//! A site's public API as plain text, one page at a time: what the
//! stability snapshot tests hold (spec
//! `docs/superpowers/specs/2026-11-29-phase-6-2-the-stability-policy-design.md`
//! §4.1).

use crate::model::{Impl, Item, Member, MemberKind, Module, Package, Site};

/// One page of a site's public API as plain text: what the stability
/// snapshot tests hold (6.2).
pub struct Outline {
    /// The page's title: `std` for std's front page (its builtin
    /// functions and primitive types), else the module's, `std::core`
    /// or `app::util`.
    pub title: String,
    /// The page's public signatures, one a line, in a fixed order, with
    /// no docs.
    pub text: String,
}

impl Site {
    /// Every page's public API, as plain text, sorted by title.
    pub fn outline(&self) -> Vec<Outline> {
        let mut pages = Vec::new();
        for p in &self.packages {
            if p.std {
                pages.push(Outline {
                    title: p.name.clone(),
                    text: front(p),
                });
            }
            for m in &p.modules {
                pages.push(Outline {
                    title: m.qual.clone(),
                    text: module(m),
                });
            }
        }
        pages.sort_by(|a, b| a.title.cmp(&b.title));
        pages
    }
}

/// std's front page: its builtins, sorted, then its primitive types,
/// sorted, each with its impls.
fn front(p: &Package) -> String {
    let mut out = String::new();
    let mut builtins: Vec<(&str, String)> = p
        .builtins
        .iter()
        .map(|b| (b.name, plain(&b.signature)))
        .collect();
    builtins.sort();
    for (_, signature) in builtins {
        line(&mut out, 0, &signature);
    }
    let mut primitives: Vec<_> = p.primitives.iter().collect();
    primitives.sort_by_key(|pr| pr.name);
    for pr in primitives {
        line(&mut out, 0, &format!("primitive {}", pr.name));
        impls(&mut out, 2, &pr.impls);
    }
    out
}

/// A module's page: its items sorted by name, then kind, each with its
/// members and impls two spaces in; then its impls on other types.
fn module(m: &Module) -> String {
    let mut out = String::new();
    let mut items: Vec<&Item> = m.items.iter().collect();
    items.sort_by(|a, b| (&a.name, a.kind.word()).cmp(&(&b.name, b.kind.word())));
    for item in items {
        line(
            &mut out,
            0,
            &marked(item.deprecated.is_some(), plain(&item.signature)),
        );
        // Fields and variants in their order; a trait's associated types,
        // then its methods, each sorted.
        let of = |kind: MemberKind| item.members.iter().filter(move |m| m.kind == kind);
        for m in of(MemberKind::Field).chain(of(MemberKind::Variant)) {
            line(&mut out, 2, &plain(&m.signature));
        }
        for kind in [MemberKind::AssocType, MemberKind::Method] {
            for signature in sorted(of(kind)) {
                line(&mut out, 2, &signature);
            }
        }
        if item.hidden_fields {
            line(&mut out, 2, "(private fields)");
        }
        impls(&mut out, 2, &item.impls);
    }
    impls(&mut out, 0, &m.other_impls);
    out
}

/// `line` starting `@deprecated ` for a deprecated item or member, its
/// note left out: a reworded note is docs, which the outline leaves out
/// (6.3).
fn marked(deprecated: bool, line: String) -> String {
    if deprecated {
        format!("@deprecated {line}")
    } else {
        line
    }
}

/// `members`' signatures, sorted by name, then signature; a provided
/// method's ends ` { ... }`, read as Nova with its body left out, and a
/// deprecated one's starts `@deprecated ` (6.3).
fn sorted<'m>(members: impl Iterator<Item = &'m Member>) -> Vec<String> {
    let mut named: Vec<(&str, String)> = members
        .map(|m| {
            let signature = plain(&m.signature);
            let line = if m.provided {
                format!("{signature} {{ ... }}")
            } else {
                signature
            };
            (m.name.as_str(), marked(m.deprecated.is_some(), line))
        })
        .collect();
    named.sort();
    named.into_iter().map(|(_, signature)| signature).collect()
}

/// `impls`, sorted by header, then members: each header `depth` spaces
/// in, then, two more, a trait impl's bindings, sorted, then its methods,
/// sorted: an inherent impl's `methods`, a trait impl's `trait_methods`
/// (6.3), as a trait lists its associated types, then its methods.
fn impls(out: &mut String, depth: usize, impls: &[Impl]) {
    let mut blocks: Vec<(String, Vec<String>)> = impls
        .iter()
        .map(|i| {
            let mut members = sorted(i.bindings.iter());
            members.extend(sorted(i.methods.iter().chain(&i.trait_methods)));
            (plain(&i.header), members)
        })
        .collect();
    blocks.sort();
    for (header, members) in blocks {
        line(out, depth, &header);
        for m in members {
            line(out, depth + 2, &m);
        }
    }
}

