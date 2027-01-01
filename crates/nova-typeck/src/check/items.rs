//! The item stage: passes 1 to 5 of [`check_with`](super::check_with)
//! (spec
//! `docs/superpowers/specs/2026-11-06-phase-5-3-the-type-checker-and-hir-design.md`
//! §3.1, ADR 0055), as [`check_items`], and std's item tables built once
//! and shared by many programs ([`SharedItems`], §3.4), for the hidden HIR
//! dump alone.
//!
//! Pass 1 is the language server's index (`note_item_declarations`),
//! which records nothing unless asked; passes 2 to 5 collect the generic
//! parameters' checks, the arities, supertraits, records, sums, traits,
//! impls with their checks, signatures and externs. [`check_items`] runs all
//! five, so that [`check_with`](super::check_with) calls it first and its
//! output is as it was; the self-hosted type checker ports passes 2 to 5.

use super::*;

/// What passes 1 to 5 build: the item tables, the item diagnostics in
/// the order the passes emitted them, and the state the bodies start from.
pub struct ItemTables {
    pub(crate) sigs: FxHashMap<DefId, FnSig>,
    pub(crate) method_locs: FxHashMap<DefId, MethodLoc>,
    pub(crate) selfless: FxHashSet<DefId>,
    pub(crate) mut_self: FxHashSet<DefId>,
    pub(crate) sums: Vec<hir::SumType>,
    pub(crate) records: Vec<hir::RecordType>,
    pub(crate) supertraits: FxHashMap<DefId, Vec<DefId>>,
    pub(crate) traits: Vec<hir::TraitDef>,
    pub(crate) impls: Vec<hir::ImplInfo>,
    pub(crate) impl_param_names: Vec<Vec<String>>,
    pub(crate) impl_selves: FxHashMap<usize, ImplSelf>,
    pub(crate) type_arity: FxHashMap<DefId, u32>,
    pub(crate) externs: Vec<hir::ExternFn>,
    /// Each impl's self type's span, whether it is std's, and its methods'
    /// names' spans, by the index of `impls`: what the impl checks read.
    pub(crate) impl_spans: Vec<Span>,
    pub(crate) impl_in_std: Vec<bool>,
    pub(crate) impl_method_spans: Vec<Vec<Span>>,
    /// The deprecated definitions and trait methods, and the spans E0106
    /// was given at in the item passes, which the bodies do not warn at
    /// again (6.3).
    pub(crate) deprecated: FxHashMap<DefId, Deprecation>,
    pub(crate) deprecated_trait_methods: FxHashMap<(DefId, u32), Deprecation>,
    pub(crate) deprecated_warned: FxHashSet<Span>,
    /// The item diagnostics, in the order the passes emitted them.
    pub diagnostics: Vec<Diagnostic>,
    index: Option<Index>,
    cur_module: ModuleId,
    type_params: Vec<(String, Span)>,
    impl_self: Option<ImplSelf>,
}

/// Passes 1 to 5 of [`check_with`](super::check_with) over `file`: the
/// item tables and the item diagnostics, which are the prefix of
/// `check_with`'s diagnostics (5.3a).
pub fn check_items(file: &ast::File, defs: &Definitions, options: &CheckOptions) -> ItemTables {
    let mut checker = Checker::new(file, defs, options, None);
    checker.collect_items();
    checker.into_tables()
}

/// std's item tables, built once from the check of a program of no module
/// of its own, which each program's [`check_items_shared`] reads with std's
/// ids rebased past its own (spec 5.3 §3.4): std's items are not collected
/// again. For the hidden HIR dump alone, and the MIR dump, which splices
/// std's checked functions into each program ([`shared_module`], 5.4).
pub struct SharedItems {
    tables: ItemTables,
    /// std's definitions and items, numbered from 0.
    defs: u32,
    /// std's checked functions, in `hir::Module`'s order: its functions,
    /// methods and constants by `DefId`, then its closures and wrappers,
    /// from `defs` on, as they were lifted (5.4).
    functions: Vec<hir::Function>,
    /// Whether std's items gave no diagnostic: one would come between a
    /// program's, which the shared path drops, so a program is then
    /// checked in full.
    shareable: bool,
}

impl SharedItems {
    /// std's item tables, from `file` and `defs`, the resolution of a
    /// program of no module of its own. std's bodies are checked once
    /// too (5.3b, spec 5.3 §4.5): should they give a diagnostic, as its
    /// items, nothing is shared. Their functions are kept, for the MIR
    /// dump (5.4).
    pub fn new(file: &ast::File, defs: &Definitions, options: &CheckOptions) -> SharedItems {
        let tables = check_items(file, defs, options);
        let bodies = check_program(file, defs, options);
        SharedItems {
            shareable: tables.diagnostics.is_empty() && bodies.diagnostics.is_empty(),
            defs: defs.defs().len() as u32,
            functions: bodies.functions,
            tables,
        }
    }

    /// Whether a program may read these tables ([`SharedItems::shareable`]'s
    /// field): std's items and bodies gave no diagnostic.
    pub fn shareable(&self) -> bool {
        self.shareable
    }

    /// std's tables, as std's part of the dump prints them.
    pub fn tables(&self) -> &ItemTables {
        &self.tables
    }
}

/// [`check_items`] reading std's tables from `shared`: `file` holds the
/// program's own items only, and `defs` its definitions followed by std's,
/// rebased (`nova_resolver::resolve_program_with_shared_std_for_check`).
/// Each pass runs over the program's items, and std's part of each table is
/// added where the full check would have collected it, after the program's;
/// the impl checks then pair the program's impls with std's as the full
/// check does. The caller checks in full when `shared` is not shareable.
pub fn check_items_shared(
    file: &ast::File,
    defs: &Definitions,
    options: &CheckOptions,
    shared: &SharedItems,
) -> ItemTables {
    let mut checker = shared_checker(file, defs, options, shared);
    checker.collect_items();
    checker.into_tables()
}

/// A checker over the program `file` and `defs` that reads std's tables
/// from `shared` ([`check_items_shared`]).
fn shared_checker<'a>(
    file: &'a ast::File,
    defs: &'a Definitions,
    options: &CheckOptions<'a>,
    shared: &'a SharedItems,
) -> Checker<'a> {
    let own_defs = defs.defs().len() as u32 - shared.defs;
    let rebase = Rebase {
        def: own_defs,
        item: file.items.len(),
    };
    let mut checker = Checker::new(file, defs, options, Some((shared, rebase)));
    checker.own_defs = own_defs;
    checker
}

/// What the whole type checker built for a program, for the HIR dump
/// (5.3b, spec 5.3 §4.3, ADR 0056): the item tables, the functions, and
/// every diagnostic it gave, the item passes' then the bodies'.
pub struct Checked {
    /// The item tables, whose `diagnostics` are the item passes' alone.
    pub tables: ItemTables,
    /// Every diagnostic the type checker gave, in order.
    pub diagnostics: Vec<Diagnostic>,
    /// Every function as `hir::Module` holds them: the program's, then
    /// std's when they were checked, then the closures and wrappers in the
    /// order they were lifted, the program's before std's.
    pub(crate) functions: Vec<hir::Function>,
    /// The first closure's or wrapper's id, past every definition
    /// (`defs.len()`), and the first of std's.
    pub(crate) closures: u32,
    pub(crate) std_closures: u32,
}

