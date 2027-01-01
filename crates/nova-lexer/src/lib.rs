//! Lexer for the Nova programming language.
//!
//! Converts Nova source text into [`Tokens`]: the tokens, each marked with
//! whether a line break comes before it. Uses `logos` for
//! the core token recognition and a hand-written state machine wrapper for
//! string interpolation (`"Hello, ${name}!"`).
//!
//! An interpolation hole is lexed *inline* — its tokens go straight into the
//! one stream, bracketed by `InterpOpen`/`InterpClose` — rather than being
//! captured as a span and re-lexed. The hole therefore ends at the `}` that
//! matches its `${`, which the lexer tracks with a per-hole brace counter so
//! that `"${f(R { v: 1 })}"` works.
//!
//! # Usage
//!
//! ```
//! use nova_diagnostics::{FileDb, FileId};
//! use nova_lexer::lex;
//!
//! let mut db = FileDb::new();
//! let file = db.add("<test>", r#"fn main() { println("hi") }"#);
//! let (tokens, errors) = lex(r#"fn main() { println("hi") }"#, file);
//! assert!(errors.is_empty());
//! ```

// No `unsafe` in this crate (docs/security/unsafe.md).
#![forbid(unsafe_code)]
// Every public item has a doc comment (ADR 0070).
#![deny(missing_docs)]

mod dump;
mod error;
mod token;
mod tokens;

pub use dump::dump_tokens;
pub use error::LexError;
pub use token::Token;
pub use tokens::Tokens;

/// Every keyword, in the order the lexer declares its tokens: the words
/// completion offers, and the extension's grammar colours (spec
/// `docs/superpowers/specs/2026-10-08-phase-3-2-lsp-core-design.md` §4.3,
/// §7.4). `tests/keywords.rs` keeps it equal to the lexer's alphabetic
/// tokens.
pub const KEYWORDS: [&str; 32] = [
    "let", "mut", "const", "fn", "return", "if", "else", "while", "for", "in", "break", "continue",
    "match", "type", "record", "trait", "impl", "import", "module", "pub", "async", "await",
    "extern", "unsafe", "true", "false", "as", "is", "where", "with", "self", "Self",
];

use nova_diagnostics::{FileId, Span, Spanned};

/// Lex `source` and return all tokens and any errors encountered.
///
/// Errors are non-fatal: the lexer continues after a bad character and collects
/// all errors in the returned `Vec`.
pub fn lex(source: &str, file: FileId) -> (Tokens, Vec<LexError>) {
    let mut lexer = Lexer::new(source, file);
    let (tokens, errors) = lexer.tokenize();
    (Tokens::marked(tokens, source), errors)
}

/// [`lex`], plus every comment it skipped, in source order: what the
/// formatter needs to keep them (spec
/// `docs/superpowers/specs/2026-10-07-phase-3-1-formatter-design.md` §3.1).
/// The tokens and errors are exactly `lex`'s.
pub fn lex_with_comments(source: &str, file: FileId) -> (Tokens, Vec<Comment>, Vec<LexError>) {
    let mut lexer = Lexer::new(source, file);
    let (tokens, errors) = lexer.tokenize();
    (Tokens::marked(tokens, source), lexer.comments, errors)
}

/// A comment the lexer skipped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Comment {
    /// Whether it is a line or a block comment.
    pub kind: CommentKind,
    /// From `//` to the end of its line, without the line break, which is a
    /// `\n`, a `\r\n` or a lone `\r`; or from `/*` through `*/`.
    pub span: Span,
}

/// Which kind of comment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommentKind {
    /// `// …`, including `//// …`.
    Line,
    /// `/* … */`, which does not nest.
    Block,
}

/// One open `${…}` interpolation hole.
struct InterpFrame {
    /// Byte offset of the `$` in the `${` that opened this hole, for the
    /// unterminated-hole diagnostic.
    open: usize,
    /// How many `{` opened *inside* this hole are still unmatched. A `}` only
    /// ends the hole once this reaches zero.
    braces: usize,
}

