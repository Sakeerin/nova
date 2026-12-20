//! Lexer error types.

use nova_diagnostics::Span;
use thiserror::Error;

/// A non-fatal error produced by the lexer.
///
/// Lexing continues after any of these; all errors are collected and returned
/// alongside the token stream.
#[derive(Debug, Clone, Error)]
pub enum LexError {
    /// A string or raw string literal still open at the end of the file, and
    /// the span of its open part.
    #[error("unterminated string literal")]
    UnterminatedString(Span),

    /// A `${` still open at the end of the file, the innermost one, and its span.
    #[error("unterminated string interpolation: this `${{` has no matching `}}`")]
    UnterminatedInterpolation(Span),

    /// A `/*` with no `*/` after it, and the span from it to the end of the file.
    #[error("unterminated block comment")]
    UnterminatedBlockComment(Span),

    /// A string escape Nova does not accept: the character after the
    /// backslash, and where it was found.
    #[error("invalid escape sequence `\\{0}`")]
    InvalidEscapeSequence(char, Span),

    /// A string's Unicode escape whose braces hold no valid character code,
    /// and where it was found.
    #[error("invalid unicode escape sequence")]
    InvalidUnicodeEscape(Span),

    /// A literal the lexer could not read, and its span; raised today only for
    /// an `r` and `#`s with no `"` after them, a raw string's broken start.
    #[error("invalid numeric literal")]
    InvalidNumberLiteral(Span),

    /// A character at which no token could be read, and its span.
    #[error("unexpected character `{0}`")]
    UnexpectedCharacter(char, Span),
}

impl LexError {
    /// The span the error points at.
    pub fn span(&self) -> Span {
        match self {
            LexError::UnterminatedString(s) => *s,
            LexError::UnterminatedInterpolation(s) => *s,
            LexError::UnterminatedBlockComment(s) => *s,
            LexError::InvalidEscapeSequence(_, s) => *s,
            LexError::InvalidUnicodeEscape(s) => *s,
            LexError::InvalidNumberLiteral(s) => *s,
            LexError::UnexpectedCharacter(_, s) => *s,
        }
    }
}
