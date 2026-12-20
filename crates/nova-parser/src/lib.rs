//! Parser for the Nova programming language.
//!
//! Converts the [`Tokens`] `nova-lexer` produces into an `ast::File`. The
//! tokens' line-break marks drive the newline rule (spec
//! `docs/superpowers/specs/2026-10-26-phase-5-0-the-language-and-std-a-compiler-needs-design.md`
//! §3.5).
//! A hand-written recursive-descent parser: after an error it skips to the next
//! item or statement boundary and keeps going.
//!
//! # Usage
//!
//! ```
//! use nova_diagnostics::FileDb;
//! use nova_lexer::lex;
//! use nova_parser::parse;
//!
//! let mut db = FileDb::new();
//! let file_id = db.add("main.nova", "fn main() {}");
//! let source = db.get_source(file_id).unwrap();
//! let (tokens, _lex_errs) = lex(source, file_id);
//! let (ast, _parse_errs) = parse(&tokens, file_id);
//! ```

// No `unsafe` in this crate (docs/security/unsafe.md).
#![forbid(unsafe_code)]
// Every public item has a doc comment (ADR 0070).
#![deny(missing_docs)]

mod dump;
mod error;
mod grammar;

pub use dump::dump_ast;
pub use error::ParseError;

use nova_ast::File;
use nova_diagnostics::{FileId, Spanned};
use nova_lexer::Tokens;

/// How deeply source may nest: past it, the parser reports
/// [`ParseError::TooDeep`] (P0002) and stops (spec
/// `docs/superpowers/specs/2026-10-30-phase-5-1-the-lexer-the-parser-and-the-ast-design.md`
/// §4.4, ADR 0052). `grammar.rs`'s `Parser::deeper` says what a level is.
pub const MAX_DEPTH: usize = 128;

/// Parse a token stream into a `File` AST.
///
/// Returns `Some(File)` even when errors are present: the parser skips to the
/// next item or statement boundary after an error and keeps going. It
/// currently never returns `None`.
pub fn parse(tokens: &Tokens, file: FileId) -> (Option<File>, Vec<ParseError>) {
    grammar::parse_file(tokens, file)
}

/// What [`parse_recovering`] returns.
#[derive(Debug)]
pub struct Parsed {
    /// The file, with every item that parsed.
    pub file: File,
    /// Every parse error, in the order found.
    pub errors: Vec<ParseError>,
    /// The names of the top-level items dropped after their names were
    /// read: `fn f(x: Int {` drops `f`.
    pub dropped: Vec<Spanned<String>>,
}

/// [`parse`], also naming the items it dropped (spec
/// `docs/superpowers/specs/2026-10-08-phase-3-2-lsp-core-design.md` §3.2).
/// The language server's analysis calls this; every other caller uses
/// [`parse`], whose result is the same file and errors.
pub fn parse_recovering(tokens: &Tokens, file: FileId) -> Parsed {
    grammar::parse_recovering(tokens, file)
}
