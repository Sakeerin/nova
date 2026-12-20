//! Pattern AST nodes (used in `let`, `match` arms, `for` loops).

use nova_diagnostics::Spanned;

use crate::{expr::Literal, Path};

/// A pattern.
#[derive(Debug, Clone)]
pub enum Pattern {
    /// `_` — wildcard, matches anything without binding.
    Wildcard,

    /// A literal value pattern: `0`, `true`, `'a'`, `"str"`.
    Lit(Literal),

    /// A bare identifier binding: `x`, `mut y`.
    Ident {
        /// Whether it is written `mut`.
        is_mut: bool,
        /// The name bound.
        name: Spanned<String>,
    },

    /// A binding with a sub-pattern: `x @ 0..=9`.
    Binding {
        /// The name bound to the whole value.
        name: Spanned<String>,
        /// The pattern after `@`, which the value must match too.
        inner: Box<Spanned<Pattern>>,
    },

    /// A tuple-struct / enum variant pattern: `Some(x)`, `Ok(v)`.
    TupleStruct {
        /// The variant's or record's path.
        path: Path,
        /// The sub-patterns in its parentheses, in order.
        fields: Vec<Spanned<Pattern>>,
    },

    /// A record / struct pattern: `Point { x, y }`.
    Record {
        /// The record's path.
        path: Path,
        /// The fields it names, in order.
        fields: Vec<FieldPat>,
        /// Whether it ends in `..`, which leaves the other fields unmatched.
        rest: bool,
    },

    /// A tuple pattern: `(a, b, c)`.
    Tuple(Vec<Spanned<Pattern>>),

    /// An array pattern: `[a, b, c]`.
    Array(Vec<Spanned<Pattern>>),

    /// An or-pattern: `None | Some(0)`.
    Or(Vec<Spanned<Pattern>>),

    /// A range pattern: `0..=9`, `'a'..='z'`.
    Range {
        /// The low end.
        lo: Box<Spanned<Pattern>>,
        /// The high end.
        hi: Box<Spanned<Pattern>>,
        /// Whether it is `..=`, which includes `hi`.
        inclusive: bool,
    },

    /// A bare path that could be an enum variant without payload: `None`, `MyEnum::Variant`.
    Path(Path),
}

/// A single field in a record pattern.
#[derive(Debug, Clone)]
pub struct FieldPat {
    /// The field's name.
    pub name: Spanned<String>,
    /// `None` means shorthand `{ x }` which binds to a variable named `x`.
    pub pattern: Option<Spanned<Pattern>>,
}
