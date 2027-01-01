//! Error reporting infrastructure for the Nova compiler.
//!
//! Provides `Span`, `FileId`, `Spanned<T>`, and diagnostic rendering via
//! `codespan-reporting`. Every compiler crate that produces user-facing errors
//! depends on this crate.

// No `unsafe` in this crate (docs/security/unsafe.md).
#![forbid(unsafe_code)]
// Every public item has a doc comment (ADR 0070).
#![deny(missing_docs)]

pub mod files;
pub mod line_index;
pub mod lines;
pub mod render;
pub mod suggest;

pub use files::{FileDb, FileId};
pub use line_index::LineIndex;

/// A byte-range span inside a single source file.
///
/// Uses `u32` offsets to keep `Spanned<T>` structs compact.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Span {
    /// The offset of the span's first byte.
    pub start: u32,
    /// The offset just past its last byte.
    pub end: u32,
    /// The file it lies in.
    pub file: FileId,
}

impl Span {
    /// The span from byte `start` up to byte `end`, not included, in `file`.
    pub fn new(start: u32, end: u32, file: FileId) -> Self {
        Self { start, end, file }
    }

    /// A zero-width span at a single byte position.
    pub fn point(offset: u32, file: FileId) -> Self {
        Self {
            start: offset,
            end: offset,
            file,
        }
    }

    /// Merge two spans into one that covers both.
    pub fn merge(self, other: Span) -> Self {
        debug_assert_eq!(
            self.file, other.file,
            "cannot merge spans from different files"
        );
        Self {
            start: self.start.min(other.start),
            end: self.end.max(other.end),
            file: self.file,
        }
    }

    /// The span's offsets as a range, to slice the file's text with.
    pub fn as_range(self) -> std::ops::Range<usize> {
        self.start as usize..self.end as usize
    }
}

/// A value paired with the source span it came from.
#[derive(Debug, Clone)]
pub struct Spanned<T> {
    /// The value the span locates.
    pub value: T,
    /// The span it came from.
    pub span: Span,
}

impl<T> Spanned<T> {
    /// Pair `value` with `span`.
    pub fn new(value: T, span: Span) -> Self {
        Self { value, span }
    }

    /// Map the value with `f`, keeping its span.
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Spanned<U> {
        Spanned {
            value: f(self.value),
            span: self.span,
        }
    }
}

/// Severity level of a diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    /// An error, which fails the build.
    Error,
    /// A warning, shown while the build goes on.
    Warning,
    /// A note; no stage gives one today.
    Note,
    /// A help message; no stage gives one today.
    Help,
}

/// A single compiler diagnostic shown to the user.
///
/// Every diagnostic has an error code (e.g. `E0042`), a title, at least one
/// source span, and an optional suggestion.
#[derive(Debug, Clone)]
pub struct Diagnostic {
    /// How severe it is.
    pub severity: Severity,
    /// Its code, such as `E0042`.
    pub code: String,
    /// Its title.
    pub message: String,
    /// The source locations it labels, in the order added.
    pub labels: Vec<Label>,
    /// Its notes, in the order added.
    pub notes: Vec<String>,
    /// Suggested changes, shown as `help:` lines and offered as quick
    /// fixes (spec 3.4b §3).
    pub fixes: Vec<Fix>,
}

/// A labelled source location within a diagnostic.
#[derive(Debug, Clone)]
pub struct Label {
    /// The location it labels.
    pub span: Span,
    /// The text shown at the location.
    pub message: String,
    /// Whether it marks the diagnostic's own place (primary) or a related one.
    pub primary: bool,
}
/// A suggested change: a title, and the text edits that make it (spec
/// `docs/superpowers/specs/2026-10-10-phase-3-4b-fixes-and-colour-design.md`
/// §3.1). A span carries its file, so one fix may edit several files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fix {
    /// What the fix does, as its `help:` line and quick fix name it.
    pub title: String,
    /// The text edits that make it.
    pub edits: Vec<Edit>,
}