impl Checked {
    /// The item passes' output alone ([`check_items`], [`check_items_shared`])
    /// and no function, which prints as 5.3a's item dump: for tests alone.
    #[cfg(test)]
    pub fn items(tables: ItemTables) -> Checked {
        Checked {
            diagnostics: tables.diagnostics.clone(),
            tables,
            functions: Vec::new(),
            closures: u32::MAX,
            std_closures: u32::MAX,
        }
    }

    /// The functions, in `hir::Module`'s order.
    pub fn functions(&self) -> &[hir::Function] {
        &self.functions
    }

    /// The module [`check_with`](super::check_with) builds, from the full
    /// check's tables and functions, for the MIR dump (5.4, spec
    /// `docs/superpowers/specs/2026-11-14-phase-5-4-mir-design.md` §3.3).
    pub fn into_module(self) -> hir::Module {
        hir::Module {
            sums: self.tables.sums,
            records: self.tables.records,
            traits: self.tables.traits,
            impls: self.tables.impls,
            functions: self.functions,
            externs: self.tables.externs,
        }
    }
}

/// [`check_with`](super::check_with) over `file`, with the item tables kept
/// beside the functions, for the HIR dump (5.3b): the program's bodies,
/// then std's, each in `DefId` order (spec 5.3 §4.1).
pub fn check_program(file: &ast::File, defs: &Definitions, options: &CheckOptions) -> Checked {
    let tables = check_items(file, defs, options);
    let checker = Checker::new(file, defs, options, None);
    checker.checked(tables)
}

/// [`check_program`] reading std's tables from `shared`
/// ([`check_items_shared`]): the program's bodies alone, since std's are
/// std's part of the dump, checked once by [`SharedItems::new`] (5.3b,
/// spec 5.3 §4.5). Every program can take it: std's bodies see std's impls
/// alone (6.3, ADR 0065), so nothing a program implements, on whatever
/// type, could check them otherwise. The caller checks in full when
/// `shared` is not shareable.
pub fn check_program_shared(
    file: &ast::File,
    defs: &Definitions,
    options: &CheckOptions,
    shared: &SharedItems,
) -> Checked {
    let tables = check_items_shared(file, defs, options, shared);
    shared_checker(file, defs, options, shared).checked(tables)
}

/// The module the full check builds ([`Checked::into_module`]), from a
/// program's shared check `checked` ([`check_program_shared`]) and std's
/// checked functions, which [`SharedItems::new`] kept, copied in with their
/// ids moved to where the full check numbers them (5.4, spec
/// `docs/superpowers/specs/2026-11-14-phase-5-4-mir-design.md` §5, ADR
/// 0057). With `S` std's definitions, `D` the program's and `P` its
/// closures and wrappers (`Shift`): every id below `S` moves up by `D`,
/// every closure's or wrapper's, `S` and up, by `D + P`, past the
/// program's, and a lifted function's name `closure$N` or `fnval$N` takes
/// its new id; nothing else changes. std's functions go after the
/// program's functions, methods and constants, std's closures after the
/// program's, as the full check orders them (`Checker::check_bodies`). The
/// tables are the shared check's, std's parts rebased already.
pub fn shared_module(checked: Checked, shared: &SharedItems) -> hir::Module {
    let own_defs = checked.closures - shared.defs;
    let shift = Shift {
        std_defs: shared.defs,
        defs: own_defs,
        closures: own_defs + (checked.std_closures - checked.closures),
    };
    let Checked {
        tables,
        functions: own,
        closures,
        ..
    } = checked;
    let lifted = |fs: &[hir::Function], from: u32| {
        fs.iter()
            .position(|f| f.def_id.0 >= from)
            .unwrap_or(fs.len())
    };
    let std = &shared.functions;
    let std_lifted = lifted(std, shared.defs);
    let own_lifted = lifted(&own, closures);
    let mut own = own.into_iter();
    let mut functions: Vec<hir::Function> = own.by_ref().take(own_lifted).collect();
    functions.extend(std[..std_lifted].iter().map(|f| shift.function(f)));
    functions.extend(own);
    functions.extend(std[std_lifted..].iter().map(|f| shift.function(f)));
    hir::Module {
        sums: tables.sums,
        records: tables.records,
        traits: tables.traits,
        impls: tables.impls,
        functions,
        externs: tables.externs,
    }
}

/// How std's checked functions' ids move in a program ([`shared_module`]):
/// a definition's, below `std_defs`, up by the program's `defs`; a closure's
/// or wrapper's, from `std_defs` on, up by `closures`, the program's
/// definitions and its own closures and wrappers.
struct Shift {
    std_defs: u32,
    defs: u32,
    closures: u32,
}

impl Shift {
    fn id(&self, id: DefId) -> DefId {
        if id.0 < self.std_defs {
            DefId(id.0 + self.defs)
        } else {
            DefId(id.0 + self.closures)
        }
    }

    /// A copy of std's function `f`, its ids moved: its own and its
    /// bounds', every type's on its locals, its return and its body, and
    /// every id its body names. A closure's or wrapper's name holds its id
    /// (`Checker::lift_closure`, `Checker::make_fn_wrapper`), so it is
    /// written again; any other name is kept.
    fn function(&self, f: &hir::Function) -> hir::Function {
        let def_id = self.id(f.def_id);
        let mut name = f.name.clone();
        if f.def_id.0 >= self.std_defs {
            for prefix in ["closure$", "fnval$"] {
                if f.name == format!("{prefix}{}", f.def_id.0) {
                    name = format!("{prefix}{}", def_id.0);
                }
            }
        }
        let mut locals = f.locals.clone();
        for local in &mut locals {
            self.ty(&mut local.ty);
        }
        let mut ret_ty = f.ret_ty.clone();
        self.ty(&mut ret_ty);
        let mut body = f.body.clone();
        self.expr(&mut body);
        hir::Function {
            def_id,
            name,
            generics: f.generics,
            bounds: f
                .bounds
                .iter()
                .map(|b| b.iter().map(|&t| self.id(t)).collect())
                .collect(),
            takes_env: f.takes_env,
            capture_count: f.capture_count,
            params: f.params,
            locals,
            ret_ty,
            is_async: f.is_async,
            is_component: f.is_component,
            body,
            span: f.span,
        }
    }

    fn ty(&self, ty: &mut Ty) {
        match ty {
            Ty::Fn { params, ret } => {
                self.tys(params);
                self.ty(ret);
            }
            Ty::Future(inner) | Ty::Array(inner) => self.ty(inner),
            Ty::Sum { def_id, args } | Ty::Record { def_id, args } => {
                *def_id = self.id(*def_id);
                self.tys(args);
            }
            Ty::Tuple(elems) => self.tys(elems),
            Ty::Assoc { on, assoc } => {
                self.ty(on);
                *assoc = self.id(*assoc);
            }
            Ty::Int
            | Ty::Float
            | Ty::Bool
            | Ty::Char
            | Ty::String
            | Ty::Bytes
            | Ty::Unit
            | Ty::Param(_)
            | Ty::Var(_)
            | Ty::Never
            | Ty::Error => {}
        }
    }

    fn tys(&self, tys: &mut [Ty]) {
        for ty in tys {
            self.ty(ty);
        }
    }