/// Stateful lexer that wraps the `logos`-generated token recognizer and adds
/// string-interpolation tracking.
pub struct Lexer<'src> {
    source: &'src str,
    file: FileId,
    // Current byte position in source.
    pos: usize,
    // Open `${...}` holes, innermost last. Each frame counts its own unmatched
    // `{` so a hole ends at the `}` matching its `${`, not at the first `}`.
    interp: Vec<InterpFrame>,
    // Whether we are currently inside a string literal (between delimiters).
    in_string: bool,
    // Every comment skipped so far, in source order.
    comments: Vec<Comment>,
    // Every error so far, in source order but for two: an unterminated
    // hole, which `tokenize` gives at the end, and a lone `\r` inside an
    // unterminated block comment, which comes before the comment's own.
    errors: Vec<LexError>,
    // Whether the file's one error for a lone `\r` has been given.
    cr_told: bool,
}

impl<'src> Lexer<'src> {
    /// A lexer at the start of `source`, the text of the file `file`.
    pub fn new(source: &'src str, file: FileId) -> Self {
        Self {
            source,
            file,
            pos: 0,
            interp: Vec::new(),
            in_string: false,
            comments: Vec::new(),
            errors: Vec::new(),
            cr_told: false,
        }
    }

    /// Lex the rest of the source: its tokens in order, `Token::Eof` last, and
    /// every error met, none of which stops it.
    pub fn tokenize(&mut self) -> (Vec<Spanned<Token>>, Vec<LexError>) {
        let mut tokens = Vec::new();

        while self.pos < self.source.len() {
            match self.next_token() {
                Ok(Some(tok)) => tokens.push(tok),
                Ok(None) => {}
                Err(e) => self.errors.push(e),
            }
        }

        // A hole still open at EOF never found its `}`. Report the innermost
        // one — the first the author has to close — rather than letting the
        // parser guess at a stream that just stops mid-expression.
        if let Some(frame) = self.interp.last() {
            let end = (frame.open + 2).min(self.source.len());
            let span = self.span(frame.open, end);
            self.errors.push(LexError::UnterminatedInterpolation(span));
        }

        let mut tokens = self.split_tuple_indexes(tokens);
        tokens.push(Spanned::new(
            Token::Eof,
            Span::point(self.source.len() as u32, self.file),
        ));

        (tokens, std::mem::take(&mut self.errors))
    }

    /// After a `.`, a float whose text is digits, `.`, digits becomes an
    /// integer, a `.` and an integer, so `t.1.0` reads as `(t.1).0` and
    /// `t.0.1.2` chains (spec
    /// `docs/superpowers/specs/2026-10-26-phase-5-0-the-language-and-std-a-compiler-needs-design.md`
    /// §4.2). It splits by the source text, not the value, so `t.1.10` is
    /// `(t.1).10`. A `..` or any other token before it, an `_`, an exponent,
    /// or a part too large for an integer leaves the float as it is.
    fn split_tuple_indexes(&self, tokens: Vec<Spanned<Token>>) -> Vec<Spanned<Token>> {
        let mut out: Vec<Spanned<Token>> = Vec::with_capacity(tokens.len());
        for tok in tokens {
            let after_dot = matches!(out.last(), Some(prev) if prev.value == Token::Dot);
            if let (true, Token::Float(_)) = (after_dot, &tok.value) {
                let (start, end) = (tok.span.start as usize, tok.span.end as usize);
                let text = self.source.get(start..end).unwrap_or("");
                if let Some((int, frac)) = text.split_once('.') {
                    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
                    if let (true, true, Ok(a), Ok(b)) = (
                        digits(int),
                        digits(frac),
                        int.parse::<i64>(),
                        frac.parse::<i64>(),
                    ) {
                        let dot = start + int.len();
                        out.push(Spanned::new(Token::Int(a), self.span(start, dot)));
                        out.push(Spanned::new(Token::Dot, self.span(dot, dot + 1)));
                        out.push(Spanned::new(Token::Int(b), self.span(dot + 1, end)));
                        continue;
                    }
                }
            }
            out.push(tok);
        }
        out
    }

    fn span(&self, start: usize, end: usize) -> Span {
        Span::new(start as u32, end as u32, self.file)
    }

