//! Code actions: each fix as a quick fix, and organize imports (spec
//! `docs/superpowers/specs/2026-10-10-phase-3-4b-fixes-and-colour-design.md`
//! §5).

use std::collections::HashMap;
use std::path::Path;

use lsp_types as lsp;
use nova_diagnostics::{Diagnostic, Fix};

use crate::analysis::Answer;
use crate::navigate::Locator;
use crate::rename::{in_registry, owner, Owner};
use crate::{convert, std_cache};

/// Whether an action of `kind` is wanted, given the request's `only`: its
/// kind is an entry, or starts with an entry and a `.` (spec §5).
fn wanted(kind: &lsp::CodeActionKind, only: Option<&[lsp::CodeActionKind]>) -> bool {
    only.map_or(true, |only| {
        only.iter().any(|o| {
            kind.as_str() == o.as_str() || kind.as_str().starts_with(&format!("{}.", o.as_str()))
        })
    })
}

/// The actions for bytes `start..end` of `path`'s document (spec §5).
/// None inside std's cache or a downloaded package, as rename refuses
/// there.
pub fn code_actions(
    answer: &Answer,
    path: &Path,
    start: u32,
    end: u32,
    only: Option<&[lsp::CodeActionKind]>,
    uri_of: &dyn Fn(&Path) -> String,
) -> Vec<lsp::CodeActionOrCommand> {
    if std_cache::in_std_cache(path) || in_registry(path) {
        return Vec::new();
    }
    let mut out = Vec::new();
    if wanted(&lsp::CodeActionKind::QUICKFIX, only) {
        out.extend(quick_fixes(answer, start, end, uri_of));
    }
    if wanted(&lsp::CodeActionKind::SOURCE_ORGANIZE_IMPORTS, only) {
        if let Some(action) = crate::organize::action(answer, uri_of) {
            out.push(lsp::CodeActionOrCommand::CodeAction(action));
        }
    }
    out
}

/// Each fix of each diagnostic whose primary label overlaps
/// `start..end`, once, in the diagnostics' order (spec §5). A fix with an
/// edit outside the owning project is dropped.
fn quick_fixes(
    answer: &Answer,
    start: u32,
    end: u32,
    uri_of: &dyn Fn(&Path) -> String,
) -> Vec<lsp::CodeActionOrCommand> {
    let a = &answer.analysis;
    let mut found: Vec<(u32, &Diagnostic, &Fix)> = Vec::new();
    for d in &a.diagnostics {
        let Some(label) = d.labels.iter().find(|l| l.primary) else {
            continue;
        };
        if label.span.file != answer.file || label.span.start > end || start > label.span.end {
            continue;
        }
        for fix in &d.fixes {
            if fix
                .edits
                .iter()
                .all(|e| matches!(owner(a, e.span.file), Owner::Own))
            {
                found.push((label.span.start, d, fix));
            }
        }
    }
    found.sort_by_key(|(at, _, _)| *at);
    let locator = Locator::new(a, uri_of);
    let mut actions: Vec<(&Fix, lsp::CodeAction)> = Vec::new();
    for (_, d, fix) in found {
        let diagnostic = lsp_diagnostic(&locator, d);
        if let Some((_, action)) = actions.iter_mut().find(|(f, _)| **f == *fix) {
            action
                .diagnostics
                .get_or_insert_with(Vec::new)
                .extend(diagnostic);
            continue;
        }
        let Some(edit) = workspace_edit(&locator, fix) else {
            continue;
        };
        actions.push((
            fix,
            lsp::CodeAction {
                title: capitalised(&fix.title),
                kind: Some(lsp::CodeActionKind::QUICKFIX),
                diagnostics: Some(diagnostic.into_iter().collect()),
                edit: Some(edit),
                is_preferred: Some(d.fixes.len() == 1),
                ..Default::default()
            },
        ));
    }
    actions
        .into_iter()
        .map(|(_, action)| lsp::CodeActionOrCommand::CodeAction(action))
        .collect()
}

/// `d` as the server publishes it, at its primary label, without related
/// information (plan decision 14).
fn lsp_diagnostic(locator: &Locator, d: &Diagnostic) -> Option<lsp::Diagnostic> {
    let label = d.labels.iter().find(|l| l.primary)?;
    Some(lsp::Diagnostic {
        range: locator.range(label.span)?,
        severity: Some(convert::severity(d.severity)),
        code: Some(lsp::NumberOrString::String(d.code.clone())),
        code_description: convert::code_description(d),
        source: Some("nova".to_string()),
        message: convert::message(d, None),
        tags: convert::tags(d),
        ..Default::default()
    })
}