    fn exprs(&self, exprs: &mut [hir::Expr]) {
        for e in exprs {
            self.expr(e);
        }
    }

    /// `e`, its type and every node below it, each id moved.
    fn expr(&self, e: &mut hir::Expr) {
        use hir::ExprKind as K;
        self.ty(&mut e.ty);
        match &mut e.kind {
            K::IntLit(_)
            | K::FloatLit(_)
            | K::BoolLit(_)
            | K::StrLit(_)
            | K::CharLit(_)
            | K::Unit
            | K::Local(_)
            | K::Break
            | K::Continue => {}
            K::MakeClosure {
                func,
                type_args,
                captures,
            } => {
                *func = self.id(*func);
                self.tys(type_args);
                self.exprs(captures);
            }
            K::Call {
                func,
                type_args,
                args,
            } => {
                if let hir::Callee::Def(id) = func {
                    *id = self.id(*id);
                }
                self.tys(type_args);
                self.exprs(args);
            }
            K::MakeVariant { sum, args, .. } => {
                *sum = self.id(*sum);
                self.exprs(args);
            }
            K::MakeRecord { record, fields } => {
                *record = self.id(*record);
                self.exprs(fields);
            }
            K::MakeTuple { elems } | K::MakeArray { elems } | K::StrConcat(elems) => {
                self.exprs(elems)
            }
            K::FieldGet { target, .. }
            | K::ArrayLen { target }
            | K::Unary { expr: target, .. }
            | K::Let { init: target, .. }
            | K::Assign { value: target, .. }
            | K::ToStr(target)
            | K::Await(target) => self.expr(target),
            K::FieldSet { target, value, .. } => {
                self.expr(target);
                self.expr(value);
            }
            K::ArrayRepeat { init, len } => {
                self.expr(init);
                self.expr(len);
            }
            K::Index { target, index } => {
                self.expr(target);
                self.expr(index);
            }
            K::IndexSet {
                target,
                index,
                value,
            } => {
                self.expr(target);
                self.expr(index);
                self.expr(value);
            }
            K::TraitCall {
                trait_id,
                self_ty,
                type_args,
                receiver,
                args,
                ..
            } => {
                *trait_id = self.id(*trait_id);
                self.ty(self_ty);
                self.tys(type_args);
                if let Some(r) = receiver {
                    self.expr(r);
                }
                self.exprs(args);
            }
            K::Binary { lhs, rhs, .. } | K::LogicalAnd { lhs, rhs } | K::LogicalOr { lhs, rhs } => {
                self.expr(lhs);
                self.expr(rhs);
            }
            K::Block { stmts, trailing } => {
                self.exprs(stmts);
                if let Some(t) = trailing {
                    self.expr(t);
                }
            }
            K::If { cond, then, else_ } => {
                self.expr(cond);
                self.expr(then);
                if let Some(e) = else_ {
                    self.expr(e);
                }
            }
            K::While { cond, body } => {
                self.expr(cond);
                self.expr(body);
            }
            K::Match { scrutinee, arms } => {
                self.expr(scrutinee);
                for arm in arms {
                    self.pattern(&mut arm.pattern);
                    if let Some(g) = &mut arm.guard {
                        self.expr(g);
                    }
                    self.expr(&mut arm.body);
                }
            }
            K::Return(value) => {
                if let Some(v) = value {
                    self.expr(v);
                }
            }
        }
    }

    fn pattern(&self, p: &mut hir::Pattern) {
        match p {
            hir::Pattern::Variant { sum, fields, .. } => {
                *sum = self.id(*sum);
                for f in fields {
                    self.pattern(f);
                }
            }
            hir::Pattern::Tuple(ps) | hir::Pattern::Or(ps) => {
                for q in ps {
                    self.pattern(q);
                }
            }
            hir::Pattern::Wildcard
            | hir::Pattern::Bind(_)
            | hir::Pattern::LitInt(_)
            | hir::Pattern::LitBool(_)
            | hir::Pattern::LitStr(_)
            | hir::Pattern::LitChar(_)
            | hir::Pattern::Range { .. } => {}
        }
    }
}

/// How std's ids move in a program: its definitions come after the
/// program's `def`, its items after the program's `item`.
#[derive(Clone, Copy)]
pub(crate) struct Rebase {
    def: u32,
    item: usize,
}

impl Rebase {
    fn id(self, id: DefId) -> DefId {
        DefId(id.0 + self.def)
    }

    fn ids(self, ids: &[DefId]) -> Vec<DefId> {
        ids.iter().map(|&id| self.id(id)).collect()
    }

    fn bounds(self, bounds: &[Vec<DefId>]) -> Vec<Vec<DefId>> {
        bounds.iter().map(|b| self.ids(b)).collect()
    }

    fn tys(self, tys: &[Ty]) -> Vec<Ty> {
        tys.iter().map(|t| self.ty(t)).collect()
    }

    fn ty(self, ty: &Ty) -> Ty {
        match ty {
            Ty::Fn { params, ret } => Ty::Fn {
                params: self.tys(params),
                ret: Box::new(self.ty(ret)),
            },
            Ty::Future(out) => Ty::Future(Box::new(self.ty(out))),
            Ty::Sum { def_id, args } => Ty::Sum {
                def_id: self.id(*def_id),
                args: self.tys(args),
            },
            Ty::Record { def_id, args } => Ty::Record {
                def_id: self.id(*def_id),
                args: self.tys(args),
            },
            Ty::Array(elem) => Ty::Array(Box::new(self.ty(elem))),
            Ty::Tuple(elems) => Ty::Tuple(self.tys(elems)),
            Ty::Assoc { on, assoc } => Ty::Assoc {
                on: Box::new(self.ty(on)),
                assoc: self.id(*assoc),
            },
            Ty::Int
            | Ty::Float
            | Ty::Bool
            | Ty::Char
            | Ty::String
            | Ty::Bytes
            | Ty::Unit
            | Ty::Param(_)
            | Ty::Var(_)
            | Ty::Never
            | Ty::Error => ty.clone(),
        }
    }

    fn head(self, head: TyHead) -> TyHead {
        match head {
            TyHead::Sum(id) => TyHead::Sum(self.id(id)),
            TyHead::Record(id) => TyHead::Record(self.id(id)),
            other => other,
        }
    }

    fn sig(self, sig: &FnSig) -> FnSig {
        FnSig {
            generics: sig.generics,
            bounds: self.bounds(&sig.bounds),
            params: self.tys(&sig.params),
            ret: self.ty(&sig.ret),
        }
    }

    fn imp(self, imp: &hir::ImplInfo) -> hir::ImplInfo {
        hir::ImplInfo {
            trait_id: imp.trait_id.map(|t| self.id(t)),
            self_head: self.head(imp.self_head),
            self_ty: self.ty(&imp.self_ty),
            generics: imp.generics,
            bounds: self.bounds(&imp.bounds),
            methods: imp
                .methods
                .iter()
                .map(|(n, d)| (n.clone(), self.id(*d)))
                .collect(),
            assoc_bindings: imp
                .assoc_bindings
                .iter()
                .map(|(d, t)| (self.id(*d), self.ty(t)))
                .collect(),
        }
    }