    /// The `\r` at `at`, outside a string's text: an error, the file's first
    /// alone, unless a `\n` follows it.
    fn carriage_return(&mut self, at: usize) {
        if !self.cr_told && self.source.as_bytes().get(at + 1) != Some(&b'\n') {
            self.cr_told = true;
            let span = self.span(at, at + 1);
            self.errors.push(LexError::LoneCarriageReturn(span));
        }
    }

    /// Advance past whitespace, `//` line comments, and `/* */` block
    /// comments, recording each comment. A line comment ends at a `\r` as at a
    /// `\n`, so that a lone one hides nothing. A `///` doc comment, exactly three
    /// slashes, is *not* trivia: it is left for the tokenizer to emit as a
    /// `DocComment`. Four or more slashes make a plain comment, as in Rust. A
    /// `/*` with no `*/` before the end of the file is an error (10-LEXER.md
    /// §6).
    fn skip_trivia(&mut self) -> Result<(), LexError> {
        let b = self.source.as_bytes();
        loop {
            while self.pos < b.len() {
                match b[self.pos] {
                    b' ' | b'\t' | b'\n' => self.pos += 1,
                    b'\r' => {
                        self.carriage_return(self.pos);
                        self.pos += 1;
                    }
                    _ => break,
                }
            }
            if self.pos + 1 < b.len() && b[self.pos] == b'/' && b[self.pos + 1] == b'/' {
                let doc = b.get(self.pos + 2) == Some(&b'/') && b.get(self.pos + 3) != Some(&b'/');
                if doc {
                    break;
                }
                let start = self.pos;
                let text = &b[start..];
                let end = text.iter().position(|&c| c == b'\n' || c == b'\r');
                self.pos += end.unwrap_or(text.len());
                self.comments.push(Comment {
                    kind: CommentKind::Line,
                    span: self.span(start, self.pos),
                });
                continue;
            }
            if self.pos + 1 < b.len() && b[self.pos] == b'/' && b[self.pos + 1] == b'*' {
                let start = self.pos;
                self.pos += 2;
                while self.pos + 1 < b.len() && !(b[self.pos] == b'*' && b[self.pos + 1] == b'/') {
                    if b[self.pos] == b'\r' {
                        self.carriage_return(self.pos);
                    }
                    self.pos += 1;
                }
                if self.pos + 1 >= b.len() {
                    self.pos = b.len();
                    return Err(LexError::UnterminatedBlockComment(
                        self.span(start, b.len()),
                    ));
                }
                self.pos += 2;
                self.comments.push(Comment {
                    kind: CommentKind::Block,
                    span: self.span(start, self.pos),
                });
                continue;
            }
            break;
        }
        Ok(())
    }

    fn next_token(&mut self) -> Result<Option<Spanned<Token>>, LexError> {
        // Inside a string (including resuming after `${expr}`) whitespace is
        // significant — dispatch to string-content lexing before any skipping.
        if self.in_string {
            if self.pos >= self.source.len() {
                return Ok(None);
            }
            return self.lex_string_content();
        }

        // Skip whitespace and comments together. Comments must be stripped
        // here (not only inside `lex_logos`) because string and raw-string
        // literals are detected before `lex_logos`; a comment sitting right
        // before a `"`/`r"` would otherwise misdirect the dispatch.
        self.skip_trivia()?;

        if self.pos >= self.source.len() {
            return Ok(None);
        }

        // String literal handling
        if self.source.as_bytes()[self.pos] == b'"' {
            return self.lex_string_start();
        }

        // Check for raw strings
        if self.pos + 1 < self.source.len()
            && self.source.as_bytes()[self.pos] == b'r'
            && (self.source.as_bytes()[self.pos + 1] == b'"'
                || self.source.as_bytes()[self.pos + 1] == b'#')
        {
            return self.lex_raw_string();
        }

        // Use the logos-generated lexer for everything else
        self.lex_logos()
    }

    fn lex_string_start(&mut self) -> Result<Option<Spanned<Token>>, LexError> {
        let start = self.pos;
        self.pos += 1; // skip opening `"`
        self.in_string = true;
        // Emit StrStart, then lex content on next call
        Ok(Some(Spanned::new(
            Token::StrStart,
            self.span(start, self.pos),
        )))
    }

