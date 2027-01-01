//! Renders `Diagnostic` values to stderr using `codespan-reporting`.

use codespan_reporting::{
    diagnostic::{Diagnostic as CsDiag, Label as CsLabel, Severity as CsSeverity},
    files::SimpleFiles,
    term::{
        self,
        termcolor::{ColorChoice, StandardStream},
        Config,
    },
};

use std::{
    borrow::Cow,
    collections::hash_map::{Entry, HashMap},
};

use crate::{Diagnostic, FileDb, FileId, Severity};

/// The files `diagnostics` have labels in, as codespan reads them, and each
/// one's id there.
fn shown_files<'a>(
    db: &'a FileDb,
    diagnostics: &[Diagnostic],
) -> (SimpleFiles<&'a str, Cow<'a, str>>, HashMap<FileId, usize>) {
    let mut files = SimpleFiles::new();
    let mut id_map = HashMap::new();
    for label in diagnostics.iter().flat_map(|d| &d.labels) {
        let fid = label.span.file;
        if let Entry::Vacant(e) = id_map.entry(fid) {
            if let (Some(name), Some(src)) = (db.get_name(fid), db.get_source(fid)) {
                e.insert(files.add(name, shown_source(src)));
            }
        }
    }
    (files, id_map)
}

/// `source` with a space for each carriage return that no line feed
/// follows, of the same length, so that no span moves: printed, it would
/// send a terminal back over the line's start, and a caret under it would
/// have no width (6.7c0, ADR 0073).
fn shown_source(source: &str) -> Cow<'_, str> {
    let lone = |at: usize| source.as_bytes().get(at + 1) != Some(&b'\n');
    if !source.match_indices('\r').any(|(at, _)| lone(at)) {
        return Cow::Borrowed(source);
    }
    let shown = source
        .char_indices()
        .map(|(at, c)| if c == '\r' && lone(at) { ' ' } else { c });
    Cow::Owned(shown.collect())
}

/// Render a slice of diagnostics to stderr.
pub fn emit_all(db: &FileDb, diagnostics: &[Diagnostic]) {
    let (files, id_map) = shown_files(db, diagnostics);
    let writer = StandardStream::stderr(ColorChoice::Auto);
    let config = Config::default();

    for diag in diagnostics {
        let cs_severity = match diag.severity {
            Severity::Error => CsSeverity::Error,
            Severity::Warning => CsSeverity::Warning,
            Severity::Note => CsSeverity::Note,
            Severity::Help => CsSeverity::Help,
        };

        let labels: Vec<_> = diag
            .labels
            .iter()
            .filter_map(|l| {
                let cs_file = *id_map.get(&l.span.file)?;
                let range = l.span.as_range();
                let cs_label = if l.primary {
                    CsLabel::primary(cs_file, range)
                } else {
                    CsLabel::secondary(cs_file, range)
                };
                Some(cs_label.with_message(l.message.clone()))
            })
            .collect();

        let cs_diag = CsDiag::new(cs_severity)
            .with_code(&diag.code)
            .with_message(&diag.message)
            .with_labels(labels)
            .with_notes(notes(diag));

        term::emit(&mut writer.lock(), &config, &files, &cs_diag)
            .expect("failed to write diagnostic");
    }
}

/// Render diagnostics to a `String` (useful for tests and snapshot testing).
pub fn render_to_string(db: &FileDb, diagnostics: &[Diagnostic]) -> String {
    use codespan_reporting::term::termcolor::NoColor;
    use std::io::Write;

    let (files, id_map) = shown_files(db, diagnostics);
    let mut buf = Vec::new();
    let mut writer = NoColor::new(&mut buf);
    let config = Config::default();

    for diag in diagnostics {
        let cs_severity = match diag.severity {
            Severity::Error => CsSeverity::Error,
            Severity::Warning => CsSeverity::Warning,
            Severity::Note => CsSeverity::Note,
            Severity::Help => CsSeverity::Help,
        };

        let labels: Vec<_> = diag
            .labels
            .iter()
            .filter_map(|l| {
                let cs_file = *id_map.get(&l.span.file)?;
                let range = l.span.as_range();
                let cs_label = if l.primary {
                    CsLabel::primary(cs_file, range)
                } else {
                    CsLabel::secondary(cs_file, range)
                };
                Some(cs_label.with_message(l.message.clone()))
            })
            .collect();

        let cs_diag = CsDiag::new(cs_severity)
            .with_code(&diag.code)
            .with_message(&diag.message)
            .with_labels(labels)
            .with_notes(notes(diag));

        term::emit(&mut writer, &config, &files, &cs_diag).expect("failed to render diagnostic");
    }

    let _ = writer.flush();
    String::from_utf8(buf).expect("diagnostic output is not valid UTF-8")
}

/// The notes, then each fix's title as `help: …` (spec 3.4b §3.3), then
/// `see <url>`, the code's page in the error index (6.7b spec §3.3).
fn notes(diag: &Diagnostic) -> Vec<String> {
    diag.notes
        .iter()
        .cloned()
        .chain(diag.fixes.iter().map(|f| format!("help: {}", f.title)))
        .chain(crate::code_url(&diag.code).map(|url| format!("see {url}")))
        .collect()
}