/// Replace `span`'s text with `text`. An empty span inserts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edit {
    /// Where the replaced text is; an empty span inserts there.
    pub span: Span,
    /// The text put in its place.
    pub text: String,
}

impl Edit {
    /// Insert `text` at byte `at` of `file`.
    pub fn insert(at: u32, file: FileId, text: impl Into<String>) -> Edit {
        Edit {
            span: Span::point(at, file),
            text: text.into(),
        }
    }

    /// Replace `span` with `text`.
    pub fn replace(span: Span, text: impl Into<String>) -> Edit {
        Edit {
            span,
            text: text.into(),
        }
    }
}

impl Fix {
    /// A fix titled `title` that makes `edits`.
    pub fn new(title: impl Into<String>, edits: Vec<Edit>) -> Fix {
        Fix {
            title: title.into(),
            edits,
        }
    }

    /// Each file the fix edits, in the order its edits first name them,
    /// with the text its edits make. `None` when an edit lies outside its
    /// file, splits a character, or overlaps another edit.
    pub fn apply(&self, db: &FileDb) -> Option<Vec<(FileId, String)>> {
        let mut files: Vec<FileId> = Vec::new();
        for e in &self.edits {
            if !files.contains(&e.span.file) {
                files.push(e.span.file);
            }
        }
        let mut out = Vec::new();
        for file in files {
            let text = db.get_source(file)?;
            let mut edits: Vec<&Edit> = self.edits.iter().filter(|e| e.span.file == file).collect();
            edits.sort_by_key(|e| (e.span.start, e.span.end));
            if edits.windows(2).any(|w| w[0].span.end > w[1].span.start) {
                return None;
            }
            let mut new = text.to_string();
            for e in edits.iter().rev() {
                let (start, end) = (e.span.start as usize, e.span.end as usize);
                if start > end
                    || end > text.len()
                    || !text.is_char_boundary(start)
                    || !text.is_char_boundary(end)
                {
                    return None;
                }
                new.replace_range(start..end, &e.text);
            }
            out.push((file, new));
        }
        Some(out)
    }
}

impl Diagnostic {
    /// An error with `code` and `message`, and no labels, notes or fixes yet.
    pub fn error(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Error,
            code: code.into(),
            message: message.into(),
            labels: Vec::new(),
            notes: Vec::new(),
            fixes: Vec::new(),
        }
    }

    /// A warning with `code` and `message`, and no labels, notes or fixes yet.
    pub fn warning(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Warning,
            code: code.into(),
            message: message.into(),
            labels: Vec::new(),
            notes: Vec::new(),
            fixes: Vec::new(),
        }
    }

    /// Add a label at `span`, primary or secondary as `primary` says.
    pub fn with_label(mut self, span: Span, message: impl Into<String>, primary: bool) -> Self {
        self.labels.push(Label {
            span,
            message: message.into(),
            primary,
        });
        self
    }

    /// Add a primary label at `span`.
    pub fn with_primary_label(self, span: Span, message: impl Into<String>) -> Self {
        self.with_label(span, message, true)
    }

    /// Add a secondary label at `span`.
    pub fn with_secondary_label(self, span: Span, message: impl Into<String>) -> Self {
        self.with_label(span, message, false)
    }

    /// Add a note.
    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.notes.push(note.into());
        self
    }

    /// Add a suggested fix.
    pub fn with_fix(mut self, fix: Fix) -> Self {
        self.fixes.push(fix);
        self
    }
}

/// The error index on the project site, `https://sakeerin.github.io/nova/errors/`:
/// a page per code, `<CODE>.html`, from `docs/errors/<CODE>.md` (ADR 0071).
pub const ERROR_INDEX: &str = "https://sakeerin.github.io/nova/errors/";