    fn lex_string_content(&mut self) -> Result<Option<Spanned<Token>>, LexError> {
        let src = self.source.as_bytes();
        let start = self.pos;

        // Check for end of string
        if src[self.pos] == b'"' {
            self.pos += 1;
            self.in_string = false;
            return Ok(Some(Spanned::new(
                Token::StrEnd,
                self.span(start, self.pos),
            )));
        }

        // Check for interpolation open `${`
        if self.pos + 1 < src.len() && src[self.pos] == b'$' && src[self.pos + 1] == b'{' {
            self.pos += 2;
            self.in_string = false; // switch to expression mode
            self.interp.push(InterpFrame {
                open: start,
                braces: 0,
            });
            return Ok(Some(Spanned::new(
                Token::InterpOpen,
                self.span(start, self.pos),
            )));
        }

        // Collect a string segment
        let mut buf = String::new();
        while self.pos < src.len() && src[self.pos] != b'"' {
            // Check for interpolation
            if self.pos + 1 < src.len() && src[self.pos] == b'$' && src[self.pos + 1] == b'{' {
                break;
            }
            // Handle escape sequences
            if src[self.pos] == b'\\' {
                self.pos += 1;
                if self.pos >= src.len() {
                    return Err(LexError::UnterminatedString(self.span(start, self.pos)));
                }
                match src[self.pos] {
                    b'n' => {
                        buf.push('\n');
                        self.pos += 1;
                    }
                    b't' => {
                        buf.push('\t');
                        self.pos += 1;
                    }
                    b'r' => {
                        buf.push('\r');
                        self.pos += 1;
                    }
                    b'"' => {
                        buf.push('"');
                        self.pos += 1;
                    }
                    b'\\' => {
                        buf.push('\\');
                        self.pos += 1;
                    }
                    b'0' => {
                        buf.push('\0');
                        self.pos += 1;
                    }
                    b'u' => {
                        self.pos += 1;
                        if self.pos < src.len() && src[self.pos] == b'{' {
                            self.pos += 1;
                            let hex_start = self.pos;
                            while self.pos < src.len() && src[self.pos] != b'}' {
                                self.pos += 1;
                            }
                            let hex = &self.source[hex_start..self.pos];
                            if self.pos < src.len() {
                                self.pos += 1;
                            } // skip `}`
                              // `from_str_radix` alone takes a `+` before them.
                            let code = if hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                                u32::from_str_radix(hex, 16).ok()
                            } else {
                                None
                            };
                            match code.and_then(char::from_u32) {
                                Some(c) => buf.push(c),
                                None => {
                                    return Err(LexError::InvalidUnicodeEscape(
                                        self.span(start, self.pos),
                                    ))
                                }
                            }
                        } else {
                            return Err(LexError::InvalidEscapeSequence(
                                'u',
                                self.span(start, self.pos),
                            ));
                        }
                    }
                    c => {
                        return Err(LexError::InvalidEscapeSequence(
                            c as char,
                            self.span(start, self.pos),
                        ));
                    }
                }
            } else {
                // Safety: valid UTF-8 since source is &str
                let ch_len = utf8_char_width(src[self.pos]);
                let slice = &self.source[self.pos..self.pos + ch_len];
                buf.push_str(slice);
                self.pos += ch_len;
            }
        }

        if self.pos >= src.len() && !buf.is_empty() {
            return Err(LexError::UnterminatedString(self.span(start, self.pos)));
        }

