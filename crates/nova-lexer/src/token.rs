//! The `Token` enum — every token kind in the Nova language.

/// Every token produced by the Nova lexer.
#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // --- Keywords ---
    /// The keyword `let`.
    Let,
    /// The keyword `mut`.
    Mut,
    /// The keyword `const`.
    Const,
    /// The keyword `fn`.
    Fn,
    /// The keyword `return`.
    Return,
    /// The keyword `if`.
    If,
    /// The keyword `else`.
    Else,
    /// The keyword `while`.
    While,
    /// The keyword `for`.
    For,
    /// The keyword `in`.
    In,
    /// The keyword `break`.
    Break,
    /// The keyword `continue`.
    Continue,
    /// The keyword `match`.
    Match,
    /// The keyword `type`.
    Type,
    /// The keyword `record`.
    Record,
    /// The keyword `trait`.
    Trait,
    /// The keyword `impl`.
    Impl,
    /// The keyword `import`.
    Import,
    /// The keyword `module`.
    Module,
    /// The keyword `pub`.
    Pub,
    /// The keyword `async`.
    Async,
    /// The keyword `await`.
    Await,
    /// The keyword `extern`.
    Extern,
    /// The keyword `unsafe`.
    Unsafe,
    /// The keyword `true`.
    True,
    /// The keyword `false`.
    False,
    /// The keyword `as`.
    As,
    /// The keyword `is`.
    Is,
    /// The keyword `where`.
    Where,
    /// The keyword `with`.
    With,
    /// The keyword `self`.
    SelfLower,
    /// The keyword `Self`.
    SelfUpper,

    // --- Punctuation ---
    /// The token `(`.
    LParen,
    /// The token `)`.
    RParen,
    /// The token `[`.
    LBracket,
    /// The token `]`.
    RBracket,
    /// The token `{`.
    LBrace,
    /// The token `}`, where it closes no `${…}` hole.
    RBrace,
    /// The token `,`.
    Comma,
    /// The token `;`.
    Semicolon,
    /// The token `:`.
    Colon,
    /// The token `::`.
    ColonColon,
    /// The token `->`.
    Arrow,
    /// The token `=>`.
    FatArrow,
    /// The token `.`.
    Dot,
    /// The token `..`.
    DotDot,
    /// The token `..=`.
    DotDotEq,
    /// The token `@`.
    At,
    /// The token `?`.
    Question,

    // Comparison / assignment
    /// The token `=`.
    Eq,
    /// The token `==`.
    EqEq,
    /// The token `!=`.
    BangEq,
    /// The token `<`.
    Lt,
    /// The token `<=`.
    LtEq,
    /// The token `>`.
    Gt,
    /// The token `>=`.
    GtEq,
    /// The token `&&`.
    AmpAmp,
    /// The token `||`.
    PipePipe,
    /// The token `!`.
    Bang,

    // Arithmetic
    /// The token `+`.
    Plus,
    /// The token `-`.
    Minus,
    /// The token `*`.
    Star,
    /// The token `/`.
    Slash,
    /// The token `%`.
    Percent,
    /// The token `+=`.
    PlusEq,
    /// The token `-=`.
    MinusEq,
    /// The token `*=`.
    StarEq,
    /// The token `/=`.
    SlashEq,
    /// The token `%=`.
    PercentEq,

    // Bitwise
    /// The token `&`.
    Amp,
    /// The token `|`.
    Pipe,
    /// The token `^`.
    Caret,
    /// The token `~`.
    Tilde,
    /// The token `<<`.
    LtLt,
    /// The token `>>`.
    GtGt,
    /// The token `&=`.
    AmpEq,
    /// The token `|=`.
    PipeEq,
    /// The token `^=`.
    CaretEq,
    /// The token `<<=`.
    LtLtEq,
    /// The token `>>=`.
    GtGtEq,

    // --- Literals ---
    /// An integer literal, decimal, `0x` hex, `0o` octal or `0b` binary, `_`s allowed: its value.
    Int(i64),
    /// A float literal, with a fraction or an exponent, `_`s allowed: its value.
    Float(f64),
    /// A char literal: its character, with any escape read.
    Char(char),

    // --- String tokens (state machine output) ---
    /// Opening `"` of a string literal.
    StrStart,
    /// A literal text segment inside a string.
    StrPart(String),
    /// The closing `"` of a string literal.
    StrEnd,
    /// The `${` that opens an interpolation expression.
    InterpOpen,
    /// The `}` that closes an interpolation expression.
    InterpClose,
    /// A raw string literal `r"..."` or `r#"..."#`.
    RawStr(String),

    // --- Identifiers / comments ---
    /// An identifier: its text.
    Ident(String),
    /// `/// doc comment text` (without the leading `///`).
    DocComment(String),

    // --- End of file ---
    /// The end of the file: the last token, always present.
    Eof,
}