fn line(out: &mut String, depth: usize, text: &str) {
    out.push_str(&" ".repeat(depth));
    out.push_str(text);
    out.push('\n');
}

/// A signature's HTML as plain text, on one line: its tags dropped, the
/// five entities [`crate::escape`] writes decoded, `&amp;` last, and each
/// line break joined with the indentation after it: nothing after an
/// opening bracket or before a closing one, a comma just before a closing
/// bracket dropped, one space elsewhere. Every other gap is already
/// nothing or one space (`signature::gap`), and a string's spaces stay.
fn plain(html: &str) -> String {
    let mut text = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(at) = rest.find('<') {
        text.push_str(&rest[..at]);
        rest = rest[at..].find('>').map_or("", |end| &rest[at + end + 1..]);
    }
    text.push_str(rest);
    let text = text
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&");
    let mut out = String::with_capacity(text.len());
    for (k, next) in text.split('\n').enumerate() {
        let next = if k == 0 {
            next
        } else {
            next.trim_start_matches([' ', '\t'])
        };
        if k > 0 && !next.is_empty() {
            let closes = next.starts_with([')', ']', '>', '}']);
            if closes && out.ends_with(',') {
                out.pop();
            } else if !closes && !out.ends_with(['(', '[', '<', '{']) {
                out.push(' ');
            }
        }
        out.push_str(next);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{document_package, sample_site, Failure};
    use std::path::{Path, PathBuf};

    /// A fresh, empty directory with a fixed name, so each run replaces the
    /// last.
    fn fresh(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("nova-doc-outline-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        dir
    }

    /// The site of the library `lib` in a package `shapes` written to
    /// `dir`.
    fn site_of(dir: &Path, lib: &str) -> Site {
        std::fs::write(
            dir.join("nova.toml"),
            "[package]\nname = \"shapes\"\nversion = \"0.1.0\"\nedition = \"2026\"\n",
        )
        .unwrap();
        std::fs::write(dir.join("src/lib.nova"), lib).unwrap();
        match document_package(dir) {
            Ok(d) => d.site,
            Err(Failure::Diagnostics { db, diagnostics }) => panic!(
                "{}",
                nova_diagnostics::render::render_to_string(&db, &diagnostics)
            ),
            Err(Failure::Other(why)) => panic!("{why}"),
        }
    }

    /// The outline of the library `lib` in a package written to `dir`, by
    /// its pages' titles.
    fn outline_of(dir: &Path, lib: &str) -> Vec<Outline> {
        site_of(dir, lib).outline()
    }

    fn page<'o>(outline: &'o [Outline], title: &str) -> &'o str {
        &outline
            .iter()
            .find(|o| o.title == title)
            .unwrap_or_else(|| panic!("no page {title}"))
            .text
    }

    #[test]
    fn the_sample_sites_pages_in_order() {
        let outline = sample_site().outline();
        let titles: Vec<&str> = outline.iter().map(|o| o.title.as_str()).collect();
        assert_eq!(titles, ["app", "app::util", "std", "std::core"]);
        // Sorted whatever order the site holds its packages in.
        let mut site = sample_site();
        site.packages.reverse();
        let again: Vec<String> = site.outline().into_iter().map(|o| o.title).collect();
        assert_eq!(again, titles);
        // A field, its link dropped, then the note for the private ones.
        assert_eq!(
            page(&outline, "app"),
            "pub record Point\n  pub x: Int\n  (private fields)\n"
        );
        assert_eq!(page(&outline, "app::util"), "");
        // The builtin, `-&gt;` decoded, then the primitive.
        assert_eq!(
            page(&outline, "std"),
            "fn println(String) -> ()\nprimitive Int\n"
        );
        assert_eq!(page(&outline, "std::core"), "");
    }

    #[test]
    fn a_signature_is_its_text_on_one_line() {
        // Tags dropped, the five entities decoded, `&amp;` last.
        assert_eq!(
            plain(
                "<span class=\"kw\">pub</span> <a href=\"../a.html#x\">Vec</a>&lt;T&gt; \
                 &quot;&#39;&amp;lt;&quot;"
            ),
            "pub Vec<T> \"'&lt;\""
        );
        // Nothing after an opening bracket or before a closing one, a
        // comma before a closing bracket dropped, one space elsewhere.
        assert_eq!(
            plain("fn far(\n    self,\n    to: Int,\n) -&gt; Int"),
            "fn far(self, to: Int) -> Int"
        );
        assert_eq!(plain("impl&lt;\n  T,\n&gt; [T] {\n}"), "impl<T> [T] {}");
        assert_eq!(
            plain("fn f&lt;T&gt;(x: T) -&gt; T\n    where T: Show,\n    T: Eq"),
            "fn f<T>(x: T) -> T where T: Show, T: Eq"
        );
        assert_eq!(plain("f(\n\ta,\n\tb\n)"), "f(a, b)");
        // A string keeps its spaces.
        assert_eq!(
            plain("const S: String = <span class=\"lit\">&quot;a  b&quot;</span>"),
            "const S: String = \"a  b\""
        );
    }

    const SHAPES: &str = "/// A rectangle.\npub record Rect {\n    pub w: Int,\n    pub h: Int,\n}\n\nimpl Rect {\n    /// Its area.\n    pub fn area(self) -> Int { self.w * self.h }\n\n    /// A square.\n    pub fn square(\n        side: Int,\n    ) -> Rect {\n        Rect { w: 1, h: 1 }\n    }\n}\n\n/// What can be measured.\npub trait Measure {\n    /// The size.\n    fn size(self) -> Int\n\n    /// Twice the size.\n    fn double(self) -> Int { self.size() * 2 }\n}\n\nimpl Measure for Rect {\n    fn size(self) -> Int { self.area() }\n}\n\nimpl Rect {\n    /// Its width.\n    pub fn width(self) -> Int { self.w }\n}\n\n/// A shape.\npub type Shape =\n    | Square(Int)\n    | Circle(Float)\n\nimpl Int {\n    /// Twice it.\n    pub fn doubled(self) -> Int { self * 2 }\n}\n";

    /// Items, members and impls in their order; a provided method's line
    /// ends ` { ... }`, and a trait impl's methods are under its type-side
    /// header, its trait-side one a header alone (6.3, spec §3.2).
    #[test]
    fn a_page_sorts_its_items_methods_and_impls() {
        let dir = fresh("sorted");
        let outline = outline_of(&dir, SHAPES);
        assert_eq!(
            page(&outline, "shapes"),
            "pub trait Measure\n  fn double(self) -> Int { ... }\n  fn size(self) -> Int\n  \
             impl Measure for Rect\n\
             pub record Rect\n  pub w: Int\n  pub h: Int\n  \
             impl Measure for Rect\n    fn size(self) -> Int\n  \
             impl Rect\n    pub fn area(self) -> Int\n    pub fn square(side: Int) -> Rect\n  \
             impl Rect\n    pub fn width(self) -> Int\n\
             pub type Shape\n  Square(Int)\n  Circle(Float)\n\
             impl Int\n  pub fn doubled(self) -> Int\n"
        );
        // std's pages are there too, and its front page first among them.
        let titles: Vec<&str> = outline.iter().map(|o| o.title.as_str()).collect();
        assert_eq!(titles[..3], ["shapes", "std", "std::bytes"]);
        let front = page(&outline, "std");
        assert!(front.contains("\nprimitive Int\n"), "{front}");
        assert!(front.contains("\n  impl Int\n    pub fn "), "{front}");
    }

    /// A trait impl's binding prints from `type` to its type, then its
    /// methods, each sorted, under the impl's type-side header (6.3, spec
    /// §3.2); neither is in any HTML page, which shows the impl's header
    /// alone, nor under the trait's copy of the header.
    #[test]
    fn a_trait_impls_binding_and_methods_are_in_the_outline_alone() {
        let dir = fresh("binding");
        let site = site_of(
            &dir,
            "/// Yields numbers.\npub trait Source {\n    type Item\n    \
             fn take(self, by: Int) -> Int\n    fn peek(self) -> Int { 0 }\n}\n\n\
             /// Counts.\npub record Counter { pub n: Int }\n\n\
             impl Source for Counter {\n    type Item = [Int]\n    \
             fn take(self, step: Int) -> Int { self.n + step }\n    \
             fn peek(self) -> Int { self.n }\n}\n",
        );
        assert_eq!(
            page(&site.outline(), "shapes"),
            "pub record Counter\n  pub n: Int\n  impl Source for Counter\n    \
             type Item = [Int]\n    fn peek(self) -> Int\n    \
             fn take(self, step: Int) -> Int\n\
             pub trait Source\n  type Item\n  fn peek(self) -> Int { ... }\n  \
             fn take(self, by: Int) -> Int\n  impl Source for Counter\n"
        );
        let html: String = crate::render::pages(&site)
            .into_iter()
            .filter(|(path, _)| path.starts_with("shapes/"))
            .map(|(_, html)| html)
            .collect();
        assert!(html.contains("impl"), "{html}");
        assert!(
            !html.contains("step"),
            "a trait impl's method in a page: {html}"
        );
        assert!(
            !html.contains("{ ... }"),
            "a default body in a page: {html}"
        );
        assert!(!html.contains("[Int]"), "a binding in a page: {html}");
    }

    /// A library deprecating a function, a record, an inherent method and
    /// a provided trait method, with a note to escape (6.3).
    const DEPRECATING: &str = "/// Adds.\n@deprecated(\"use `add` <now> & \\\"then\\\"\")\npub fn old_add(a: Int, b: Int) -> Int { a + b }\n\n\
         pub fn add(a: Int, b: Int) -> Int { a + b }\n\n\
         @deprecated(\"use Pair\")\npub record Point { pub x: Int }\n\n\
         pub record Counter { pub n: Int }\n\n\
         impl Counter {\n    pub fn bump(self) -> Counter { self }\n    \
         @deprecated(\"use bump\")\n    pub fn incr(self) -> Counter { self }\n}\n\n\
         pub trait Shape {\n    fn size(self) -> Int\n    \
         @deprecated(\"use size\")\n    fn area(self) -> Int { 0 }\n}\n\n\
         impl Shape for Counter {\n    fn size(self) -> Int { self.n }\n}\n";

    /// A deprecated item's or member's line starts `@deprecated `, the note
    /// left out, so a reworded note leaves the outline as it was; the page
    /// shows "Deprecated: NOTE" after the signature, before the docs, the
    /// note escaped (6.3).
    #[test]
    fn a_deprecated_items_line_is_marked_and_its_page_shows_the_note() {
        let dir = fresh("deprecated");
        let site = site_of(&dir, DEPRECATING);
        let outline = page(&site.outline(), "shapes").to_string();
        assert_eq!(
            outline,
            "pub record Counter\n  pub n: Int\n  impl Counter\n    \
             pub fn bump(self) -> Counter\n    @deprecated pub fn incr(self) -> Counter\n  \
             impl Shape for Counter\n    fn size(self) -> Int\n\
             @deprecated pub record Point\n  pub x: Int\n\
             pub trait Shape\n  @deprecated fn area(self) -> Int { ... }\n  \
             fn size(self) -> Int\n  impl Shape for Counter\n\
             pub fn add(a: Int, b: Int) -> Int\n\
             @deprecated pub fn old_add(a: Int, b: Int) -> Int\n"
        );
        let reworded = DEPRECATING.replace("use bump", "call bump");
        assert_eq!(page(&outline_of(&dir, &reworded), "shapes"), outline);
        let html: String = crate::render::pages(&site)
            .into_iter()
            .filter(|(path, _)| path.starts_with("shapes/"))
            .map(|(_, html)| html)
            .collect();
        let note =
            "<p class=\"note\">Deprecated: use `add` &lt;now&gt; &amp; &quot;then&quot;</p>\n";
        let at = html.find(note).unwrap_or_else(|| panic!("no note: {html}"));
        let signature = html.find("old_add</span>").expect("the signature");
        let docs = html.find("Adds.").expect("the docs");
        assert!(signature < at && at < docs, "{html}");
        for n in ["use Pair", "use bump", "use size"] {
            assert!(
                html.contains(&format!("Deprecated: {n}</p>")),
                "{n}: {html}"
            );
        }
        assert_eq!(html.matches("Deprecated: ").count(), 4, "{html}");
    }

    #[test]
    fn a_doc_change_leaves_the_outline_and_a_type_change_does_not() {
        let dir = fresh("changes");
        let before = page(&outline_of(&dir, SHAPES), "shapes").to_string();
        let docs = SHAPES.replace("/// Its area.", "/// Its area, in square units.");
        assert_eq!(page(&outline_of(&dir, &docs), "shapes"), before);
        let typed = SHAPES.replace("side: Int,", "side: Float,");
        let after = page(&outline_of(&dir, &typed), "shapes").to_string();
        assert_ne!(after, before);
        assert!(
            after.contains("    pub fn square(side: Float) -> Rect\n"),
            "{after}"
        );
    }
}
