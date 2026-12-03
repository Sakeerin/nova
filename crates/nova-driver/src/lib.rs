//! Compilation pipeline orchestration for Nova.
//!
//! Drives source → lex → parse → resolve → typecheck → MIR →
//! Cranelift (JIT for `nova run`, object emission + native linking for
//! `nova build`), rendering diagnostics from every stage through
//! `nova-diagnostics`. This is the crate behind `nova run`,
//! `nova build`, and `nova check`.

mod analyze;
mod link;
mod program;
mod runtime_cache;

pub use analyze::{analyze, analyze_program, Analysis, DiskSources, Options, Probe, Sources};
pub use nova_codegen_cranelift::CompiledProgram;
/// The MIR dump's forms, for the self-hosted compiler's differential test
/// (spec 5.4 §4).
pub use nova_mir::dump as mir_dump;
/// The resolution dump's forms, for the self-hosted resolver's differential
/// test (spec 5.2 §3.4).
pub use nova_resolver::dump as resolution_dump;
pub use nova_resolver::CompileTarget as Target;
/// The HIR dump's forms, for the self-hosted type checker's differential
/// test (spec 5.3 §3.3).
pub use nova_typeck::dump as hir_dump;
pub use program::{package_of, Program, Root, RootKind, Roots};
pub use runtime_cache::{set_embedded_runtime, EmbeddedRuntime};

use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use nova_diagnostics::{render, Diagnostic, FileDb, FileId, Severity, Span};
use nova_hir as hir;
use nova_hir::Ty;
use nova_pm::PackageId;
use nova_resolver::{Builtin, Def, DefId, DefKind, Definitions, ModuleId, ModuleSource, TestFn};
use program::Loaded;

/// Outcome of a pipeline invocation that may fail with user errors.
pub enum Outcome<T> {
    /// The pipeline succeeded.
    Ok(T),
    /// User-facing errors were reported (already rendered to stderr).
    Failed {
        /// Number of error-severity diagnostics.
        errors: usize,
    },
}

/// Type-check a file, printing diagnostics. `Outcome::Ok(())` means the
/// program is well-formed and would compile.
///
/// This also runs monomorphization (MIR lowering), since some checks —
/// notably trait-bound satisfaction — are performed there per
/// `12-TYPESYSTEM.md` §5.4. Without it `nova check` would call a program
/// "well-formed" that `nova run` / `nova build` then reject.
pub fn check_file(path: &Path) -> Result<Outcome<()>> {
    check_program(Program::for_file(path))
}

/// What [`check_program_counted`] rendered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Checked {
    pub errors: usize,
    /// The warnings shown. A registry package's are not (spec 3.3b §5.4).
    pub warnings: usize,
}

/// [`check_file`] on `program` (spec 3.3a §5.1). MIR runs only when the
/// program runs: its entry is `src/main.nova`, or a loose file.
pub fn check_program(program: Program) -> Result<Outcome<()>> {
    let checked = check_program_counted(program)?;
    if checked.errors > 0 {
        Ok(Outcome::Failed {
            errors: checked.errors,
        })
    } else {
        Ok(Outcome::Ok(()))
    }
}

/// [`check_program`], counting the errors and warnings it rendered.
/// Publishing's verification fails on either (spec 3.3b §6.6).
pub fn check_program_counted(program: Program) -> Result<Checked> {
    check_program_counted_for(program, Target::Native)
}

/// [`check_program`] for `target`: against its std and its rules (spec
/// `docs/superpowers/specs/2026-10-14-phase-4-0-foundations-design.md`
/// §3.1).
pub fn check_program_for(program: Program, target: Target) -> Result<Outcome<()>> {
    let checked = check_program_counted_for(program, target)?;
    if checked.errors > 0 {
        Ok(Outcome::Failed {
            errors: checked.errors,
        })
    } else {
        Ok(Outcome::Ok(()))
    }
}

/// [`check_program_counted`] for `target`.
pub fn check_program_counted_for(program: Program, target: Target) -> Result<Checked> {
    let runs = program.runs;
    let mut ctx = FrontendContext::new(program)?.for_target(target);
    if let Some((module, _tests, _fresh_def_id)) = ctx.check(false)? {
        if runs {
            let lowered = nova_mir::lower_module_with(&module, &mir_options(ctx.runtime.as_ref()));
            if let Err(diags) = lowered {
                ctx.render(&diags);
            }
        }
    }
    Ok(Checked {
        errors: ctx.errors,
        warnings: ctx.warnings,
    })
}

/// The resolution dumps of programs for one target (`nova_resolver::dump`;
/// spec
/// `docs/superpowers/specs/2026-11-02-phase-5-2-the-loader-and-the-resolver-design.md`
/// §3.4 and §4, ADRs 0053 and 0054), under `check`'s pipeline or `nova
/// test`'s, with std's modules lexed and parsed once for them all, as the
/// self-hosted resolver parses them: each program's own file database
/// registers std's modules first, so their ids, and the parsed trees'
/// spans, are the same in every program.
pub struct ResolutionDumps {
    target: Target,
    test: bool,
    std: nova_resolver::SharedStd,
    /// A file database holding std's files alone, each program's starting
    /// point, and their labels: registered once, as std is parsed once.
    std_db: FileDb,
    std_labels: Vec<(FileId, String)>,
    /// Whether each program reads std resolved once
    /// ([`nova_resolver::resolve_program_with_shared_std`]), or resolves
    /// it again, as `check` does ([`ResolutionDumps::unshared`]).
    shared: bool,
}

impl ResolutionDumps {
    /// std's modules for `target`, parsed, and `std/test` after them under
    /// test mode (`test`), as `nova test` registers it.
    /// std is also resolved once, and each program reads it (5.2b, ADR
    /// 0054 §9).
    pub fn new(target: Target, test: bool) -> ResolutionDumps {
        let mut db = FileDb::new();
        let (std_files, extra, labels) = register_std_for(&mut db, target, test);
        let parsed = nova_resolver::parse_std(target, &std_files, extra);
        ResolutionDumps {
            target,
            test,
            std: nova_resolver::SharedStd::new(target, parsed),
            std_db: db,
            std_labels: labels,
            shared: true,
        }
    }

    /// [`ResolutionDumps::new`], each program resolving std again, as
    /// `check` resolves it: the dumps are the same, which a test checks.
    pub fn unshared(target: Target, test: bool) -> ResolutionDumps {
        ResolutionDumps {
            shared: false,
            ..ResolutionDumps::new(target, test)
        }
    }

    /// The resolution dump of the program whose root is `path`, as `nova
    /// check FILE` takes it (`Program::for_file`): a loose file and the
    /// files beside it that it imports, or, for a file directly in a
    /// package's `src/` or `tests/`, a module of that package, with its
    /// graph read from the `nova.toml`s. The pipeline is `check`'s up to the
    /// resolver, rendering nothing, and syncing nothing: the graph's
    /// diagnostics, the program stopped there on any error; the loader, the
    /// program stopped there on any error; then the `@test` functions
    /// stripped, and the resolver. Under test mode it is `nova test`'s
    /// (`FrontendContext::check(true)`): the root package's and a loose
    /// program's `@test` functions are kept, `std/test` joins std, and the
    /// tests of a `tests/` file are named `<file stem>::<function>`. A
    /// registry package's warnings are dropped, as `check` hides them. The
    /// dump holds what was built and every diagnostic so far. `Err` when the
    /// root cannot be read.
    pub fn dump(&self, path: &Path) -> std::io::Result<String> {
        let resolve = if self.shared {
            Resolve::Shared
        } else {
            Resolve::Full
        };
        self.front(path, resolve, false, |front| {
            nova_resolver::dump::dump_program(
                self.target,
                self.test,
                front.sources,
                front.labels,
                front.resolved,
                &front.diagnostics,
            )
        })
    }

    /// The pipeline [`ResolutionDumps::dump`] describes, up to the
    /// resolver, resolving as `resolve` says, handed to `then`. `Err` when
    /// the root cannot be read. With `only_if_runs`, a root whose program
    /// does not run, a package module but `src/main.nova`, as `check`
    /// decides it (`Program::for_file_with`), is handed on before the
    /// loader, with nothing built (the MIR dump's `runs=false`, 5.4).
    fn front<R>(
        &self,
        path: &Path,
        resolve: Resolve,
        only_if_runs: bool,
        then: impl FnOnce(Front<'_>) -> R,
    ) -> std::io::Result<R> {
        let db = self.std_db.clone();
        let mut labels = self.std_labels.clone();
        let Program {
            mut db,
            graph,
            roots,
            runs,
            diagnostics: graph_diagnostics,
        } = Program::for_file_with(path, db);
        if only_if_runs && !runs {
            return Ok(then(Front {
                db: &db,
                sources: &[],
                labels: &labels,
                runs,
                resolved: None,
                diagnostics: Vec::new(),
                registry: &HashSet::new(),
            }));
        }
        labels.extend(manifest_labels(graph.as_ref(), &graph_diagnostics));
        let has_error = |ds: &[Diagnostic]| ds.iter().any(|d| d.severity == Severity::Error);
        if has_error(&graph_diagnostics) {
            return Ok(then(Front {
                db: &db,
                sources: &[],
                labels: &labels,
                runs,
                resolved: None,
                diagnostics: graph_diagnostics,
                registry: &HashSet::new(),
            }));
        }
        let load = program::load_program(graph.as_ref(), &roots, &DiskSources, &mut db)?;
        let mut modules = load.modules;
        let registry = program::registry_files(graph.as_ref(), &modules);
        let shown = |ds: &[Diagnostic]| -> Vec<Diagnostic> {
            ds.iter()
                .filter(|d| !program::a_dependencys_warning(d, &registry))
                .cloned()
                .collect()
        };
        let mut diagnostics = graph_diagnostics;
        let loaded = shown(&load.diagnostics);
        let failed = has_error(&loaded);
        diagnostics.extend(loaded);
        if !failed {
            strip_test_functions(&mut modules, self.test);
        }
        labels.extend(modules.iter().map(|m| (m.file, m.name.clone())));
        let sources: Vec<ModuleSource> = modules
            .iter()
            .map(|m| ModuleSource {
                name: m.name.clone(),
                file: &m.ast,
                imports: m.imports.clone(),
                text: db.get_source(m.file),
                package: m.package.map(|p| p.0),
                importable: m.importable.clone(),
            })
            .collect();
        let mut resolved = (!failed).then(|| match resolve {
            Resolve::Shared => nova_resolver::resolve_program_with_shared_std(&sources, &self.std),
            Resolve::SharedForCheck => {
                nova_resolver::resolve_program_with_shared_std_for_check(&sources, &self.std)
            }
            Resolve::Full => {
                nova_resolver::resolve_program_with_std(self.target, &sources, self.std.parsed())
            }
        });
        if let Some(resolved) = &mut resolved {
            name_tests(&mut resolved.tests, &resolved.definitions, &modules);
            diagnostics.extend(shown(&resolved.diagnostics));
        }
        Ok(then(Front {
            db: &db,
            sources: &sources,
            labels: &labels,
            runs,
            resolved: resolved.as_ref(),
            diagnostics,
            registry: &registry,
        }))
    }
}

/// How [`ResolutionDumps::front`] resolves a program: with std resolved
/// once, for the resolution dump or, with std's definitions, for the type
/// checker; or in full, as `check` does.
#[derive(Clone, Copy)]
enum Resolve {
    Shared,
    SharedForCheck,
    Full,
}

/// What [`ResolutionDumps::front`] built: the files, the modules, their
/// labels, whether the program runs, the resolution once it got that far,
/// every diagnostic so far, and the registry packages' files, whose
/// warnings are not shown.
struct Front<'a> {
    db: &'a FileDb,
    sources: &'a [ModuleSource<'a>],
    labels: &'a [(FileId, String)],
    runs: bool,
    resolved: Option<&'a nova_resolver::ProgramResolution>,
    diagnostics: Vec<Diagnostic>,
    registry: &'a HashSet<FileId>,
}

/// The HIR dumps of programs for one target and mode (`nova_typeck::dump`;
/// spec
/// `docs/superpowers/specs/2026-11-06-phase-5-3-the-type-checker-and-hir-design.md`
/// §3.3, §3.4, §4.3 and §4.5, ADR 0055 and ADR 0056): [`ResolutionDumps`]'s
/// pipeline, then, when it stopped on no error, the type checker with
/// `check`'s options (the sources, no probe, no index): the item passes and
/// the bodies. std is parsed, resolved, its items collected
/// and its bodies checked once, and each program reads std's tables
/// rebased past its own ([`nova_typeck::check_program_shared`]), its own
/// bodies alone checked; should std alone give a diagnostic or hold a test,
/// every program is checked in full, and so is a program that implements
/// anything on a type it does not own
/// ([`nova_typeck::implements_on_a_type_it_does_not_own`]).
pub struct HirDumps {
    front: ResolutionDumps,
    items: nova_typeck::SharedItems,
    shared: bool,
    /// The roots the shared path handed to the full check, in order.
    fallbacks: std::sync::Mutex<Vec<std::path::PathBuf>>,
}

impl HirDumps {
    /// std's modules for `target`, parsed, resolved, their items collected
    /// and their bodies checked once, under test mode with `std/test`
    /// (`test`).
    pub fn new(target: Target, test: bool) -> HirDumps {
        let front = ResolutionDumps::new(target, test);
        let alone = front.std.alone();
        let items = nova_typeck::SharedItems::new(
            &alone.file,
            &alone.definitions,
            &nova_typeck::CheckOptions {
                sources: Some(&front.std_db),
                ..Default::default()
            },
        );
        let shared = front.std.shareable() && items.shareable();
        HirDumps {
            front,
            items,
            shared,
            fallbacks: std::sync::Mutex::new(Vec::new()),
        }
    }

    /// [`HirDumps::new`], each program resolving and checking std again,
    /// as `check` does: the dumps are the same, which a test checks.
    pub fn unshared(target: Target, test: bool) -> HirDumps {
        HirDumps {
            shared: false,
            ..HirDumps::new(target, test)
        }
    }

    /// The roots whose check the shared path handed to the full one
    /// because they implement something on a type they do not own, in the
    /// order they were dumped.
    pub fn fallbacks(&self) -> Vec<std::path::PathBuf> {
        self.fallbacks.lock().map(|f| f.clone()).unwrap_or_default()
    }

    /// The HIR dump of the program whose root is `path`, taken as
    /// [`ResolutionDumps::dump`] takes it: the type checker's item tables,
    /// its functions and every diagnostic so far, or, for a program that
    /// stopped before the type checker, `checked=false` and the
    /// diagnostics. `Err` when the root cannot be read.
    pub fn dump(&self, path: &Path) -> std::io::Result<String> {
        let dumps = self.dumps(path, Wanted::HIR)?;
        Ok(dumps.hir.unwrap_or_default())
    }

    /// The dumps `wanted` names of the program whose root is `path`, from
    /// one check: shared when it can be, in full otherwise, the root then
    /// listed among the fallbacks. `Err` when the root cannot be read.
    fn dumps(&self, path: &Path, wanted: Wanted) -> std::io::Result<RootDumps> {
        if self.shared {
            if let Some(dumps) = self.dumps_with(path, Resolve::SharedForCheck, wanted)? {
                return Ok(dumps);
            }
            if let Ok(mut fallbacks) = self.fallbacks.lock() {
                fallbacks.push(path.to_path_buf());
            }
        }
        Ok(self
            .dumps_with(path, Resolve::Full, wanted)?
            .unwrap_or_default())
    }