    fn trait_def(self, t: &hir::TraitDef) -> hir::TraitDef {
        hir::TraitDef {
            def_id: self.id(t.def_id),
            name: t.name.clone(),
            supertraits: self.ids(&t.supertraits),
            methods: t
                .methods
                .iter()
                .map(|m| hir::TraitMethod {
                    name: m.name.clone(),
                    params: self.tys(&m.params),
                    ret: self.ty(&m.ret),
                    has_self: m.has_self,
                    mut_self: m.mut_self,
                    generics: m.generics,
                    bounds: self.bounds(&m.bounds),
                    default_def: m.default_def.map(|d| self.id(d)),
                })
                .collect(),
            assoc_types: t
                .assoc_types
                .iter()
                .map(|(n, d)| (n.clone(), self.id(*d)))
                .collect(),
        }
    }

    fn impl_self(self, s: &ImplSelf) -> ImplSelf {
        ImplSelf {
            ty: self.ty(&s.ty),
            trait_id: s.trait_id.map(|t| self.id(t)),
        }
    }
}

/// Where in the passes std's part of a table is added: where the full
/// check would have collected std's items, at the end of a pass's loop.
#[derive(Clone, Copy)]
pub(super) enum Splice {
    Deprecations,
    Arities,
    Supertraits,
    Records,
    Sums,
    Traits,
    TraitDefaults,
    Impls,
    Signatures,
    Externs,
}

impl<'a> Checker<'a> {
    /// A checker over `file` and `defs` with empty tables, reading std's
    /// from `shared` when given.
    pub(super) fn new(
        file: &'a ast::File,
        defs: &'a Definitions,
        options: &CheckOptions<'a>,
        shared: Option<(&'a SharedItems, Rebase)>,
    ) -> Checker<'a> {
        Checker {
            file,
            defs,
            cur_module: ModuleId(0),
            sigs: FxHashMap::default(),
            method_locs: FxHashMap::default(),
            selfless: FxHashSet::default(),
            mut_self: FxHashSet::default(),
            sums: Vec::new(),
            records: Vec::new(),
            supertraits: FxHashMap::default(),
            traits: Vec::new(),
            impls: Vec::new(),
            impl_param_names: Vec::new(),
            impl_self: None,
            impl_selves: FxHashMap::default(),
            extra_functions: Vec::new(),
            next_closure_def: defs.defs().len() as u32,
            type_arity: FxHashMap::default(),
            externs: Vec::new(),
            diagnostics: Vec::new(),
            probe: options.probe,
            probe_result: ProbeResult::default(),
            probe_pending: None,
            probe_locals_pending: None,
            index: options.index.then(Index::default),
            type_params: Vec::new(),
            sources: options.sources,
            bindings: FxHashMap::default(),
            qualified_callee: None,
            pats: PatState::default(),
            quiet_splits: FxHashSet::default(),
            deprecated: FxHashMap::default(),
            deprecated_trait_methods: FxHashMap::default(),
            deprecated_warned: FxHashSet::default(),
            impl_spans: Vec::new(),
            impl_in_std: Vec::new(),
            impl_method_spans: Vec::new(),
            own_defs: defs.defs().len() as u32,
            shared,
        }
    }

    /// Passes 1 to 5.
    fn collect_items(&mut self) {
        // Before any collection pass: every later pass builds a generic scope, and
        // one containing `Self` would give the name two meanings at once.
        self.note_item_declarations();
        // Before every pass that resolves a name: a signature, a bound or an
        // impl's header may use a deprecated item (6.3).
        self.collect_deprecations();
        self.splice(Splice::Deprecations);
        self.reject_self_type_params();
        self.collect_type_arities();
        self.splice(Splice::Arities);
        // Before `collect_records`: since Task 1 of the iterator-finishing plan,
        // `collect_records` resolves each record's bounds and calls
        // `expand_bounds`, which folds transitive supertraits in from
        // `Checker::supertraits` — the very table `collect_supertraits` builds.
        // Moved ahead of `collect_records` (and `collect_sums`, which never reads
        // it but has no reason to run first either) so that table is populated
        // before the first `expand_bounds` call, not just before
        // `collect_traits`'s. `collect_supertraits` itself only reads trait
        // declarations via `self.defs` (already fully resolved before `check`
        // runs) and `decl.supertraits`, so it has no ordering dependency on
        // `collect_type_arities`, `collect_records`, or `collect_sums`.
        //
        // It did change the *order* diagnostics are rendered in, and nothing sorts
        // `self.diagnostics` before rendering, so pass order is emission order.
        // Measured on one program carrying an unresolvable supertrait, a duplicate
        // record generic and a sum-type bound: `E0001` -> `E0403` -> `E0900` now,
        // `E0403` -> `E0900` -> `E0001` with this call back in its old slot (the
        // move was re-run in both directions to confirm it, not inferred from the
        // pass list). Cosmetic — every diagnostic is still reported, with its own
        // span — and recorded rather than fixed: stabilizing order would mean
        // sorting by span, which is a separate decision affecting every diagnostic
        // in the compiler.
        self.collect_supertraits();
        self.splice(Splice::Supertraits);
        self.collect_records();
        self.splice(Splice::Records);
        self.collect_sums();
        self.splice(Splice::Sums);
        self.collect_traits();
        self.collect_impls();
        self.collect_signatures();
        self.splice(Splice::Signatures);
        self.collect_externs();
        self.splice(Splice::Externs);
    }