/// The page of `code` in the error index, such as
/// `https://sakeerin.github.io/nova/errors/E0010.html` for `E0010`; `None`
/// for an empty code, which has no page.
pub fn code_url(code: &str) -> Option<String> {
    (!code.is_empty()).then(|| format!("{ERROR_INDEX}{code}.html"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_files() -> (FileDb, FileId, FileId) {
        let mut db = FileDb::new();
        let a = db.add("a.nova", "let x = 1\n");
        let b = db.add("b.nova", "fn f() {}\n");
        (db, a, b)
    }

    #[test]
    fn a_fix_rides_on_its_diagnostic() {
        let (_, a, _) = two_files();
        let fix = Fix::new("make `x` mutable", vec![Edit::insert(4, a, "mut ")]);
        let d = Diagnostic::error("E0060", "cannot assign").with_fix(fix.clone());
        assert_eq!(d.fixes, vec![fix]);
        assert!(Diagnostic::warning("E0021", "unreachable").fixes.is_empty());
    }

    #[test]
    fn a_fix_applies_to_each_file_it_edits() {
        let (db, a, b) = two_files();
        let fix = Fix::new(
            "two files",
            vec![
                Edit::replace(Span::new(3, 4, b), "g"),
                Edit::insert(4, a, "mut "),
                Edit::insert(0, b, "pub "),
            ],
        );
        assert_eq!(
            fix.apply(&db),
            Some(vec![
                (b, "pub fn g() {}\n".to_string()),
                (a, "let mut x = 1\n".to_string()),
            ])
        );
    }

    #[test]
    fn a_fix_outside_its_file_splitting_a_character_or_overlapping_does_not_apply() {
        let mut db = FileDb::new();
        // "ก" is three bytes.
        let t = db.add("t.nova", "ก = 1\n");
        let outside = Fix::new("outside", vec![Edit::insert(99, t, "x")]);
        let split = Fix::new("split", vec![Edit::insert(1, t, "x")]);
        let overlap = Fix::new(
            "overlap",
            vec![
                Edit::replace(Span::new(0, 3, t), "a"),
                Edit::replace(Span::new(2, 5, t), "b"),
            ],
        );
        assert_eq!(outside.apply(&db), None);
        assert_eq!(split.apply(&db), None);
        assert_eq!(overlap.apply(&db), None);
    }

    #[test]
    fn the_renderer_prints_each_fix_as_a_help_line_after_the_notes() {
        let (db, a, _) = two_files();
        let d = Diagnostic::error("E0060", "cannot assign to immutable variable `x`")
            .with_primary_label(Span::new(4, 5, a), "here")
            .with_note("a note")
            .with_fix(Fix::new(
                "make `x` mutable",
                vec![Edit::insert(4, a, "mut ")],
            ));
        let out = render::render_to_string(&db, &[d]);
        let note = out.find("= a note").unwrap_or_else(|| panic!("{out}"));
        let help = out
            .find("= help: make `x` mutable")
            .unwrap_or_else(|| panic!("{out}"));
        assert!(note < help, "{out}");
        // 6.7b spec §3.3 (M2): the link after every `help:` line.
        let see = out
            .find("= see https://sakeerin.github.io/nova/errors/E0060.html")
            .unwrap_or_else(|| panic!("{out}"));
        assert!(help < see, "{out}");
    }

    /// A carriage return with no line feed after it would send a terminal
    /// back over the line's start, and has no width for a caret.
    #[test]
    fn a_lone_carriage_return_is_shown_as_a_space() {
        let mut db = FileDb::new();
        let mac = db.add("mac.nova", "fn main() {\r    a()\r}\r");
        let thai = db.add("t.nova", "let ก = 1\r\nlet b\r\r\n");
        let d = Diagnostic::error("E0000", "a carriage return")
            .with_primary_label(Span::new(11, 12, mac), "here")
            .with_secondary_label(Span::new(16, 17, mac), "`a`")
            .with_secondary_label(Span::new(21, 22, mac), "the last");
        let crlf = Diagnostic::warning("E0000", "after a CRLF line")
            .with_primary_label(Span::new(18, 19, thai), "here");
        let out = render::render_to_string(&db, &[d, crlf]);
        let want = [
            "error[E0000]: a carriage return",
            "  ┌─ mac.nova:1:12",
            "  │",
            "1 │ fn main() {     a() } ",
            "  │            ^    -    - the last",
            "  │            │    │     ",
            "  │            │    `a`",
            "  │            here",
            "  │",
            "  = see https://sakeerin.github.io/nova/errors/E0000.html",
            "",
            "warning[E0000]: after a CRLF line",
            "  ┌─ t.nova:2:6",
            "  │",
            "2 │ let b ",
            "  │      ^ here",
            "  │",
            "  = see https://sakeerin.github.io/nova/errors/E0000.html",
            "",
            "",
        ];
        assert_eq!(out, want.join("\n"));
    }

    #[test]
    fn a_code_s_url_is_its_page_on_the_site() {
        // 6.7b spec §3.5.6: the address written out, so that a change to
        // the constant shows.
        assert_eq!(
            code_url("E0010").as_deref(),
            Some("https://sakeerin.github.io/nova/errors/E0010.html")
        );
        assert_eq!(code_url(""), None);
    }

    #[test]
    fn the_renderer_ends_each_diagnostic_with_its_link() {
        // 6.7b spec §3.3's shapes, by `render_to_string`.
        let mut db = FileDb::new();
        let a = db.add("a.nova", "let x = 1\n");
        let long = db.add("long.nova", format!("{}let y = 2\n", "\n".repeat(11)));
        let render = |d: Diagnostic| render::render_to_string(&db, &[d]);
        // Labels without notes: the border and the link.
        assert_eq!(
            render(
                Diagnostic::error("E0010", "type mismatch")
                    .with_primary_label(Span::new(8, 9, a), "here")
            ),
            "error[E0010]: type mismatch\n  \
             ┌─ a.nova:1:9\n  \
             │\n\
             1 │ let x = 1\n  \
             │         ^ here\n  \
             │\n  \
             = see https://sakeerin.github.io/nova/errors/E0010.html\n\
             \n"
        );
        // A two-digit line: the gutter is three spaces.
        assert_eq!(
            render(
                Diagnostic::error("E0001", "cannot find `y`")
                    .with_primary_label(Span::new(15, 16, long), "here")
            ),
            "error[E0001]: cannot find `y`\n   \
             ┌─ long.nova:12:5\n   \
             │\n\
             12 │ let y = 2\n   \
             │     ^ here\n   \
             │\n   \
             = see https://sakeerin.github.io/nova/errors/E0001.html\n\
             \n"
        );
        // Notes and a fix: one line, after the last `help:`.
        assert_eq!(
            render(
                Diagnostic::error("E0060", "cannot assign")
                    .with_primary_label(Span::new(4, 5, a), "here")
                    .with_note("a note")
                    .with_fix(Fix::new(
                        "make `x` mutable",
                        vec![Edit::insert(4, a, "mut ")]
                    ))
            ),
            "error[E0060]: cannot assign\n  \
             ┌─ a.nova:1:5\n  \
             │\n\
             1 │ let x = 1\n  \
             │     ^ here\n  \
             │\n  \
             = a note\n  \
             = help: make `x` mutable\n  \
             = see https://sakeerin.github.io/nova/errors/E0060.html\n\
             \n"
        );
        // No label: ` = see …`, one space, after the header.
        assert_eq!(
            render(Diagnostic::error("E0902", "cannot find `f`")),
            "error[E0902]: cannot find `f`\n \
             = see https://sakeerin.github.io/nova/errors/E0902.html\n\
             \n"
        );
    }

    #[test]
    fn a_diagnostic_with_no_code_has_no_link() {
        // 6.7b spec §3.3 (R3): no page, so no `see` and no border.
        let (db, a, _) = two_files();
        let out = render::render_to_string(
            &db,
            &[Diagnostic::error("", "something").with_primary_label(Span::new(4, 5, a), "here")],
        );
        assert_eq!(
            out,
            "error: something\n  \
             ┌─ a.nova:1:5\n  \
             │\n\
             1 │ let x = 1\n  \
             │     ^ here\n\
             \n"
        );
        let out = render::render_to_string(&db, &[Diagnostic::error("", "something")]);
        assert_eq!(out, "error: something\n\n");
    }
}