    /// [`HirDumps::dumps`], resolving as `resolve` says: `None` when the
    /// shared path cannot check the program, which the full path then
    /// checks. The MIR dump's program is checked as the HIR dump's, then,
    /// when it gave no error, its entry `main` kept
    /// ([`keep_the_entry_main`]) and lowered natively ([`MirDumps`]).
    fn dumps_with(
        &self,
        path: &Path,
        resolve: Resolve,
        wanted: Wanted,
    ) -> std::io::Result<Option<RootDumps>> {
        let target = self.front.target;
        let test = self.front.test;
        let mir_only = !wanted.hir;
        self.front.front(path, resolve, mir_only, |front| {
            let mut dumps = RootDumps::default();
            let stopped = front
                .diagnostics
                .iter()
                .any(|d| d.severity == Severity::Error);
            let Some(resolved) = front.resolved.filter(|_| !stopped) else {
                if wanted.hir {
                    dumps.hir = Some(nova_typeck::dump::dump_program(
                        target,
                        test,
                        front.labels,
                        None,
                        &front.diagnostics,
                    ));
                }
                let runs = front.runs;
                dumps.mir_forms(front.labels, wanted, |_| {
                    if runs {
                        nova_mir::dump::Reached::NotChecked
                    } else {
                        nova_mir::dump::Reached::NotRun
                    }
                });
                return Some(dumps);
            };
            let options = nova_typeck::CheckOptions {
                sources: Some(front.db),
                ..Default::default()
            };
            let (file, defs) = (&resolved.file, &resolved.definitions);
            let checked = match resolve {
                Resolve::SharedForCheck => {
                    nova_typeck::check_program_shared(file, defs, &options, &self.items)?
                }
                _ => nova_typeck::check_program(file, defs, &options),
            };
            let shown: Vec<Diagnostic> = checked
                .diagnostics
                .iter()
                .filter(|d| !program::a_dependencys_warning(d, front.registry))
                .cloned()
                .collect();
            let checked_clean = !shown.iter().any(|d| d.severity == Severity::Error);
            if wanted.hir {
                let mut diagnostics = front.diagnostics.clone();
                diagnostics.extend(shown);
                dumps.hir = Some(nova_typeck::dump::dump_program(
                    target,
                    test,
                    front.labels,
                    Some((resolved, &checked)),
                    &diagnostics,
                ));
            }
            if !(wanted.mir || wanted.before) {
                return Some(dumps);
            }
            if !front.runs {
                dumps.mir_forms(front.labels, wanted, |_| nova_mir::dump::Reached::NotRun);
                return Some(dumps);
            }
            if !checked_clean {
                dumps.mir_forms(front.labels, wanted, |_| {
                    nova_mir::dump::Reached::NotChecked
                });
                return Some(dumps);
            }
            // The full check's module: std's checked functions spliced into
            // the shared check's, their ids moved (5.4, spec §5).
            let mut module = match resolve {
                Resolve::SharedForCheck => nova_typeck::shared_module(checked, &self.items),
                _ => checked.into_module(),
            };
            keep_the_entry_main(&mut module, defs);
            let lowered = |stop_before_async: bool| {
                nova_mir::lower_module_with(
                    &module,
                    &nova_mir::Options {
                        stop_before_async,
                        ..mir_options(None)
                    },
                )
            };
            let after = wanted.mir.then(|| lowered(false));
            let before = wanted.before.then(|| lowered(true));
            dumps.mir_forms(front.labels, wanted, |before_async| {
                let result = if before_async { &before } else { &after };
                nova_mir::dump::Reached::Lowered {
                    result: result.as_ref().expect("a form asked for is lowered"),
                    async_lowered: !before_async,
                }
            });
            // The after form's module, which `build --release` emits
            // (5.5a, spec §3.3), is the one the `.ll` is made of.
            if let (true, Some(Ok(module)), Some(mir)) = (wanted.ll, &after, &mut dumps.mir) {
                mir.push_str(&ll_part(module));
            }
            Some(dumps)
        })
    }
}

/// Which dumps of a root one check gives: the HIR dump's, the MIR dump's
/// after the async transform and before it (5.4), and, after the after
/// form of a root that lowered, its `.ll` (5.5a).
#[derive(Clone, Copy)]
struct Wanted {
    hir: bool,
    mir: bool,
    before: bool,
    ll: bool,
}

impl Wanted {
    const HIR: Wanted = Wanted {
        hir: true,
        mir: false,
        before: false,
        ll: false,
    };

    /// Every dump but the `.ll`: the driver's guard's, natively. The `.ll`
    /// is a function of the after form's module alone, so equal MIR gives
    /// an equal `.ll` (5.5a, spec §3.3).
    #[cfg(test)]
    const ALL: Wanted = Wanted {
        hir: true,
        mir: true,
        before: true,
        ll: false,
    };
}

/// A root's `.ll` part, after its MIR after form (5.5a, spec
/// `docs/superpowers/specs/2026-11-18-phase-5-5a-the-ll-emitter-design.md`
/// §4): `(Ll ok)` and `nova_codegen_llvm::compile_ir`'s text of `module`,
/// byte for byte, ending in its own line break; or, when the emitter
/// refuses the module, one line `(Ll error "…")`, the emitter's own words
/// quoted as the dumps quote a string, without `build --release`'s context
/// line.
fn ll_part(module: &nova_mir::Module) -> String {
    match nova_codegen_llvm::compile_ir(module) {
        Ok(ir) => format!("(Ll ok)\n{ir}"),
        Err(e) => {
            let mut part = String::from("(Ll error ");
            nova_resolver::dump::quote(&mut part, &e.to_string());
            part.push_str(")\n");
            part
        }
    }
}

/// One root's dumps, as [`Wanted`] asked for them.
#[derive(Debug, Default, PartialEq, Eq)]
struct RootDumps {
    hir: Option<String>,
    mir: Option<String>,
    before: Option<String>,
}

impl RootDumps {
    /// The MIR forms `wanted` names, each from `reached`, given whether it
    /// is the before form.
    fn mir_forms<'a>(
        &mut self,
        labels: &[(FileId, String)],
        wanted: Wanted,
        reached: impl Fn(bool) -> nova_mir::dump::Reached<'a>,
    ) {
        if wanted.mir {
            self.mir = Some(nova_mir::dump::dump_program(labels, reached(false)));
        }
        if wanted.before {
            self.before = Some(nova_mir::dump::dump_program(labels, reached(true)));
        }
    }
}

/// The MIR dumps of programs, natively (`nova_mir::dump`; spec
/// `docs/superpowers/specs/2026-11-14-phase-5-4-mir-design.md` §3.3, ADR
/// 0057): for each root, a program that does not run, as `check` decides
/// it, is `runs=false`, before the front end; otherwise [`HirDumps`]'s
/// pipeline and check, and, when neither gave an error, the full check's
/// module, the entry `main` kept and the module lowered natively, after
/// the async transform or, with `before_async`, before it. std's checked
/// functions are kept once and spliced into each program's shared check
/// with their ids moved ([`nova_typeck::shared_module`], spec §5); a
/// program the shared path cannot check, and every program when std alone
/// gives a diagnostic or holds a test, is checked in full. With `ll`, the
/// after form of a root that lowered is followed by its `.ll`
/// ([`ll_part`], 5.5a): `nova_codegen_llvm::compile_ir` of the module the
/// after form prints, which is the module `build --release` emits. A user
/// sees nothing of it: `check`, `build`, `run`, `test` and the language
/// server keep their own paths.
pub struct MirDumps {
    hir: HirDumps,
    before_async: bool,
    ll: bool,
}

impl MirDumps {
    /// std's modules, natively, parsed, resolved, their items collected
    /// and their bodies checked once, each program's dump after the async
    /// transform or, with `before_async`, before it; with `ll`, the after
    /// form followed by the `.ll` (the before form takes none).
    pub fn new(before_async: bool, ll: bool) -> MirDumps {
        MirDumps {
            hir: HirDumps::new(Target::Native, false),
            before_async,
            ll,
        }
    }

    /// [`MirDumps::new`], each program resolving and checking std again,
    /// as `check` does: the dumps are the same, which a test checks.
    pub fn unshared(before_async: bool, ll: bool) -> MirDumps {
        MirDumps {
            hir: HirDumps::unshared(Target::Native, false),
            before_async,
            ll,
        }
    }

    /// The roots whose check the shared path handed to the full one, in
    /// the order they were dumped ([`HirDumps::fallbacks`]).
    pub fn fallbacks(&self) -> Vec<std::path::PathBuf> {
        self.hir.fallbacks()
    }

    /// The MIR dump of the program whose root is `path` (the type's docs).
    /// `Err` when the root cannot be read.
    pub fn dump(&self, path: &Path) -> std::io::Result<String> {
        let wanted = Wanted {
            hir: false,
            mir: !self.before_async,
            before: self.before_async,
            ll: self.ll && !self.before_async,
        };
        let dumps = self.hir.dumps(path, wanted)?;
        Ok(if self.before_async {
            dumps.before
        } else {
            dumps.mir
        }
        .unwrap_or_default())
    }
}

/// std's part of the HIR dump for `target`, under test mode with `std/test`
/// (`test`): the item tables and the functions of a program of no module of
/// its own, which are std's in every program, and every diagnostic, the
/// resolver's and the type checker's.
pub fn dump_std_hir(target: Target, test: bool) -> String {
    let mut db = FileDb::new();
    let (std_files, extra, labels) = register_std_for(&mut db, target, test);
    let resolved = nova_resolver::resolve_program_for(target, &[], &std_files, extra);
    let options = nova_typeck::CheckOptions {
        sources: Some(&db),
        ..Default::default()
    };
    let checked = nova_typeck::check_program(&resolved.file, &resolved.definitions, &options);
    let mut diagnostics = resolved.diagnostics.clone();
    diagnostics.extend(checked.diagnostics.iter().cloned());
    nova_typeck::dump::dump_std(target, test, &labels, &resolved, &checked, &diagnostics)
}

/// The label of each manifest a program's graph read (ADR 0054 §1):
/// `nova.toml` for the root package's, and `<import name>/nova.toml` for a
/// dependency's, the name its modules' labels begin with. Without a graph
/// only the root's manifest was read, and every file the graph's
/// diagnostics name is it.
fn manifest_labels(
    graph: Option<&nova_pm::Graph>,
    diagnostics: &[Diagnostic],
) -> Vec<(FileId, String)> {
    match graph {
        Some(graph) => graph
            .packages
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let label = if i == 0 {
                    nova_pm::MANIFEST.to_string()
                } else {
                    format!("{}/{}", p.import_name, nova_pm::MANIFEST)
                };
                (p.manifest_file, label)
            })
            .collect(),
        None => {
            let mut files: Vec<FileId> = Vec::new();
            for label in diagnostics.iter().flat_map(|d| &d.labels) {
                if !files.contains(&label.span.file) {
                    files.push(label.span.file);
                }
            }
            files
                .into_iter()
                .map(|file| (file, nova_pm::MANIFEST.to_string()))
                .collect()
        }
    }
}

/// std's part of the resolution dump for `target`, under test mode with
/// `std/test` (`test`): the resolution of a program of no module of its
/// own, which is std's in every program.
pub fn dump_std_resolution(target: Target, test: bool) -> String {
    let mut db = FileDb::new();
    let (std_files, extra, labels) = register_std_for(&mut db, target, test);
    let resolved = nova_resolver::resolve_program_for(target, &[], &std_files, extra);
    nova_resolver::dump::dump_std(target, test, &labels, &resolved)
}

/// Register each of `target`'s std modules in `db` as `check` does, as
/// `<std/core>`: their ids, in order, and each id with that name.
fn register_std(db: &mut FileDb, target: Target) -> (Vec<FileId>, Vec<(FileId, String)>) {
    let mut ids = Vec::new();
    let mut labels = Vec::new();
    for &(name, src) in target.std_modules() {
        let short = name.strip_prefix("$std.").unwrap_or(name);
        let label = format!("<std/{short}>");
        let id = db.add(label.clone(), src);
        ids.push(id);
        labels.push((id, label));
    }
    (ids, labels)
}

/// [`register_std`], then, under test mode, `std/test` as `nova test`
/// registers it (`FrontendContext::check`): the target's std ids, the
/// extra module the resolver takes, and every id with its name.
#[allow(clippy::type_complexity)]
fn register_std_for(
    db: &mut FileDb,
    target: Target,
    test: bool,
) -> (
    Vec<FileId>,
    Option<((&'static str, &'static str), FileId)>,
    Vec<(FileId, String)>,
) {
    let (ids, mut labels) = register_std(db, target);
    let extra = test.then(|| {
        let (name, src) = nova_resolver::STD_TEST_MODULE;
        let short = name.strip_prefix("$std.").unwrap_or(name);
        let label = format!("<std/{short}>");
        let id = db.add(label.clone(), src);
        labels.push((id, label));
        (nova_resolver::STD_TEST_MODULE, id)
    });
    (ids, extra, labels)
}

/// The stack of the threads the pipeline runs on: every command's (`nova`'s
/// `main`), the language server's checker's and `nova dev`'s rebuilds'
/// (spec
/// `docs/superpowers/specs/2026-10-30-phase-5-1-the-lexer-the-parser-and-the-ast-design.md`
/// §4.4, ADR 0052). The parser recurses once per level of nesting, up to
/// `nova_parser::MAX_DEPTH`, and the stages after it about once per node,
/// so a debug build on Windows' 1 MB main thread could overflow before the
/// parser's limit; with 64 MB, the limit, not the platform, decides what a
/// deep input meets. The WASM backend's own thread has 256 MB.
pub const PIPELINE_STACK: usize = 64 << 20;

/// Compile a file to native code via the Cranelift JIT.
pub fn compile_file(path: &Path) -> Result<Outcome<CompiledProgram>> {
    compile_program(Program::for_file(path))
}

/// [`compile_file`] on `program`.
pub fn compile_program(program: Program) -> Result<Outcome<CompiledProgram>> {
    let mir = match lower_to_mir(program)? {
        Outcome::Ok(mir) => mir,
        Outcome::Failed { errors } => return Ok(Outcome::Failed { errors }),
    };
    match nova_codegen_cranelift::compile_jit(&mir) {
        Ok(program) => Ok(Outcome::Ok(program)),
        Err(e) => {
            // An unresolvable `extern` symbol is a user error (the symbol isn't
            // in the C runtime / any loaded library), not a compiler bug — the
            // JIT can only discover it at finalize time. Report it as a clean
            // diagnostic, mirroring the `nova build` linker-error path.
            if let Some(sym) = e.downcast_ref::<nova_codegen_cranelift::UnresolvedExternSymbol>() {
                let diag = Diagnostic::error(
                    "E0902",
                    format!(
                        "{sym} at run time; an `extern` function must be provided by the \
                         C runtime or an already-loaded library (a `nova build` executable \
                         resolves it at link time instead)"
                    ),
                );
                render::emit_all(&FileDb::new(), &[diag]);
                return Ok(Outcome::Failed { errors: 1 });
            }
            Err(e).context("internal codegen error (this is a compiler bug)")
        }
    }
}

/// Compile a file to a standalone native executable (`nova build`).
///
/// Emits a Cranelift object file next to `output`, links it with the
/// `nova-runtime` static library through the platform linker, and removes
/// the intermediate object on success.
pub fn build_file(path: &Path, output: &Path) -> Result<Outcome<PathBuf>> {
    build_program(Program::for_file(path), output)
}