    /// The deprecated definitions among the program's own (6.3, spec
    /// §3.1.5): each function, const, record, sum, trait and inherent
    /// method or associated function whose attributes hold a note
    /// (`nova_ast::deprecation`), under its E0106 name. A trait's methods
    /// are `collect_traits`', which numbers them.
    fn collect_deprecations(&mut self) {
        let file: &'a ast::File = self.file;
        for (i, def) in self
            .defs
            .defs()
            .iter()
            .enumerate()
            .take(self.own_defs as usize)
        {
            let named = |name: &Spanned<String>, attrs: &'a [ast::Attribute]| {
                ast::deprecation(attrs).map(|note| (name.value.clone(), note))
            };
            let item = match &def.kind {
                DefKind::Fn { item_index }
                | DefKind::Const { item_index }
                | DefKind::Record { item_index }
                | DefKind::Sum { item_index, .. }
                | DefKind::Trait { item_index }
                | DefKind::Method { item_index, .. } => file.items.get(*item_index),
                DefKind::ExternFn { .. } | DefKind::AssocType { .. } => None,
            };
            let found = match (&def.kind, item.map(|i| &i.value)) {
                (DefKind::Fn { .. }, Some(ast::Item::Function(f))) => named(&f.name, &f.attrs),
                (DefKind::Const { .. }, Some(ast::Item::Const(c))) => named(&c.name, &c.attrs),
                (DefKind::Record { .. }, Some(ast::Item::Record(r))) => named(&r.name, &r.attrs),
                (DefKind::Sum { .. }, Some(ast::Item::Type(t))) => named(&t.name, &t.attrs),
                (DefKind::Trait { .. }, Some(ast::Item::Trait(t))) => named(&t.name, &t.attrs),
                (
                    DefKind::Method {
                        method_index,
                        owner: MethodOwner::Impl,
                        ..
                    },
                    Some(ast::Item::Impl(imp)),
                ) if imp.trait_.is_none() => {
                    let f = &imp.functions[*method_index];
                    ast::deprecation(&f.attrs).map(|note| {
                        let ty = ast::impl_type_name(&imp.ty.value);
                        (format!("{ty}::{}", f.name.value), note)
                    })
                }
                _ => None,
            };
            if let Some((name, note)) = found {
                let note = note.to_string();
                self.deprecated
                    .insert(DefId(i as u32), Deprecation { name, note });
            }
        }
    }

    /// The tables, taken out of the checker.
    fn into_tables(self) -> ItemTables {
        ItemTables {
            sigs: self.sigs,
            method_locs: self.method_locs,
            selfless: self.selfless,
            mut_self: self.mut_self,
            sums: self.sums,
            records: self.records,
            supertraits: self.supertraits,
            traits: self.traits,
            impls: self.impls,
            impl_param_names: self.impl_param_names,
            impl_selves: self.impl_selves,
            type_arity: self.type_arity,
            externs: self.externs,
            impl_spans: self.impl_spans,
            impl_in_std: self.impl_in_std,
            impl_method_spans: self.impl_method_spans,
            deprecated: self.deprecated,
            deprecated_trait_methods: self.deprecated_trait_methods,
            deprecated_warned: self.deprecated_warned,
            diagnostics: self.diagnostics,
            index: self.index,
            cur_module: self.cur_module,
            type_params: self.type_params,
            impl_self: self.impl_self,
        }
    }

    /// The checker as [`Checker::into_tables`] left it, for the bodies.
    pub(super) fn restore(&mut self, tables: ItemTables) {
        self.sigs = tables.sigs;
        self.method_locs = tables.method_locs;
        self.selfless = tables.selfless;
        self.mut_self = tables.mut_self;
        self.sums = tables.sums;
        self.records = tables.records;
        self.supertraits = tables.supertraits;
        self.traits = tables.traits;
        self.impls = tables.impls;
        self.impl_param_names = tables.impl_param_names;
        self.impl_selves = tables.impl_selves;
        self.type_arity = tables.type_arity;
        self.externs = tables.externs;
        self.impl_spans = tables.impl_spans;
        self.impl_in_std = tables.impl_in_std;
        self.impl_method_spans = tables.impl_method_spans;
        self.deprecated = tables.deprecated;
        self.deprecated_trait_methods = tables.deprecated_trait_methods;
        self.deprecated_warned = tables.deprecated_warned;
        self.diagnostics = tables.diagnostics;
        self.index = tables.index;
        self.cur_module = tables.cur_module;
        self.type_params = tables.type_params;
        self.impl_self = tables.impl_self;
    }

    /// This new checker restored from `tables`, as
    /// [`check_with`](super::check_with) restores it, after the bodies
    /// ([`Checker::check_bodies`]): the tables, the functions and every
    /// diagnostic.
    fn checked(mut self, tables: ItemTables) -> Checked {
        let items = tables.diagnostics.len();
        let closures = self.next_closure_def;
        self.restore(tables);
        let (functions, std_closures) = self.check_bodies();
        let mut tables = self.into_tables();
        let diagnostics = std::mem::take(&mut tables.diagnostics);
        tables.diagnostics = diagnostics[..items].to_vec();
        Checked {
            tables,
            diagnostics,
            functions,
            closures,
            std_closures,
        }
    }

    /// Whether the definition `id` is the program's own, which the passes
    /// collect: every one, unless std's tables are shared.
    pub(super) fn own(&self, id: DefId) -> bool {
        id.0 < self.own_defs
    }

    /// Add std's part of the tables `at` fills, rebased, when they are
    /// shared; nothing otherwise.
    pub(super) fn splice(&mut self, at: Splice) {
        let Some((shared, r)) = self.shared else {
            return;
        };
        let std = &shared.tables;
        match at {
            Splice::Deprecations => {
                for id in sorted(&std.deprecated) {
                    self.deprecated
                        .insert(r.id(id), std.deprecated[&id].clone());
                }
            }
            Splice::Arities => {
                for id in sorted(&std.type_arity) {
                    self.type_arity.insert(r.id(id), std.type_arity[&id]);
                }
            }
            Splice::Supertraits => {
                for id in sorted(&std.supertraits) {
                    self.supertraits
                        .insert(r.id(id), r.ids(&std.supertraits[&id]));
                }
            }
            Splice::Records => {
                self.records.extend(std.records.iter().map(|rec| {
                    hir::RecordType {
                        def_id: r.id(rec.def_id),
                        name: rec.name.clone(),
                        generics: rec.generics,
                        fields: rec
                            .fields
                            .iter()
                            .map(|f| hir::RecordField {
                                name: f.name.clone(),
                                ty: r.ty(&f.ty),
                            })
                            .collect(),
                    }
                }));
            }
            Splice::Sums => {
                self.sums.extend(std.sums.iter().map(|s| {
                    hir::SumType {
                        def_id: r.id(s.def_id),
                        name: s.name.clone(),
                        generics: s.generics,
                        variants: s
                            .variants
                            .iter()
                            .map(|v| hir::Variant {
                                name: v.name.clone(),
                                fields: r.tys(&v.fields),
                            })
                            .collect(),
                    }
                }));
            }
            Splice::Traits => {
                self.traits
                    .extend(std.traits.iter().map(|t| r.trait_def(t)));
                for key in sorted(&std.deprecated_trait_methods) {
                    let d = std.deprecated_trait_methods[&key].clone();
                    self.deprecated_trait_methods
                        .insert((r.id(key.0), key.1), d);
                }
            }
            Splice::TraitDefaults => self.splice_methods(MethodOwner::TraitDefault),
            Splice::Impls => {
                self.splice_methods(MethodOwner::Impl);
                self.impls.extend(std.impls.iter().map(|i| r.imp(i)));
                self.impl_spans.extend(std.impl_spans.iter().copied());
                self.impl_in_std.extend(std.impl_in_std.iter().copied());
                self.impl_method_spans
                    .extend(std.impl_method_spans.iter().cloned());
                self.impl_param_names
                    .extend(std.impl_param_names.iter().cloned());
                for item in sorted(&std.impl_selves) {
                    let s = r.impl_self(&std.impl_selves[&item]);
                    self.impl_selves.insert(item + r.item, s);
                }
            }
            Splice::Signatures => {
                for id in sorted(&std.sigs) {
                    if matches!(
                        self.defs.def(r.id(id)).kind,
                        DefKind::Fn { .. } | DefKind::Const { .. }
                    ) {
                        self.sigs.insert(r.id(id), r.sig(&std.sigs[&id]));
                    }
                }
            }
            Splice::Externs => {
                for id in sorted(&std.sigs) {
                    if matches!(self.defs.def(r.id(id)).kind, DefKind::ExternFn { .. }) {
                        self.sigs.insert(r.id(id), r.sig(&std.sigs[&id]));
                    }
                }
                self.externs
                    .extend(std.externs.iter().map(|e| hir::ExternFn {
                        def_id: r.id(e.def_id),
                        symbol: e.symbol.clone(),
                        abi: e.abi,
                        params: r.tys(&e.params),
                        ret: r.ty(&e.ret),
                        span: e.span,
                    }));
            }
        }
    }

    /// std's methods owned by `owner`: their signatures, places and
    /// receivers.
    fn splice_methods(&mut self, owner: MethodOwner) {
        let Some((shared, r)) = self.shared else {
            return;
        };
        let std = &shared.tables;
        for id in sorted(&std.method_locs) {
            let loc = std.method_locs[&id];
            if loc.owner != owner {
                continue;
            }
            let at = r.id(id);
            if let Some(sig) = std.sigs.get(&id) {
                self.sigs.insert(at, r.sig(sig));
            }
            self.method_locs.insert(
                at,
                MethodLoc {
                    item_index: loc.item_index + r.item,
                    ..loc
                },
            );
            if std.selfless.contains(&id) {
                self.selfless.insert(at);
            }
            if std.mut_self.contains(&id) {
                self.mut_self.insert(at);
            }
        }
    }
}

