//! Monomorphization: instantiate generic functions per concrete
//! type-argument list, reachable from `main`.

use nova_diagnostics::Diagnostic;
use nova_hir as hir;
use nova_hir::Ty;
use nova_resolver::DefId;
use rustc_hash::{FxHashMap, FxHashSet};

use crate::lower::lower_function;
use crate::{mangle, mir_ty, ExternDecl, Function, MirTy, Module, RtFunc, Stmt, Temp, WasmRuntime};

/// `std/rt`'s functions, by name: what a WASM build calls where a native one
/// calls `nova-runtime` (spec
/// `docs/superpowers/specs/2026-10-14-phase-4-0-foundations-design.md`
/// §5.4).
#[derive(Debug, Default)]
pub struct RuntimeImpls {
    /// Each `std/rt` function's definition, by its name.
    pub functions: FxHashMap<String, DefId>,
}

/// How [`lower_module_with`] lowers.
#[derive(Debug, Default, Clone, Copy)]
pub struct Options<'a> {
    /// For a WASM build: each [`WasmRuntime::Nova`] runtime function becomes
    /// a call to its `std/rt` function, which joins the module; each
    /// [`WasmRuntime::Unavailable`] one is E0091. `None` lowers natively.
    pub runtime: Option<&'a RuntimeImpls>,
    /// Return the module as lowering left it, the async `main`'s shim
    /// pushed, before the async transform: its `async fn`s still flagged,
    /// with their `Stmt::Await` markers. Only the hidden MIR dump's
    /// `--before-async` sets it (spec
    /// `docs/superpowers/specs/2026-11-14-phase-5-4-mir-design.md` §3.2, ADR
    /// 0057), natively; no codegen backend can take such a module.
    pub stop_before_async: bool,
}

/// The name of `std/rt`'s allocator, a root of every WASM build.
const RT_ALLOC: &str = "rt_alloc";

/// What an `async fn main`'s shim calls on WASM: `std/rt`'s entry to the
/// event loop, which spawns the root and runs the first turn (spec 4.1
/// §4.4).
const RT_MAIN: &str = "rt_task_main";

/// The `std/rt` functions a WASM build with an `async fn main` also
/// exports, by export name: the turn JS calls on each timer, and the
/// collector's switches, set before `main` (spec 4.1 §5, §6.6).
const RT_TURN_EXPORTS: [(&str, &str); 2] = [
    ("nova_turn", "rt_turn"),
    ("nova_gc_switches", "rt_gc_switches"),
];

/// What a WASM build exports once JS can call in, by export name, keyed by
/// the `std/rt` function whose presence means it can: registering a
/// closure JS may call brings `nova_call`, and waiting on a token
/// `nova_wake`; either brings the turn and the switches, if an
/// `async fn main` has not already rooted them (spec
/// `docs/superpowers/specs/2026-10-16-phase-4-2-std-dom-and-the-shim-design.md`
/// §5.2, §7.1).
const RT_JS_ENTRIES: [(&str, [(&str, &str); 3]); 2] = [
    (
        "rt_closure_register",
        [
            ("nova_call", "rt_call"),
            ("nova_turn", "rt_turn"),
            ("nova_gc_switches", "rt_gc_switches"),
        ],
    ),
    (
        "rt_task_host_future",
        [
            ("nova_wake", "rt_wake"),
            ("nova_turn", "rt_turn"),
            ("nova_gc_switches", "rt_gc_switches"),
        ],
    ),
];

