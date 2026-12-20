//! Expression AST nodes.

use nova_diagnostics::Spanned;

use crate::{item::Param, pattern::Pattern, ty::Type, Block, Path};

/// An expression.
#[derive(Debug, Clone)]
pub enum Expr {
    /// A literal.
    Lit(Literal),
    /// A name or a path, as `x` or `Shape::Circle`.
    Path(Path),
    /// A tuple `(a, b)`: its elements, in order.
    Tuple(Vec<Spanned<Expr>>),
    /// An array literal `[a, b, c]`: its elements, in order.
    Array(Vec<Spanned<Expr>>),
    /// `[init; n]` — an `n`-slot array whose every slot is `init`, with both
    /// `init` and `n` evaluated once at runtime.
    ///
    /// `init` is **not** copied per slot: it is evaluated a single time and that
    /// one value goes into every slot, so for a heap element type all `n` slots
    /// refer to the same object (`[Cell { n: 0 }; 3]` is one `Cell` seen three
    /// times, and `a[0].n = 42` shows through `a[1]` and `a[2]`). Nova has
    /// reference semantics throughout and no `Copy`, so there is no per-slot
    /// clone to perform.
    ArrayRepeat {
        /// The value every slot holds.
        init: Box<Spanned<Expr>>,
        /// The number of slots.
        len: Box<Spanned<Expr>>,
    },
    /// A block `{ … }`.
    Block(Block),

    /// An `if` expression.
    If {
        /// The condition.
        cond: Box<Spanned<Expr>>,
        /// The block run when the condition is true.
        then: Box<Spanned<Block>>,
        /// The `else` branch, if any: an `Expr::Block`, or an `Expr::If` for `else if`.
        else_: Option<Box<Spanned<Expr>>>,
    },

    /// A `match` expression.
    Match {
        /// The value matched on.
        scrutinee: Box<Spanned<Expr>>,
        /// The arms, in order.
        arms: Vec<MatchArm>,
    },

    /// A `while` loop.
    While {
        /// The condition, checked before each iteration.
        cond: Box<Spanned<Expr>>,
        /// The loop's body.
        body: Box<Spanned<Block>>,
    },

    /// A `for` loop: `for pattern in iter { body }`.
    For {
        /// The pattern each element binds.
        pattern: Spanned<Pattern>,
        /// The value iterated over.
        iter: Box<Spanned<Expr>>,
        /// The loop's body.
        body: Box<Spanned<Block>>,
    },

    /// A range expression `lo..hi` (exclusive) or `lo..=hi` (inclusive).
    /// Phase 1 supports these only as the iterable of a `for` loop.
    Range {
        /// The start.
        lo: Box<Spanned<Expr>>,
        /// The end.
        hi: Box<Spanned<Expr>>,
        /// Whether it is `..=`, which includes `hi`.
        inclusive: bool,
    },

    /// `return`, with its value if one follows.
    Return(Option<Box<Spanned<Expr>>>),
    /// `break`, with its value if one follows.
    Break(Option<Box<Spanned<Expr>>>),
    /// `continue`.
    Continue,

    /// A closure `|params| body`, or `|params| -> T body`.
    Closure {
        /// The parameters, in order; one written without a type has `Type::Infer`.
        params: Vec<Param>,
        /// The return type after `->`, if written.
        ret: Option<Spanned<Type>>,
        /// The body.
        body: Box<Spanned<Expr>>,
    },

    /// A record literal: `Point { x: 1, y: 2 }`.
    Record {
        /// The record's path.
        path: Path,
        /// The fields it gives, in order.
        fields: Vec<FieldInit>,
        /// `..base` spread
        base: Option<Box<Spanned<Expr>>>,
    },

    /// A binary operation: `lhs op rhs`.
    Binary {
        /// The operator.
        op: BinOp,
        /// The left operand.
        lhs: Box<Spanned<Expr>>,
        /// The right operand.
        rhs: Box<Spanned<Expr>>,
    },

    /// A prefix operation: `op expr`.
    Unary {
        /// The operator.
        op: UnOp,
        /// The operand.
        expr: Box<Spanned<Expr>>,
    },

    /// A call `callee(args)`; a method call `a.f(x)` is one whose callee is an `Expr::Field`.
    Call {
        /// The expression called.
        callee: Box<Spanned<Expr>>,
        /// The arguments, in order.
        args: Vec<Spanned<Expr>>,
    },

    /// An index `target[index]`.
    Index {
        /// The value indexed.
        target: Box<Spanned<Expr>>,
        /// The index.
        index: Box<Spanned<Expr>>,
    },

    /// A field access `target.field`, or a tuple index `target.0`.
    Field {
        /// The value whose field is read.
        target: Box<Spanned<Expr>>,
        /// The field's name or a tuple index's decimal value; empty after an unfinished `target.`.
        field: Spanned<String>,
    },

    /// `expr?` — the try / error-propagation operator.
    Try(Box<Spanned<Expr>>),

    /// `expr.await`.
    Await(Box<Spanned<Expr>>),

    /// `expr as Type`.
    Cast {
        /// The value cast.
        expr: Box<Spanned<Expr>>,
        /// The type it is cast to.
        ty: Spanned<Type>,
    },

