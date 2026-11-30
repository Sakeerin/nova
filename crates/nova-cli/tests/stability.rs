//! The stability promise's snapshots (`docs/stability.md`; spec
//! `docs/superpowers/specs/2026-11-29-phase-6-2-the-stability-policy-design.md`
//! §4.2): std's public signatures, one snapshot per page of its
//! documentation, and every command's `--help`, whole. A change to either
//! fails here, printing the difference, until its snapshots are updated
//! with `INSTA_UPDATE=always cargo test -p nova-cli --test stability`, so
//! that the change shows in review.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Where insta keeps this file's snapshots.
fn snapshots() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/snapshots")
}

/// A page to hold: its snapshot's name, the description its header shows,
/// and its text.
struct Page {
    name: String,
    description: String,
    text: String,
}

/// Assert every page against its snapshot, the rest even after one fails,
/// so that each difference shows in one run; then fail, naming each page
/// that differed and each `stability__<prefix>*.snap` file that no page
/// asserted.
fn assert_all(prefix: &str, pages: &[Page]) {
    let mut failed = Vec::new();
    for page in pages {
        let held = catch_unwind(AssertUnwindSafe(|| {
            insta::with_settings!({
                description => page.description.as_str(),
                omit_expression => true,
            }, {
                insta::assert_snapshot!(page.name.as_str(), page.text);
            });
        }));
        if held.is_err() {
            failed.push(page.name.clone());
        }
    }
    let start = format!("stability__{prefix}");
    let files: Vec<String> = match std::fs::read_dir(snapshots()) {
        Ok(entries) => entries
            .map(|e| e.expect("read tests/snapshots").file_name())
            .map(|f| f.to_string_lossy().into_owned())
            .collect(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => panic!("cannot read tests/snapshots: {e}"),
    };
    let mut stale = Vec::new();
    for file in files {
        let Some(name) = file
            .strip_suffix(".snap")
            .and_then(|f| f.strip_prefix("stability__"))
        else {
            continue;
        };
        if file.starts_with(&start) && !pages.iter().any(|p| p.name == name) {
            stale.push(format!("tests/snapshots/{file}"));
        }
    }
    stale.sort();
    assert!(
        failed.is_empty() && stale.is_empty(),
        "these pages differ from their snapshots, or have none: {failed:?}; these snapshot \
         files belong to no page, so delete them: {stale:?}. If each change is meant, update \
         the snapshots with \
         `INSTA_UPDATE=always cargo test -p nova-cli --test stability`, and commit the \
         .snap files with the change."
    );
}

#[test]
fn std_public_signatures_match_their_snapshots() {
    let site = match nova_doc::document_std() {
        Ok(documented) => documented.site,
        Err(_) => panic!("std is not documented"),
    };
    let pages: Vec<Page> = site
        .outline()
        .into_iter()
        .map(|o| Page {
            name: o.title.replace("::", "_"),
            description: o.title,
            text: o.text,
        })
        .collect();
    assert_all("std", &pages);
}

/// `text` with `\r\n` read as `\n`, each line's trailing spaces dropped
/// (insta trims only a snapshot's end, so they would stay inside one,
/// where `git diff --check` reports them), and `nova{suffix}`, the binary
/// as it was run, written `nova` where a line starts the usage, `Usage: `,
/// or continues it, seven spaces in.
fn normalise(text: &str, suffix: &str) -> String {
    let usage = format!("Usage: nova{suffix} ");
    let more = format!("       nova{suffix} ");
    text.replace("\r\n", "\n")
        .split('\n')
        .map(str::trim_end)
        .map(|line| {
            if let Some(rest) = line.strip_prefix(&usage) {
                format!("Usage: nova {rest}")
            } else if let Some(rest) = line.strip_prefix(&more) {
                format!("       nova {rest}")
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// `nova <args> --help`, without colour and with a `NOVA_HOME` of its own:
/// it exits 0 and writes nothing to standard error.
fn help(home: &Path, args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_nova"))
        .args(args)
        .arg("--help")
        .env("NO_COLOR", "1")
        .env_remove("CLICOLOR_FORCE")
        .env("NOVA_HOME", home)
        .output()
        .expect("run nova");
    let shown = format!("nova {} --help", args.join(" "));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{shown}: {:?}\n{err}", out.status);
    assert!(err.is_empty(), "{shown} wrote to standard error:\n{err}");
    let text = normalise(
        &String::from_utf8_lossy(&out.stdout),
        std::env::consts::EXE_SUFFIX,
    );
    assert!(!text.contains("nova.exe"), "{shown}:\n{text}");
    text
}

/// The commands `nova --help` lists under "Commands:", each on a line two
/// spaces in (a description that wraps is further in), clap's `help` left
/// out.
fn commands(top: &str) -> Vec<String> {
    top.split('\n')
        .skip_while(|line| *line != "Commands:")
        .skip(1)
        .take_while(|line| !line.is_empty())
        .filter(|line| line.starts_with("  ") && !line.starts_with("   "))
        .filter_map(|line| line.split_whitespace().next())
        .filter(|name| *name != "help")
        .map(str::to_string)
        .collect()
}

#[test]
fn every_commands_help_matches_its_snapshot() {
    let home = std::env::temp_dir().join("nova-stability-test-home");
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).expect("make the test's NOVA_HOME");
    let top = help(&home, &[]);
    let names = commands(&top);
    assert!(names.len() >= 20, "{names:?} from:\n{top}");
    let mut pages = vec![Page {
        name: "help".to_string(),
        description: "nova --help".to_string(),
        text: top,
    }];
    for name in names {
        pages.push(Page {
            text: help(&home, &[&name]),
            description: format!("nova {name} --help"),
            name: format!("help_{name}"),
        });
    }
    assert_all("help", &pages);
}

#[test]
fn the_usage_line_names_nova() {
    // Tested with `.exe` on every system, as Windows runs it.
    assert_eq!(
        normalise(
            "Usage: nova.exe build [OPTIONS] [FILE]\r\n\r\nOptions:\r\n",
            ".exe"
        ),
        "Usage: nova build [OPTIONS] [FILE]\n\nOptions:\n"
    );
    assert_eq!(
        normalise(
            "Usage: nova.exe run [FILE]\n       nova.exe run <COMMAND>\n",
            ".exe"
        ),
        "Usage: nova run [FILE]\n       nova run <COMMAND>\n"
    );
    // Elsewhere the name stays as it is.
    assert_eq!(
        normalise("  build  Run nova.exe build\n", ".exe"),
        "  build  Run nova.exe build\n"
    );
    assert_eq!(
        normalise("Usage: nova.exe parse <FILE>\n", ""),
        "Usage: nova.exe parse <FILE>\n"
    );
    assert_eq!(
        normalise("Usage: nova parse <FILE>\r\n", ""),
        "Usage: nova parse <FILE>\n"
    );
    // A line's trailing spaces are dropped, as clap's blank line among
    // `nova check --help`'s possible values has ten.
    assert_eq!(
        normalise(
            "  - wasm: A WASM module\n          \n  [default: native] \r\n",
            ""
        ),
        "  - wasm: A WASM module\n\n  [default: native]\n"
    );
}