/// One of [`RT_JS_ENTRIES`]'s roots: its export, its function, and that
/// function's mangled name.
type JsRoot = (&'static str, DefId, String);

/// The other `std/rt` functions every WASM build exports, by export name:
/// roots, since only the shim calls them (spec 4.1 §6.3).
const RT_EXPORTS: [(&str, &str); 1] = [("nova_alloc_leaf", "rt_alloc_leaf")];

/// E0601 if `main` returns a value: what a program's `main` returned would
/// be lost, a failure's `Err` with it (ADR 0073). What an `async fn main`
/// returns is the type inside its `Future`. Public for the driver, which
/// asks it of each documentation example's `main`.
pub fn main_returns_a_value(main: &hir::Function) -> Option<Diagnostic> {
    let (returned, note) = match &main.ret_ty {
        ty if main.is_component => (ty, MAIN_MOUNTS),
        Ty::Future(output) if main.is_async => (&**output, MAIN_FAILS),
        Ty::Future(_) => (&main.ret_ty, MAIN_AWAITS),
        ty => (ty, MAIN_FAILS),
    };
    (*returned != Ty::Unit).then(|| {
        Diagnostic::error("E0601", "`main` cannot return a value")
            .with_primary_label(main.span, "invalid `main` signature")
            .with_note(note)
    })
}

/// How a program reports a failure, which its `main` cannot return.
const MAIN_FAILS: &str = "when `main` returns, the program has succeeded: to report a failure, \
                          print it with `eprintln` and call `exit(1)`";

/// How a program shows the component its `main` is.
const MAIN_MOUNTS: &str = "a component is not a program: give it another name, and mount it \
                           from `fn main()`";

/// How a program runs the future its `main` returns.
const MAIN_AWAITS: &str = "to run a future, write `async fn main()` and `.await` it there";

/// Lower a typed HIR module to monomorphized MIR.
///
/// Instances are discovered from `main` outward, so unreferenced functions
/// (and never-instantiated generic functions) are not emitted.
pub fn lower_module(module: &hir::Module) -> Result<Module, Vec<Diagnostic>> {
    lower_module_with(module, &Options::default())
}

/// [`lower_module`] as `options` say: natively, or for WASM with `std/rt`.
pub fn lower_module_with(
    module: &hir::Module,
    options: &Options,
) -> Result<Module, Vec<Diagnostic>> {
    let mut diagnostics = Vec::new();
    let Some(main) = module.functions.iter().find(|f| f.name == "main") else {
        diagnostics.push(Diagnostic::error(
            "E0601",
            "no `main` function found; `nova run` needs a `fn main()` entry point",
        ));
        return Err(diagnostics);
    };
    if main.generics != 0 || main.params != 0 {
        diagnostics.push(
            Diagnostic::error("E0601", "`main` cannot be generic or take parameters")
                .with_primary_label(main.span, "invalid `main` signature"),
        );
        return Err(diagnostics);
    }
    if let Some(value) = main_returns_a_value(main) {
        diagnostics.push(value);
        return Err(diagnostics);
    }

    let entry = main.def_id;
    let main_span = main.span;
    let mut mir = Module::default();
    let mut done: FxHashSet<String> = FxHashSet::default();
    let mut worklist: Vec<(DefId, Vec<Ty>)> = vec![(entry, Vec::new())];
    // On WASM, what an `async fn main`'s shim calls instead of `block_on`.
    let mut main_entry: Option<String> = None;
    // A WASM build's allocator is a root: the backend calls it for every
    // `Make*`, and the async transform adds calls to it after this loop. So
    // is each function only JS calls, and, for an `async fn main`, what its
    // shim, made after this loop, calls (spec 4.1 §4.4, §5, §6.3).
    if let Some(impls) = options.runtime {
        let mut root = |rt: &str| {
            let (&def, f) = impls
                .functions
                .get(rt)
                .and_then(|def| module.function(*def).map(|f| (def, f)))?;
            worklist.push((def, Vec::new()));
            Some(mangle(def, &f.name, &[]))
        };
        mir.runtime_alloc = root(RT_ALLOC);
        for (export, rt) in RT_EXPORTS {
            if let Some(name) = root(rt) {
                mir.runtime_exports.push((export, name));
            }
        }
        if main.is_async {
            main_entry = root(RT_MAIN);
            for (export, rt) in RT_TURN_EXPORTS {
                if let Some(name) = root(rt) {
                    mir.runtime_exports.push((export, name));
                }
            }
        }
    }
    // The roots JS's calls in need, added once the function that means them
    // is lowered (spec 4.2 §5.2, §7.1).
    let js_entries: Vec<(DefId, Vec<JsRoot>)> = options
        .runtime
        .map(|impls| {
            RT_JS_ENTRIES
                .iter()
                .filter_map(|(trigger, exports)| {
                    let trigger = *impls.functions.get(*trigger)?;
                    let roots = exports
                        .iter()
                        .filter_map(|&(export, rt)| {
                            let def = *impls.functions.get(rt)?;
                            let f = module.function(def)?;
                            Some((export, def, mangle(def, &f.name, &[])))
                        })
                        .collect();
                    Some((trigger, roots))
                })
                .collect()
        })
        .unwrap_or_default();
    // The symbol an `async fn main` was lowered under, once it has been
    // lowered — the future-building wrapper `async_main_shim` calls. `None`
    // for the ordinary case of a non-async entry point.
    let mut async_entry: Option<String> = None;

    while let Some((def_id, type_args)) = worklist.pop() {
        for (trigger, roots) in &js_entries {
            if *trigger != def_id {
                continue;
            }
            for (export, def, name) in roots {
                if !mir.runtime_exports.iter().any(|(e, _)| e == export) {
                    worklist.push((*def, Vec::new()));
                    mir.runtime_exports.push((export, name.clone()));
                }
            }
        }
        let Some(func) = module.function(def_id) else {
            // Not a Nova function: if it is an `extern` declaration, record it
            // (a leaf — no body to lower) so codegen imports its raw C symbol.
            // Deduped by symbol via the shared `done` set (raw symbols never
            // collide with `name.<defid>`-mangled function names). Two extern
            // declarations that share a symbol but disagree on signature would
            // otherwise collapse to one import and miscompile (or crash codegen)
            // the mismatched caller, so that is rejected here.
            if let Some(ext) = module.extern_fn(def_id) {
                let params: Vec<MirTy> = ext.params.iter().map(mir_ty).collect();
                let ret = mir_ty(&ext.ret);
                if done.insert(ext.symbol.clone()) {
                    mir.externs.push(ExternDecl {
                        symbol: ext.symbol.clone(),
                        abi: ext.abi,
                        params,
                        ret,
                    });
                } else if let Some(prev) = mir.externs.iter().find(|e| e.symbol == ext.symbol) {
                    if prev.params != params || prev.ret != ret {
                        diagnostics.push(
                            Diagnostic::error(
                                "E0075",
                                format!(
                                    "extern symbol `{}` is declared with conflicting signatures",
                                    ext.symbol
                                ),
                            )
                            .with_primary_label(ext.span, "conflicting declaration"),
                        );
                    }
                }
            }
            continue;
        };
        // The entry point keeps the bare symbol `main` (the backends look it up
        // by that name); every other function is mangled with its DefId so that
        // same-named items from different modules never collapse to one symbol.
        //
        // An `async fn main` is the one exception, and it is mangled like any
        // other function: the async transform hands the entry symbol to the
        // future-building *wrapper*, which allocates a state object, returns a
        // future and never polls it, while the backends call `main` for its
        // effects and discard what it returns. So `main` goes to
        // `async_main_shim` below, which is what actually drives the future.
        //
        // Keyed on `is_async`, never on "does `ret_ty` start with `Future`": a
        // non-async function may itself declare `-> Future<T>` and forward an
        // async call's result unchanged (see `wrap_fn_value` in `nova-typeck`),
        // and such a `main` needs no shim — it already returns without
        // suspending.
        let name = if def_id == entry && !func.is_async {
            "main".to_string()
        } else {
            mangle(def_id, &func.name, &type_args)
        };
        if def_id == entry && func.is_async {
            async_entry = Some(name.clone());
        }
        if !done.insert(name.clone()) {
            continue;
        }
        if type_args.iter().any(Ty::has_params) || type_args.iter().any(Ty::has_vars) {
            diagnostics.push(
                Diagnostic::error(
                    "E0011",
                    format!(
                        "cannot monomorphize `{}` with non-concrete type arguments",
                        func.name
                    ),
                )
                .with_primary_label(func.span, "instantiated here"),
            );
            continue;
        }

        // Check that each concrete type argument satisfies its generic
        // parameter's trait bounds (spec 12-TYPESYSTEM §5.4: bounds are
        // verified during monomorphization).
        let mut bounds_ok = true;
        for (i, bounds) in func.bounds.iter().enumerate() {
            let Some(arg) = type_args.get(i) else {
                continue;
            };
            for &trait_id in bounds {
                let satisfied = impl_satisfies(module, arg, trait_id);
                if !satisfied {
                    bounds_ok = false;
                    let trait_name = module
                        .trait_def(trait_id)
                        .map(|t| t.name.clone())
                        .unwrap_or_else(|| format!("trait#{}", trait_id.0));
                    let mut diagnostic = Diagnostic::error(
                        "E0013",
                        format!(
                            "trait bound `{}: {}` is not satisfied when instantiating `{}`",
                            type_name(arg, module),
                            trait_name,
                            func.name
                        ),
                    )
                    .with_primary_label(func.span, "required by this generic parameter");
                    if matches!(arg, Ty::Tuple(_)) {
                        diagnostic = diagnostic.with_note(hir::TUPLE_HAS_NO_IMPLS);
                    }
                    diagnostics.push(diagnostic);
                }
            }
        }
        // Skip lowering an instance with unsatisfied bounds: its body would
        // fail to resolve the very trait methods the bound guarantees,
        // producing a duplicate diagnostic for one root cause.
        if !bounds_ok {
            continue;
        }

        // Specialize the function body for these type arguments, resolving every
        // associated-type projection the now-concrete arguments make resolvable
        // (normalization seam 3 — see `Specializer`).
        let mut spec = Specializer {
            args: &type_args,
            impls: &module.impls,
            unresolved: None,
            overflow: None,
        };
        let specialized = spec.function(func);
        // A projection that survives to `mir_ty` is mapped to `MirTy::Unit` by
        // its defensive arm, so the failure is a *unit-typed value where another
        // type was meant* — not a crash. Measured before this seam existed:
        // `unwrap_item(W { v: 7 })` printed `0` and `unwrap_item(W { v: true })`
        // printed `false`, exit code 0, no diagnostic at all; and a projection in
        // a parameter position dropped the parameter from the Cranelift
        // signature, so the caller passed two arguments to a one-argument
        // function and the backend aborted with a verifier error. Both are why
        // this has to be reported here, where a diagnostic is still possible.
        let mut resolved_ok = true;
        if let Some((at, limit)) = spec.overflow {
            resolved_ok = false;
            // The same condition and the same remedy as `Checker::normalize`'s
            // `E0078`, so the same code: it names the error class, not the phase
            // that noticed. A second code for one condition would be worse.
            let detail = match limit {
                hir::NormalizeLimit::Depth => format!(
                    "the chain of bindings is more than {} deep, or does not terminate",
                    hir::NORMALIZE_DEPTH_LIMIT,
                ),
                hir::NormalizeLimit::Steps => format!(
                    "it resolves to more than {} type nodes",
                    hir::NORMALIZE_STEP_LIMIT,
                ),
            };
            diagnostics.push(
                Diagnostic::error(
                    "E0078",
                    format!(
                        "could not resolve the associated types in `{}` when instantiating \
                         `{}`: {}",
                        type_name(&at, module),
                        func.name,
                        detail,
                    ),
                )
                .with_primary_label(func.span, "instantiated here"),
            );
        }
        if let Some(at) = spec.unresolved {
            resolved_ok = false;
            diagnostics.push(
                Diagnostic::error(
                    "E0079",
                    format!(
                        "`{}` is still an unresolved associated type after instantiating `{}`; \
                         no impl in scope binds it for this Self type",
                        type_name(&at, module),
                        func.name,
                    ),
                )
                .with_primary_label(func.span, "instantiated here"),
            );
        }
        // Skip lowering, for the same reason an instance with unsatisfied bounds
        // is skipped: its types are not the types they claim to be, so lowering
        // would add its own diagnostics — or emit the invalid code this check
        // exists to prevent — for one root cause.
        if !resolved_ok {
            continue;
        }
        let mut request = |def: DefId, args: Vec<Ty>| worklist.push((def, args));
        match lower_function(&specialized, &name, module, entry, &mut request) {
            Ok(mut f) => {
                if let Some(impls) = options.runtime {
                    for def in route_runtime(&mut f, impls, module) {
                        worklist.push((def, Vec::new()));
                    }
                }
                mir.functions.push(f)
            }
            Err(d) => diagnostics.extend(d),
        }
    }

    if diagnostics.is_empty() {
        // Before the transform, so the shim is in place whichever order the two
        // are read in: it is not `is_async`, so `transform` walks past it.
        if let Some(wrapper) = async_entry {
            mir.functions
                .push(async_main_shim(&wrapper, main_entry.as_deref()));
        }
        // The hidden MIR dump's before form: nothing natively follows the
        // transform, and the asserts below are on its output.
        if options.stop_before_async {
            return Ok(mir);
        }
        // Run on the finished module rather than per function inside the loop:
        // it needs no generics resolved and lands once for both codegen
        // backends.
        crate::async_lower::transform(&mut mir);
        if let Some(impls) = options.runtime {
            // The transform's state objects call `RtFunc::Alloc`, whose
            // function is a root and so lowered already.
            for f in &mut mir.functions {
                route_runtime(f, impls, module);
            }
            diagnostics.extend(unavailable_on_wasm(&mir, main_span));
            if !diagnostics.is_empty() {
                return Err(diagnostics);
            }
        }
        debug_assert!(
            mir.functions.iter().all(|f| !f.is_async),
            "the async transform must leave no function flagged: one that reaches \
             codegen still flagged is emitted under its own symbol with its BODY's \
             return class instead of a future's pointer (see `Function::is_async`)"
        );
        debug_assert!(
            !mir.functions
                .iter()
                .flat_map(|f| &f.blocks)
                .flat_map(|b| &b.stmts)
                .any(|s| matches!(s, crate::Stmt::Await { .. })),
            "the async transform must consume every await marker: no codegen \
             backend can emit one, and a function that is not `is_async` cannot \
             have had its awaits split (see `Stmt::Await`)"
        );
        Ok(mir)
    } else {
        Err(diagnostics)
    }
}

/// Turn each of `f`'s calls to a [`WasmRuntime::Nova`] runtime function into
/// a call to its `std/rt` function, returning those functions for the
/// worklist (spec 4.0 §5.4). A name `impls` lacks stays a `CallRuntime`, and
/// [`unavailable_on_wasm`] reports it.
fn route_runtime(f: &mut Function, impls: &RuntimeImpls, module: &hir::Module) -> Vec<DefId> {
    let mut needed = Vec::new();
    for block in &mut f.blocks {
        for stmt in &mut block.stmts {
            let Stmt::CallRuntime { dst, func, args } = stmt else {
                continue;
            };
            let WasmRuntime::Nova(name) = func.on_wasm() else {
                continue;
            };
            let Some((&def, hir_name)) = impls
                .functions
                .get(name)
                .and_then(|def| module.function(*def).map(|g| (def, &g.name)))
            else {
                continue;
            };
            *stmt = Stmt::Call {
                dst: *dst,
                callee: mangle(def, hir_name, &[]),
                args: std::mem::take(args),
            };
            needed.push(def);
        }
    }
    needed
}

/// E0091 for each runtime function the module still calls that is neither
/// the shim's, the backend's, nor routed to `std/rt` (spec 4.0 §3.3), once
/// per function.
fn unavailable_on_wasm(mir: &Module, main_span: nova_diagnostics::Span) -> Vec<Diagnostic> {
    let mut seen: Vec<RtFunc> = Vec::new();
    for stmt in mir
        .functions
        .iter()
        .flat_map(|f| &f.blocks)
        .flat_map(|b| &b.stmts)
    {
        if let Stmt::CallRuntime { func, .. } = stmt {
            let kept = matches!(func.on_wasm(), WasmRuntime::Host(_) | WasmRuntime::Builtin);
            if !kept && !seen.contains(func) {
                seen.push(*func);
            }
        }
    }
    seen.iter()
        .map(|func| {
            let name = func.symbol().trim_start_matches("nova_rt_");
            Diagnostic::error(
                "E0091",
                format!("this program needs `{name}`, which target wasm does not have"),
            )
            .with_primary_label(main_span, "in the program this `main` starts")
        })
        .collect()
}

/// The `main` an `async fn main` gets: call the future-building wrapper
/// `wrapper`, then hand the future to the executor.
///
/// This is what makes `async fn main` mean anything. An `async fn`'s body is
/// rewritten into a poll function, and the symbol its callers were compiled
/// against goes to a wrapper that returns a `{ poll_code, state }` future
/// without polling it — so an entry point named that way would allocate a state
/// object and exit, running none of the user's code, with exit 0 and no
/// diagnostic. The wrapper is therefore mangled like any other function (see
/// `lower_module`) and the entry symbol goes to this shim instead.
///
/// Built here rather than in the driver, and as MIR rather than as a
/// synthesized `hir::Function`, so that every caller of `lower_module` gets it:
/// `nova check`, `nova run`, `nova build` and this crate's own tests all reach
/// the same shim, and none of them has to know that an entry point might need
/// wrapping.
///
/// `Stmt::CallRuntime`'s `dst` is `None`, so the executor's `i64` return —
/// which is the future's output slot — is discarded. That matches what happens
/// to a non-async `fn main`'s return value, and it is why this shim does not
/// need to know the output's machine class.
///
/// On WASM, `entry` names `std/rt`'s `rt_task_main`, which the shim calls
/// instead: it spawns the root and returns to JS once nothing can run
/// without a timer (spec 4.1 §4.4).
fn async_main_shim(wrapper: &str, entry: Option<&str>) -> Function {
    let future = Temp(0);
    let drive = match entry {
        Some(entry) => crate::Stmt::Call {
            dst: None,
            callee: entry.to_string(),
            args: vec![future],
        },
        None => crate::Stmt::CallRuntime {
            dst: None,
            func: crate::RtFunc::TaskBlockOn,
            args: vec![future],
        },
    };
    Function {
        name: "main".to_string(),
        params: 0,
        takes_env: false,
        capture_count: 0,
        temps: vec![MirTy::Ptr],
        ret: MirTy::Unit,
        is_async: false,
        blocks: vec![crate::Block {
            stmts: vec![
                crate::Stmt::Call {
                    dst: Some(future),
                    callee: wrapper.to_string(),
                    args: Vec::new(),
                },
                drive,
            ],
            term: crate::Terminator::Return(None),
        }],
    }
}

/// Whether concrete type `arg` implements `trait_id`. The matching impl's self
/// type must fit `arg` structurally (so `impl Foo for Pair<Int, Int>` does not
/// cover `Pair<Int, Bool>`); a generic impl (`impl<T: Bound> Trait for Box<T>`)
/// additionally requires its own generic bounds to hold for the type arguments
/// recovered from `arg`.
///
/// This recursion is well-founded and needs no depth cap: each recursive call
/// checks a bound against a type argument that is a strict sub-term of `arg`
/// (impl self types are always named constructors, so recovered arguments are
/// proper components), and a finite type has finite nesting.
fn impl_satisfies(module: &hir::Module, arg: &Ty, trait_id: DefId) -> bool {
    let Some(head) = arg.head() else {
        return false;
    };
    // Any impl of the trait for this head that both fits `arg` structurally
    // and whose own generic bounds hold satisfies the requirement. Selecting
    // by head alone (and committing to the first) would miss a later impl that
    // actually fits, and coherence guarantees at most one fits anyway.
    module
        .impls
        .iter()
        .filter(|im| im.trait_id == Some(trait_id) && im.self_head == head)
        .any(|imp| match imp.match_args(arg) {
            // For a non-generic or unconstrained impl `bounds` is empty, so
            // the fit alone suffices; otherwise every parameter's bounds hold.
            Some(impl_args) => imp.bounds.iter().enumerate().all(|(i, param_bounds)| {
                param_bounds.iter().all(|&bound| {
                    impl_args
                        .get(i)
                        .map(|a| impl_satisfies(module, a, bound))
                        .unwrap_or(false)
                })
            }),
            None => false,
        })
}

/// A short display name for a type in monomorphization diagnostics.
///
/// `nova-typeck`'s `display_ty` is the richer renderer but it needs
/// `&Definitions`, which mono does not have; this reads names out of the HIR
/// module instead. A projection is spelled `<on>::Name`, matching `display_ty`,
/// by finding the owning trait — the associated type's `DefId` belongs to
/// exactly one, so the scan is unambiguous.
fn type_name(ty: &Ty, module: &hir::Module) -> String {
    match ty {
        Ty::Int => "Int".to_string(),
        Ty::Float => "Float".to_string(),
        Ty::Bool => "Bool".to_string(),
        Ty::Char => "Char".to_string(),
        Ty::String => "String".to_string(),
        Ty::Bytes => "Bytes".to_string(),
        Ty::Unit => "()".to_string(),
        Ty::Sum { def_id, .. } => module
            .sum(*def_id)
            .map(|s| s.name.clone())
            .unwrap_or_else(|| "?".to_string()),
        Ty::Record { def_id, .. } => module
            .record(*def_id)
            .map(|r| r.name.clone())
            .unwrap_or_else(|| "?".to_string()),
        Ty::Array(elem) => format!("[{}]", type_name(elem, module)),
        Ty::Tuple(elems) => {
            let names: Vec<String> = elems.iter().map(|e| type_name(e, module)).collect();
            if names.len() == 1 {
                format!("({},)", names[0])
            } else {
                format!("({})", names.join(", "))
            }
        }
        Ty::Future(out) => format!("Future<{}>", type_name(out, module)),
        Ty::Assoc { on, assoc } => {
            let name = module
                .traits
                .iter()
                .flat_map(|t| t.assoc_types.iter())
                .find(|(_, d)| d == assoc)
                .map(|(n, _)| n.as_str())
                .unwrap_or("?");
            format!("{}::{}", type_name(on, module), name)
        }
        _ => "?".to_string(),
    }
}

/// `subst` followed by normalization — **normalization seam 3** (design doc
/// §4.1), and the reason it belongs here rather than in `nova-typeck`.
///
/// Inside a generic body a projection on a generic parameter is genuinely
/// abstract: `Assoc { on: Param(0) }` has no [`Ty::head`], so no impl can be
/// selected and seam 1 correctly leaves it alone. Monomorphization is the first
/// point where `Param(0)` is known, so `subst` turns it into
/// `Assoc { on: W<Int> }` — which does have a head — and normalization resolves
/// it to the impl's binding. Both halves have to happen together at every type
/// in the instance; `subst` alone is what let a projection reach `mir_ty`.
///
/// Carries the *first* failure of each kind rather than reporting per type: one
/// unresolvable projection appears in a parameter type, in the corresponding
/// local, and again on every expression node that mentions it, so reporting at
/// each site would give one root cause a dozen diagnostics.
struct Specializer<'a> {
    /// The instance's type arguments, indexed by `Param`.
    args: &'a [Ty],
    /// The whole impl table. `normalize_ty` takes a plain `&[hir::ImplInfo]`
    /// slice precisely so this crate can pass `&module.impls` and share the
    /// identical code with `Checker::normalize`'s `&self.impls` — two copies of
    /// projection resolution would be free to disagree silently about a *type*.
    impls: &'a [hir::ImplInfo],
    /// A projection that normalization could not resolve even with concrete
    /// type arguments in hand. Reaching `mir_ty` with one is a miscompile
    /// (§9 risk 1), so it must be a diagnostic.
    unresolved: Option<Ty>,
    /// Normalization ran out of budget: `(the type asked about, which limit)`.
    overflow: Option<(Ty, hir::NormalizeLimit)>,
}

