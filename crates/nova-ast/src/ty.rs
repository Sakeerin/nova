//! Type expression AST nodes.

use nova_diagnostics::Spanned;

use crate::Path;

/// A type expression.
#[derive(Debug, Clone)]
pub enum Type {
    /// A named type, possibly with generic arguments: `Vec<Int>`, `String`.
    Path {
        /// The type's name or path.
        path: Path,
        /// The generic arguments in `<…>`, in order; empty without them.
        args: Vec<Spanned<Type>>,
    },
    /// A shared reference `&T` or mutable reference `&mut T`.
    Ref {
        /// Whether it is `&mut`.
        is_mut: bool,
        /// The referenced type.
        inner: Box<Spanned<Type>>,
    },
    /// A raw pointer `*T` or `*mut T` (unsafe only).
    Ptr {
        /// Whether it is `*mut`.
        is_mut: bool,
        /// The pointed-to type.
        inner: Box<Spanned<Type>>,
    },
    /// An array / slice type `[T]`.
    Array(Box<Spanned<Type>>),
    /// A tuple type `(A, B, C)`. Empty tuple `()` is the unit type.
    Tuple(Vec<Spanned<Type>>),
    /// A function type `fn(A, B) -> C`.
    Fn {
        /// The parameters' types, in order.
        params: Vec<Spanned<Type>>,
        /// The return type; the unit type `()` when no `->` is written.
        ret: Box<Spanned<Type>>,
    },
    /// The optional sugar `T?` (equivalent to `Option<T>`).
    Optional(Box<Spanned<Type>>),
    /// A placeholder `_` that tells the compiler to infer the type.
    Infer,
}

/// A generic type parameter, e.g. `T: Display + Clone`.
#[derive(Debug, Clone)]
pub struct TypeParam {
    /// The parameter's name.
    pub name: Spanned<String>,
    /// The trait bounds after `:`, in order.
    pub bounds: Vec<Spanned<Path>>,
}