impl Token {
    /// Human-readable description used in parse error messages.
    pub fn description(&self) -> &str {
        match self {
            Token::Let => "`let`",
            Token::Mut => "`mut`",
            Token::Const => "`const`",
            Token::Fn => "`fn`",
            Token::Return => "`return`",
            Token::If => "`if`",
            Token::Else => "`else`",
            Token::While => "`while`",
            Token::For => "`for`",
            Token::In => "`in`",
            Token::Break => "`break`",
            Token::Continue => "`continue`",
            Token::Match => "`match`",
            Token::Type => "`type`",
            Token::Record => "`record`",
            Token::Trait => "`trait`",
            Token::Impl => "`impl`",
            Token::Import => "`import`",
            Token::Module => "`module`",
            Token::Pub => "`pub`",
            Token::Async => "`async`",
            Token::Await => "`await`",
            Token::Extern => "`extern`",
            Token::Unsafe => "`unsafe`",
            Token::True => "`true`",
            Token::False => "`false`",
            Token::As => "`as`",
            Token::Is => "`is`",
            Token::Where => "`where`",
            Token::With => "`with`",
            Token::SelfLower => "`self`",
            Token::SelfUpper => "`Self`",
            Token::LParen => "`(`",
            Token::RParen => "`)`",
            Token::LBracket => "`[`",
            Token::RBracket => "`]`",
            Token::LBrace => "`{`",
            Token::RBrace => "`}`",
            Token::Comma => "`,`",
            Token::Semicolon => "`;`",
            Token::Colon => "`:`",
            Token::ColonColon => "`::`",
            Token::Arrow => "`->`",
            Token::FatArrow => "`=>`",
            Token::Dot => "`.`",
            Token::DotDot => "`..`",
            Token::DotDotEq => "`..=`",
            Token::At => "`@`",
            Token::Question => "`?`",
            Token::Eq => "`=`",
            Token::EqEq => "`==`",
            Token::BangEq => "`!=`",
            Token::Lt => "`<`",
            Token::LtEq => "`<=`",
            Token::Gt => "`>`",
            Token::GtEq => "`>=`",
            Token::AmpAmp => "`&&`",
            Token::PipePipe => "`||`",
            Token::Bang => "`!`",
            Token::Plus => "`+`",
            Token::Minus => "`-`",
            Token::Star => "`*`",
            Token::Slash => "`/`",
            Token::Percent => "`%`",
            Token::PlusEq => "`+=`",
            Token::MinusEq => "`-=`",
            Token::StarEq => "`*=`",
            Token::SlashEq => "`/=`",
            Token::PercentEq => "`%=`",
            Token::Amp => "`&`",
            Token::Pipe => "`|`",
            Token::Caret => "`^`",
            Token::Tilde => "`~`",
            Token::LtLt => "`<<`",
            Token::GtGt => "`>>`",
            Token::AmpEq => "`&=`",
            Token::PipeEq => "`|=`",
            Token::CaretEq => "`^=`",
            Token::LtLtEq => "`<<=`",
            Token::GtGtEq => "`>>=`",
            Token::Int(_) => "integer literal",
            Token::Float(_) => "float literal",
            Token::Char(_) => "char literal",
            Token::StrStart => "`\"`",
            Token::StrPart(_) => "string segment",
            Token::StrEnd => "`\"`",
            Token::InterpOpen => "`${`",
            Token::InterpClose => "`}`",
            Token::RawStr(_) => "raw string literal",
            Token::Ident(_) => "identifier",
            Token::DocComment(_) => "doc comment",
            Token::Eof => "end of file",
        }
    }
}