impl Specializer<'_> {
    fn ty(&mut self, ty: &Ty) -> Ty {
        let substituted = ty.subst(self.args);
        // Not observable — `normalize_ty` on a projection-free type returns an
        // equal value — but it is a real cost here in a way it is not at the
        // other two seams: this runs over *every* type of every local and every
        // expression node of every instance, where conformance runs over a
        // handful of signatures. Every Nova program compiles all of std, so the
        // saved tree clones are not hypothetical.
        if !substituted.has_assoc() {
            return substituted;
        }
        match hir::normalize_ty(&substituted, self.impls) {
            Ok(resolved) => {
                if resolved.has_assoc() && self.unresolved.is_none() {
                    self.unresolved = Some(resolved.clone());
                }
                resolved
            }
            Err(hir::NormalizeOverflow { at, limit }) => {
                if self.overflow.is_none() {
                    self.overflow = Some((at, limit));
                }
                // Returned unresolved rather than as `Ty::Error`: the caller
                // skips lowering this instance entirely because a diagnostic was
                // recorded, so nothing reads it, and `Ty::Error` would be a
                // second lie on top of the one being reported.
                substituted
            }
        }
    }

    /// Clone a function with every type substituted and normalized: locals,
    /// signature, and body, including the type arguments recorded at nested call
    /// sites — those pick the callee's instance, so a projection left in one
    /// would monomorphize the wrong function.
    fn function(&mut self, func: &hir::Function) -> hir::Function {
        hir::Function {
            def_id: func.def_id,
            name: func.name.clone(),
            generics: 0,
            bounds: Vec::new(),
            takes_env: func.takes_env,
            capture_count: func.capture_count,
            params: func.params,
            locals: func
                .locals
                .iter()
                .map(|l| hir::Local {
                    name: l.name.clone(),
                    ty: self.ty(&l.ty),
                    is_mut: l.is_mut,
                    span: l.span,
                })
                .collect(),
            ret_ty: self.ty(&func.ret_ty),
            is_async: func.is_async,
            is_component: func.is_component,
            body: self.expr(&func.body),
            span: func.span,
        }
    }
}