/// [`build_file`] on `program`.
pub fn build_program(program: Program, output: &Path) -> Result<Outcome<PathBuf>> {
    let mir = match lower_to_mir(program)? {
        Outcome::Ok(mir) => mir,
        Outcome::Failed { errors } => return Ok(Outcome::Failed { errors }),
    };
    let bytes = nova_codegen_cranelift::compile_object(&mir)
        .context("internal codegen error (this is a compiler bug)")?;

    let obj_ext = if cfg!(windows) { "obj" } else { "o" };
    let obj_path = intermediate(output, obj_ext);
    std::fs::write(&obj_path, bytes)
        .with_context(|| format!("failed to write {}", obj_path.display()))?;

    let linked = link::link_executable(&obj_path, output);
    let _ = std::fs::remove_file(&obj_path);
    linked?;
    Ok(Outcome::Ok(output.to_path_buf()))
}

/// Build `program` for WASM into `out_dir`: `index.html`, `app.js` and
/// `app.wasm`, replacing those three and leaving the rest of the directory
/// alone (spec
/// `docs/superpowers/specs/2026-10-14-phase-4-0-foundations-design.md`
/// §7).
pub fn build_program_wasm(program: Program, out_dir: &Path) -> Result<Outcome<PathBuf>> {
    let mir = match lower_to_mir_for(program, Target::Wasm)? {
        Outcome::Ok(mir) => mir,
        Outcome::Failed { errors } => return Ok(Outcome::Failed { errors }),
    };
    let output = nova_codegen_wasm::compile_module(&mir).map_err(|e| {
        if e.is::<nova_codegen_wasm::Limit>() {
            e
        } else {
            e.context("internal WASM codegen error (this is a compiler bug)")
        }
    })?;
    let app_js = nova_codegen_wasm::shim(&output.imports)
        .context("internal WASM codegen error (this is a compiler bug)")?;
    std::fs::create_dir_all(out_dir)
        .with_context(|| format!("failed to create {}", out_dir.display()))?;
    for (name, bytes) in [
        ("index.html", nova_codegen_wasm::INDEX_HTML.as_bytes()),
        ("app.js", app_js.as_bytes()),
        ("app.wasm", output.wasm.as_slice()),
        ("package.json", nova_codegen_wasm::PACKAGE_JSON.as_bytes()),
    ] {
        let path = out_dir.join(name);
        std::fs::write(&path, bytes)
            .with_context(|| format!("failed to write {}", path.display()))?;
    }
    Ok(Outcome::Ok(out_dir.to_path_buf()))
}

/// An intermediate-file path derived from `output` that can never alias it:
/// the full output file name plus `.nova.<ext>` (so even `-o out.ll` /
/// `-o out.obj` yield a distinct `out.ll.nova.ll` / `out.obj.nova.obj` and the
/// final binary is never overwritten or deleted as an intermediate).
fn intermediate(output: &Path, ext: &str) -> PathBuf {
    let mut name = output
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_else(|| std::ffi::OsString::from("out"));
    name.push(".nova.");
    name.push(ext);
    output.with_file_name(name)
}

/// Compile a file to an optimized standalone executable via the LLVM backend
/// (`nova build --release`).
///
/// Emits textual LLVM IR next to `output`, compiles it to an object file with
/// a discovered LLVM toolchain (`clang`/`llc`, `-O2`), then links it with the
/// `nova-runtime` static library through the same platform linker as the debug
/// build. If no LLVM toolchain is found the generated `.ll` is left in place
/// and a helpful error is returned.
pub fn build_file_release(path: &Path, output: &Path) -> Result<Outcome<PathBuf>> {
    build_program_release(Program::for_file(path), output)
}

/// [`build_file_release`] on `program`.
pub fn build_program_release(program: Program, output: &Path) -> Result<Outcome<PathBuf>> {
    let mir = match lower_to_mir(program)? {
        Outcome::Ok(mir) => mir,
        Outcome::Failed { errors } => return Ok(Outcome::Failed { errors }),
    };
    let ir = nova_codegen_llvm::compile_ir(&mir)
        .context("internal LLVM IR generation error (this is a compiler bug)")?;

    let ll_path = intermediate(output, "ll");
    std::fs::write(&ll_path, ir.as_bytes())
        .with_context(|| format!("failed to write {}", ll_path.display()))?;

    let obj_ext = if cfg!(windows) { "obj" } else { "o" };
    let obj_path = intermediate(output, obj_ext);

    // Compile IR → object, then link. Keep the `.ll` on failure (for the LLVM
    // toolchain to be pointed at or for inspection); remove it on success.
    let result = link::compile_ir_to_object(&ll_path, &obj_path)
        .and_then(|()| link::link_executable(&obj_path, output));
    let _ = std::fs::remove_file(&obj_path);
    match result {
        Ok(()) => {
            let _ = std::fs::remove_file(&ll_path);
            Ok(Outcome::Ok(output.to_path_buf()))
        }
        Err(e) => Err(e.context(format!(
            "release build failed; generated LLVM IR left at {}",
            ll_path.display()
        ))),
    }
}

/// A name no Nova source can ever produce for a top-level function: the
/// lexer's identifier grammar is `[a-zA-Z_][a-zA-Z0-9_]*` (`nova-lexer/src/
/// lib.rs`'s `RawToken::Ident` regex), which cannot lex a `.` inside one
/// `Ident` token — the same "impossible in surface syntax" property
/// `nova_mir::mangle` already relies on (its symbols are `name.<def_id>`).
/// `build_test_binary` uses this to rename a user's own `main`, if the
/// source declares one, so it cannot be mistaken for the synthesized one.
const SHADOWED_USER_MAIN_NAME: &str = "main.shadowed_by_nova_test";

/// What every function called `main` outside the entry module is renamed
/// to (spec
/// `docs/superpowers/specs/2026-10-08-phase-3-3a-local-packages-design.md`
/// §4.6): a name the lexer cannot produce, like
/// [`SHADOWED_USER_MAIN_NAME`].
const NOT_THE_ENTRY_MAIN: &str = "main.not_the_entry";

/// The test function each doc test module adds (spec
/// `docs/superpowers/specs/2026-10-11-phase-3-5b-doc-tests-design.md`
/// §5.2): in a program of doc tests, the only `@test` function collected.
/// Each module is its own namespace, so each can use this name.
pub const DOC_TEST_FUNCTION: &str = "nova_doctest";

/// `std/rt`'s functions in `module`, by name (spec
/// `docs/superpowers/specs/2026-10-14-phase-4-0-foundations-design.md`
/// §5.4).
fn runtime_impls(module: &hir::Module, definitions: &Definitions) -> nova_mir::RuntimeImpls {
    let mut impls = nova_mir::RuntimeImpls::default();
    for function in &module.functions {
        let def = definitions.defs().get(function.def_id.0 as usize);
        if let Some(Def {
            kind: DefKind::Fn { item_index },
            ..
        }) = def
        {
            if definitions.module_name(definitions.module_of(*item_index)) == "$std.rt" {
                impls
                    .functions
                    .insert(function.name.clone(), function.def_id);
            }
        }
    }
    impls
}

/// The options MIR lowering takes for this context's target.
fn mir_options(runtime: Option<&nova_mir::RuntimeImpls>) -> nova_mir::Options<'_> {
    nova_mir::Options {
        runtime,
        ..Default::default()
    }
}

/// Rename every `main` declared outside the entry module, `ModuleId(0)`,
/// so that `nova_mir::lower_module`'s search by name finds the entry's own
/// `main`, or reports E0601 (spec 3.3a §4.6). A call reaches its function
/// by `DefId`, so the rename breaks no call.
fn keep_the_entry_main(module: &mut hir::Module, definitions: &Definitions) {
    for function in &mut module.functions {
        if function.name != "main" {
            continue;
        }
        let def = definitions.defs().get(function.def_id.0 as usize);
        if let Some(Def {
            kind: DefKind::Fn { item_index },
            ..
        }) = def
        {
            if definitions.module_of(*item_index) != ModuleId(0) {
                function.name = NOT_THE_ENTRY_MAIN.to_string();
            }
        }
    }
}

/// Name each test of a `tests/` file `<file stem>::<function>` (spec 3.3a
/// §4.6). The synthesized `main` prints these names as its inventory, so
/// `nova test` and the binary agree on them.
fn name_tests(tests: &mut [TestFn], definitions: &Definitions, modules: &[Loaded]) {
    for test in tests {
        let def = definitions.defs().get(test.def_id.0 as usize);
        let Some(Def {
            kind: DefKind::Fn { item_index },
            ..
        }) = def
        else {
            continue;
        };
        let module = definitions.module_of(*item_index).0 as usize;
        if let Some(module) = modules.get(module).filter(|m| m.test_file) {
            test.name = format!(
                "{}::{}",
                FrontendContext::module_name(&module.path),
                test.name
            );
        }
    }
}

/// Compile `path` as a test binary (`nova test`, Task 5): `main` is
/// synthesized to dispatch to exactly one collected `@test` by index
/// (`Builtin::TestSelector`) rather than to the file's own `main` — a test
/// file need not define one, since a missing `main` is enforced only at MIR
/// lowering (`E0601` in `nova_mir::lower_module`), which the synthesized
/// function supplies before that check ever runs.
///
/// If the source *does* declare its own `main`, that function is renamed
/// (never removed — something else in the module may still call it by
/// `DefId`) before the synthesized dispatcher is pushed, so the dispatcher
/// is the only function left named `"main"`. This matters because
/// `nova-mir/src/mono.rs`'s entry-point search is
/// `module.functions.iter().find(|f| f.name == "main")` — the *first*
/// match — while pushing onto `module.functions` puts the dispatcher
/// *last*: without the rename, a source file with both `@test` functions
/// and its own `main` would silently run the user's `main` instead of any
/// test, compiling and linking cleanly with no diagnostic anywhere.
///
/// Returns the built executable's path and the collected tests in source
/// order, so a caller can run the binary once per test with `NOVA_TEST_INDEX`
/// set without recompiling or re-deriving either the path or the inventory
/// from the source again.
pub fn build_test_binary(path: &Path) -> Result<(PathBuf, Vec<TestFn>)> {
    build_test_program(Program::for_file(path))
}

/// Rewrites a diagnostic before it is counted and rendered, with the
/// program's files at hand (spec
/// `docs/superpowers/specs/2026-10-11-phase-3-5b-doc-tests-design.md` §7):
/// it may move the diagnostic's labels into other files of the database,
/// adding them. `false` hides a warning; an error is always shown.
pub type MapDiagnostic<'a> = dyn Fn(&mut FileDb, &mut Diagnostic) -> bool + 'a;

/// The text of the std module a program's `FileDb` names `name`, such as
/// `<std/time>`, or `None` for any other name. The build adds std's modules
/// to the database only after loading, so a [`MapDiagnostic`] that shows a
/// diagnostic in one, as a std doc test's does (spec 3.5b §7), reads its
/// text here.
pub fn std_source(name: &str) -> Option<&'static str> {
    let short = name.strip_prefix("<std/")?.strip_suffix('>')?;
    nova_resolver::STD_MODULES
        .iter()
        .chain(std::iter::once(&nova_resolver::STD_TEST_MODULE))
        .chain(&nova_resolver::WASM_STD_MODULES)
        .find(|(module, _)| module.strip_prefix("$std.") == Some(short))
        .map(|&(_, text)| text)
}

/// [`build_test_binary`] on `program`: the test binary of its roots.
pub fn build_test_program(program: Program) -> Result<(PathBuf, Vec<TestFn>)> {
    build_test_program_with(program, &DiskSources, None)
}

/// [`build_test_program`], reading every module through `sources`, and
/// passing each diagnostic through `map` before it is counted and rendered
/// (spec 3.5b §7, §11.2). Doc tests are modules no file holds.
pub fn build_test_program_with(
    program: Program,
    sources: &dyn Sources,
    map: Option<&MapDiagnostic>,
) -> Result<(PathBuf, Vec<TestFn>)> {
    let entry = program
        .roots
        .first()
        .map(|root| root.path.clone())
        .unwrap_or_default();
    let mut ctx = FrontendContext::with(program, sources, map)?;
    let Some((mut module, tests, fresh_def_id)) = ctx.check(true)? else {
        anyhow::bail!(
            "could not compile due to {} previous error{}",
            ctx.errors,
            if ctx.errors == 1 { "" } else { "s" }
        );
    };
    for f in &mut module.functions {
        if f.name == "main" {
            f.name = SHADOWED_USER_MAIN_NAME.to_string();
        }
    }
    module
        .functions
        .push(synthesize_test_main(fresh_def_id, &tests));

    let mir = match nova_mir::lower_module(&module) {
        Ok(mir) => mir,
        Err(diags) => {
            ctx.render(&diags);
            anyhow::bail!(
                "could not compile due to {} previous error{}",
                ctx.errors,
                if ctx.errors == 1 { "" } else { "s" }
            );
        }
    };
    let bytes = nova_codegen_cranelift::compile_object(&mir)
        .context("internal codegen error (this is a compiler bug)")?;

    // A caller-distinguishing directory, keyed on the *canonicalized* input
    // path rather than its file stem: fixtures overwhelmingly share the
    // name `main.nova` (50 occurrences in this workspace's own
    // `nova-cli/tests/run_tests.rs` alone), so two different source files in
    // two different directories must not resolve to the same output path —
    // a real race under `cargo test`'s default parallelism (a locked-file
    // link error on Windows; a binary overwritten mid-execution on Unix).
    let dir = std::env::temp_dir()
        .join("nova-test-bin")
        .join(path_fingerprint(&entry));
    std::fs::create_dir_all(&dir).with_context(|| format!("failed to create {}", dir.display()))?;
    let output = dir.join(format!(
        "{}{}",
        FrontendContext::module_name(&entry),
        std::env::consts::EXE_SUFFIX
    ));

    let obj_ext = if cfg!(windows) { "obj" } else { "o" };
    let obj_path = intermediate(&output, obj_ext);
    std::fs::write(&obj_path, bytes)
        .with_context(|| format!("failed to write {}", obj_path.display()))?;

    let linked = link::link_executable(&obj_path, &output);
    let _ = std::fs::remove_file(&obj_path);
    linked?;
    Ok((output, tests))
}