/// `fix`'s edits as LSP's, each file under the URI the locator gives it;
/// `None` when one cannot be placed.
// `WorkspaceEdit::changes` is a `HashMap` keyed by `lsp::Uri`, whose
// parsed form caches into a `Cell`; the key is never changed here.
#[allow(clippy::mutable_key_type)]
fn workspace_edit(locator: &Locator, fix: &Fix) -> Option<lsp::WorkspaceEdit> {
    let mut changes: HashMap<lsp::Uri, Vec<lsp::TextEdit>> = HashMap::new();
    for e in &fix.edits {
        let uri = locator.uri(e.span.file)?;
        let range = locator.range(e.span)?;
        changes.entry(uri).or_default().push(lsp::TextEdit {
            range,
            new_text: e.text.clone(),
        });
    }
    Some(lsp::WorkspaceEdit {
        changes: Some(changes),
        ..Default::default()
    })
}

/// A fix's title as the editor shows it (spec decision 16).
fn capitalised(title: &str) -> String {
    let mut chars = title.chars();
    match chars.next() {
        Some(c) => c.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An E0106, as both conversions give it, the code actions' and the
    /// published diagnostics', carries the `DEPRECATED` tag, through one
    /// `convert::tags`; another warning carries none (6.3).
    #[test]
    fn an_e0106_is_tagged_deprecated_in_both_conversions() {
        let dir = std::env::temp_dir().join("nova-deprecated-test-tags");
        let main = dir.join("main.nova");
        let overlay = crate::workspace::Overlay::default()
            .with(
                &main,
                "import old::{old_add}\n\nfn main() {\n    let v = old_add(1, 2)\n    match v {\n        \
                 _ => println(\"a\")\n        1 => println(\"b\")\n    }\n}\n"
                    .to_string(),
            )
            .with(
                &dir.join("old.nova"),
                "@deprecated(\"use add\")\npub fn old_add(a: Int, b: Int) -> Int { a + b }\n"
                    .to_string(),
            );
        let options = crate::analysis::options(None, false);
        let answer = crate::analysis::answering(&main, &overlay, &options).expect("an answer");
        let a = &answer.analysis;
        let codes: Vec<&str> = a.diagnostics.iter().map(|d| d.code.as_str()).collect();
        assert_eq!(codes, ["E0106", "E0021"]);
        let uri_of = |p: &std::path::Path| format!("file://{}", p.display());
        let locator = Locator::new(a, &uri_of);
        let deprecated = Some(vec![lsp::DiagnosticTag::DEPRECATED]);
        let tags: Vec<_> = a
            .diagnostics
            .iter()
            .map(|d| lsp_diagnostic(&locator, d).expect("placed").tags)
            .collect();
        assert_eq!(tags, [deprecated.clone(), None]);
        let published = convert::diagnostics_for(a, answer.file, answer.file, None, &uri_of);
        let tags: Vec<_> = published.iter().map(|d| d.tags.clone()).collect();
        assert_eq!(tags, [deprecated, None]);
    }

    /// Both conversions give each diagnostic its code's page as
    /// `codeDescription`, through one `convert::code_description`; an
    /// empty code has none (6.7b spec §3.4, §3.5.8).
    #[test]
    fn both_constructors_link_the_code_s_page() {
        let dir = std::env::temp_dir().join("nova-deprecated-test-links");
        let main = dir.join("main.nova");
        let overlay = crate::workspace::Overlay::default()
            .with(
                &main,
                "import old::{old_add}\n\nfn main() {\n    let v = old_add(1, 2)\n    match v {\n        \
                 _ => println(\"a\")\n        1 => println(\"b\")\n    }\n}\n"
                    .to_string(),
            )
            .with(
                &dir.join("old.nova"),
                "@deprecated(\"use add\")\npub fn old_add(a: Int, b: Int) -> Int { a + b }\n"
                    .to_string(),
            );
        let options = crate::analysis::options(None, false);
        let answer = crate::analysis::answering(&main, &overlay, &options).expect("an answer");
        let a = &answer.analysis;
        let codes: Vec<&str> = a.diagnostics.iter().map(|d| d.code.as_str()).collect();
        assert_eq!(codes, ["E0106", "E0021"]);
        let href = |d: &lsp::Diagnostic| {
            d.code_description
                .as_ref()
                .map(|c| c.href.as_str().to_string())
        };
        let pages = [
            Some("https://sakeerin.github.io/nova/errors/E0106.html".to_string()),
            Some("https://sakeerin.github.io/nova/errors/E0021.html".to_string()),
        ];
        let uri_of = |p: &std::path::Path| format!("file://{}", p.display());
        let locator = Locator::new(a, &uri_of);
        let copies: Vec<_> = a
            .diagnostics
            .iter()
            .map(|d| href(&lsp_diagnostic(&locator, d).expect("placed")))
            .collect();
        assert_eq!(copies, pages);
        let published = convert::diagnostics_for(a, answer.file, answer.file, None, &uri_of);
        let published: Vec<_> = published.iter().map(href).collect();
        assert_eq!(published, pages);
        for d in &a.diagnostics {
            let url = nova_diagnostics::code_url(&d.code).expect("a code");
            let got = convert::code_description(d).expect("a page");
            assert_eq!(got.href.as_str(), url);
        }
        assert_eq!(
            convert::code_description(&Diagnostic::error("", "no code")),
            None
        );
    }
}