    /// `lhs = rhs`, `lhs += rhs`, etc.
    Assign {
        /// Which assignment: `=`, or a compound one such as `+=`.
        op: AssignOp,
        /// The place assigned to.
        lhs: Box<Spanned<Expr>>,
        /// The value assigned.
        rhs: Box<Spanned<Expr>>,
    },

    /// A string with interpolated expressions: `"Hello, ${name}!"`.
    StringInterp(Vec<StringPart>),

    /// `view { … }`: a tree of elements, text and views, which the type
    /// checker desugars into `std/ui`'s calls (RFC 0001). It holds the
    /// children as written; the type checker requires exactly one.
    View(Vec<Spanned<ViewNode>>),
}

/// A child of `view { … }` (RFC 0001).
#[derive(Debug, Clone)]
pub enum ViewNode {
    /// `name(args) { children }`: an element, built by the function `name`.
    /// `children` is `None` when no trailing block follows.
    Element {
        /// The name of the function that builds the element.
        name: Spanned<String>,
        /// The arguments in its parentheses, in order.
        args: Vec<ViewArg>,
        /// The children in its trailing block, or `None` without one.
        children: Option<Vec<Spanned<ViewNode>>>,
    },
    /// Any other child: `text(e)`, or an expression whose value is a `View`.
    Expr(Spanned<Expr>),
}

/// An argument of an element in `view { … }`.
#[derive(Debug, Clone)]
pub enum ViewArg {
    /// `name: value`, an attribute, a property or an event's handler.
    Named {
        /// The name before the `:`.
        name: Spanned<String>,
        /// The value after the `:`.
        value: Spanned<Expr>,
    },
    /// An `Attr` expression, used as it is.
    Positional(Spanned<Expr>),
}

/// A segment of a string-interpolation expression.
#[derive(Debug, Clone)]
pub enum StringPart {
    /// Literal text, its escapes read.
    Lit(String),
    /// The expression of a `${…}` hole.
    Expr(Spanned<Expr>),
}

/// A scalar literal value.
#[derive(Debug, Clone)]
pub enum Literal {
    /// An integer literal: its value.
    Int(i64),
    /// A float literal: its value.
    Float(f64),
    /// A string literal's text: a raw string's, or a plain string's in a pattern
    /// (elsewhere a plain string is an `Expr::StringInterp`).
    Str(String),
    /// A char literal: its character, with any escape read.
    Char(char),
    /// `true` or `false`.
    Bool(bool),
}

/// A single arm in a `match` expression.
#[derive(Debug, Clone)]
pub struct MatchArm {
    /// The pattern the value is matched against.
    pub pattern: Spanned<Pattern>,
    /// The `if` guard after the pattern, if any.
    pub guard: Option<Spanned<Expr>>,
    /// The expression after `=>`.
    pub body: Spanned<Expr>,
}

/// Field initialiser in a record literal: `point { x: 1.0, y: 2.0 }`.
#[derive(Debug, Clone)]
pub struct FieldInit {
    /// The field's name.
    pub name: Spanned<String>,
    /// `None` for shorthand `{ x }` (equivalent to `{ x: x }`).
    pub value: Option<Spanned<Expr>>,
}

/// Binary operators in order of precedence (low → high, mirroring the spec table).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    /// `||`, logical or.
    Or, // ||
    /// `&&`, logical and.
    And, // &&
    /// `==`, equal.
    Eq, // ==
    /// `!=`, not equal.
    Ne, // !=
    /// `<`, less than.
    Lt, // <
    /// `<=`, less than or equal.
    Le, // <=
    /// `>`, greater than.
    Gt, // >
    /// `>=`, greater than or equal.
    Ge, // >=
    /// `|`, bitwise or.
    BitOr, // |
    /// `^`, bitwise exclusive or.
    BitXor, // ^
    /// `&`, bitwise and.
    BitAnd, // &
    /// `<<`, shift left.
    Shl, // <<
    /// `>>`, shift right.
    Shr, // >>
    /// `+`, addition.
    Add, // +
    /// `-`, subtraction.
    Sub, // -
    /// `*`, multiplication.
    Mul, // *
    /// `/`, division.
    Div, // /
    /// `%`, remainder.
    Rem, // %
}

/// Unary (prefix) operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnOp {
    /// `-`, negation.
    Neg, // -
    /// `!`, logical not.
    Not, // !
    /// `~`, bitwise not.
    BitNot, // ~
    /// `&`, a shared reference; parsed, but `nova-typeck` reports `E0900`
    /// for it.
    Ref, // &
    /// `&mut`, a mutable reference; parsed, but `nova-typeck` reports
    /// `E0900` for it.
    RefMut, // &mut
    /// `*`, a dereference; parsed, but `nova-typeck` reports `E0900` for it.
    Deref, // *
}

/// Assignment operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssignOp {
    /// `=`.
    Assign,
    /// `+=`.
    AddAssign,
    /// `-=`.
    SubAssign,
    /// `*=`.
    MulAssign,
    /// `/=`.
    DivAssign,
    /// `%=`.
    RemAssign,
    /// `|=`.
    BitOrAssign,
    /// `&=`.
    BitAndAssign,
    /// `^=`.
    BitXorAssign,
    /// `<<=`.
    ShlAssign,
    /// `>>=`.
    ShrAssign,
}