/// A short, deterministic fingerprint of `path`'s canonicalized form, for
/// `build_test_binary`'s output directory. Canonicalizing first means two
/// different relative spellings of the same file collide on purpose, while
/// two files that merely share a name in different directories do not. A
/// path no file holds, such as a doc test's (spec 3.5b §11.2), is joined
/// onto the current directory instead, so two packages' relative
/// `<doc tests>/doc0.nova` do not share a binary.
fn path_fingerprint(path: &Path) -> String {
    let canon = path.canonicalize().unwrap_or_else(|_| {
        std::env::current_dir()
            .map(|dir| dir.join(path))
            .unwrap_or_else(|_| path.to_path_buf())
    });
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    canon.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

/// A zero-width span at the dummy file: there is no source location for a
/// hand-built `hir::Function`, so every node `synthesize_test_main` builds
/// uses the same sentinel `FileId::DUMMY` documents itself for.
fn dummy_span() -> Span {
    Span::point(0, FileId::DUMMY)
}

fn expr(kind: hir::ExprKind, ty: Ty) -> hir::Expr {
    hir::Expr {
        kind,
        ty,
        span: dummy_span(),
    }
}

/// Build the dispatching `main` that `build_test_binary` adds to the module.
///
/// Constructed directly as an `hir::Function` — mirroring the synthetic
/// `main` `nova-mir/src/mono.rs`'s own unit tests build, field for field —
/// rather than as generated Nova source. Generated source is how `std`
/// reaches a program, but it would route through the resolver, which
/// enforces `pub`, and `@test` functions are deliberately not `pub`;
/// constructing the HIR directly sidesteps visibility rather than fighting
/// it. Because `nova-mir/src/mono.rs`'s monomorphizer locates the entry point
/// by the name `"main"`, not by `def_id`, nothing downstream needs to know
/// this particular `main` was synthesized rather than parsed.
///
/// Body: bind `test_selector()` to local 0 (`sel`), then one
/// `if sel == i { test_i() }` per collected test in source order, then
/// (reached only when `sel` matched none of them — including whenever
/// `sel < 0`, the documented sentinel) print the inventory: a count line,
/// then one name per line.
fn synthesize_test_main(main_id: DefId, tests: &[TestFn]) -> hir::Function {
    let sel = hir::LocalId(0);

    let mut stmts = vec![expr(
        hir::ExprKind::Let {
            local: sel,
            init: Box::new(expr(
                hir::ExprKind::Call {
                    func: hir::Callee::Builtin(Builtin::TestSelector),
                    type_args: Vec::new(),
                    args: Vec::new(),
                },
                Ty::Int,
            )),
        },
        Ty::Unit,
    )];

    for (i, t) in tests.iter().enumerate() {
        let cond = expr(
            hir::ExprKind::Binary {
                op: hir::BinOp::Eq,
                lhs: Box::new(expr(hir::ExprKind::Local(sel), Ty::Int)),
                rhs: Box::new(expr(hir::ExprKind::IntLit(i as i64), Ty::Int)),
            },
            Ty::Bool,
        );
        let call = expr(
            hir::ExprKind::Call {
                func: hir::Callee::Def(t.def_id),
                type_args: Vec::new(),
                args: Vec::new(),
            },
            // `nova-resolver`'s `test_shape_violations` rejects a `@test`
            // function that is `async` or returns non-`Unit` (E0084), so every
            // callee here is an ordinary `Unit`-typed function. Both halves are
            // load-bearing: the direct call below neither awaits nor polls, so
            // an `async` callee would be the future-building wrapper and this
            // `if` would allocate a state object and discard it, running none
            // of the test's body.
            Ty::Unit,
        );
        stmts.push(expr(
            hir::ExprKind::If {
                cond: Box::new(cond),
                then: Box::new(call),
                else_: None,
            },
            Ty::Unit,
        ));
    }

    let println = |s: String| {
        expr(
            hir::ExprKind::Call {
                func: hir::Callee::Builtin(Builtin::Println),
                type_args: Vec::new(),
                args: vec![expr(hir::ExprKind::StrLit(s), Ty::String)],
            },
            Ty::Unit,
        )
    };
    let mut inventory = vec![println(tests.len().to_string())];
    inventory.extend(tests.iter().map(|t| println(t.name.clone())));
    let sel_is_negative = expr(
        hir::ExprKind::Binary {
            op: hir::BinOp::Lt,
            lhs: Box::new(expr(hir::ExprKind::Local(sel), Ty::Int)),
            rhs: Box::new(expr(hir::ExprKind::IntLit(0), Ty::Int)),
        },
        Ty::Bool,
    );
    stmts.push(expr(
        hir::ExprKind::If {
            cond: Box::new(sel_is_negative),
            then: Box::new(expr(
                hir::ExprKind::Block {
                    stmts: inventory,
                    trailing: None,
                },
                Ty::Unit,
            )),
            else_: None,
        },
        Ty::Unit,
    ));

    hir::Function {
        def_id: main_id,
        name: "main".to_string(),
        generics: 0,
        bounds: Vec::new(),
        takes_env: false,
        capture_count: 0,
        params: 0,
        locals: vec![hir::Local {
            name: "sel".to_string(),
            ty: Ty::Int,
            is_mut: false,
            span: dummy_span(),
        }],
        ret_ty: Ty::Unit,
        // The synthesized `@test` harness entry point is plain generated
        // dispatch code (a chain of `if sel == i { test_i() }`), never a
        // user-written `async fn` — so it is never async.
        is_async: false,
        body: expr(
            hir::ExprKind::Block {
                stmts,
                trailing: None,
            },
            Ty::Unit,
        ),
        span: dummy_span(),
    }
}

/// Run the front end and MIR lowering, rendering any diagnostics.
fn lower_to_mir(program: Program) -> Result<Outcome<nova_mir::Module>> {
    lower_to_mir_for(program, Target::Native)
}

/// [`lower_to_mir`] for `target`.
fn lower_to_mir_for(program: Program, target: Target) -> Result<Outcome<nova_mir::Module>> {
    let mut ctx = FrontendContext::new(program)?.for_target(target);
    let Some((module, _tests, _fresh_def_id)) = ctx.check(false)? else {
        return Ok(Outcome::Failed { errors: ctx.errors });
    };
    match nova_mir::lower_module_with(&module, &mir_options(ctx.runtime.as_ref())) {
        Ok(mir) => Ok(Outcome::Ok(mir)),
        Err(diags) => {
            ctx.render(&diags);
            Ok(Outcome::Failed { errors: ctx.errors })
        }
    }
}

/// Compile and immediately execute a file (`nova run`), with `args` as the
/// program's arguments: `std/process`'s `args()` returns exactly this list.
pub fn run_file(path: &Path, args: Vec<String>) -> Result<Outcome<()>> {
    run_program(Program::for_file(path), args)
}

/// [`run_file`] on `program`.
pub fn run_program(program: Program, args: Vec<String>) -> Result<Outcome<()>> {
    match compile_program(program)? {
        Outcome::Ok(program) => {
            program.run_with_args(args);
            Ok(Outcome::Ok(()))
        }
        Outcome::Failed { errors } => Ok(Outcome::Failed { errors }),
    }
}

/// Shared front-end state: what to load, the file database, and error
/// accounting.
struct FrontendContext<'a> {
    db: FileDb,
    graph: Option<nova_pm::Graph>,
    roots: Vec<Root>,
    errors: usize,
    warnings: usize,
    /// The registry packages' modules, once loaded: a warning only about
    /// them is not shown.
    registry_files: HashSet<FileId>,
    /// Where every module is read (spec 3.5b §11.2).
    sources: &'a dyn Sources,
    /// Called on each diagnostic before it is counted and rendered (spec
    /// 3.5b §7).
    map: Option<&'a MapDiagnostic<'a>>,
    /// What the program is compiled for: its std modules and rules (spec
    /// 4.0 §3).
    target: Target,
    /// For a WASM build, once checked: `std/rt`'s functions, by name (spec
    /// 4.0 §5.4).
    runtime: Option<nova_mir::RuntimeImpls>,
}

impl<'a> FrontendContext<'a> {
    /// Take `program`, rendering its graph's diagnostics. When they hold
    /// no error, the entry must exist: imported modules are read lazily.
    fn new(program: Program) -> Result<Self> {
        FrontendContext::with(program, &DiskSources, None)
    }

    /// [`FrontendContext::new`], reading every module through `sources`
    /// and passing each diagnostic through `map`.
    fn with(
        program: Program,
        sources: &'a dyn Sources,
        map: Option<&'a MapDiagnostic<'a>>,
    ) -> Result<Self> {
        let Program {
            db,
            graph,
            roots,
            diagnostics,
            ..
        } = program;
        let mut ctx = FrontendContext {
            db,
            graph,
            roots,
            errors: 0,
            warnings: 0,
            registry_files: HashSet::new(),
            sources,
            map,
            target: Target::Native,
            runtime: None,
        };
        ctx.render(&diagnostics);
        if ctx.errors == 0 {
            let entry = ctx
                .entry()
                .context("nothing to compile: the package has no source file for this")?;
            ctx.sources
                .read(entry)
                .with_context(|| format!("failed to open {}", entry.display()))?;
        }
        Ok(ctx)
    }

    /// Compile for `target` rather than natively.
    fn for_target(mut self, target: Target) -> Self {
        self.target = target;
        self
    }

    /// The first root.
    fn entry(&self) -> Option<&Path> {
        self.roots.first().map(|root| root.path.as_path())
    }

    fn render(&mut self, diagnostics: &[Diagnostic]) {
        let mut shown: Vec<Diagnostic> = diagnostics
            .iter()
            .filter(|d| !program::a_dependencys_warning(d, &self.registry_files))
            .cloned()
            .collect();
        if let Some(map) = self.map {
            let db = &mut self.db;
            shown.retain_mut(|d| map(db, d) || d.severity == Severity::Error);
        }
        self.errors += shown
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .count();
        self.warnings += shown
            .iter()
            .filter(|d| d.severity == Severity::Warning)
            .count();
        if !shown.is_empty() {
            render::emit_all(&self.db, &shown);
        }
    }

    /// The module name for a source path — its file stem.
    fn module_name(path: &Path) -> String {
        path.file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "main".to_string())
    }

    /// Load, lex and parse every module the roots reach, through
    /// `sources`, rendering the lex, parse and import diagnostics. The
    /// loading itself is [`program::load_program`], which the language
    /// server shares.
    fn load_modules(&mut self) -> Result<Vec<Loaded>> {
        let entry = self.entry().map(Path::to_path_buf).unwrap_or_default();
        let load =
            program::load_program(self.graph.as_ref(), &self.roots, self.sources, &mut self.db)
                .with_context(|| format!("failed to read {}", entry.display()))?;
        self.registry_files = program::registry_files(self.graph.as_ref(), &load.modules);
        self.render(&load.diagnostics);
        Ok(load.modules)
    }

    /// Run load → lex → parse → resolve → typecheck across all modules.
    /// Returns the merged typed module, the `@test` functions collected along
    /// the way (source order, per `nova_resolver::TestFn`'s doc comment), and
    /// a `DefId` that no definition and no function of the module holds — or
    /// `None` if any stage reported errors.
    ///
    /// `with_test_module` seeds `std/test` (`assert`/`assert_eq`/`assert_ne`)
    /// alongside every `STD_MODULES` entry, so it is glob-imported the same way — but
    /// only when `true`. `build_test_binary` is the only caller that passes
    /// `true`; `check_file` and `lower_to_mir` (behind `check_file`,
    /// `compile_file`, `build_file`, `build_file_release`) pass `false`, so
    /// those names never resolve in an ordinary compile.
    ///
    /// The fresh `DefId` is past both kinds of id the module holds.
    /// `Definitions` documents `defs` as one global counter shared by every
    /// definition kind (functions, sums, records, traits, methods, externs,
    /// associated types), allocated by `push_def` in strict `Vec::len()`
    /// order, so every id resolution handed out is `< defs().len()`. The type
    /// checker then numbers the functions it lifts for closures and for named
    /// functions used as values from `defs().len()` on, so the fresh id is
    /// also past every function's. `build_test_binary` uses it to name a
    /// synthesized `main` that cannot alias an id a `@test` function or a
    /// lifted closure already owns.
    fn check(
        &mut self,
        with_test_module: bool,
    ) -> Result<Option<(nova_hir::Module, Vec<TestFn>, DefId)>> {
        // The graph's errors were rendered by `new`.
        if self.errors > 0 {
            return Ok(None);
        }
        let mut modules = self.load_modules()?;
        if self.errors > 0 {
            return Ok(None);
        }
        // Whole-branch review, finding 1 (Critical): a `@test` function's
        // body is written assuming `std/test`'s `assert`/`assert_eq`/
        // `assert_ne` are in scope, which — per the doc comment above — is
        // true only when `with_test_module` is `true`. Left in the
        // compilation unit under `nova run`/`build`/`check`, such a body's
        // calls to them fail to resolve (`E0001`), which means a program
        // could never both `nova build` and `nova test` cleanly, and `nova
        // check` (the editor path) reported spurious errors on every test in
        // the project. Stripping the items here — before any of them reaches
        // `nova_resolver::resolve_program` — removes the problem instead of
        // working around it: a stripped function gets no `DefId`, no scope
        // entry, and its body is never visited by anything downstream, the
        // same "does not exist in this build" semantics as Rust's
        // `#[cfg(test)]`. See `strip_test_functions`'s own doc comment for
        // why this must happen *before* resolution rather than after.
        //
        // Phase 3.3a: under `nova test` the root package's tests are
        // kept and a dependency's stripped (spec
        // docs/superpowers/specs/2026-10-08-phase-3-3a-local-packages-design.md
        // §4.6). Phase 3.5b: a program of doc tests keeps only the test
        // each doc test adds (spec 3.5b §5.2).
        strip_test_functions(&mut modules, with_test_module);
        // Register each embedded std module's source in the `FileDb` so a
        // syntax error inside one (a compiler bug, since they ship with the
        // compiler) is reported against a real, named file instead of
        // `FileId::DUMMY`. One id per entry of the target's std modules
        // (`CompileTarget::std_modules`), in order — e.g. `$std.core` names
        // `<std/core>`.
        let (std_files, _) = register_std(&mut self.db, self.target);
        // `std/test`, registered the same way but only under `nova test`
        // (`with_test_module`): one more `FileId` allocated *conditionally*,
        // which is fine precisely because it rides alongside `STD_MODULES`
        // rather than being folded into it — nothing computes an index from
        // `STD_MODULES.len()` expecting it to already include this entry.
        let extra_std = with_test_module.then(|| {
            let (name, src) = nova_resolver::STD_TEST_MODULE;
            let short = name.strip_prefix("$std.").unwrap_or(name);
            let file_id = self.db.add(format!("<std/{short}>"), src);
            (nova_resolver::STD_TEST_MODULE, file_id)
        });
        let sources: Vec<ModuleSource> = modules
            .iter()
            .map(|m| ModuleSource {
                name: m.name.clone(),
                file: &m.ast,
                imports: m.imports.clone(),
                text: self.db.get_source(m.file),
                package: m.package.map(|p| p.0),
                importable: m.importable.clone(),
            })
            .collect();
        let resolved =
            nova_resolver::resolve_program_for(self.target, &sources, &std_files, extra_std);
        self.render(&resolved.diagnostics);
        if self.errors > 0 {
            return Ok(None);
        }
        let mut tests = resolved.tests;
        name_tests(&mut tests, &resolved.definitions, &modules);

        let checked = nova_typeck::check_with(
            &resolved.file,
            &resolved.definitions,
            &nova_typeck::CheckOptions {
                sources: Some(&self.db),
                ..Default::default()
            },
        );
        self.render(&checked.diagnostics);
        if self.errors > 0 {
            return Ok(None);
        }
        let mut module = checked.module;
        keep_the_entry_main(&mut module, &resolved.definitions);
        if self.target == Target::Wasm {
            self.runtime = Some(runtime_impls(&module, &resolved.definitions));
        }
        let fresh_def_id = DefId(
            module
                .functions
                .iter()
                .map(|f| f.def_id.0 + 1)
                .fold(resolved.definitions.defs().len() as u32, u32::max),
        );
        Ok(Some((module, tests, fresh_def_id)))
    }
}