        let end = self.pos;
        Ok(Some(Spanned::new(
            Token::StrPart(buf),
            self.span(start, end),
        )))
    }

    fn lex_raw_string(&mut self) -> Result<Option<Spanned<Token>>, LexError> {
        let start = self.pos;
        self.pos += 1; // skip `r`
        let mut hash_count = 0usize;
        let src = self.source.as_bytes();

        while self.pos < src.len() && src[self.pos] == b'#' {
            hash_count += 1;
            self.pos += 1;
        }

        if self.pos >= src.len() || src[self.pos] != b'"' {
            return Err(LexError::InvalidRawString(self.span(start, self.pos)));
        }
        self.pos += 1; // skip `"`

        let mut content = String::new();
        loop {
            if self.pos >= src.len() {
                return Err(LexError::UnterminatedString(self.span(start, self.pos)));
            }
            if src[self.pos] == b'"' {
                // Check for matching `"###...`
                let mut end_hashes = 0;
                let mut look = self.pos + 1;
                while look < src.len() && src[look] == b'#' && end_hashes < hash_count {
                    end_hashes += 1;
                    look += 1;
                }
                if end_hashes == hash_count {
                    self.pos = look;
                    break;
                }
            }
            let ch_len = utf8_char_width(src[self.pos]);
            content.push_str(&self.source[self.pos..self.pos + ch_len]);
            self.pos += ch_len;
        }

        Ok(Some(Spanned::new(
            Token::RawStr(content),
            self.span(start, self.pos),
        )))
    }

    /// A number, `tok`, was read from `start` to the cursor. A letter, a digit
    /// or a `_` straight after it is part of no number: the error is over the
    /// whole run, and so is the token, so the parser gives no second one. So
    /// it is over a number past its type's range, which `too_large` says: of
    /// the two errors, the first alone.
    fn number(&mut self, tok: Token, start: usize, too_large: bool) -> Spanned<Token> {
        let b = self.source.as_bytes();
        let end = self.pos;
        while self.pos < b.len() && (b[self.pos].is_ascii_alphanumeric() || b[self.pos] == b'_') {
            self.pos += 1;
        }
        let span = self.span(start, self.pos);
        if self.pos > end || too_large {
            let text = self.source[start..self.pos].to_owned();
            self.errors.push(if self.pos > end {
                LexError::InvalidNumberLiteral(text, span)
            } else if matches!(tok, Token::Float(_)) {
                LexError::FloatTooLarge(text, span)
            } else {
                LexError::IntTooLarge(text, span)
            });
        }
        Spanned::new(tok, span)
    }

    /// Decide what a `}` means. It closes the innermost `${…}` hole only when
    /// that hole has no unmatched `{` of its own; otherwise it is the ordinary
    /// `RBrace` closing one of those (a record literal, a block, …).
    ///
    /// `}` inside a nested string/raw string/char literal never reaches here:
    /// those are recognised before `lex_logos` runs, so their braces are text.
    fn maybe_close_interp(&mut self, start: usize) -> Spanned<Token> {
        let span = self.span(start, self.pos);
        match self.interp.last_mut() {
            Some(frame) if frame.braces > 0 => {
                frame.braces -= 1;
                Spanned::new(Token::RBrace, span)
            }
            Some(_) => {
                self.interp.pop();
                self.in_string = true;
                Spanned::new(Token::InterpClose, span)
            }
            None => Spanned::new(Token::RBrace, span),
        }
    }

    fn lex_logos(&mut self) -> Result<Option<Spanned<Token>>, LexError> {
        use logos::Logos;
        // We run logos on the remaining slice.
        let remaining = &self.source[self.pos..];
        let mut lex = RawToken::lexer(remaining);

        match lex.next() {
            None => {
                self.pos = self.source.len();
                Ok(None)
            }
            Some(Ok(raw)) => {
                // `lex.span()` is relative to `remaining` and excludes any
                // trivia logos skipped (comments, whitespace), so the token
                // may not start at `self.pos`. Account for the skipped
                // prefix, otherwise `pos` drifts into the comment text.
                let tok_span = lex.span();
                let tok_start = self.pos + tok_span.start;
                self.pos += tok_span.end;

                // Braces are the one pair that interacts with interpolation:
                // a `{` opened inside a hole has to be matched before that
                // hole's own `}` is reached.
                match raw {
                    RawToken::LBrace => {
                        if let Some(frame) = self.interp.last_mut() {
                            frame.braces += 1;
                        }
                    }
                    RawToken::RBrace => return Ok(Some(self.maybe_close_interp(tok_start))),
                    RawToken::Int(n) => {
                        return Ok(Some(self.number(Token::Int(n), tok_start, false)));
                    }
                    RawToken::Float(f) => {
                        let tok = Token::Float(f);
                        return Ok(Some(self.number(tok, tok_start, f.is_infinite())));
                    }
                    // `///[^\n\r]*`, and the `\r` of a `\r\n` after it.
                    RawToken::DocComment if remaining[tok_span.end..].starts_with("\r\n") => {
                        self.pos += 1;
                    }
                    _ => {}
                }

                let tok = raw_to_token(raw, lex.slice());
                Ok(Some(Spanned::new(tok, self.span(tok_start, self.pos))))
            }
            Some(Err(())) => {
                // Skip any trivia before the offending character so the
                // error span points at the character itself.
                let err_offset = lex.span().start;
                if remaining.as_bytes()[err_offset].is_ascii_digit() {
                    // An integer matched whole, and its callback refused it:
                    // it is past `Int`'s range.
                    let start = self.pos + err_offset;
                    self.pos += lex.span().end;
                    return Ok(Some(self.number(Token::Int(i64::MAX), start, true)));
                }
                let ch = remaining[err_offset..].chars().next().unwrap_or('?');
                let err_start = self.pos + err_offset;
                self.pos = err_start + ch.len_utf8();
                Err(LexError::UnexpectedCharacter(
                    ch,
                    self.span(err_start, self.pos),
                ))
            }
        }
    }
}