/// A map's keys sorted, so that no map's order reaches a table.
fn sorted<K: Ord + Copy, V>(map: &FxHashMap<K, V>) -> Vec<K> {
    let mut keys: Vec<K> = map.keys().copied().collect();
    keys.sort();
    keys
}

#[cfg(test)]
mod tests {
    use super::*;
    use nova_diagnostics::FileId;
    use nova_resolver::{ModuleSource, ParsedStd, ProgramResolution, SharedStd};

    fn parse(src: &str) -> ast::File {
        let (tokens, _) = nova_lexer::lex(src, FileId::DUMMY);
        let parsed = nova_parser::parse_recovering(&tokens, FileId::DUMMY);
        assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
        parsed.file
    }

    /// std for the native target, `extra` (a module's name and text) after
    /// its modules.
    fn std_with(extra: Option<(&'static str, &'static str)>) -> ParsedStd {
        let ids: Vec<FileId> = CompileTarget::Native
            .std_modules()
            .iter()
            .map(|_| FileId::DUMMY)
            .collect();
        nova_resolver::parse_std(
            CompileTarget::Native,
            &ids,
            extra.map(|e| (e, FileId::DUMMY)),
        )
    }

    /// The text of a program's part, from its resolution and what the
    /// type checker built.
    fn shown(r: &ProgramResolution, t: &Checked) -> String {
        let labels = [(FileId::DUMMY, "main".to_string())];
        let mut diagnostics = r.diagnostics.clone();
        diagnostics.extend(t.diagnostics.iter().cloned());
        crate::dump::dump_program(
            CompileTarget::Native,
            false,
            &labels,
            Some((r, t)),
            &diagnostics,
        )
    }

    /// Every table of `t`, a map's or a set's entries sorted by key.
    fn tables_text(t: &ItemTables) -> String {
        fn set(s: &FxHashSet<DefId>) -> Vec<DefId> {
            let mut v: Vec<DefId> = s.iter().copied().collect();
            v.sort();
            v
        }
        let sigs: Vec<_> = sorted(&t.sigs)
            .into_iter()
            .map(|k| (k, &t.sigs[&k]))
            .collect();
        let locs: Vec<_> = sorted(&t.method_locs)
            .into_iter()
            .map(|k| (k, t.method_locs[&k]))
            .collect();
        let supers: Vec<_> = sorted(&t.supertraits)
            .into_iter()
            .map(|k| (k, &t.supertraits[&k]))
            .collect();
        let selves: Vec<_> = sorted(&t.impl_selves)
            .into_iter()
            .map(|k| (k, &t.impl_selves[&k]))
            .collect();
        let arity: Vec<_> = sorted(&t.type_arity)
            .into_iter()
            .map(|k| (k, t.type_arity[&k]))
            .collect();
        format!(
            "{sigs:?}\n{locs:?}\n{:?}\n{:?}\n{:?}\n{:?}\n{supers:?}\n{:?}\n{:?}\n{:?}\n{selves:?}\n\
             {arity:?}\n{:?}\n{:?}\n{:?}\n{:?}",
            set(&t.selfless),
            set(&t.mut_self),
            t.sums,
            t.records,
            t.traits,
            t.impls,
            t.impl_param_names,
            t.externs,
            t.impl_spans,
            t.impl_in_std,
            t.impl_method_spans,
        )
    }

    const PROGRAMS: &[&str] = &[
        "fn main() {}\n",
        "record P<T> { x: T }\ntype S = | A(Int) | B\ntrait Show {\n    type Item\n    \
         fn show(self) -> String\n}\nimpl<T> Show for P<T> {\n    type Item = T\n    \
         fn show(self) -> String { \"p\" }\n}\nfn f<T: Show>(x: T) -> T::Item { panic(\"\") }\n\
         fn main() {}\n",
        "fn f<T: Nope, T>(x: Missing) -> Int { 1 }\nimpl Eq for Int {\n    \
         fn eq(self, other: Int) -> Bool { true }\n}\nimpl [Int] {\n    fn len(self) -> Int { 0 }\n}\n\
         trait A: B {}\nimpl A for Bool {}\nextern \"C\" {\n    fn nova_x(a: String) -> [Int]\n}\n\
         fn main() {}\n",
        "impl<T> Ord for [T] {}\ntrait It {\n    type Item\n    type Item\n    fn g(self)\n    \
         fn g(self)\n}\nimpl It for Int {\n    type Item = Self::Item\n    fn h(self) {}\n}\n\
         fn main() {}\n",
    ];

    /// `check_items` is the item stage of `check_with`: its diagnostics are
    /// the prefix of `check_with`'s, and its tables the module's.
    #[test]
    fn check_items_is_the_prefix_of_check_with() {
        for src in PROGRAMS {
            let ast = parse(src);
            let r = nova_resolver::resolve(&ast);
            let options = CheckOptions::default();
            let items = check_items(&r.file, &r.definitions, &options);
            let all = check_with(&r.file, &r.definitions, &options);
            let n = items.diagnostics.len();
            assert!(all.diagnostics.len() >= n, "{src}");
            assert_eq!(
                format!("{:?}", &all.diagnostics[..n]),
                format!("{:?}", items.diagnostics),
                "{src}"
            );
            let m = &all.module;
            assert_eq!(format!("{:?}", m.sums), format!("{:?}", items.sums));
            assert_eq!(format!("{:?}", m.records), format!("{:?}", items.records));
            assert_eq!(format!("{:?}", m.traits), format!("{:?}", items.traits));
            assert_eq!(format!("{:?}", m.impls), format!("{:?}", items.impls));
            assert_eq!(format!("{:?}", m.externs), format!("{:?}", items.externs));
        }
    }