/// Remove top-level `@test` functions from `modules`, in place, before
/// resolution:
/// - without `keep_root_tests` (`nova run`, `build` and `check`), every one;
/// - with it (`nova test`, and the language server's `tests` option), a
///   dependency's, whose tests never run in its dependent's binary (spec
///   3.3a §4.6), keeping the root package's and a loose program's;
/// - with it, in a program of doc tests (spec
///   `docs/superpowers/specs/2026-10-11-phase-3-5b-doc-tests-design.md`
///   §5.2, §6.2), every one but the [`DOC_TEST_FUNCTION`] each doc test
///   module adds: the library's tests run in the unit tests' binary, and a
///   `@test` function a block declares is not collected.
///
/// What follows was written when this ran only for `nova run`, `build`
/// and `check`, and every module was the program's own; why a test is
/// removed before resolution still holds for every one it removes.
///
/// A `@test` function is ordinary Nova source with no special compilation
/// unit of its own — before this fix, `nova_resolver::resolve_program` collected it,
/// gave it a `DefId`, and `nova_typeck::check` type-checked its body exactly
/// like any other function, regardless of `with_test_module`. That body is
/// written assuming `std/test`'s `assert`/`assert_eq`/`assert_ne` are in
/// scope; they are seeded only under `nova test` (this file's own doc
/// comment on `check`), so under every other compilation mode those calls
/// failed to resolve (`E0001`) — a program containing so much as one test
/// could not be built or checked at all, and `nova check` (the editor path)
/// reported spurious errors on every test in the project on every keystroke.
///
/// **Removed here, before `resolve_program` ever runs**, rather than kept
/// through resolution and typeck and discarded afterward. Two designs were
/// available and only one is actually correct:
///
/// - *Strip before resolution* (this one): the function never gets a
///   `DefId`, never enters its module's scope, and its body is never visited
///   by anything — the same "does not exist in this build" semantics as
///   Rust's `#[cfg(test)]`. Anything that still tries to call it by name
///   (unusual, but not forbidden by anything in the language) gets the
///   ordinary, well-tested "cannot find function" `E0001`, exactly as if the
///   function had never been written.
/// - *Strip after resolution* (e.g. filter `nova_typeck::check`'s per-`DefId`
///   iteration instead): resolution would still assign the function a real
///   `DefId` and scope entry, and `collect_signatures` runs before any
///   per-function body pass, so *other*, kept, functions could still
///   type-check a call to it successfully against a signature that then has
///   no corresponding `hir::Function` body in the compiled module — a
///   dangling `DefId` reference that MIR lowering has no defined behavior
///   for. This is strictly worse than the bug being fixed: today's failure
///   is a clean compile error; that failure mode would be a compiler panic
///   or a silently broken binary, and only in the one case where non-test
///   code happens to reference a test function by name.
///
/// Deliberately done in `nova-driver`, not `nova_resolver`, and keyed off
/// this driver's own `with_test_module` rather than any new parameter on
/// `nova_resolver::resolve_program`: `nova_resolver::resolve`/`resolve_program`
/// are also called directly, with no notion of "compiling for `nova test`",
/// by a large fraction of `nova-resolver`'s and `nova-typeck`'s own unit
/// tests — including the very tests that pin `E0082`-`E0085` and `TestFn`
/// collection on `@test` functions (`nova-typeck/src/check.rs`'s
/// `an_unknown_attribute_is_e0082_and_names_it` and neighbors). Teaching
/// `resolve_program` to drop `@test` items itself, gated on whether it was
/// given `extra_std`, would silently empty out every one of those functions'
/// subject items before validation ever ran, breaking them. Confining the
/// strip to this driver function leaves `nova_resolver`'s validation and
/// collection behavior — and every test that exercises it directly —
/// completely unchanged.
///
/// As a consequence, `nova_resolver::validate_test_function`'s attribute-
/// shape diagnostics (`E0082`-`E0085`) do not fire for a stripped function
/// — matching `#[cfg(test)]`, where an invalid test signature is likewise
/// uncaught outside `cargo test`. `nova test` validates the shape of every
/// `@test` function it keeps.
fn strip_test_functions(modules: &mut [Loaded], keep_root_tests: bool) {
    let doc_tests = modules.iter().any(|m| m.doc);
    for module in modules.iter_mut() {
        let root = matches!(module.package, None | Some(PackageId(0)));
        let doc = module.doc;
        module.ast.items.retain(|item| match &item.value {
            nova_ast::Item::Function(f) if f.attrs.iter().any(|a| a.name.value == "test") => {
                keep_root_tests
                    && if doc_tests {
                        doc && f.name.value == DOC_TEST_FUNCTION
                    } else {
                        root
                    }
            }
            _ => true,
        });
    }
}

/// The resolution dumps of packages and under test mode (5.2b, ADR 0054):
/// the tests a dump lists are `nova test`'s, and std resolved once dumps
/// what std resolved for each program dumps.
#[cfg(test)]
mod resolution_dumps {
    use super::*;

    /// Write each `(path, text)` under a fresh `dir`, a fixed name under the
    /// system temp directory.
    fn package(name: &str, files: &[(&str, &str)]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("nova-driver-resolution-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        for (path, text) in files {
            let path = dir.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        dir
    }

    /// The `(Test` lines of a dump: each test's id, name and
    /// `should_panic`, without the `)` that closes the program after the
    /// last.
    fn tests_of(dump: &str) -> Vec<String> {
        dump.lines()
            .filter(|l| l.starts_with("  (Test "))
            .map(|l| {
                l.strip_suffix("))")
                    .map_or(l.to_string(), |l| format!("{l})"))
            })
            .collect()
    }

    /// A [`TestFn`] as the dump prints it.
    fn line(test: &TestFn) -> String {
        format!(
            "  (Test u{} \"{}\" should_panic={})",
            test.def_id.0, test.name, test.should_panic
        )
    }

    /// Under test mode the dump shows what `nova test`'s own path resolves
    /// (`FrontendContext::check(true)`, which `build_test_program` runs):
    /// the same tests, by id, name and `should_panic`, in the same order,
    /// for a `tests/` file of a package with a dependency, whose `@test`
    /// functions are stripped while the root package's are kept, and for a
    /// loose file; and its `std/test` makes `assert_eq` resolve, which
    /// `check`'s mode does not have.
    #[test]
    fn test_mode_dumps_the_tests_nova_test_collects() {
        let manifest = |name: &str, extra: &str| {
            format!(
                "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2026\"\n{extra}"
            )
        };
        let dir = package(
            "test-mode",
            &[
                (
                    "app/nova.toml",
                    &manifest("app", "\n[dependencies]\ngeom = { path = \"../geom\" }\n"),
                ),
                (
                    "app/src/lib.nova",
                    "import geom\n\npub fn twice(n: Int) -> Int {\n    n * width()\n}\n\n\
                     @test\nfn twice_doubles() {\n    assert_eq(twice(2), 4)\n}\n",
                ),
                (
                    "app/tests/api.nova",
                    "import app\n\n@test\nfn first() {\n    assert_eq(twice(1), 2)\n}\n\n\
                     @test(should_panic)\nfn second() {\n    panic(\"no\")\n}\n",
                ),
                ("geom/nova.toml", &manifest("geom", "")),
                (
                    "geom/src/lib.nova",
                    "pub fn width() -> Int {\n    2\n}\n\n@test\nfn stripped() {}\n",
                ),
                (
                    "loose.nova",
                    "@test\nfn alone() {\n    assert_eq(1, 1)\n}\n\nfn main() {}\n",
                ),
            ],
        );
        let dumps = ResolutionDumps::new(Target::Native, true);
        for root in [dir.join("app/tests/api.nova"), dir.join("loose.nova")] {
            let mut ctx = FrontendContext::new(Program::for_file(&root)).unwrap();
            let (_, tests, _) = ctx.check(true).unwrap().expect("the program checks");
            let dump = dumps.dump(&root).unwrap();
            assert!(dump.starts_with("(Program target=native mode=test resolved=true\n"));
            assert!(dump.ends_with("\n(Diagnostics)\n"), "{dump}");
            let want: Vec<String> = tests.iter().map(line).collect();
            assert!(!want.is_empty());
            assert_eq!(tests_of(&dump), want, "{}", root.display());
        }
        let api = dumps.dump(&dir.join("app/tests/api.nova")).unwrap();
        assert_eq!(
            tests_of(&api)
                .iter()
                .map(|l| l.split('"').nth(1).unwrap())
                .collect::<Vec<_>>(),
            ["api::first", "api::second", "twice_doubles"]
        );
        // `check`'s mode strips every test and has no `assert_eq`.
        let check = ResolutionDumps::new(Target::Native, false)
            .dump(&dir.join("app/tests/api.nova"))
            .unwrap();
        assert!(tests_of(&check).is_empty());
        assert!(!check.contains("(Value.Def \"assert_eq\""));
        assert!(api.contains("(Value.Def \"assert_eq\""));
    }

    /// The repository, two levels above this crate.
    fn repository() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .expect("the repository")
            .to_path_buf()
    }

    /// Every `.nova` file under `dir`, sorted, skipping `target`,
    /// `node_modules`, directories whose names begin with `.`, and `skip`.
    fn nova_files(dir: &Path, skip: &Path, out: &mut Vec<std::path::PathBuf>) {
        let mut entries: Vec<_> = std::fs::read_dir(dir)
            .expect("read a directory")
            .map(|e| e.expect("a directory entry").path())
            .collect();
        entries.sort();
        for path in entries {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if path.is_dir() {
                if name != "target"
                    && name != "node_modules"
                    && !name.starts_with('.')
                    && path != skip
                {
                    nova_files(&path, skip, out);
                }
            } else if name.ends_with(".nova") {
                out.push(path);
            }
        }
    }

    /// The programs of a directory of the differential's cases (the
    /// harness's `case_roots`): each `.nova` file, each `.nova` file directly
    /// in a package's `src/` and `tests/`, and each other directory's
    /// `main.nova`.
    fn case_roots(cases: &Path) -> Vec<std::path::PathBuf> {
        let mut entries: Vec<_> = std::fs::read_dir(cases)
            .expect("read the cases")
            .map(|e| e.expect("a directory entry").path())
            .collect();
        entries.sort();
        let mut roots = Vec::new();
        for path in entries {
            if path.join("nova.toml").is_file() {
                for sub in ["src", "tests"] {
                    if let Ok(dir) = std::fs::read_dir(path.join(sub)) {
                        let mut files: Vec<_> = dir
                            .map(|e| e.expect("a directory entry").path())
                            .filter(|p| p.extension().is_some_and(|e| e == "nova"))
                            .collect();
                        files.sort();
                        roots.extend(files);
                    }
                }
            } else if path.is_dir() {
                roots.push(path.join("main.nova"));
            } else if path.extension().is_some_and(|e| e == "nova") {
                roots.push(path);
            }
        }
        roots
    }

    /// std resolved once and shared by every program of a process (5.2b,
    /// ADR 0054 §9) dumps what resolving it again for each program dumps,
    /// byte for byte, under `check`, for the WASM target and under test
    /// mode: on the differential's inputs of each mode, the corpus's and
    /// the cases', in their order and again in reverse, so that nothing a
    /// program leaves in the shared state reaches the next.
    #[test]
    fn std_resolved_once_dumps_what_std_resolved_for_each_program_dumps() {
        let root = repository();
        let cases = root.join("crates/nova-cli/tests/selfhost/cases");
        let mut corpus = Vec::new();
        nova_files(&root, &cases, &mut corpus);
        let has_test = |p: &std::path::PathBuf| {
            std::fs::read_to_string(p)
                .unwrap_or_default()
                .lines()
                .any(|l| l.trim_start().starts_with("@test"))
        };
        let under = |p: &std::path::PathBuf, dir: &str| p.starts_with(root.join(dir));
        let sets: Vec<(Target, bool, Vec<std::path::PathBuf>)> = vec![
            (
                Target::Native,
                false,
                corpus
                    .iter()
                    .cloned()
                    .chain(case_roots(&cases.join("resolve")))
                    .collect(),
            ),
            (
                Target::Wasm,
                false,
                corpus
                    .iter()
                    .filter(|p| under(p, "tests/dom") || under(p, "tests/wasm"))
                    .cloned()
                    .chain(case_roots(&cases.join("resolve-wasm")))
                    .collect(),
            ),
            (
                Target::Native,
                true,
                corpus
                    .iter()
                    .filter(|p| has_test(p))
                    .cloned()
                    .chain(case_roots(&cases.join("resolve-test")))
                    .collect(),
            ),
        ];
        std::thread::scope(|scope| {
            let runs: Vec<_> = sets
                .iter()
                .map(|(target, test, roots)| {
                    scope.spawn(move || {
                        let dump_all = |dumps: &ResolutionDumps, roots: &[std::path::PathBuf]| {
                            roots
                                .iter()
                                .map(|r| dumps.dump(r).map_err(|e| e.kind()))
                                .collect::<Vec<_>>()
                        };
                        let unshared = dump_all(&ResolutionDumps::unshared(*target, *test), roots);
                        let shared = ResolutionDumps::new(*target, *test);
                        let forward = dump_all(&shared, roots);
                        let reversed: Vec<std::path::PathBuf> =
                            roots.iter().rev().cloned().collect();
                        let mut backward = dump_all(&shared, &reversed);
                        backward.reverse();
                        for (i, r) in roots.iter().enumerate() {
                            assert_eq!(
                                forward[i],
                                unshared[i],
                                "{target:?} {test}: {}",
                                r.display()
                            );
                            assert_eq!(
                                backward[i],
                                unshared[i],
                                "{target:?} {test}, reversed: {}",
                                r.display()
                            );
                        }
                        let resolved = unshared
                            .iter()
                            .filter(|d| d.as_ref().is_ok_and(|d| d.contains(" resolved=true")))
                            .count();
                        (roots.len(), resolved)
                    })
                })
                .collect();
            for (run, floor) in runs.into_iter().zip([400, 60, 120]) {
                let (roots, resolved) = run.join().expect("a mode's thread");
                assert!(
                    roots >= floor && resolved * 2 > roots,
                    "{roots} roots, {resolved} resolved"
                );
            }
        });
    }

    /// The HIR dump's roots of each mode (5.3a): the corpus's and the
    /// cases' of the resolution dump and of the type checker, as the
    /// harness takes them; natively, MIR's cases too (5.4).
    fn hir_sets() -> Vec<(Target, bool, Vec<std::path::PathBuf>)> {
        let root = repository();
        let cases = root.join("crates/nova-cli/tests/selfhost/cases");
        let mut corpus = Vec::new();
        nova_files(&root, &cases, &mut corpus);
        let has_test = |p: &std::path::PathBuf| {
            std::fs::read_to_string(p)
                .unwrap_or_default()
                .lines()
                .any(|l| l.trim_start().starts_with("@test"))
        };
        let under = |p: &std::path::PathBuf, dir: &str| p.starts_with(root.join(dir));
        let cases_of = |dirs: &[&str]| -> Vec<std::path::PathBuf> {
            dirs.iter()
                .flat_map(|d| case_roots(&cases.join(d)))
                .collect()
        };
        vec![
            (
                Target::Native,
                false,
                corpus
                    .iter()
                    .cloned()
                    .chain(cases_of(&["resolve", "check", "mir"]))
                    .collect(),
            ),
            (
                Target::Wasm,
                false,
                corpus
                    .iter()
                    .filter(|p| under(p, "tests/dom") || under(p, "tests/wasm"))
                    .cloned()
                    .chain(cases_of(&["resolve-wasm", "check-wasm"]))
                    .collect(),
            ),
            (
                Target::Native,
                true,
                corpus
                    .iter()
                    .filter(|p| has_test(p))
                    .cloned()
                    .chain(cases_of(&["resolve-test", "check-test"]))
                    .collect(),
            ),
        ]
    }