fn utf8_char_width(b: u8) -> usize {
    match b {
        0x00..=0x7F => 1,
        0xC0..=0xDF => 2,
        0xE0..=0xEF => 3,
        0xF0..=0xFF => 4,
        _ => 1,
    }
}

/// Convert a `RawToken` (logos output) into a `Token`.
fn raw_to_token(raw: RawToken, slice: &str) -> Token {
    match raw {
        RawToken::Let => Token::Let,
        RawToken::Mut => Token::Mut,
        RawToken::Const => Token::Const,
        RawToken::Fn => Token::Fn,
        RawToken::Return => Token::Return,
        RawToken::If => Token::If,
        RawToken::Else => Token::Else,
        RawToken::While => Token::While,
        RawToken::For => Token::For,
        RawToken::In => Token::In,
        RawToken::Break => Token::Break,
        RawToken::Continue => Token::Continue,
        RawToken::Match => Token::Match,
        RawToken::Type => Token::Type,
        RawToken::Record => Token::Record,
        RawToken::Trait => Token::Trait,
        RawToken::Impl => Token::Impl,
        RawToken::Import => Token::Import,
        RawToken::Module => Token::Module,
        RawToken::Pub => Token::Pub,
        RawToken::Async => Token::Async,
        RawToken::Await => Token::Await,
        RawToken::Extern => Token::Extern,
        RawToken::Unsafe => Token::Unsafe,
        RawToken::True => Token::True,
        RawToken::False => Token::False,
        RawToken::As => Token::As,
        RawToken::Is => Token::Is,
        RawToken::Where => Token::Where,
        RawToken::With => Token::With,
        RawToken::SelfLower => Token::SelfLower,
        RawToken::SelfUpper => Token::SelfUpper,
        RawToken::LParen => Token::LParen,
        RawToken::RParen => Token::RParen,
        RawToken::LBracket => Token::LBracket,
        RawToken::RBracket => Token::RBracket,
        RawToken::LBrace => Token::LBrace,
        RawToken::RBrace => Token::RBrace, // handled before this function for interp
        RawToken::Comma => Token::Comma,
        RawToken::Semicolon => Token::Semicolon,
        RawToken::Colon => Token::Colon,
        RawToken::ColonColon => Token::ColonColon,
        RawToken::Arrow => Token::Arrow,
        RawToken::FatArrow => Token::FatArrow,
        RawToken::Dot => Token::Dot,
        RawToken::DotDot => Token::DotDot,
        RawToken::DotDotEq => Token::DotDotEq,
        RawToken::At => Token::At,
        RawToken::Question => Token::Question,
        RawToken::Eq => Token::Eq,
        RawToken::EqEq => Token::EqEq,
        RawToken::BangEq => Token::BangEq,
        RawToken::Lt => Token::Lt,
        RawToken::LtEq => Token::LtEq,
        RawToken::Gt => Token::Gt,
        RawToken::GtEq => Token::GtEq,
        RawToken::AmpAmp => Token::AmpAmp,
        RawToken::PipePipe => Token::PipePipe,
        RawToken::Bang => Token::Bang,
        RawToken::Plus => Token::Plus,
        RawToken::Minus => Token::Minus,
        RawToken::Star => Token::Star,
        RawToken::Slash => Token::Slash,
        RawToken::Percent => Token::Percent,
        RawToken::PlusEq => Token::PlusEq,
        RawToken::MinusEq => Token::MinusEq,
        RawToken::StarEq => Token::StarEq,
        RawToken::SlashEq => Token::SlashEq,
        RawToken::PercentEq => Token::PercentEq,
        RawToken::Amp => Token::Amp,
        RawToken::Pipe => Token::Pipe,
        RawToken::Caret => Token::Caret,
        RawToken::Tilde => Token::Tilde,
        RawToken::LtLt => Token::LtLt,
        RawToken::GtGt => Token::GtGt,
        RawToken::AmpEq => Token::AmpEq,
        RawToken::PipeEq => Token::PipeEq,
        RawToken::CaretEq => Token::CaretEq,
        RawToken::LtLtEq => Token::LtLtEq,
        RawToken::GtGtEq => Token::GtGtEq,
        RawToken::Float(f) => Token::Float(f),
        RawToken::Int(n) => Token::Int(n),
        RawToken::Char(c) => Token::Char(c),
        // Leading whitespace kept, so indentation inside a doc's Markdown
        // survives; trailing whitespace, `\r` included, dropped (spec §3.2).
        RawToken::DocComment => Token::DocComment(slice[3..].trim_end().to_owned()),
        RawToken::Ident => Token::Ident(slice.to_owned()),
    }
}