/// Helper methods so a struct literal below can call several of them in one
/// expression: each returns an owned value, so its `&mut self` borrow ends with
/// the call.
impl Specializer<'_> {
    fn tys(&mut self, tys: &[Ty]) -> Vec<Ty> {
        tys.iter().map(|t| self.ty(t)).collect()
    }

    fn exprs(&mut self, exprs: &[hir::Expr]) -> Vec<hir::Expr> {
        exprs.iter().map(|e| self.expr(e)).collect()
    }

    fn boxed(&mut self, expr: &hir::Expr) -> Box<hir::Expr> {
        Box::new(self.expr(expr))
    }

    fn opt(&mut self, expr: Option<&hir::Expr>) -> Option<Box<hir::Expr>> {
        expr.map(|e| self.boxed(e))
    }

    fn expr(&mut self, expr: &hir::Expr) -> hir::Expr {
        use hir::ExprKind as K;
        let kind = match &expr.kind {
            K::IntLit(v) => K::IntLit(*v),
            K::FloatLit(v) => K::FloatLit(*v),
            K::BoolLit(v) => K::BoolLit(*v),
            K::StrLit(v) => K::StrLit(v.clone()),
            K::CharLit(v) => K::CharLit(*v),
            K::Unit => K::Unit,
            K::Break => K::Break,
            K::Continue => K::Continue,
            K::Local(l) => K::Local(*l),
            K::MakeClosure {
                func,
                type_args,
                captures,
            } => K::MakeClosure {
                func: *func,
                type_args: self.tys(type_args),
                captures: self.exprs(captures),
            },
            K::Call {
                func,
                type_args,
                args: call_args,
            } => K::Call {
                func: *func,
                type_args: self.tys(type_args),
                args: self.exprs(call_args),
            },
            K::MakeVariant {
                sum,
                variant,
                args: v_args,
            } => K::MakeVariant {
                sum: *sum,
                variant: *variant,
                args: self.exprs(v_args),
            },
            K::MakeRecord {
                record,
                fields: rec_fields,
            } => K::MakeRecord {
                record: *record,
                fields: self.exprs(rec_fields),
            },
            K::MakeTuple { elems } => K::MakeTuple {
                elems: self.exprs(elems),
            },
            K::FieldGet { target, index } => K::FieldGet {
                target: self.boxed(target),
                index: *index,
            },
            K::FieldSet {
                target,
                index,
                value,
            } => K::FieldSet {
                target: self.boxed(target),
                index: *index,
                value: self.boxed(value),
            },
            K::MakeArray { elems } => K::MakeArray {
                elems: self.exprs(elems),
            },
            K::ArrayRepeat { init, len } => K::ArrayRepeat {
                init: self.boxed(init),
                len: self.boxed(len),
            },
            K::Index { target, index } => K::Index {
                target: self.boxed(target),
                index: self.boxed(index),
            },
            K::IndexSet {
                target,
                index,
                value,
            } => K::IndexSet {
                target: self.boxed(target),
                index: self.boxed(index),
                value: self.boxed(value),
            },
            K::ArrayLen { target } => K::ArrayLen {
                target: self.boxed(target),
            },
            K::TraitCall {
                trait_id,
                method,
                self_ty,
                type_args,
                receiver,
                args: call_args,
            } => K::TraitCall {
                trait_id: *trait_id,
                method: *method,
                self_ty: self.ty(self_ty),
                type_args: self.tys(type_args),
                // `None` for a trait associated function; substitution must not
                // invent a receiver for one.
                receiver: self.opt(receiver.as_deref()),
                args: self.exprs(call_args),
            },
            K::Binary { op, lhs, rhs } => K::Binary {
                op: *op,
                lhs: self.boxed(lhs),
                rhs: self.boxed(rhs),
            },
            K::LogicalAnd { lhs, rhs } => K::LogicalAnd {
                lhs: self.boxed(lhs),
                rhs: self.boxed(rhs),
            },
            K::LogicalOr { lhs, rhs } => K::LogicalOr {
                lhs: self.boxed(lhs),
                rhs: self.boxed(rhs),
            },
            K::Unary { op, expr: inner } => K::Unary {
                op: *op,
                expr: self.boxed(inner),
            },
            K::Let { local, init } => K::Let {
                local: *local,
                init: self.boxed(init),
            },
            K::Assign { local, value } => K::Assign {
                local: *local,
                value: self.boxed(value),
            },
            K::Block { stmts, trailing } => K::Block {
                stmts: self.exprs(stmts),
                trailing: self.opt(trailing.as_deref()),
            },
            K::If { cond, then, else_ } => K::If {
                cond: self.boxed(cond),
                then: self.boxed(then),
                else_: self.opt(else_.as_deref()),
            },
            K::While { cond, body } => K::While {
                cond: self.boxed(cond),
                body: self.boxed(body),
            },
            K::Match { scrutinee, arms } => K::Match {
                scrutinee: self.boxed(scrutinee),
                arms: arms
                    .iter()
                    .map(|a| hir::Arm {
                        pattern: a.pattern.clone(),
                        guard: a.guard.as_ref().map(|g| self.expr(g)),
                        body: self.expr(&a.body),
                        span: a.span,
                    })
                    .collect(),
            },
            K::Return(v) => K::Return(self.opt(v.as_deref())),
            K::ToStr(inner) => K::ToStr(self.boxed(inner)),
            K::StrConcat(parts) => K::StrConcat(self.exprs(parts)),
            K::Await(inner) => K::Await(self.boxed(inner)),
        };
        hir::Expr {
            kind,
            ty: self.ty(&expr.ty),
            span: expr.span,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nova_diagnostics::{FileId, Span};
    use nova_hir::{Callee, Expr, ExprKind as K, ImplInfo, Local, TraitDef, TyHead};

    const TRAIT: DefId = DefId(10);
    const ITEM: DefId = DefId(11);
    const OTHER: DefId = DefId(12);
    const REC: DefId = DefId(13);
    const MAIN: DefId = DefId(14);
    const F: DefId = DefId(15);

    fn dummy_span() -> Span {
        Span::point(0, FileId::DUMMY)
    }

    fn w() -> Ty {
        Ty::Record {
            def_id: REC,
            args: Vec::new(),
        }
    }

    fn expr(kind: K, ty: Ty) -> Expr {
        Expr {
            kind,
            ty,
            span: dummy_span(),
        }
    }

    /// A module where `main` calls `f::<W>`, and `f` holds one local whose
    /// declared type is the projection `Param(0)::Item`.
    ///
    /// `binding` is what `impl ? for W` binds, keyed by associated type — so
    /// passing `ITEM` gives an impl that answers the projection and passing
    /// `OTHER` gives one that shares the head but binds something else. That is
    /// the difference between a projection this seam resolves and one that
    /// survives it, with everything else held equal.
    fn module_with(binding: DefId) -> hir::Module {
        // `let y = 5` where `y: Param(0)::Item`. Nothing else, so the only thing
        // under test is what that type becomes.
        let body = expr(
            K::Block {
                stmts: vec![expr(
                    K::Let {
                        local: nova_hir::LocalId(0),
                        init: Box::new(expr(K::IntLit(5), Ty::Int)),
                    },
                    Ty::Unit,
                )],
                trailing: None,
            },
            Ty::Unit,
        );
        let f = hir::Function {
            def_id: F,
            name: "f".to_string(),
            generics: 1,
            // No bounds: `E0013` is a different check and would mask this one.
            bounds: vec![Vec::new()],
            takes_env: false,
            capture_count: 0,
            params: 0,
            locals: vec![Local {
                name: "y".to_string(),
                ty: Ty::Assoc {
                    on: Box::new(Ty::Param(0)),
                    assoc: ITEM,
                },
                is_mut: false,
                span: dummy_span(),
            }],
            ret_ty: Ty::Unit,
            is_async: false,
            is_component: false,
            body,
            span: dummy_span(),
        };
        let main = hir::Function {
            def_id: MAIN,
            name: "main".to_string(),
            generics: 0,
            bounds: Vec::new(),
            takes_env: false,
            capture_count: 0,
            params: 0,
            locals: Vec::new(),
            ret_ty: Ty::Unit,
            is_async: false,
            is_component: false,
            body: expr(
                K::Block {
                    stmts: vec![expr(
                        K::Call {
                            func: Callee::Def(F),
                            type_args: vec![w()],
                            args: Vec::new(),
                        },
                        Ty::Unit,
                    )],
                    trailing: None,
                },
                Ty::Unit,
            ),
            span: dummy_span(),
        };
        hir::Module {
            sums: Vec::new(),
            records: vec![hir::RecordType {
                def_id: REC,
                name: "W".to_string(),
                generics: 0,
                fields: Vec::new(),
            }],
            traits: vec![TraitDef {
                def_id: TRAIT,
                name: "It".to_string(),
                supertraits: Vec::new(),
                methods: Vec::new(),
                assoc_types: vec![("Item".to_string(), ITEM)],
            }],
            impls: vec![ImplInfo {
                trait_id: Some(TRAIT),
                self_head: TyHead::Record(REC),
                self_ty: w(),
                generics: 0,
                bounds: Vec::new(),
                methods: Vec::new(),
                assoc_bindings: vec![(binding, Ty::Int)],
            }],
            functions: vec![main, f],
            externs: Vec::new(),
        }
    }

    #[test]
    fn a_projection_on_a_generic_parameter_resolves_once_the_argument_is_known() {
        // The positive half of seam 3, at the level the diagnostic lives: `f`'s
        // local is declared `Param(0)::Item`, the instance is `f::<W>`, and the
        // impl binds `Item = Int`. So the lowered temp must be `I64`.
        //
        // `MirTy::Unit` is the discriminating value, not an arbitrary one: it is
        // exactly what `mir_ty`'s defensive arm returns for an unresolved
        // `Assoc`, so this assertion fails precisely when the projection reaches
        // codegen unresolved.
        let module = module_with(ITEM);
        let mir = lower_module(&module).expect("no diagnostics");
        let f = mir
            .functions
            .iter()
            .find(|f| f.name.starts_with("f."))
            .expect("f was instantiated");
        assert_eq!(
            f.temps.first(),
            Some(&MirTy::I64),
            "W::Item is Int, so the local is an i64, not a dropped unit"
        );
    }

    #[test]
    fn a_projection_that_survives_monomorphization_is_a_diagnostic() {
        // The same module with the impl binding a *different* associated type, so
        // no binding answers `W::Item` and normalization returns the projection
        // unchanged. Without the check this reaches `mir_ty`, which maps it to
        // `MirTy::Unit` — a unit-typed value where an `Int` was meant, with no
        // diagnostic at all. That is spec §9's risk 1, and it is the one failure
        // mode this seam exists to make impossible.
        //
        // Constructed here rather than in a `.nova` file because **it is not
        // reachable from source**. Seven probes were tried and each is closed by
        // an earlier diagnostic: an unresolvable projection at a concrete call
        // site is `E0010` from seam 1, a supertrait whose impl does not fit
        // structurally is `E0072`, and an impl generic that the self type does
        // not mention is `E0073` — that last one being the only route that would
        // otherwise reach here, via `match_args` resolving the unused parameter
        // to `Ty::Error`. Instrumenting this branch and running the whole suite
        // reached it zero times. So it is a backstop, and a backstop with no test
        // is exactly what Task 5's review found twice.
        let module = module_with(OTHER);
        let diagnostics = lower_module(&module).expect_err("a surviving projection");
        let codes: Vec<&str> = diagnostics.iter().map(|d| d.code.as_str()).collect();
        assert_eq!(codes, ["E0079"], "{diagnostics:?}");
        // The message has to name the projection. A diagnostic that says only
        // "could not resolve an associated type" leaves the user with nothing to
        // look at, and `type_name` returning `?` for `Assoc` (as it did before
        // this task) would still satisfy an assertion on the code alone.
        assert!(
            diagnostics[0].message.contains("`W::Item`"),
            "{}",
            diagnostics[0].message
        );
    }

    #[test]
    fn mangle_ty_distinguishes_futures_by_output_type() {
        // A Future's mangled name must depend on its output type. `Ty::Assoc`
        // mangling to a constant "X" already shipped as a miscompile on this
        // project: two instantiations collided on one symbol and both dispatched
        // to the first's code. A constant here reproduces that exactly.
        let a = crate::mangle_ty(&hir::Ty::Future(Box::new(hir::Ty::Int)));
        let b = crate::mangle_ty(&hir::Ty::Future(Box::new(hir::Ty::Float)));
        let c = crate::mangle_ty(&hir::Ty::Future(Box::new(hir::Ty::Bool)));
        assert_ne!(a, b);
        assert_ne!(b, c);
        assert_ne!(a, c);
        // And distinct from the array mangling of the same element type, so the
        // two single-argument constructors cannot collide either.
        assert_ne!(a, crate::mangle_ty(&hir::Ty::Array(Box::new(hir::Ty::Int))));
    }

    #[test]
    fn mangle_ty_gives_bytes_a_distinct_string_from_every_nullary_type_with_its_own_arm() {
        // `mangle_ty` mapping two types to the same string has already shipped
        // as a miscompile on this project (see
        // `mangle_ty_distinguishes_futures_by_output_type` above): two
        // monomorphized instances collide on one symbol and both dispatch to
        // the first one's code. `Bytes` reaching this function is not
        // hypothetical or Task-2-only: a value-less generic instantiation --
        // a zero-field generic record's constructor called at `Box<Bytes>`,
        // the same pattern `tests/runtime/assoc_types.nova` already uses for
        // `Vec::new()` -- calls `mangle_ty(&Ty::Bytes)` for the symbol name
        // with no `Bytes` value ever constructed. Checked against every other
        // nullary type with its own `mangle_ty` arm, not just `String` (the
        // structural twin it is most likely to be confused with): a
        // collision with `Int` or `Char` would be exactly as wrong, and this
        // loop covers all seven of them. `Ty::Error` (also nullary) is
        // deliberately not among them -- it shares the pre-existing `"X"`
        // catch-all with `Param`/`Var`/`Assoc`, a latent, already-documented
        // collision (see `mangle_ty`'s own comment on that arm) this test
        // does not touch.
        let bytes = crate::mangle_ty(&hir::Ty::Bytes);
        for (name, other) in [
            ("Int", hir::Ty::Int),
            ("Float", hir::Ty::Float),
            ("Bool", hir::Ty::Bool),
            ("Char", hir::Ty::Char),
            ("String", hir::Ty::String),
            ("Unit", hir::Ty::Unit),
            ("Never", hir::Ty::Never),
        ] {
            assert_ne!(
                bytes,
                crate::mangle_ty(&other),
                "Bytes's mangled string must not collide with {name}'s"
            );
        }
    }

    #[test]
    fn mangle_ty_gives_distinct_tuple_types_distinct_strings() {
        // A shared mangling has shipped as a miscompile twice (see above):
        // every pair of these tuple types, which differ in arity, element
        // type, nesting or element order, must mangle apart, and apart from
        // the other one-argument constructors of the same element (5.0 spec
        // §4.1, §10 risk 3).
        use hir::Ty;
        let t = |e: Vec<Ty>| Ty::Tuple(e);
        let types = [
            t(vec![Ty::Int]),
            t(vec![Ty::Int, Ty::Int]),
            t(vec![Ty::Int, Ty::Int, Ty::Int]),
            t(vec![Ty::Int, Ty::Bool]),
            t(vec![Ty::Bool, Ty::Int]),
            t(vec![Ty::Int, t(vec![Ty::Int, Ty::Int])]),
            t(vec![t(vec![Ty::Int, Ty::Int]), Ty::Int]),
            t(vec![t(vec![Ty::Int]), Ty::Int]),
            t(vec![t(vec![Ty::Int, Ty::Int])]),
            t(vec![Ty::Array(Box::new(Ty::Int))]),
            Ty::Array(Box::new(t(vec![Ty::Int]))),
            Ty::Array(Box::new(Ty::Int)),
            Ty::Future(Box::new(Ty::Int)),
            Ty::Int,
            Ty::Unit,
        ];
        let names: Vec<String> = types.iter().map(crate::mangle_ty).collect();
        for (i, a) in names.iter().enumerate() {
            for (j, b) in names.iter().enumerate().skip(i + 1) {
                assert_ne!(a, b, "{:?} and {:?}", types[i], types[j]);
            }
        }
        // And within `mangle`'s `_`-joined argument list.
        let f = |args: &[Ty]| crate::mangle(DefId(3), "f", args);
        assert_ne!(
            f(&[t(vec![Ty::Int, Ty::Int]), Ty::Int]),
            f(&[Ty::Int, t(vec![Ty::Int, Ty::Int])])
        );
    }

    #[test]
    fn mir_ty_maps_a_tuple_to_ptr() {
        // A tuple is a heap record; `MirTy::Unit` would drop it from a
        // signature, as the projection bug did.
        assert_eq!(
            crate::mir_ty(&hir::Ty::Tuple(vec![hir::Ty::Int])),
            crate::MirTy::Ptr
        );
    }

    #[test]
    fn mir_ty_maps_future_to_ptr() {
        // A future value is the fat pointer { poll_code, state_ptr }.
        // MirTy::Unit would be catastrophic and silent: unit parameters are
        // DROPPED from the Cranelift signature, which is how the 2.2c projection
        // bug produced wrong values with exit 0 and no diagnostic.
        assert_eq!(
            crate::mir_ty(&hir::Ty::Future(Box::new(hir::Ty::Int))),
            crate::MirTy::Ptr
        );
    }
}