    /// std never warns of its own deprecated items (6.3, spec §3.1.5): with
    /// a std whose `bytes` deprecates `bytes_from_ints`, which `io` and
    /// `crypto` call, and whose `core` deprecates `Display::fmt`, which
    /// std's bodies and every interpolation call, std alone gives no
    /// diagnostic and stays shareable; a program's `bytes_from_ints(…)` and
    /// `.fmt()` warn, its interpolation, a call the compiler writes, does
    /// not; the shared check gives what the full check gives, std's
    /// deprecations rebased.
    #[test]
    fn std_never_warns_of_its_own_deprecated_items() {
        let texts: Vec<(&str, String)> = nova_resolver::STD_MODULES
            .iter()
            .map(|&(name, text)| {
                let text = match name {
                    "$std.bytes" => text.replacen(
                        "pub fn bytes_from_ints(",
                        "@deprecated(\"use from_ints\")\npub fn bytes_from_ints(",
                        1,
                    ),
                    // LF line endings first: a CRLF checkout on Windows gives std CRLF.
                    "$std.core" => text.replace("\r\n", "\n").replacen(
                        "    fn fmt(self) -> String\n",
                        "    @deprecated(\"use show\")\n    fn fmt(self) -> String\n",
                        1,
                    ),
                    _ => text.to_string(),
                };
                (name, text)
            })
            .collect();
        assert!(texts.iter().all(|(_, t)| !t.is_empty()));
        let entries: Vec<(&str, &str)> = texts.iter().map(|(n, t)| (*n, t.as_str())).collect();
        let ids: Vec<FileId> = entries.iter().map(|_| FileId::DUMMY).collect();
        let parsed = || nova_resolver::parse_std_from(&entries, &ids);
        let std = parsed();
        let shared_std = SharedStd::new(CompileTarget::Native, parsed());
        assert!(shared_std.shareable());
        let alone = shared_std.alone();
        let options = CheckOptions::default();
        let items = SharedItems::new(&alone.file, &alone.definitions, &options);
        assert!(items.shareable(), "std alone gave a diagnostic");
        assert!(items.tables().deprecated.len() == 1);
        assert!(items.tables().deprecated_trait_methods.len() == 1);
        let program = "record R { n: Int }\nimpl Display for R {\n    \
                       fn fmt(self) -> String { \"r\" }\n}\n\
                       fn main() {\n    let b = bytes_from_ints([1])\n    let r = R { n: 1 }\n    \
                       let shown = r.fmt()\n    println(\"${b.len()} ${r} ${shown}\")\n}\n";
        let ast = parse(program);
        let sources = [ModuleSource::new("main", &ast)];
        let full = nova_resolver::resolve_program_with_std(CompileTarget::Native, &sources, &std);
        let full_checked = check_program(&full.file, &full.definitions, &options);
        let warned: Vec<(&str, &str)> = full_checked
            .diagnostics
            .iter()
            .map(|d| {
                let at = d.labels[0].span;
                (
                    d.message.as_str(),
                    &program[at.start as usize..at.end as usize],
                )
            })
            .collect();
        assert_eq!(
            warned,
            [
                (
                    "`bytes_from_ints` is deprecated: use from_ints",
                    "bytes_from_ints"
                ),
                ("`Display::fmt` is deprecated: use show", "fmt"),
            ]
        );
        let shared =
            nova_resolver::resolve_program_with_shared_std_for_check(&sources, &shared_std);
        let shared_checked =
            check_program_shared(&shared.file, &shared.definitions, &options, &items);
        assert_eq!(shown(&full, &full_checked), shown(&shared, &shared_checked));
    }

    /// The shared path gives a program what the full check gives it, with a
    /// std of one more module whose trait and impl a program's items pair
    /// with (E0074, E0105's kin and conformance), and std alone with an
    /// item diagnostic is not shareable, so the driver checks in full.
    #[test]
    fn shared_items_check_what_the_full_check_does() {
        let extra = (
            "$std.zz",
            "pub trait Zed {\n    fn z(self) -> Int\n}\nimpl Zed for Int {\n    \
             fn z(self) -> Int { 1 }\n}\nimpl Bool {\n    pub fn z(self) -> Int { 2 }\n}\n\
             extern \"C\" {\n    fn zz_abs(x: Int) -> Int\n}\n",
        );
        let program = "impl Zed for Int {\n    fn z(self) -> Int { 3 }\n}\n\
                       impl Zed for Bool {\n    fn z(self) -> Int { 4 }\n}\n\
                       record R { z: Option<Int> }\nfn main() {}\n";
        let std = std_with(Some(extra));
        let shared_std = SharedStd::new(CompileTarget::Native, std_with(Some(extra)));
        assert!(shared_std.shareable());
        let alone = shared_std.alone();
        let options = CheckOptions::default();
        let items = SharedItems::new(&alone.file, &alone.definitions, &options);
        assert!(items.shareable());
        let ast = parse(program);
        let sources = [ModuleSource::new("main", &ast)];
        let full = nova_resolver::resolve_program_with_std(CompileTarget::Native, &sources, &std);
        let full_tables = Checked::items(check_items(&full.file, &full.definitions, &options));
        let shared =
            nova_resolver::resolve_program_with_shared_std_for_check(&sources, &shared_std);
        let shared_tables = Checked::items(check_items_shared(
            &shared.file,
            &shared.definitions,
            &options,
            &items,
        ));
        let text = shown(&full, &full_tables);
        assert!(text.contains("E0074"), "{text}");
        assert!(text.contains("E0105"), "{text}");
        assert_eq!(text, shown(&shared, &shared_tables));
        // Every table, std's part included: the splices add, rebased, what
        // the full passes collect, though no item pass reads some of it
        // (std's records, sums, method places and impl selves are the
        // bodies', 5.3b's).
        assert_eq!(
            tables_text(&full_tables.tables),
            tables_text(&shared_tables.tables)
        );

        let broken = ("$std.zz", "pub record Bad { x: Missing }\n");
        let alone = nova_resolver::resolve_program_with_std(
            CompileTarget::Native,
            &[],
            &std_with(Some(broken)),
        );
        let items = SharedItems::new(&alone.file, &alone.definitions, &options);
        assert!(!items.shareable());
    }

