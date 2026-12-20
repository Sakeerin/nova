//! Top-level item AST nodes.

use nova_diagnostics::{Span, Spanned};

use crate::{expr::Expr, ty::Type, Block, Path};

/// Re-export from expr for convenience (AssignOp needed by callers of item).
pub use crate::expr::AssignOp;

/// An `@name` or `@name(arg, ...)` attribute on an item or a member.
///
/// An argument is a bare identifier (`@test(should_panic)`) or a string
/// (`@deprecated("use g instead")`), never an expression. Widening it
/// later is additive; narrowing it would not be.
#[derive(Debug, Clone)]
pub struct Attribute {
    /// The name after the `@`.
    pub name: Spanned<String>,
    /// The arguments in its parentheses, in order; empty without them.
    pub args: Vec<AttrArg>,
    /// The span of the leading `@` alone, not of the whole attribute.
    pub span: Span,
}

/// One argument of an [`Attribute`].
#[derive(Debug, Clone)]
pub enum AttrArg {
    /// A bare identifier.
    Ident(Spanned<String>),
    /// A string literal: its text, escapes read, spanned over its
    /// quotes (a raw string's `r"…"` or `r#"…"#` whole).
    Str(Spanned<String>),
}

impl AttrArg {
    /// The span the argument covers in the source.
    pub fn span(&self) -> Span {
        match self {
            AttrArg::Ident(s) | AttrArg::Str(s) => s.span,
        }
    }
}

/// The note of the first `@deprecated` in `attrs` whose one argument is
/// a string: what the type checker, `nova doc` and the language server
/// read, once the resolver has accepted the attributes (6.3).
pub fn deprecation(attrs: &[Attribute]) -> Option<&str> {
    attrs.iter().find_map(|a| match a.args.as_slice() {
        [AttrArg::Str(note)] if a.name.value == "deprecated" => Some(note.value.as_str()),
        _ => None,
    })
}

/// How E0106 and E0107 name an inherent impl's self type, before a
/// method's `::name` (6.3): its last path segment without arguments
/// (`Counter`, `Box` for `Box<T>`), `[T]` for an array, whatever its
/// element, and `Self` for a type no impl can name.
pub fn impl_type_name(ty: &Type) -> String {
    match ty {
        Type::Path { path, .. } => path
            .segments
            .last()
            .map(|s| s.value.clone())
            .unwrap_or_default(),
        Type::Array(_) => "[T]".to_string(),
        _ => "Self".to_string(),
    }
}

/// Visibility of a declaration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visibility {
    /// Written `pub`.
    Pub,
    /// Written without `pub`; a trait's provided method, which cannot take
    /// one, is always this.
    Private,
}

/// A function parameter.
#[derive(Debug, Clone)]
pub struct Param {
    /// Whether it is written `mut`.
    pub is_mut: bool,
    /// The parameter's name.
    pub name: Spanned<String>,
    /// Its type; `Type::Infer` for a `self` or a closure's parameter written without one.
    pub ty: Spanned<Type>,
}

/// A `where` clause bound, e.g. `T: Display + Clone`.
#[derive(Debug, Clone)]
pub struct WhereBound {
    /// The type bounded.
    pub ty: Spanned<Type>,
    /// The trait bounds after `:`, in order.
    pub bounds: Vec<Spanned<Path>>,
}

