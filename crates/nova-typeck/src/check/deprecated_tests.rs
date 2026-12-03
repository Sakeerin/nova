//! E0106, a use of a deprecated item outside its module (spec
//! `docs/superpowers/specs/2026-12-01-phase-6-3-before-the-freeze-design.md`
//! §3.1.5): each kind of use, one label at the use, none in the item's own
//! module, at an import or for a call the compiler writes, one a span, and
//! one inside a deprecated item.

use super::*;
use nova_diagnostics::{FileDb, FileId};
use nova_lexer::lex;
use nova_parser::parse;

/// `main` and `old`, checked together with std, each under its own file:
/// the E0106s, each as its words, then each label with the text it
/// covers and its file's name, then its notes' and fixes' counts.
fn warnings(main_src: &str, old_src: &str) -> Vec<String> {
    let mut db = FileDb::new();
    let ids = [db.add("main", main_src), db.add("old", old_src)];
    let parse_one = |src: &str, id: FileId| {
        let (tokens, lex_errors) = lex(src, id);
        assert!(lex_errors.is_empty(), "lex errors: {lex_errors:?}");
        let (ast, parse_errors) = parse(&tokens, id);
        assert!(parse_errors.is_empty(), "parse errors: {parse_errors:?}");
        ast.expect("an AST")
    };
    let (main, old) = (parse_one(main_src, ids[0]), parse_one(old_src, ids[1]));
    let mut sources = [
        nova_resolver::ModuleSource::new("main", &main),
        nova_resolver::ModuleSource::new("old", &old),
    ];
    nova_resolver::name_imports(&mut sources);
    let std_files: Vec<FileId> = nova_resolver::STD_MODULES
        .iter()
        .map(|_| FileId::DUMMY)
        .collect();
    let resolved = nova_resolver::resolve_program(&sources, &std_files, None);
    assert!(
        resolved.diagnostics.is_empty(),
        "{:#?}",
        resolved.diagnostics
    );
    let result = check(&resolved.file, &resolved.definitions);
    let errors: Vec<&Diagnostic> = result
        .diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .collect();
    assert!(errors.is_empty(), "{errors:#?}");
    result
        .diagnostics
        .iter()
        .filter(|d| d.code == "E0106")
        .map(|d| {
            assert_eq!(d.severity, Severity::Warning);
            let labels: Vec<String> = d
                .labels
                .iter()
                .map(|l| {
                    let (name, src) = if l.span.file == ids[0] {
                        ("main", main_src)
                    } else {
                        ("old", old_src)
                    };
                    let at = &src[l.span.start as usize..l.span.end as usize];
                    format!("{}:{at}:{}", name, l.message)
                })
                .collect();
            format!(
                "{} {labels:?} {} {}",
                d.message,
                d.notes.len(),
                d.fixes.len()
            )
        })
        .collect()
}

/// `old`: a deprecated function, const, record, sum, trait, a trait's
/// method, inherent methods and an associated function, each used inside
/// `old` too, where nothing warns.
const OLD: &str = "\
@deprecated(\"use add\")\npub fn old_add(a: Int, b: Int) -> Int { a + b }\n\
@deprecated(\"use LIMIT\")\npub const MAX: Int = 10\n\
@deprecated(\"use Pair\")\npub record Point { pub x: Int, pub y: Int }\n\
@deprecated(\"use Hue\")\npub type Shade = | Light | Dark(Int)\n\
@deprecated(\"use Measure\")\npub trait Old { fn o(self) -> Int }\n\
pub trait Shape {\n    @deprecated(\"use size\")\n    fn area(self) -> Int\n    fn size(self) -> Int\n    \
@deprecated(\"use fresh\")\n    fn make() -> Self\n}\n\
pub record Counter { pub n: Int }\n\
impl Counter {\n    @deprecated(\"use bump\")\n    pub fn incr(self) -> Counter { Counter { n: self.n + 1 } }\n    \
@deprecated(\"use zero\")\n    pub fn start() -> Counter { Counter { n: 0 } }\n}\n\
impl Shape for Counter {\n    fn area(self) -> Int { self.n }\n    fn size(self) -> Int { self.n }\n    \
fn make() -> Counter { Counter { n: 1 } }\n}\n\
impl Old for Counter { fn o(self) -> Int { self.n } }\n\
pub fn inside(p: Point, s: Shade) -> Int {\n    let c = Counter::start().incr()\n    \
let _ = Counter::make()\n    let d = match s {\n        Light => 0\n        Dark(n) => n\n    }\n    \
old_add(p.x, MAX) + c.area() + c.o() + d\n}\n";