    /// The shared path checks a program's own bodies alone and dumps what
    /// the full check dumps, std's closures after the program's (5.3b, spec
    /// 5.3 §4.1, §4.5), whatever the program implements and on what type
    /// (6.3, ADR 0065): std's bodies see std's impls alone, so a program's
    /// impl on a std record or sum, a primitive or arrays, which took the
    /// full check until 6.3, neither gives std's bodies a diagnostic in the
    /// full check (the dumps would differ) nor binds one of their calls to
    /// the program's method (the modules, std's functions spliced into the
    /// shared check's, would). Among them the two programs of ADR 0056 §4:
    /// a trait of the program's own on `Stdout` with std's `flush`, which
    /// made `ui::ssr`'s `stdout().flush()` ambiguous (E0015), and an
    /// inherent `flush` on it, which took that call over; and an inherent
    /// method of another type on a record of std's whose trait method of
    /// that name a std body calls (E0010 in that body until 6.3). std whose
    /// bodies give a diagnostic, with clean items, is not shareable.
    #[test]
    fn shared_bodies_check_what_the_full_check_does() {
        let extra = (
            "$std.zz",
            "pub record Zr { n: Int }
pub trait Zt {
    fn zm(self) -> Int
}
impl Zt for Zr {
    fn zm(self) -> Int { self.n }
}
pub fn zz(x: Int) -> Int {
    \
             Some(x).map(|y| y + 1).unwrap_or(0)
}
pub fn zcall(z: Zr) -> Int { z.zm() }
",
        );
        let std = std_with(Some(extra));
        let shared_std = SharedStd::new(CompileTarget::Native, std_with(Some(extra)));
        let alone = shared_std.alone();
        let options = CheckOptions::default();
        let items = SharedItems::new(&alone.file, &alone.definitions, &options);
        assert!(items.shareable());
        for program in [
            "fn main() {\n    let f = |x: Int| x * 2\n    let g = zz\n    \
             println(\"${f(2)} ${g(1)}\")\n}\n",
            "record Mine { x: Int }\nimpl Mine {\n    fn m(self) -> Int { \"s\" }\n}\n\
             trait T {\n    fn t(self) -> Int\n}\nimpl T for Mine {\n    \
             fn t(self) -> Int { 1 }\n}\nfn main() {}\n",
            "impl Zr {\n    fn m(self) -> Int { 1 }\n}\nfn main() {}\n",
            "trait T {\n    fn t(self) -> Int\n}\nimpl T for Int {\n    \
             fn t(self) -> Int { 1 }\n}\nfn main() {}\n",
            "impl<T> [T] {\n    fn m(self) -> Int { 1 }\n}\nfn main() {}\n",
            "trait Mine {\n    fn flush(self) -> Int\n}\nimpl Mine for Stdout {\n    \
             fn flush(self) -> Int { 0 }\n}\nfn main() {}\n",
            "async fn mine() -> Result<(), IoError> { Ok(()) }\nimpl Stdout {\n    \
             fn flush(self) -> Future<Result<(), IoError>> { mine() }\n}\nfn main() {}\n",
            "impl Zr {\n    fn zm(self) -> String { \"s\" }\n}\nfn main() {}\n",
        ] {
            let ast = parse(program);
            let sources = [ModuleSource::new("main", &ast)];
            let full =
                nova_resolver::resolve_program_with_std(CompileTarget::Native, &sources, &std);
            let full_checked = check_program(&full.file, &full.definitions, &options);
            let shared =
                nova_resolver::resolve_program_with_shared_std_for_check(&sources, &shared_std);
            let shared_checked =
                check_program_shared(&shared.file, &shared.definitions, &options, &items);
            let text = shown(&full, &full_checked);
            assert!(text.contains("(Function u"), "{text}");
            assert_eq!(text, shown(&shared, &shared_checked), "{program}");
            let lifted = |c: &Checked| {
                let defs = full.definitions.defs().len() as u32;
                c.functions()
                    .iter()
                    .filter(|f| f.def_id.0 >= defs)
                    .map(|f| f.def_id.0)
                    .collect::<Vec<u32>>()
            };
            let (all, own) = (lifted(&full_checked), lifted(&shared_checked));
            assert!(all.len() > own.len(), "{all:?} {own:?}");
            assert_eq!(all[..own.len()], own[..]);
            assert_eq!(
                format!("{:?}", shared_module(shared_checked, &items)),
                format!("{:?}", full_checked.into_module()),
                "{program}"
            );
        }

        // A program's closures print alike whatever std's size: std's one
        // more module moves their ids, not what the dump shows.
        let program = "fn main() {\n    let f = |x: Int| x * 2\n    println(\"${f(2)}\")\n}\n";
        let text_with = |std: &ParsedStd| {
            let ast = parse(program);
            let sources = [ModuleSource::new("main", &ast)];
            let r = nova_resolver::resolve_program_with_std(CompileTarget::Native, &sources, std);
            shown(&r, &check_program(&r.file, &r.definitions, &options))
        };
        let text = text_with(&std);
        assert!(text.contains("\"closure$u1\""), "{text}");
        assert_eq!(text, text_with(&std_with(None)));

        let broken = ("$std.zz", "pub fn bad() -> Int { \"s\" }\n");
        let alone = nova_resolver::resolve_program_with_std(
            CompileTarget::Native,
            &[],
            &std_with(Some(broken)),
        );
        assert!(check_items(&alone.file, &alone.definitions, &options)
            .diagnostics
            .is_empty());
        let items = SharedItems::new(&alone.file, &alone.definitions, &options);
        assert!(!items.shareable());
    }

    /// std's checked functions, kept once and spliced into a program's
    /// shared check, give the module the full check gives, by its `Debug`
    /// text (5.4, spec 5.4 §5): over programs with no closure, one and
    /// several with a wrapper, a method and a constant, against a std of
    /// one more module holding a closure, a wrapper, a record, a sum, a
    /// trait, an impl, a generic function and a constant, so that the
    /// program's definitions and closures, `D` and `P`, both vary.
    #[test]
    fn shared_module_is_the_full_checks_module() {
        let extra = (
            "$std.zz",
            "pub record Zr { n: Int }\npub type Zs = | Za(Int) | Zb\n\
             pub trait Zt {\n    fn zt(self) -> Int\n}\n\
             impl Zt for Zr {\n    fn zt(self) -> Int { self.n }\n}\n\
             pub fn zz(x: Int) -> Int {\n    Some(x).map(|y| y + 1).unwrap_or(0)\n}\n\
             pub fn zw(s: Zs) -> Int {\n    let h = zz\n    match s {\n        \
             Za(n) => h(n)\n        Zb => Zr { n: 2 }.zt()\n    }\n}\n\
             pub fn zg<T: Zt>(x: T) -> Int { x.zt() }\npub const ZC: Int = 3\n",
        );
        let std = std_with(Some(extra));
        let shared_std = SharedStd::new(CompileTarget::Native, std_with(Some(extra)));
        let alone = shared_std.alone();
        let options = CheckOptions::default();
        let items = SharedItems::new(&alone.file, &alone.definitions, &options);
        assert!(items.shareable());
        let std_lifted = items
            .functions
            .iter()
            .filter(|f| f.def_id.0 >= items.defs)
            .count();
        assert!(std_lifted >= 2, "{std_lifted} of std's functions lifted");
        let mut own_lifted = Vec::new();
        for program in [
            "fn main() {\n    println(\"${zz(1)} ${ZC}\")\n}\n",
            "fn main() {\n    let f = |x: Int| x * 2\n    println(\"${f(zw(Zb))}\")\n}\n",
            "record Mine { x: Int }\nimpl Mine {\n    \
             fn m(self) -> Int {\n        let g = |y: Int| y + self.x\n        g(1)\n    }\n}\n\
             impl Zt for Mine {\n    fn zt(self) -> Int { self.x }\n}\nconst K: Int = 4\n\
             fn twice(f: fn(Int) -> Int, x: Int) -> Int { f(f(x)) }\n\
             fn main() {\n    let a = |x: Int| x + K\n    let b = |x: Int| x * 2\n    \
             let c = zz\n    let s = Za(1)\n    \
             println(\"${twice(a, 1)} ${twice(b, 2)} ${c(3)} ${zg(Mine { x: 1 })} \
             ${Mine { x: 2 }.m()} ${zw(s)}\")\n}\n",
        ] {
            let ast = parse(program);
            let sources = [ModuleSource::new("main", &ast)];
            let full =
                nova_resolver::resolve_program_with_std(CompileTarget::Native, &sources, &std);
            let all = check_with(&full.file, &full.definitions, &options);
            assert!(
                all.diagnostics.is_empty(),
                "{program}: {:?}",
                all.diagnostics
            );
            let shared =
                nova_resolver::resolve_program_with_shared_std_for_check(&sources, &shared_std);
            let checked = check_program_shared(&shared.file, &shared.definitions, &options, &items);
            own_lifted.push(checked.std_closures - checked.closures);
            let spliced = shared_module(checked, &items);
            assert_eq!(
                format!("{spliced:?}"),
                format!("{:?}", all.module),
                "{program}"
            );
            // Each of std's lifted functions is named for its new id.
            let defs = full.definitions.defs().len() as u32;
            for f in spliced.functions.iter().filter(|f| f.def_id.0 >= defs) {
                assert!(f.name.ends_with(&format!("${}", f.def_id.0)), "{}", f.name);
            }
        }
        assert_eq!(own_lifted, [0, 1, 4]);
    }
}