/// A function or method declaration.
#[derive(Debug, Clone)]
pub struct Function {
    /// The `///` lines before it, one entry per line, holding the text after
    /// the `///` (spec
    /// `docs/superpowers/specs/2026-10-07-phase-3-1-formatter-design.md` §4).
    pub docs: Vec<Spanned<String>>,
    /// The attributes before it, in order.
    pub attrs: Vec<Attribute>,
    /// Whether it is written `pub`.
    pub vis: Visibility,
    /// Whether it is written `async`.
    pub is_async: bool,
    /// Written `component Name(params) { … }` (RFC 0001): its return type is
    /// `std/ui`'s `View`, and `return_ty` is `None`.
    pub is_component: bool,
    /// The function's name.
    pub name: Spanned<String>,
    /// The type parameters in its `<…>`, in order.
    pub generics: Vec<crate::ty::TypeParam>,
    /// The parameters, in order.
    pub params: Vec<Param>,
    /// The return type after `->`; `None` when none is written.
    pub return_ty: Option<Spanned<Type>>,
    /// The bounds of its `where` clause, in order.
    pub where_clause: Vec<WhereBound>,
    /// The body.
    pub body: Spanned<Block>,
}

/// A `record` (struct) declaration.
#[derive(Debug, Clone)]
pub struct Record {
    /// The `///` lines before it, one entry per line, holding the text after
    /// the `///` (spec
    /// `docs/superpowers/specs/2026-10-07-phase-3-1-formatter-design.md` §4).
    pub docs: Vec<Spanned<String>>,
    /// The attributes before it, in order.
    pub attrs: Vec<Attribute>,
    /// Whether it is written `pub`.
    pub vis: Visibility,
    /// The record's name.
    pub name: Spanned<String>,
    /// The type parameters in its `<…>`, in order.
    pub generics: Vec<crate::ty::TypeParam>,
    /// The fields, in order.
    pub fields: Vec<RecordField>,
}

/// A single field inside a `record { ... }` body.
#[derive(Debug, Clone)]
pub struct RecordField {
    /// The `///` lines before it, one entry per line, holding the text after
    /// the `///` (spec
    /// `docs/superpowers/specs/2026-10-07-phase-3-1-formatter-design.md` §4).
    pub docs: Vec<Spanned<String>>,
    /// Whether it is written `pub`.
    pub vis: Visibility,
    /// The field's name.
    pub name: Spanned<String>,
    /// The field's type.
    pub ty: Spanned<Type>,
}

/// A `type` alias or sum type declaration.
///
/// ```nova
/// type Color = | Red | Green | Blue
/// type Alias<T> = Vec<T>
/// ```
#[derive(Debug, Clone)]
pub struct TypeDecl {
    /// The `///` lines before it, one entry per line, holding the text after
    /// the `///` (spec
    /// `docs/superpowers/specs/2026-10-07-phase-3-1-formatter-design.md` §4).
    pub docs: Vec<Spanned<String>>,
    /// The attributes before it, in order.
    pub attrs: Vec<Attribute>,
    /// Whether it is written `pub`.
    pub vis: Visibility,
    /// The declared type's name.
    pub name: Spanned<String>,
    /// The type parameters in its `<…>`, in order.
    pub generics: Vec<crate::ty::TypeParam>,
    /// What it declares: the aliased type, or the variants.
    pub def: TypeDef,
}

/// The right-hand side of a `type` declaration.
#[derive(Debug, Clone)]
pub enum TypeDef {
    /// A plain type alias.
    Alias(Spanned<Type>),
    /// A sum type (algebraic data type / enum).
    Sum(Vec<Variant>),
}

/// A variant of a sum type.
#[derive(Debug, Clone)]
pub struct Variant {
    /// The `///` lines before it, one entry per line, holding the text after
    /// the `///` (spec
    /// `docs/superpowers/specs/2026-10-07-phase-3-1-formatter-design.md` §4).
    pub docs: Vec<Spanned<String>>,
    /// The variant's name.
    pub name: Spanned<String>,
    /// Fields of a tuple-style variant, e.g. `Ok(T)` has one field.
    pub fields: Vec<Spanned<Type>>,
}

