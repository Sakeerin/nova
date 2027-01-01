# 10 — Lexer Specification

> Crate: `nova-lexer`
> Phase: 0
> Depends on: `nova-diagnostics`

---

## 1. Goals

- Convert `&str` source to `Vec<Spanned<Token>>` or iterator
- Preserve span info (byte offsets) for every token
- Recover from errors (don't stop at first bad char)
- UTF-8 aware
- Fast: > 50 MB/s on hot paths (use `logos` if performance matters; `chumsky` lex if simpler)

**Decision:** Use `logos` for the lexer. Chumsky for parser only. `logos` is ~2-3x faster and has explicit token regex patterns.

**Amended 2026-10-06 (branch `phase-2-closeout`):** the lexer uses `logos`, as
decided. The parser does not use chumsky either: it is hand-written
(`11-PARSER.md` §1's note), and `docs/adr/0025-phase-2-boundary.md` decides
it stays. §7's fuzz target does not exist; there is no `fuzz/` directory, and
ADR 0025 maps fuzzing to Phase 6.

---

## 2. Token Set

Implement these as `enum Token` with `#[derive(Logos)]`:

### 2.1 Keywords
```
let mut const fn return if else while for in break continue
match type record trait impl import module pub
async await async_fn extern unsafe true false
as is where with self Self
```

### 2.2 Punctuation
```
( ) [ ] { }
, ; : :: -> => . .. ..= @ ?
= == != < <= > >= && || !
+ - * / % += -= *= /= %=
& | ^ ~ << >> &= |= ^= <<= >>=
| (pipe in patterns)
```

### 2.3 Literals
```
INT_LIT       — 0, 42, 1_000_000, 0xff, 0b1010, 0o755
FLOAT_LIT     — 1.5, 1e10, 1.5e-3, 1_000.5
STRING_LIT    — "hello", "with \n escapes", "with ${interp}"
CHAR_LIT      — 'a', '\n', '\u{1F600}'
RAW_STRING    — r"raw\nstring", r#"with "quotes""#
```

**Amended 2027-01-01 (branch `claude/loving-archimedes-frtf5q-67c0`, ADR
0073):** a number ends where its digits end, and a letter, a digit that is
not one of its own or a `_` straight after it makes the whole run an
invalid number: `0b12`, `0XFF`, `5i64`, `1.5e`. `_` may stand among an
integer's digits and a float's before its exponent, and not in an
exponent: `1.0e1_0` is invalid. `1..5`, `1.max(2)` and `t.0.1` are as
before. An integer past 9223372036854775807 and a float that is not
finite, `1e400`, are errors; `1e-400` is 0. `\u{…}` takes hex digits
alone, one or more, which must be a character's code.

### 2.4 Identifiers
```
IDENT         — [a-zA-Z_][a-zA-Z0-9_]*
DOC_COMMENT   — /// rest of line, captured as token (passed to parser)
```

Comments (`//`, `/* */`) are skipped, NOT emitted.

**Amended 2026-10-07 (branch `phase-3-1-formatter`):** a doc comment is a
line comment that starts with exactly three slashes; four or more make a
plain comment, as in Rust. Its token carries the text after `///`, with its
leading whitespace and without its trailing whitespace. `lex` still skips
plain comments. `lex_with_comments` returns the same tokens, and every plain
comment, line or block, with its span, for the formatter
(`docs/superpowers/specs/2026-10-07-phase-3-1-formatter-design.md` §3).

**Amended 2026-10-17 (branch `claude/loving-archimedes-frtf5q-44`):** `component` and
`view` are contextual keywords: the lexer makes them identifiers, and the
parser reads them as keywords only in their places (RFC 0001). `KEYWORDS`,
the 32 reserved words a test keeps equal to the lexer's tokens, does not
change. `||` stays one token, which the parser takes as a closure with no
parameters where an expression starts (`docs/superpowers/specs/2026-10-17-phase-4-4-component-syntax-design.md` §2, §3; ADR 0043).

---

## 3. String Interpolation Handling

`"Hello, ${name}!"` is tricky. Two approaches:

**Approach A (chosen):** Lexer emits compound tokens:
```
STR_START("Hello, ")
INTERP_OPEN
IDENT(name)
INTERP_CLOSE
STR_PART("!")
STR_END
```

The parser then assembles these into a `StringLiteral { parts: Vec<StringPart> }` AST node.

This requires the lexer to track a stack:
- When inside `"..."`, scan until `${` or `"`
- On `${`, push state, switch to expression-lexing mode
- On matching `}`, pop state, resume string-lexing

Implement via `logos` callbacks + manual state machine wrapper in `Lexer::next_token()`.

---

## 4. Span Type

```rust
// in nova-diagnostics
pub struct Span {
    pub start: u32,  // byte offset
    pub end: u32,
    pub file: FileId,
}

pub struct Spanned<T> {
    pub value: T,
    pub span: Span,
}
```

Use `u32` not `usize` to keep tokens compact.

---

## 5. Public API

```rust
pub struct Lexer<'src> { /* ... */ }

impl<'src> Lexer<'src> {
    pub fn new(source: &'src str, file: FileId) -> Self;
    pub fn tokenize(&mut self) -> (Vec<Spanned<Token>>, Vec<LexError>);
}

pub fn lex(source: &str, file: FileId) -> (Vec<Spanned<Token>>, Vec<LexError>);
```

Errors are non-fatal — collect and continue.

---

## 6. Error Cases

Each becomes a `LexError` with span:
- `UnterminatedString`
- `UnterminatedBlockComment`
- `InvalidEscapeSequence(char)`
- `InvalidUnicodeEscape`
- `InvalidNumberLiteral`
- `UnexpectedCharacter(char)`

**Amended 2026-10-07 (branch `phase-3-1-formatter`):**
`UnterminatedBlockComment` is reported, spanning from the `/*` to the end of
the file. Until 3.1 an unterminated `/*` silently commented out the rest of
the file (`docs/superpowers/specs/2026-10-07-phase-3-1-formatter-design.md`
§3.3).

**Amended 2027-01-01 (branch `claude/loving-archimedes-frtf5q-67c0`, ADR
0073):** `InvalidNumberLiteral`, which until now meant only a raw
string's broken start, is a number run into a word, and holds its text.
New: `InvalidRawString`, an `r` and `#`s with no `"` after them;
`IntTooLarge` and `FloatTooLarge`, each with its text; and
`LoneCarriageReturn`, a carriage return with no line feed after it,
outside a string's and a character's text, reported at the file's first
alone. A `//` or `///` comment ends at one, so it hides no text; a
`/* */` comment goes on to its `*/`. A number that is an error stays a
token, so that the parser gives no second error for it but after a `.`.
`docs/superpowers/specs/2026-12-25-phase-6-7c0-fixes-before-the-references-design.md`
§3.8 has the messages. `UnterminatedInterpolation`, which the list above
never had, is older.

---

## 7. Tests Required

In `crates/nova-lexer/tests/`:

1. **Snapshot tests** (`insta`) for token streams of:
   - All keywords
   - Each operator
   - Each literal kind (including edge cases: `0`, `0.0`, `0xff`, `1e10`, `1_000`)
   - String with all escape sequences
   - Interpolated string nested 2 levels: `"a${b("c${d}")}e"`
   - Raw strings with various `#` counts

2. **Property tests** (`proptest`):
   - Lex never panics on arbitrary UTF-8 input
   - Roundtrip: `tokens.iter().map(|t| t.text()).collect::<String>() == original` (when no whitespace involved)

3. **Fuzz target** in `fuzz/fuzz_targets/lex.rs`: feed random bytes, must not panic.
   **Amended 2026-12-18 (branch `claude/loving-archimedes-frtf5q-66`, ADR
   0069):** the target is a test,
   `the_lexer_and_the_parser_survive_their_fuzz_inputs` in
   `crates/nova-cli/tests/fuzz.rs`, on fixed seeds; the lexer takes
   `&str`, so random bytes are made text first. No `fuzz/`, and no `cargo
   fuzz`.

4. **Snapshot of error messages** for each error case.

---

## 8. Performance Target

- Lex `1MB` of representative Nova source in `< 30ms` on M2-class hardware
- Add a Criterion benchmark in `crates/nova-lexer/benches/lex.rs`

---

## 9. Reference Implementation Sketch

```rust
use logos::Logos;

#[derive(Logos, Debug, Clone, PartialEq)]
#[logos(skip r"[ \t\n\r]+")]
#[logos(skip r"//[^\n]*")]
pub enum Token {
    // Keywords
    #[token("let")] Let,
    #[token("mut")] Mut,
    #[token("fn")] Fn,
    // ... etc

    // Punctuation
    #[token("(")] LParen,
    #[token(")")] RParen,
    #[token("->")] Arrow,
    #[token("=>")] FatArrow,
    // ... etc

    // Literals — callbacks to parse value
    #[regex(r"[0-9][0-9_]*", parse_int)]
    Int(i64),

    #[regex(r"[a-zA-Z_][a-zA-Z0-9_]*", |lex| lex.slice().to_owned())]
    Ident(String),

    // String handled separately (state machine wrapper)
    StringStart,
    StringPart(String),
    StringEnd,
    InterpOpen,
    InterpClose,

    Error,
}

fn parse_int(lex: &mut logos::Lexer<Token>) -> Option<i64> {
    let s = lex.slice().replace('_', "");
    s.parse().ok()
}
```

Then wrap with `Lexer` struct that handles the string state machine and produces `Spanned<Token>`.