/// Each kind of use from another module: a function called and as a
/// value, a const, a record in a signature, an annotation, a type
/// argument and a literal, a sum's variants bare and qualified
/// in an expression and a pattern, a trait as a bound, in a `where` clause
/// and in an impl's header, an associated function and a trait's one by
/// `Type::f`, and inherent and trait methods on a concrete type and
/// through a bound; one E0106 each, one label at the use, no note or fix,
/// and one for a provided trait method's parameter, which two item passes
/// meet.
#[test]
fn each_kind_of_use_outside_the_module_warns_once_at_the_use() {
    let main = "\
import old::{old_add, MAX, Point, Shade, Light, Old, Shape, Counter}\n\
record Mine { n: Int }\n\
impl Old for Mine { fn o(self) -> Int { self.n } }\n\
fn sig(p: Point) -> Int { p.x }\n\
trait Tr { fn d(self, p: Point) -> Int { p.y } }\n\
fn bound<T: Old>(x: T) -> Int { x.o() }\n\
fn wh<T>(x: T) -> Int where T: Old { x.o() }\n\
fn via<T: Shape>(x: T) -> Int { x.area() }\n\
fn main() {\n    let f = old_add\n    let a = old_add(1, MAX)\n    let q: Option<Point> = None\n    \
let p = Point { x: f(a, 1), y: 2 }\n    let s = Light\n    \
let t = Shade::Dark(3)\n    let n = match t {\n        Light => 0\n        Shade::Dark(k) => k\n    }\n    \
let c = Counter::start()\n    let m = Counter::make()\n    let total = c.incr().n + c.area() + m.n\n    \
let _ = (q, s, n, total, sig(p), bound(Mine { n: 1 }), wh(c), via(c))\n}\n";
    let got = warnings(main, OLD);
    let want = [
        "`Point` is deprecated: use Pair [\"main:Point:deprecated\"] 0 0",
        "`Old` is deprecated: use Measure [\"main:Old:deprecated\"] 0 0",
        "`Point` is deprecated: use Pair [\"main:Point:deprecated\"] 0 0",
        "`Old` is deprecated: use Measure [\"main:Old:deprecated\"] 0 0",
        "`Old` is deprecated: use Measure [\"main:Old:deprecated\"] 0 0",
        "`Shape::area` is deprecated: use size [\"main:area:deprecated\"] 0 0",
        "`old_add` is deprecated: use add [\"main:old_add:deprecated\"] 0 0",
        "`old_add` is deprecated: use add [\"main:old_add:deprecated\"] 0 0",
        "`MAX` is deprecated: use LIMIT [\"main:MAX:deprecated\"] 0 0",
        "`Point` is deprecated: use Pair [\"main:Point:deprecated\"] 0 0",
        "`Point` is deprecated: use Pair [\"main:Point:deprecated\"] 0 0",
        "`Shade` is deprecated: use Hue [\"main:Light:deprecated\"] 0 0",
        "`Shade` is deprecated: use Hue [\"main:Shade:deprecated\"] 0 0",
        "`Shade` is deprecated: use Hue [\"main:Light:deprecated\"] 0 0",
        "`Shade` is deprecated: use Hue [\"main:Shade:deprecated\"] 0 0",
        "`Counter::start` is deprecated: use zero [\"main:start:deprecated\"] 0 0",
        "`Shape::make` is deprecated: use fresh [\"main:make:deprecated\"] 0 0",
        "`Counter::incr` is deprecated: use bump [\"main:incr:deprecated\"] 0 0",
        "`Shape::area` is deprecated: use size [\"main:area:deprecated\"] 0 0",
    ];
    assert_eq!(got, want, "{got:#?}");
}

/// Not a use: an import alone, `old`'s own uses, a method of a deprecated
/// trait that is not deprecated itself, and a type no name of the program
/// writes; a use inside the program's own deprecated item still warns.
#[test]
fn an_import_a_modules_own_use_and_an_undeprecated_method_do_not_warn() {
    let main = "\
import old::{old_add, Point, Old, Counter, inside, Light}\n\
@deprecated(\"use g\")\npub fn wrapper(c: Counter) -> Int { old_add(c.o(), inside(c.pt(), Light)) }\n\
impl Counter { pub fn pt(self) -> Point { Point { x: self.n, y: 0 } } }\n\
fn main() {\n    let c = Counter { n: 1 }\n    let _ = c.o()\n}\n";
    let got = warnings(main, OLD);
    let want = [
        "`Point` is deprecated: use Pair [\"main:Point:deprecated\"] 0 0",
        "`old_add` is deprecated: use add [\"main:old_add:deprecated\"] 0 0",
        "`Shade` is deprecated: use Hue [\"main:Light:deprecated\"] 0 0",
        "`Point` is deprecated: use Pair [\"main:Point:deprecated\"] 0 0",
    ];
    assert_eq!(got, want, "{got:#?}");
}