/// A `trait` declaration.
#[derive(Debug, Clone)]
pub struct TraitDecl {
    /// The `///` lines before it, one entry per line, holding the text after
    /// the `///` (spec
    /// `docs/superpowers/specs/2026-10-07-phase-3-1-formatter-design.md` §4).
    pub docs: Vec<Spanned<String>>,
    /// The attributes before it, in order.
    pub attrs: Vec<Attribute>,
    /// Whether it is written `pub`.
    pub vis: Visibility,
    /// The trait's name.
    pub name: Spanned<String>,
    /// The type parameters in its `<…>`, in order.
    pub generics: Vec<crate::ty::TypeParam>,
    /// The supertraits of the `trait B: A` shorthand, in order.
    pub supertraits: Vec<Spanned<Path>>,
    /// A `where` clause on the trait itself (e.g. `trait B where Self: A`), as
    /// opposed to the `trait B: A` shorthand (stored in `supertraits`). Parsed
    /// but not otherwise supported yet — `nova-typeck` reports `E0900` for a
    /// non-empty clause here rather than acting on it.
    pub where_clause: Vec<WhereBound>,
    /// The methods and associated types in its body, in order.
    pub items: Vec<TraitItem>,
}

/// An item inside a trait body.
#[derive(Debug, Clone)]
pub enum TraitItem {
    /// A required method (signature only).
    Required(FunctionSig),
    /// A provided method (with default body).
    Provided(Function),
    /// An associated type declaration: `type Item`.
    ///
    /// `bounds` is parsed (`type Item: Display`) but **not** supported —
    /// `nova-typeck` reports `E0900` for a non-empty list, the same way a
    /// `where` clause on a trait is parsed here and rejected there. Parsing it
    /// gives a precise span and a real diagnostic instead of a syntax error.
    AssocType {
        /// The `///` lines before it, as on the items above.
        docs: Vec<Spanned<String>>,
        /// The associated type's name.
        name: Spanned<String>,
        /// The bounds after `:`, in order.
        bounds: Vec<Spanned<Path>>,
    },
}

/// A function signature without a body.
#[derive(Debug, Clone)]
pub struct FunctionSig {
    /// The `///` lines before it, one entry per line, holding the text after
    /// the `///` (spec
    /// `docs/superpowers/specs/2026-10-07-phase-3-1-formatter-design.md` §4).
    pub docs: Vec<Spanned<String>>,
    /// A required trait method's attributes (6.3); an `extern` block's
    /// functions, which share this node, keep it empty.
    pub attrs: Vec<Attribute>,
    /// Whether it is written `async`.
    pub is_async: bool,
    /// The function's name.
    pub name: Spanned<String>,
    /// The type parameters in its `<…>`, in order.
    pub generics: Vec<crate::ty::TypeParam>,
    /// The parameters, in order.
    pub params: Vec<Param>,
    /// The return type after `->`; `None` when none is written.
    pub return_ty: Option<Spanned<Type>>,
    /// The bounds of its `where` clause, in order.
    pub where_clause: Vec<WhereBound>,
}

/// An `impl` block.
#[derive(Debug, Clone)]
pub struct ImplBlock {
    /// The `///` lines before it, one entry per line, holding the text after
    /// the `///` (spec
    /// `docs/superpowers/specs/2026-10-07-phase-3-1-formatter-design.md` §4).
    pub docs: Vec<Spanned<String>>,
    /// The attributes before it, in order.
    pub attrs: Vec<Attribute>,
    /// The type parameters in its `impl<…>`, in order.
    pub generics: Vec<crate::ty::TypeParam>,
    /// If `Some`, this is a trait impl: `impl Trait for Type`.
    pub trait_: Option<Spanned<Path>>,
    /// The type the block is for: `T` in `impl T` or `impl Trait for T`.
    pub ty: Spanned<Type>,
    /// The bounds of its `where` clause, in order.
    pub where_clause: Vec<WhereBound>,
    /// The methods, in order.
    pub functions: Vec<Function>,
    /// The associated constants, in order.
    pub consts: Vec<ConstDecl>,
    /// Associated types this impl binds (`type Item = Int`).
    ///
    /// A third parallel vector beside `functions` and `consts`, not a variant
    /// of a shared item enum: an `ImplBlock` has never had a unified item
    /// list, and adding one would touch every consumer of the other two.
    pub assoc_types: Vec<AssocTypeBinding>,
}