    /// std's item tables and bodies checked once and shared by every
    /// program of a process (5.3a, 5.3b, spec 5.3 §3.4 and §4.5) dump what
    /// checking std again for each program dumps, byte for byte, under
    /// `check`, for the WASM target and under test mode: on the corpus and
    /// the cases of each mode, in their order and again in reverse, so that
    /// nothing a program leaves in the shared state reaches the next. A
    /// program that implements
    /// something on a type it does not own is checked in full, which the
    /// cases `std_bodies_*` (the research's probes) must take; the roots
    /// that take it are listed. Natively, the MIR dumps too, after the
    /// async transform and before it (5.4, spec 5.4 §5): std's checked
    /// functions spliced into each program's shared check lower as the
    /// full check's module does, from the same check as each root's HIR
    /// dump, so no root is checked twice.
    #[test]
    fn std_checked_once_dumps_what_std_checked_for_each_program_dumps() {
        let sets = hir_sets();
        std::thread::scope(|scope| {
            let runs: Vec<_> = sets
                .iter()
                .map(|(target, test, roots)| {
                    scope.spawn(move || {
                        let wanted = if *target == Target::Native && !*test {
                            Wanted::ALL
                        } else {
                            Wanted::HIR
                        };
                        let dump_all = |dumps: &HirDumps, roots: &[std::path::PathBuf]| {
                            roots
                                .iter()
                                .map(|r| dumps.dumps(r, wanted).map_err(|e| e.kind()))
                                .collect::<Vec<_>>()
                        };
                        // The full check of each root, which keeps nothing from
                        // one root to the next, in parts on threads of their own,
                        // beside the shared path's two passes in turn.
                        let (unshared, (forward, backward, fallbacks)) =
                            std::thread::scope(|inner| {
                                let parts: Vec<_> = roots
                                    .chunks(roots.len().div_ceil(3).max(1))
                                    .map(|part| {
                                        inner.spawn(move || {
                                            dump_all(&HirDumps::unshared(*target, *test), part)
                                        })
                                    })
                                    .collect();
                                let shared = HirDumps::new(*target, *test);
                                assert!(shared.shared, "std is shared");
                                let forward = dump_all(&shared, roots);
                                let fallbacks = shared.fallbacks();
                                let reversed: Vec<std::path::PathBuf> =
                                    roots.iter().rev().cloned().collect();
                                let mut backward = dump_all(&shared, &reversed);
                                backward.reverse();
                                let unshared: Vec<_> = parts
                                    .into_iter()
                                    .flat_map(|p| p.join().expect("a part's thread"))
                                    .collect();
                                (unshared, (forward, backward, fallbacks))
                            });
                        for (i, r) in roots.iter().enumerate() {
                            assert_eq!(
                                forward[i],
                                unshared[i],
                                "{target:?} {test}: {}",
                                r.display()
                            );
                            assert_eq!(
                                backward[i],
                                unshared[i],
                                "{target:?} {test}, reversed: {}",
                                r.display()
                            );
                        }
                        let holds = |d: &Option<String>, text: &str| {
                            d.as_ref().is_some_and(|d| d.contains(text))
                        };
                        let checked = unshared
                            .iter()
                            .filter(|d| d.as_ref().is_ok_and(|d| holds(&d.hir, " checked=true")))
                            .count();
                        // Natively, the programs that lower, in both forms.
                        let lowered = unshared
                            .iter()
                            .filter(|d| {
                                d.as_ref().is_ok_and(|d| {
                                    holds(&d.mir, " async_lowered=true ")
                                        && holds(&d.before, " async_lowered=false ")
                                })
                            })
                            .count();
                        // Natively the MIR dumps are compared too, whatever
                        // `wanted` says: most programs lower, each package
                        // module that does not run says so, and MIR's cases
                        // are among the roots, some taking the full check.
                        let not_run = unshared
                            .iter()
                            .filter(|d| d.as_ref().is_ok_and(|d| holds(&d.mir, "(Mir runs=false)")))
                            .count();
                        let mir_fallbacks = fallbacks
                            .iter()
                            .filter(|f| f.components().any(|c| c.as_os_str() == "mir"))
                            .count();
                        if *target == Target::Native && !*test {
                            assert!(
                                lowered >= 500 && not_run >= 100 && mir_fallbacks >= 8,
                                "{target:?}: {lowered} lower, {not_run} do not run, \
                                 {mir_fallbacks} of MIR's cases take the full check"
                            );
                        } else {
                            assert_eq!(lowered, 0);
                        }
                        let probes: Vec<&std::path::PathBuf> = roots
                            .iter()
                            .filter(|r| {
                                r.file_name()
                                    .is_some_and(|n| n.to_string_lossy().starts_with("std_bodies_"))
                            })
                            .collect();
                        for probe in &probes {
                            assert!(fallbacks.contains(probe), "{}", probe.display());
                        }
                        let root = repository();
                        let shown: Vec<String> = fallbacks
                            .iter()
                            .map(|f| f.strip_prefix(&root).unwrap_or(f).display().to_string())
                            .collect();
                        eprintln!(
                            "{target:?} {test}: {} roots take the full check: {shown:?}; \
                             {lowered} lower, {not_run} do not run",
                            shown.len()
                        );
                        (roots.len(), checked)
                    })
                })
                .collect();
            let floors = [400, 60, 120];
            for (run, floor) in runs.into_iter().zip(floors) {
                let (roots, checked) = run.join().expect("a mode's thread");
                assert!(
                    roots >= floor && checked * 2 > roots,
                    "{roots} roots, {checked} checked"
                );
            }
        });
    }

    /// std's part of the HIR dump is the same in every program: std's
    /// entries of a two-module program's check print as std's part of a
    /// program of no module (5.3a, spec 5.3 §3.3), in each mode, its
    /// functions too, std's closures among them, though the program's
    /// closures and wrappers take the ids before std's (5.3b, ADR 0056).
    #[test]
    fn std_part_of_a_programs_check_is_std_part() {
        for (target, test) in [
            (Target::Native, false),
            (Target::Wasm, false),
            (Target::Native, true),
        ] {
            let mut db = FileDb::new();
            let (std_files, extra, mut labels) = register_std_for(&mut db, target, test);
            let main_src = "import shapes\nrecord P { x: Int }\n\
                impl Eq for P {\n    fn eq(self, other: P) -> Bool { true }\n}\n\
                fn main() {\n    let f = |x: Int| x + 1\n    let g = f\n    println(\"${g(1)}\")\n}\n";
            let lib_src = "pub type Shape = | Dot\npub trait Area {\n    fn area(self) -> Int\n}\n\
                impl Area for Shape {\n    fn area(self) -> Int { Some(1).map(|x| x * 2).unwrap_or(0) }\n}\n";
            let main_id = db.add("main.nova", main_src);
            let lib_id = db.add("shapes.nova", lib_src);
            labels.push((main_id, "main".to_string()));
            labels.push((lib_id, "shapes".to_string()));
            let parse = |src: &str, id: FileId| {
                let (tokens, _) = nova_lexer::lex(src, id);
                nova_parser::parse_recovering(&tokens, id).file
            };
            let main = parse(main_src, main_id);
            let lib = parse(lib_src, lib_id);
            let mut sources = vec![
                ModuleSource::new("main", &main),
                ModuleSource::new("shapes", &lib),
            ];
            sources[0]
                .imports
                .insert("shapes".to_string(), nova_resolver::ImportTarget::Module(1));
            let resolved = nova_resolver::resolve_program_for(target, &sources, &std_files, extra);
            assert!(
                resolved.diagnostics.is_empty(),
                "{:?}",
                resolved.diagnostics
            );
            let options = nova_typeck::CheckOptions {
                sources: Some(&db),
                ..Default::default()
            };
            let checked =
                nova_typeck::check_program(&resolved.file, &resolved.definitions, &options);
            assert!(checked.diagnostics.is_empty(), "{:?}", checked.diagnostics);
            let defs = resolved.definitions.defs().len() as u32;
            let lifted = checked
                .functions()
                .iter()
                .filter(|f| f.def_id.0 >= defs)
                .count();
            assert!(lifted > 3, "{lifted} closures and wrappers");
            let part = nova_typeck::dump::std_part_of(target, test, &labels, &resolved, &checked);
            assert!(part.contains("(Function s"), "{target:?} {test}");
            let std = dump_std_hir(target, test);
            assert!(std.starts_with(&part), "{target:?} {test}");
            assert_eq!(&std[part.len()..], "(Diagnostics)\n");
        }
    }
}

/// The `.ll` part of the MIR dump (5.5a, spec
/// `docs/superpowers/specs/2026-11-18-phase-5-5a-the-ll-emitter-design.md`
/// §3, §4): each emitter error's words, and the `.ll` printed after a
/// lowered root's MIR is `compile_ir` of what `build --release` lowers.
#[cfg(test)]
mod ll_dumps {
    use super::*;
    use nova_mir::{Block, Function, MirTy, Module, OperandClass, Stmt, Temp, Terminator};

    /// A native module of one function, `name`, with `temps` and one block
    /// of `stmts` that returns nothing.
    fn module_of(name: &str, temps: Vec<MirTy>, stmts: Vec<Stmt>) -> Module {
        Module {
            functions: vec![Function {
                name: name.to_string(),
                params: 0,
                takes_env: false,
                capture_count: 0,
                temps,
                ret: MirTy::Unit,
                is_async: false,
                blocks: vec![Block {
                    stmts,
                    term: Terminator::Return(None),
                }],
            }],
            externs: Vec::new(),
            runtime_alloc: None,
            runtime_exports: Vec::new(),
        }
    }

    /// `main` applying `op` to two floats.
    fn float_bin(op: hir::BinOp) -> Module {
        module_of(
            "main",
            vec![MirTy::F64; 3],
            vec![
                Stmt::ConstFloat(Temp(0), 1.5),
                Stmt::ConstFloat(Temp(1), 2.0),
                Stmt::Bin {
                    dst: Temp(2),
                    op,
                    class: OperandClass::Float,
                    lhs: Temp(0),
                    rhs: Temp(1),
                },
            ],
        )
    }

    /// A root's `.ll` part (5.5a, spec §4): `(Ll ok)` and the emitter's
    /// text, byte for byte, ending in its line break; or one line `(Ll
    /// error "…")` with the emitter's own words, quoted, for each module
    /// it refuses: an `Await` the transform left, a float bitwise operator
    /// and no `main`. A float `%` is `frem` since 6.3.
    #[test]
    fn the_ll_part_is_the_emitters_text_or_its_words_quoted() {
        let small = module_of("main", vec![MirTy::Unit], Vec::new());
        let text = nova_codegen_llvm::compile_ir(&small).expect("a module the emitter takes");
        assert_eq!(ll_part(&small), format!("(Ll ok)\n{text}"));
        assert!(text.starts_with("; LLVM IR emitted by the Nova compiler (release backend).\n"));
        assert!(
            text.contains("\ndefine void @\"nova_main\"() {\nentry:\n"),
            "{text}"
        );
        assert!(
            text.ends_with("\n  call void @nova_main()\n  ret i32 0\n}\n"),
            "{text}"
        );
        let awaits = module_of(
            "main",
            vec![MirTy::Ptr],
            vec![Stmt::Await {
                dst: None,
                future: Temp(0),
            }],
        );
        for (module, words) in [
            (
                awaits,
                "an `.await` marker reached codegen: `nova-mir`'s async state-machine \
                 transform must split every `async fn` body at its await points before a \
                 module is emitted",
            ),
            (
                float_bin(hir::BinOp::BitAnd),
                "bitwise operators are not defined for Float",
            ),
            (
                module_of("helper", vec![MirTy::Unit], Vec::new()),
                "no `main` function in MIR module",
            ),
        ] {
            let error = nova_codegen_llvm::compile_ir(&module).expect_err(words);
            assert_eq!(error.to_string(), words);
            assert_eq!(ll_part(&module), format!("(Ll error \"{words}\")\n"));
        }
        // A float `%` is `frem double` (6.3), which it refused before.
        let rem = float_bin(hir::BinOp::Rem);
        let text = nova_codegen_llvm::compile_ir(&rem).expect("a float %");
        assert!(text.contains("\n  %r2 = frem double %r0, %r1\n"), "{text}");
        assert_eq!(ll_part(&rem), format!("(Ll ok)\n{text}"));
    }