// ---------------------------------------------------------------------------
// logos token enum (internal)
// ---------------------------------------------------------------------------

#[derive(logos::Logos, Debug, Clone, PartialEq)]
#[logos(skip r"[ \t\n\r]+")]
#[logos(skip r"//[^\n\r]*")] // line comment
#[logos(skip r"/\*([^*]|\*[^/])*\*/")] // block comment (non-recursive)
enum RawToken {
    // Keywords (must come before Ident)
    #[token("let")]
    Let,
    #[token("mut")]
    Mut,
    #[token("const")]
    Const,
    #[token("fn")]
    Fn,
    #[token("return")]
    Return,
    #[token("if")]
    If,
    #[token("else")]
    Else,
    #[token("while")]
    While,
    #[token("for")]
    For,
    #[token("in")]
    In,
    #[token("break")]
    Break,
    #[token("continue")]
    Continue,
    #[token("match")]
    Match,
    #[token("type")]
    Type,
    #[token("record")]
    Record,
    #[token("trait")]
    Trait,
    #[token("impl")]
    Impl,
    #[token("import")]
    Import,
    #[token("module")]
    Module,
    #[token("pub")]
    Pub,
    #[token("async")]
    Async,
    #[token("await")]
    Await,
    #[token("extern")]
    Extern,
    #[token("unsafe")]
    Unsafe,
    #[token("true")]
    True,
    #[token("false")]
    False,
    #[token("as")]
    As,
    #[token("is")]
    Is,
    #[token("where")]
    Where,
    #[token("with")]
    With,
    #[token("self")]
    SelfLower,
    #[token("Self")]
    SelfUpper,

    // Multi-char punctuation (longest match first)
    #[token("::")]
    ColonColon,
    #[token("->")]
    Arrow,
    #[token("=>")]
    FatArrow,
    #[token("..")]
    DotDot,
    #[token("..=")]
    DotDotEq,
    #[token("==")]
    EqEq,
    #[token("!=")]
    BangEq,
    #[token("<=")]
    LtEq,
    #[token(">=")]
    GtEq,
    #[token("&&")]
    AmpAmp,
    #[token("||")]
    PipePipe,
    #[token("+=")]
    PlusEq,
    #[token("-=")]
    MinusEq,
    #[token("*=")]
    StarEq,
    #[token("/=")]
    SlashEq,
    #[token("%=")]
    PercentEq,
    #[token("&=")]
    AmpEq,
    #[token("|=")]
    PipeEq,
    #[token("^=")]
    CaretEq,
    #[token("<<=")]
    LtLtEq,
    #[token(">>=")]
    GtGtEq,
    #[token("<<")]
    LtLt,
    #[token(">>")]
    GtGt,