/// One associated-type binding inside an `impl` block: `type Item = Int`.
///
/// There is deliberately no `vis` field. An associated-type binding is not an
/// independently nameable item — it is only ever reached through a projection
/// on the impl's trait, whose own visibility already governs it — so a `pub`
/// here would be stored and honoured by nothing. `nova-parser` rejects one
/// instead of dropping it silently.
#[derive(Debug, Clone)]
pub struct AssocTypeBinding {
    /// The `///` lines before it, one entry per line, holding the text after
    /// the `///` (spec
    /// `docs/superpowers/specs/2026-10-07-phase-3-1-formatter-design.md` §4).
    pub docs: Vec<Spanned<String>>,
    /// The associated type's name: `Item` in `type Item = Int`.
    pub name: Spanned<String>,
    /// The type bound to it: `Int` there.
    pub ty: Spanned<Type>,
}

/// A `const` declaration.
#[derive(Debug, Clone)]
pub struct ConstDecl {
    /// The `///` lines before it, one entry per line, holding the text after
    /// the `///` (spec
    /// `docs/superpowers/specs/2026-10-07-phase-3-1-formatter-design.md` §4).
    pub docs: Vec<Spanned<String>>,
    /// The attributes before it, in order.
    pub attrs: Vec<Attribute>,
    /// Whether it is written `pub`.
    pub vis: Visibility,
    /// The constant's name.
    pub name: Spanned<String>,
    /// The declared type after `:`.
    pub ty: Spanned<Type>,
    /// The value after `=`.
    pub value: Spanned<Expr>,
}

/// An `import` declaration.
#[derive(Debug, Clone)]
pub struct Import {
    /// The `///` lines before it, one entry per line, holding the text after
    /// the `///` (spec
    /// `docs/superpowers/specs/2026-10-07-phase-3-1-formatter-design.md` §4).
    pub docs: Vec<Spanned<String>>,
    /// The attributes before it, in order.
    pub attrs: Vec<Attribute>,
    /// The path imported, before any `as` or `{…}`.
    pub path: Spanned<Path>,
    /// How the import binds its names.
    pub kind: ImportKind,
}

/// How an import is bound into the current namespace.
#[derive(Debug, Clone)]
pub enum ImportKind {
    /// `import foo` — binds the last segment name.
    Simple,
    /// `import foo as bar` — binds under an alias.
    Alias(Spanned<String>),
    /// `import foo::{a, b, c}` — destructures selected names.
    List(Vec<Spanned<String>>),
}

/// A `module` declaration (refers to another file).
#[derive(Debug, Clone)]
pub struct Module {
    /// The `///` lines before it, one entry per line, holding the text after
    /// the `///` (spec
    /// `docs/superpowers/specs/2026-10-07-phase-3-1-formatter-design.md` §4).
    pub docs: Vec<Spanned<String>>,
    /// The attributes before it, in order.
    pub attrs: Vec<Attribute>,
    /// The module's path.
    pub path: Spanned<Path>,
}

/// An `extern` block for FFI declarations.
#[derive(Debug, Clone)]
pub struct ExternBlock {
    /// The `///` lines before it, one entry per line, holding the text after
    /// the `///` (spec
    /// `docs/superpowers/specs/2026-10-07-phase-3-1-formatter-design.md` §4).
    pub docs: Vec<Spanned<String>>,
    /// The attributes before it, in order.
    pub attrs: Vec<Attribute>,
    /// The ABI string after `extern`, without its quotes; `None` without one.
    pub abi: Option<String>,
    /// The functions it declares, in order.
    pub items: Vec<ExternItem>,
}

/// An item inside an `extern` block.
#[derive(Debug, Clone)]
pub enum ExternItem {
    /// A function's signature; it has no body.
    Fn(FunctionSig),
}