    /// The `.ll` the MIR dump prints after a root's after form is what
    /// `build --release` emits (5.5a, spec §2 item 4, §3.3): the dump with
    /// `--ll` is the dump without it, then `(Ll ok)` and
    /// `nova_codegen_llvm::compile_ir` of the module [`lower_to_mir`] makes
    /// of the root, `build_program_release`'s, from the full check, though
    /// the dump splices std's shared functions in, a float `%` among them
    /// (6.3); a root that did not lower, or the before form, has no `.ll`.
    #[test]
    fn the_ll_dump_is_the_module_build_release_emits() {
        let dir = std::env::temp_dir().join("nova-driver-ll-dump");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let programs = [
            (
                "hello.nova",
                "fn main() {\n    println(\"hi \\\"there\\\"\")\n}\n",
            ),
            (
                "async.nova",
                "async fn h() -> Int { 1 }\nasync fn k() -> Int { h().await + 1 }\n\
                 fn main() { println(\"${block_on(k())}\") }\n",
            ),
            (
                "extern.nova",
                "extern \"C\" {\n    fn cbrt(x: Float) -> Float\n}\nfn main() {\n    \
                 let k = 2.0\n    let f = |x: Float| cbrt(x) * k\n    println(\"${f(8.0)}\")\n}\n",
            ),
            (
                "frem.nova",
                "fn main() {\n    let a = 5.5\n    println(\"${a % 2.0}\")\n}\n",
            ),
            ("nomain.nova", "fn helper() {}\n"),
            ("bad.nova", "fn main() { let x: Int = \"s\" }\n"),
        ];
        let (with, without, before) = (
            MirDumps::new(false, true),
            MirDumps::new(false, false),
            MirDumps::new(true, true),
        );
        for (name, text) in programs {
            let path = dir.join(name);
            std::fs::write(&path, text).unwrap();
            let mir = without.dump(&path).unwrap();
            let dumped = with.dump(&path).unwrap();
            let part = dumped
                .strip_prefix(mir.as_str())
                .unwrap_or_else(|| panic!("{name}: {dumped}"));
            assert_eq!(
                before.dump(&path).unwrap(),
                MirDumps::new(true, false).dump(&path).unwrap(),
                "{name}"
            );
            if !mir.starts_with("(Mir runs=true checked=true lowered=true ") {
                assert!(["nomain.nova", "bad.nova"].contains(&name), "{name}: {mir}");
                assert_eq!(part, "", "{name}");
                continue;
            }
            let module = match lower_to_mir(Program::for_file(&path)).unwrap() {
                Outcome::Ok(module) => module,
                Outcome::Failed { errors } => panic!("{name}: {errors} errors"),
            };
            let ir =
                nova_codegen_llvm::compile_ir(&module).unwrap_or_else(|e| panic!("{name}: {e}"));
            let expected = format!("(Ll ok)\n{ir}");
            assert_eq!(part, expected, "{name}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// What doc tests need of a build (spec
/// `docs/superpowers/specs/2026-10-11-phase-3-5b-doc-tests-design.md`
/// §7, §11.2), where only this crate can see it.
#[cfg(test)]
mod doc_test_builds {
    use super::*;

    /// Every path holds an empty program.
    struct Memory;

    impl Sources for Memory {
        fn read(&self, _: &Path) -> std::io::Result<String> {
            Ok("fn main() {}\n".to_string())
        }
    }

    #[test]
    fn a_map_hides_the_warnings_it_rejects_and_never_an_error() {
        let map = |_: &mut FileDb, _: &mut Diagnostic| false;
        let program = Program::loose(Path::new("<nova driver: memory>/main.nova"));
        let mut ctx = FrontendContext::with(program, &Memory, Some(&map)).expect("the entry reads");
        ctx.render(&[
            Diagnostic::warning("W0000", "a warning"),
            Diagnostic::error("E0000", "an error"),
        ]);
        assert_eq!((ctx.errors, ctx.warnings), (1, 0));
    }

    #[test]
    fn a_path_no_file_holds_is_fingerprinted_from_the_current_directory() {
        // Two packages' relative `<doc tests>/doc0.nova` must not share a
        // test binary.
        let relative = Path::new("<nova driver: no such dir>").join("doc0.nova");
        let absolute = std::env::current_dir()
            .expect("a current directory")
            .join(&relative);
        assert_eq!(path_fingerprint(&relative), path_fingerprint(&absolute));
    }

    #[test]
    fn std_source_gives_a_std_modules_text_by_its_name_in_the_database() {
        assert_eq!(
            std_source("<std/core>"),
            Some(nova_resolver::STD_MODULES[0].1)
        );
        assert_eq!(
            std_source("<std/time>"),
            Some(nova_resolver::STD_MODULES[10].1)
        );
        assert_eq!(
            std_source("<std/test>"),
            Some(nova_resolver::STD_TEST_MODULE.1)
        );
        assert_eq!(std_source("<std/nope>"), None);
        assert_eq!(std_source("std/time/lib.nova"), None);
        assert_eq!(std_source("src/lib.nova"), None);
    }
}

/// End-to-end proof that a generated `async fn` actually *runs*: the future
/// this compiler builds, JIT-compiled, driven by the real `nova-runtime`
/// executor, with the value read back out of the state object's output slot.
///
/// This lives here rather than in `nova-codegen-cranelift` (which owns the
/// MIR → native seam) or `nova-cli` (which owns `nova run`) because it needs
/// both halves at once: the whole front end, to get real MIR out of real
/// source, and an in-process runtime, to poll the resulting future and inspect
/// the answer. `nova-driver` is the only crate that already has the front end
/// and the JIT; `nova-runtime` is a dev-dependency for the executor entry
/// points.
///
/// **Why `main` is synthesized in MIR instead of written in Nova.** Nothing in
/// the language can reach `block_on` yet. Not because a future cannot be
/// *named* — `Future` is a nameable type, handled by `nova-typeck`'s
/// `convert_ty` ahead of its primitive table, so `fn take(f: Future<Int>)`
/// type-checks — but because nothing in source can *drive* one: there is no
/// poll or await outside an `async fn`, and an `extern` signature accepts only
/// `Int`, `Float` and `Bool`, so no foreign function can be handed one either.
/// Task 7's `std/task` is what closes that. Until then the only way to
/// *execute* a generated poll function is to
/// build the calling code at the level where futures do exist — MIR — which is
/// exactly the level `nova-cli`'s `nova run` tests cannot reach. So those tests
/// assert that such a program compiles and runs; these assert that it computes
/// the right value.
#[cfg(test)]
mod async_end_to_end {
    use nova_diagnostics::FileId;
    use nova_mir::{Function, MirTy, Module, RtFunc, Stmt, Temp, Terminator};

    /// One probe per test, because the executor's task table is a
    /// `thread_local!` and libtest gives each `#[test]` its own thread: the
    /// probe's own task is therefore always id 0. A second probe on the same
    /// thread would shift the ids and make `output_bits(0)` quietly return the
    /// first probe's answer, so that is refused rather than reasoned about.
    const PROBE_TASK_ID: i64 = 0;

    thread_local! {
        static PROBED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }

    /// An argument to pass to the async function under test.
    enum Arg {
        Int(i64),
        Float(f64),
    }

    /// Compile `src`, call its `async fn <name>` with `args`, drive the
    /// resulting future to completion through the real executor, and return
    /// the raw 64 bits of its output slot.
    ///
    /// Raw bits, not a typed value: `STATE_SLOT_OUTPUT` is one 8-byte slot that
    /// the poll function stores through with the output's own machine class, and
    /// the executor copies out as an `i64` because it cannot tell a `Float` from
    /// an `Int` from a pointer. Comparing against `f64::to_bits` is therefore
    /// the strongest available check on a `Float` output — it fails if the store
    /// or the load used the wrong class, the wrong offset, or the wrong width.
    fn run_async_fn(src: &str, name: &str, args: &[Arg]) -> i64 {
        run_async_fn_with(src, name, args, &|_| {})
    }

    /// As [`run_async_fn`], with `fixup` applied to the lowered module before it
    /// is compiled.
    ///
    /// The hook exists for exactly one thing: substituting a poll function that
    /// actually suspends. Nothing compiled from Nova source can, in this phase —
    /// every future's poll either completes on its first call or stops at an
    /// await, and the awaits bottom out in an `async fn` with none, so the whole
    /// chain reports `POLL_READY` on the first poll. The `POLL_PENDING` path
    /// through a generated poll function is therefore unreachable from source
    /// until a primitive that parks exists, and the only way to execute it now is
    /// to hand the *awaiting* function -- real generated code, unmodified -- an
    /// inner future whose poll pends.
    fn run_async_fn_with(src: &str, name: &str, args: &[Arg], fixup: &dyn Fn(&mut Module)) -> i64 {
        assert!(
            !PROBED.with(|p| p.replace(true)),
            "one probe per test: see PROBE_TASK_ID"
        );

        let (tokens, lex_errors) = nova_lexer::lex(src, FileId::DUMMY);
        assert!(lex_errors.is_empty(), "lex: {lex_errors:?}");
        let (ast, parse_errors) = nova_parser::parse(&tokens, FileId::DUMMY);
        assert!(parse_errors.is_empty(), "parse: {parse_errors:?}");
        let resolved = nova_resolver::resolve(&ast.expect("no AST"));
        assert!(
            resolved.diagnostics.is_empty(),
            "resolve: {:?}",
            resolved.diagnostics
        );
        let checked = nova_typeck::check(&resolved.file, &resolved.definitions);
        assert!(
            checked.diagnostics.is_empty(),
            "typeck: {:?}",
            checked.diagnostics
        );
        let mut mir = nova_mir::lower_module(&checked.module).expect("MIR lowering");

        // The wrapper: the half of the transform that kept the original
        // mangled symbol. Its `$poll` sibling is deliberately NOT called
        // directly -- going through the wrapper is what exercises the state
        // allocation, the parameter seeding and the fat-pointer construction.
        let prefix = format!("{name}.");
        let wrapper = mir
            .functions
            .iter()
            .map(|f| f.name.clone())
            .find(|n| n.starts_with(&prefix) && !n.ends_with("$poll"))
            .unwrap_or_else(|| {
                panic!(
                    "no wrapper for `{name}`; have {:?}",
                    mir.functions.iter().map(|f| &f.name).collect::<Vec<_>>()
                )
            });
        assert!(
            mir.functions
                .iter()
                .any(|f| f.name == format!("{wrapper}$poll")),
            "the transform must also have emitted `{wrapper}$poll`"
        );

        fixup(&mut mir);
        replace_main(&mut mir, &wrapper, args);
        let program = nova_codegen_cranelift::compile_jit(&mir).expect("JIT compile");
        program.run();

        // A poll function returning a status that is neither POLL_PENDING nor
        // POLL_READY does not reach this call at all, and does not present as
        // a test failure either. `poll_one` panics naming the value, and that
        // panic then has to unwind out through the JIT-compiled `main` frame --
        // Cranelift output with no landing pads -- so **the process dies** and
        // the harness reports only that the test exited abnormally. Run the one
        // test with `-- --nocapture` to see the executor's message, which does
        // name the offending status.
        //
        // A task left queued rather than polled -- the other failure shape --
        // is caught by `output_bits` itself: it asserts the task is done
        // before handing back its output, so that case panics here with its
        // own message rather than silently returning the `output: 0`
        // initializer. There is no `nova_rt_task_is_done` pre-check for it any
        // more: that entry point now takes a future, not a task id, and this
        // harness only ever kept `PROBE_TASK_ID`, the id `TaskSpawn` returned
        // to the JIT-compiled `main` -- the future itself was never a value
        // this Rust frame held, so there is nothing to pass it.
        //
        // `output_bits` rather than `nova_rt_task_take_output`: the probe is a
        // *spawned* task, and a spawned task's GC root is released at
        // completion, so its output can no longer be taken. Every probe in
        // this module returns a scalar (`Int`, `Float`, `Bool` or unit),
        // which is what `output_bits` is for -- its bits are read, not
        // dereferenced.
        nova_runtime::task::output_bits(PROBE_TASK_ID)
    }

    /// Overwrite `main` with MIR that builds the future twice: once spawned as
    /// the probe (whose output copy the caller reads with `output_bits`), and
    /// once as `block_on`'s root, whose only job is to drain the queue so the
    /// probe gets polled. Two separate futures, because one future must not be
    /// registered as two tasks sharing a state object.
    fn replace_main(mir: &mut Module, wrapper: &str, args: &[Arg]) {
        let mut temps: Vec<MirTy> = Vec::new();
        let mut stmts: Vec<Stmt> = Vec::new();
        fn push(temps: &mut Vec<MirTy>, ty: MirTy) -> Temp {
            let t = Temp(temps.len() as u32);
            temps.push(ty);
            t
        }

        let mut arg_temps = Vec::new();
        for a in args {
            match a {
                Arg::Int(v) => {
                    let t = push(&mut temps, MirTy::I64);
                    stmts.push(Stmt::ConstInt(t, *v));
                    arg_temps.push(t);
                }
                Arg::Float(v) => {
                    let t = push(&mut temps, MirTy::F64);
                    stmts.push(Stmt::ConstFloat(t, *v));
                    arg_temps.push(t);
                }
            }
        }

        for spawn in [true, false] {
            let fut = push(&mut temps, MirTy::Ptr);
            stmts.push(Stmt::Call {
                dst: Some(fut),
                callee: wrapper.to_string(),
                args: arg_temps.clone(),
            });
            let status = push(&mut temps, MirTy::I64);
            stmts.push(Stmt::CallRuntime {
                dst: Some(status),
                func: if spawn {
                    RtFunc::TaskSpawn
                } else {
                    RtFunc::TaskBlockOn
                },
                args: vec![fut],
            });
        }

        let main = mir
            .functions
            .iter_mut()
            .find(|f| f.name == "main")
            .expect("`main` was lowered");
        *main = Function {
            name: "main".to_string(),
            params: 0,
            takes_env: false,
            capture_count: 0,
            temps,
            ret: MirTy::Unit,
            is_async: false,
            blocks: vec![nova_mir::Block {
                stmts,
                term: Terminator::Return(None),
            }],
        };
    }

    #[test]
    fn an_await_free_async_fn_returning_int_runs_and_produces_its_value() {
        let out = run_async_fn(
            "async fn f() -> Int { 40 + 2 }\nfn main() { let x = f() }",
            "f",
            &[],
        );
        assert_eq!(out, 42);
    }

    /// **The `Float` case, and the one that matters most.** `mir_ty` collapses
    /// `Int`, `Char` and every pointer-like type onto one 64-bit integer class,
    /// so an `Int` probe passes even if the output is stored, loaded or
    /// returned through the wrong one of them. `F64` is the only class that
    /// crosses register banks, and the exact type at which this project already
    /// shipped a reachable ICE: an `async fn f() -> Float { 1.5 }` merely
    /// called from `main` hit a Cranelift verifier error that the `Int` version
    /// silently survived.
    #[test]
    fn an_await_free_async_fn_returning_float_runs_and_produces_its_value() {
        let out = run_async_fn(
            "async fn f() -> Float { 1.5 }\nfn main() { let x = f() }",
            "f",
            &[],
        );
        assert_eq!(
            out as u64,
            1.5f64.to_bits(),
            "the output slot must hold 1.5 as an f64 bit pattern, not an \
             integer 1 or a truncation: got {out:#x}, want {:#x}",
            1.5f64.to_bits()
        );
    }

    /// **`std/core`'s `mix64` and the runtime's `splitmix64_finalize` compute the
    /// same function, and until these two probes nothing asserted it.** The
    /// records have said it for some time -- ADR 0005 describes `mix64` as the
    /// splitmix64 finalizer written in signed Nova with masked shifts, and the
    /// runtime's own doc comment says the constants correspond -- but each side
    /// was only ever pinned against *published* splitmix64 vectors, separately.
    /// Two implementations can both match a published vector at two points and
    /// still disagree elsewhere; nothing compared them to each other.
    ///
    /// The comparison is possible without inverting anything because the seed is
    /// a process-global `OnceLock` in `nova-runtime`, and `nova-driver` takes
    /// that crate as a dev-dependency of the *same instance* -- so
    /// `nova_rt_int_hash_seed()` here returns the very value the JIT-compiled
    /// code XORed in. Whichever side reaches the `OnceLock` first initialises
    /// it; order does not matter.
    ///
    /// One probe per test is the module's rule, so the many-key form has to
    /// arrive as a single `Int`: the Nova body XOR-accumulates `(k).hash()` over
    /// 128 keys spanning both signs, and the assertion recomputes that fold from
    /// `splitmix64_finalize`. A constant or a shift drifting on either side
    /// changes the fold with overwhelming probability -- a mask mutation alters
    /// roughly half of all inputs, so surviving 128 keys is a `2^-128`-order
    /// event rather than a coincidence to worry about.
    ///
    /// Both signs on purpose. Nova's `>>` is arithmetic and `mix64` masks each
    /// shift to emulate a logical one, so a dropped mask is visible only on
    /// inputs whose sign bit is set -- and the seed makes the *hashed* value's
    /// sign unpredictable from the key's, which is why the range is chosen
    /// rather than the mask relied upon.
    ///
    /// **What these two probes cover that nothing else did, counted rather than
    /// reasoned.** Both mutations below were applied and the whole workspace
    /// suite run for each, and the failures enumerated:
    ///
    /// - The runtime's `splitmix64_finalize` first constant, last nibble `9` to
    ///   `b`: **two failures across the suite, and they are these two probes.**
    ///   Nothing else noticed. `nova_rt_str_hash` routes through that function,
    ///   but every test of it asserts a relation -- same key same hash, different
    ///   keys different hashes -- and a relation survives any bijective change.
    /// - Nova's `mix64` first constant, `-4658895280553007687` to
    ///   `...685`: four failures -- `hash_run`, `hash_build_standalone` and these
    ///   two. The golden's `splitmix64 canonical x1/x3` line reads `false`
    ///   `false`, which is the published-vector check doing its job.
    ///
    /// So Nova-side drift already had a witness and Rust-side drift had none.
    /// That asymmetry is the whole reason these exist; the fold's own margin is
    /// secondary.
    ///
    /// `Bool` and `Char` get no probe of their own, deliberately. All three
    /// impls call this one `mix64`, differing only in what they feed it, and
    /// `tests/runtime/hash.stdout`'s `char/int agree` line already pins that
    /// agreement -- so a `Bool` or `Char` probe would cost a full compile and
    /// JIT for nothing this fold does not already establish.
    #[test]
    fn mix64_agrees_with_the_runtime_finalizer_over_keys_of_both_signs() {
        let out = run_async_fn(
            "async fn fold() -> Int {\n\
            \x20 let mut acc = 0\n\
            \x20 let mut k = -64\n\
            \x20 while k < 64 {\n\
            \x20   acc = acc ^ (k).hash()\n\
            \x20   k = k + 1\n\
            \x20 }\n\
            \x20 acc\n\
             }\n\
             fn main() { let x = fold() }",
            "fold",
            &[],
        );
        let seed = nova_runtime::nova_rt_int_hash_seed() as u64;
        let want = (-64i64..64).fold(0i64, |acc, k| {
            acc ^ nova_runtime::splitmix64_finalize((k as u64) ^ seed) as i64
        });
        assert_eq!(
            out, want,
            "Nova's `mix64` and the runtime's `splitmix64_finalize` disagree \
             somewhere in the keys -64..63. Both are the splitmix64 finalizer \
             and the records say so; one of them has drifted. The single-key \
             probe names a specific input."
        );
    }

    /// The same tie at one key, kept for diagnosis rather than for coverage.
    /// When the fold above fails it reports two folded totals, which say nothing
    /// about *where*; this one fails with a concrete input and two concrete
    /// hashes. `-1` is chosen because every one of `mix64`'s three masked shifts
    /// sign-extends on it before the seed is applied, so a dropped mask is most
    /// likely to show here.
    #[test]
    fn mix64_agrees_with_the_runtime_finalizer_at_a_single_key() {
        let out = run_async_fn(
            "async fn one() -> Int { (-1).hash() }\n\
             fn main() { let x = one() }",
            "one",
            &[],
        );
        let seed = nova_runtime::nova_rt_int_hash_seed() as u64;
        let want = nova_runtime::splitmix64_finalize((-1i64 as u64) ^ seed) as i64;
        assert_eq!(
            out, want,
            "`(-1).hash()` in Nova and `splitmix64_finalize(-1 ^ seed)` in the \
             runtime must agree: got {out:#x}, want {want:#x}"
        );
    }

    /// Arguments reach the WRAPPER, not `poll` -- so a wrapper that forgets to
    /// copy them into their state slots leaves the body reading the allocator's
    /// zeroes. At `Float`, which also proves the seeding store and the body's
    /// reload agree on the register class, not merely on the offset.
    #[test]
    fn an_async_fns_parameters_reach_its_body_through_the_state_object() {
        let out = run_async_fn(
            "async fn add(a: Float, b: Float) -> Float { a + b }\n\
             fn main() { let x = add(1.0, 2.0) }",
            "add",
            &[Arg::Float(1.5), Arg::Float(2.25)],
        );
        assert_eq!(
            out as u64,
            3.75f64.to_bits(),
            "1.5 + 2.25 must reach the body; a zeroed parameter slot yields \
             0.0. Commutative, so `parameter_slots_are_seeded_in_order` \
             covers ordering: got {out:#x}"
        );
    }

    /// Ordering, which a commutative operator cannot see: `a - b` distinguishes
    /// parameter slot 0 from slot 1.
    #[test]
    fn parameter_slots_are_seeded_in_order() {
        let out = run_async_fn(
            "async fn sub(a: Float, b: Float) -> Float { a - b }\n\
             fn main() { let x = sub(1.0, 2.0) }",
            "sub",
            &[Arg::Float(10.0), Arg::Float(2.5)],
        );
        assert_eq!(
            out as u64,
            7.5f64.to_bits(),
            "10.0 - 2.5 = 7.5; reversed slots would give -7.5: got {out:#x}"
        );
    }

    /// A value carried across block boundaries entirely through state slots --
    /// the property Task 6 relies on. A `while` loop's accumulator is written
    /// in the body block and read in the header block, so if the spill were
    /// incomplete this returns garbage or zero rather than the sum.
    #[test]
    fn a_loop_accumulator_survives_the_spill_across_blocks() {
        let out = run_async_fn(
            "async fn total(n: Int) -> Int {\n  \
             let mut i = 0\n  \
             let mut t = 0\n  \
             while i < n { t = t + i\n i = i + 1 }\n  \
             t\n\
             }\n\
             fn main() { let x = total(1) }",
            "total",
            &[Arg::Int(10)],
        );
        assert_eq!(out, 45, "0+1+..+9 = 45");
    }

    /// A heap value built INSIDE the poll function, then reduced to a scalar
    /// output. The state object holds the interpolated `String`'s pointer in a
    /// temp slot while `str_len_chars` is called on it, so this covers three
    /// things no other probe here does: `nova_rt_alloc` running from inside a
    /// generated poll function, a `Ptr`-class value round-tripping through a
    /// state slot, and a runtime call in a poll body.
    ///
    /// A `String` OUTPUT is not asserted directly, because nothing public in
    /// `nova-runtime` decodes a `NovaStr` -- the output slot would only be
    /// readable as an opaque non-zero pointer, which a wrong slot could
    /// accidentally satisfy. Comparing the string inside Nova and returning the
    /// `Bool` checks the value instead, and adds the third distinct output class
    /// (`MirTy::I8`, an 8-byte slot holding one byte) to the two above.
    #[test]
    fn a_heap_value_allocated_inside_the_poll_fn_round_trips_through_a_state_slot() {
        let out = run_async_fn(
            "async fn f(n: Int) -> Bool { let s = \"ab${n}cd\"
 s == \"ab7cd\" }
             fn main() { let x = f(1) }",
            "f",
            &[Arg::Int(7)],
        );
        assert_eq!(
            out & 0xff, 1,
            "the interpolated string must equal \"ab7cd\"; a parameter that did              not reach the body would build \"ab0cd\" and give 0: got {out:#x}"
        );
    }

    /// Replace `<name>`'s generated poll function with one that reports
    /// `POLL_PENDING` the first `pends` calls on a given state object and then
    /// completes with `value`.
    ///
    /// Hand-built MIR obeying the same ABI the transform generates against: it
    /// reads the resume tag out of slot `STATE_SLOT_TAG`, advances it, writes its
    /// `Float` result to `STATE_SLOT_OUTPUT` and returns a status. Only the
    /// *awaited* function is substituted; the function under test is the real
    /// generated code, so what the probe exercises is its suspend and its resume.
    ///
    /// One state object per call to `<name>`, since each call allocates its own,
    /// so a stub built with `pends = 1` pends once per await rather than once per
    /// program.
    fn replace_poll_with_a_pending_stub(mir: &mut Module, name: &str, pends: i64, value: f64) {
        let prefix = format!("{name}.");
        let poll = mir
            .functions
            .iter_mut()
            .find(|f| f.name.starts_with(&prefix) && f.name.ends_with("$poll"))
            .unwrap_or_else(|| panic!("no `$poll` for `{name}`"));

        // Temp 0 is the state object (the poll ABI's env), temp 1 is task_ctx.
        let mut temps = vec![MirTy::Ptr, MirTy::Ptr];
        fn push(temps: &mut Vec<MirTy>, ty: MirTy) -> Temp {
            let t = Temp(temps.len() as u32);
            temps.push(ty);
            t
        }
        let state = Temp(0);

        // Block 0 dispatches on the tag: tag k (k < pends) goes to the k-th
        // suspend block, and anything else -- which is tag `pends` -- completes.
        let tag = push(&mut temps, MirTy::I64);
        let dispatch = nova_mir::Block {
            stmts: vec![Stmt::RecordField {
                dst: tag,
                record: state,
                index: nova_mir::STATE_SLOT_TAG,
                ty: MirTy::I64,
            }],
            term: Terminator::Switch {
                disc: tag,
                arms: (0..pends)
                    .map(|k| (k, nova_mir::BlockId(k as u32 + 1)))
                    .collect(),
                default: nova_mir::BlockId(pends as u32 + 1),
            },
        };

        let mut blocks = vec![dispatch];
        for k in 0..pends {
            let next = push(&mut temps, MirTy::I64);
            let pending = push(&mut temps, MirTy::I64);
            blocks.push(nova_mir::Block {
                stmts: vec![
                    Stmt::ConstInt(next, k + 1),
                    Stmt::SetField {
                        record: state,
                        index: nova_mir::STATE_SLOT_TAG,
                        value: next,
                        ty: MirTy::I64,
                    },
                    Stmt::ConstInt(pending, nova_mir::POLL_PENDING),
                ],
                term: Terminator::Return(Some(pending)),
            });
        }
        let out = push(&mut temps, MirTy::F64);
        let ready = push(&mut temps, MirTy::I64);
        blocks.push(nova_mir::Block {
            stmts: vec![
                Stmt::ConstFloat(out, value),
                Stmt::SetField {
                    record: state,
                    index: nova_mir::STATE_SLOT_OUTPUT,
                    value: out,
                    ty: MirTy::F64,
                },
                Stmt::ConstInt(ready, nova_mir::POLL_READY),
            ],
            term: Terminator::Return(Some(ready)),
        });

        *poll = Function {
            name: poll.name.clone(),
            params: 1,
            takes_env: true,
            capture_count: 0,
            temps,
            ret: MirTy::I64,
            is_async: false,
            blocks,
        };
    }

    /// **A real suspend and a real resume.** The awaited future pends twice, so
    /// the awaiting function -- ordinary generated code -- returns `POLL_PENDING`
    /// to the executor, is re-queued, and comes back into the same await twice
    /// before the value arrives.
    ///
    /// This is the probe for the same-tag rule. A suspend that stored the tag
    /// *after* its own would resume past this await: the second poll would
    /// dispatch on a tag with no arm and reach the trap block, which aborts the
    /// process rather than failing the assertion -- so a run that gets as far as
    /// comparing a value has already proved the tag came back to the await.
    ///
    /// At `Float`, and with `+ 1.0` after the await, so the awaited value has to
    /// have travelled through the inner state object's output slot as an f64 and
    /// then been used: reading the slot before the inner future wrote it yields
    /// `0.0`, giving `1.0` rather than `3.5`.
    #[test]
    fn an_await_on_a_twice_pending_future_resumes_at_the_same_await() {
        let out = run_async_fn_with(
            "async fn g() -> Float { 0.0 }\n\
             async fn f() -> Float { g().await + 1.0 }\n\
             fn main() { let x = f() }",
            "f",
            &[],
            &|mir| replace_poll_with_a_pending_stub(mir, "g", 2, 2.5),
        );
        assert_eq!(
            out as u64,
            3.5f64.to_bits(),
            "2.5 + 1.0 must come back from the resumed await; an output slot read \
             before the inner future wrote it gives 1.0: got {out:#x}, want {:#x}",
            3.5f64.to_bits()
        );
    }

    /// An await **inside a loop**, suspending on every iteration: one suspend
    /// point resumed at four separate times, with the loop's own accumulator and
    /// counter living in state slots across each suspension.
    ///
    /// Three things only this shape reaches. The loop's back edge has to follow
    /// the renumbering the split introduces, or it lands in the resumable poll
    /// function's trap block on the second iteration. The resume has to re-enter
    /// the await rather than the loop header, or the iteration count is wrong. And
    /// the accumulator has to survive a *suspend*, not merely a block boundary --
    /// the await-free loop probe above already covers the latter, and would pass
    /// with the accumulator living in a register across the whole poll call.
    ///
    /// The result discriminates each: a lost accumulator gives `0.5`, a lost
    /// counter loops forever or once, and a wrong awaited value gives `0.0`.
    #[test]
    fn an_await_inside_a_loop_suspends_and_resumes_on_every_iteration() {
        let out = run_async_fn_with(
            "async fn half() -> Float { 0.0 }\n\
             async fn total(n: Int) -> Float {\n  \
             let mut i = 0\n  \
             let mut t = 0.0\n  \
             while i < n { t = t + half().await\n i = i + 1 }\n  \
             t\n\
             }\n\
             fn main() { let x = total(1) }",
            "total",
            &[Arg::Int(4)],
            &|mir| replace_poll_with_a_pending_stub(mir, "half", 1, 0.5),
        );
        assert_eq!(
            out as u64,
            2.0f64.to_bits(),
            "four iterations of 0.5 must accumulate to 2.0 across four \
             suspensions: got {out:#x}, want {:#x}",
            2.0f64.to_bits()
        );
    }

    /// The ready path, with no stub anywhere: a suspend point whose inner future
    /// completes on its first poll, so the await falls straight through to its
    /// continuation. This is what every `.await` a `.nova` file can write does
    /// today, and it is a different path through the status switch than the two
    /// probes above take.
    #[test]
    fn an_await_on_an_already_ready_future_falls_through_to_its_continuation() {
        let out = run_async_fn(
            "async fn g(x: Float) -> Float { x * 2.0 }\n\
             async fn f(a: Float) -> Float { g(a).await + 0.25 }\n\
             fn main() { let x = f(1.0) }",
            "f",
            &[Arg::Float(1.5)],
        );
        assert_eq!(
            out as u64,
            3.25f64.to_bits(),
            "1.5 * 2.0 + 0.25 = 3.25; the awaited value must be the inner \
             future's own output, not its argument or zero: got {out:#x}, want {:#x}",
            3.25f64.to_bits()
        );
    }

    /// Two awaits in one body, so the resume tags have to be distinct and the
    /// second await's continuation has to be reachable from the first's.
    /// Subtraction, not addition: reversed continuations give `-1.5`.
    #[test]
    fn two_awaits_in_one_body_each_get_their_own_resume_state() {
        let out = run_async_fn(
            "async fn g(x: Float) -> Float { x }\n\
             async fn f() -> Float { g(4.0).await - g(2.5).await }\n\
             fn main() { let x = f() }",
            "f",
            &[],
        );
        assert_eq!(
            out as u64,
            1.5f64.to_bits(),
            "4.0 - 2.5 = 1.5: got {out:#x}, want {:#x}",
            1.5f64.to_bits()
        );
    }

    /// An `.await` inside a `match` arm, executed. The suspend point is in a
    /// block reached through the match's own tag `Switch`, whose arm targets the
    /// split has to renumber -- an arm left naming its pre-split id reaches the
    /// resumable poll function's trap block, which aborts the process rather than
    /// producing a wrong value.
    ///
    /// The scrutinee is built inside the `async fn` rather than passed in, since
    /// a probe argument can only be a scalar.
    #[test]
    fn an_await_inside_a_match_arm_runs_the_arm_it_selected() {
        let out = run_async_fn(
            "type Choice = | Left | Right\n\
             async fn g(x: Float) -> Float { x }\n\
             async fn f(a: Float) -> Float {\n  \
             let c: Choice = Left\n  \
             match c { Left => g(a).await + 1.0, Right => 0.0, }\n\
             }\n\
             fn main() { let x = f(1.0) }",
            "f",
            &[Arg::Float(2.5)],
        );
        assert_eq!(
            out as u64,
            3.5f64.to_bits(),
            "the `Left` arm awaits and adds 1.0, so 2.5 gives 3.5; the `Right` \
             arm would give 0.0: got {out:#x}, want {:#x}",
            3.5f64.to_bits()
        );
    }

    /// A unit-output await: nothing is copied out of the inner future's output
    /// slot, but the inner future still has to be polled and the continuation
    /// still has to run. The `Float` the body returns afterwards is what shows it
    /// did.
    #[test]
    fn a_unit_output_await_still_polls_its_future_and_continues() {
        let out = run_async_fn(
            "async fn g() { }\n\
             async fn f(a: Float) -> Float { g().await\n a + 1.0 }\n\
             fn main() { let x = f(1.0) }",
            "f",
            &[Arg::Float(0.5)],
        );
        assert_eq!(
            out as u64,
            1.5f64.to_bits(),
            "0.5 + 1.0 = 1.5 must run after the unit await: got {out:#x}, want {:#x}",
            1.5f64.to_bits()
        );
    }

    /// A unit-returning `async fn` never touches the output slot itself, yet
    /// the executor reads it on completion regardless. What is asserted here is
    /// that the run completes at all: reaching `output_bits` means the poll
    /// function returned exactly `POLL_READY` and the executor's unconditional
    /// read of `STATE_SLOT_OUTPUT` stayed inside a state object with the
    /// fewest temp slots any body can have -- the `STATE_MIN_SIZE` case.
    #[test]
    fn a_unit_returning_async_fn_completes_and_reads_a_valid_output_slot() {
        let out = run_async_fn("async fn f() { }\nfn main() { let x = f() }", "f", &[]);
        assert_eq!(out, 0, "the explicit zero the transform stores for unit");
    }
}