    // Single-char punctuation
    #[token("(")]
    LParen,
    #[token(")")]
    RParen,
    #[token("[")]
    LBracket,
    #[token("]")]
    RBracket,
    #[token("{")]
    LBrace,
    #[token("}")]
    RBrace,
    #[token(",")]
    Comma,
    #[token(";")]
    Semicolon,
    #[token(":")]
    Colon,
    #[token(".")]
    Dot,
    #[token("@")]
    At,
    #[token("?")]
    Question,
    #[token("=")]
    Eq,
    #[token("<")]
    Lt,
    #[token(">")]
    Gt,
    #[token("!")]
    Bang,
    #[token("+")]
    Plus,
    #[token("-")]
    Minus,
    #[token("*")]
    Star,
    #[token("/")]
    Slash,
    #[token("%")]
    Percent,
    #[token("&")]
    Amp,
    #[token("|")]
    Pipe,
    #[token("^")]
    Caret,
    #[token("~")]
    Tilde,

    // Float literals — must be before Int to get longest match priority
    // Two patterns sharing one callback is logos's syntax, not a repeated attribute.
    #[allow(clippy::duplicated_attributes)]
    #[regex(r"[0-9][0-9_]*\.[0-9][0-9_]*([eE][+-]?[0-9]+)?", lex_float)]
    #[regex(r"[0-9][0-9_]*[eE][+-]?[0-9]+", lex_float)]
    Float(f64),

    // Integer literals
    #[regex(r"0x[0-9a-fA-F][0-9a-fA-F_]*", lex_hex_int)]
    #[regex(r"0b[01][01_]*", lex_bin_int)]
    #[regex(r"0o[0-7][0-7_]*", lex_oct_int)]
    #[regex(r"[0-9][0-9_]*", lex_dec_int)]
    Int(i64),

    // Char literals
    #[regex(r"'([^'\\]|\\.)'", lex_char)]
    Char(char),

    // Doc comments (/// ...)
    #[regex(r"///[^\n\r]*")]
    DocComment,

    // Identifiers (after keywords)
    #[regex(r"[a-zA-Z_][a-zA-Z0-9_]*")]
    Ident,
}

fn lex_hex_int(lex: &mut logos::Lexer<RawToken>) -> Option<i64> {
    let s = lex.slice()[2..].replace('_', "");
    i64::from_str_radix(&s, 16).ok()
}

fn lex_bin_int(lex: &mut logos::Lexer<RawToken>) -> Option<i64> {
    let s = lex.slice()[2..].replace('_', "");
    i64::from_str_radix(&s, 2).ok()
}

fn lex_oct_int(lex: &mut logos::Lexer<RawToken>) -> Option<i64> {
    let s = lex.slice()[2..].replace('_', "");
    i64::from_str_radix(&s, 8).ok()
}

fn lex_dec_int(lex: &mut logos::Lexer<RawToken>) -> Option<i64> {
    lex.slice().replace('_', "").parse().ok()
}

fn lex_float(lex: &mut logos::Lexer<RawToken>) -> Option<f64> {
    lex.slice().replace('_', "").parse().ok()
}

fn lex_char(lex: &mut logos::Lexer<RawToken>) -> Option<char> {
    let s = lex.slice();
    // strip surrounding `'`
    let inner = &s[1..s.len() - 1];
    if inner.starts_with('\\') {
        match inner.as_bytes().get(1)? {
            b'n' => Some('\n'),
            b't' => Some('\t'),
            b'r' => Some('\r'),
            b'\\' => Some('\\'),
            b'\'' => Some('\''),
            b'0' => Some('\0'),
            _ => None,
        }
    } else {
        inner.chars().next()
    }
}
