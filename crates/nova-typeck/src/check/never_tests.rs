//! The checker's tests of what never returns (6.7c0, ADR 0073): `!` is the
//! type of an expression that cannot return, and of nothing else. A `match`
//! whose value has no type yet keeps its variable; a variable, or a part of
//! a larger type, that met `!` takes the type of the value that comes later,
//! and `!` only when none does.

use super::*;
use nova_diagnostics::{FileId, Severity};
use nova_lexer::lex;
use nova_parser::parse;
use nova_resolver::resolve;

const NO: &str = "fn no() -> Bool { false }\n";

fn checked(src: &str) -> (CheckResult, Definitions) {
    let file_id = FileId::DUMMY;
    let (tokens, lex_errors) = lex(&format!("{NO}{src}"), file_id);
    assert!(lex_errors.is_empty(), "lex errors: {lex_errors:?}");
    let (ast, parse_errors) = parse(&tokens, file_id);
    assert!(parse_errors.is_empty(), "parse errors: {parse_errors:?}");
    let resolved = resolve(&ast.expect("an AST"));
    let diagnostics = &resolved.diagnostics;
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    let result = check(&resolved.file, &resolved.definitions);
    (result, resolved.definitions)
}

/// Each error of `src`, as `code: message`.
fn errors(src: &str) -> Vec<String> {
    let (result, _) = checked(src);
    let errors = result.diagnostics.into_iter();
    errors
        .filter(|d| d.severity == Severity::Error)
        .map(|d| format!("{}: {}", d.code, d.message))
        .collect()
}

fn refused_as(src: &str, code: &str) {
    let all = errors(src);
    assert!(!all.is_empty(), "accepted: {src}");
    assert!(all.iter().all(|e| e.starts_with(code)), "{src}\n{all:#?}");
}

/// The type of the local `name`, the first of that name in any function.
fn type_of(src: &str, name: &str) -> String {
    let (result, defs) = checked(src);
    assert!(result.diagnostics.is_empty(), "{:#?}", result.diagnostics);
    let local = result
        .module
        .functions
        .iter()
        .flat_map(|f| &f.locals)
        .find(|l| l.name == name)
        .expect("the local");
    display_ty(&local.ty, &defs)
}

fn assert_type(src: &str, name: &str, ty: &str) {
    assert_eq!(type_of(src, name), ty, "{src}");
}

#[test]
fn a_match_with_an_arm_that_yields_takes_the_type_solved_later() {
    for (none, after) in [
        ("panic(\"none\")", "o = Some(1)"),
        ("return", "o = Some(1)"),
        ("panic(\"none\")", "let n: Int = p"),
    ] {
        assert_type(
            &format!(
                "fn main() {{\n    let mut o = None\n    let p = match o {{ Some(v) => v, None => {none} }}\n    {after}\n}}\n"
            ),
            "p",
            "Int",
        );
    }
    assert_type(
        "fn main() {\n    let id = |v| match v { w => w }\n    let n = id(5)\n}\n",
        "n",
        "Int",
    );
    assert_type(
        "fn main() {\n    let back = |o| { return o }\n    let n = back(5)\n}\n",
        "n",
        "Int",
    );
}

#[test]
fn a_match_whose_arms_all_diverge_is_still_never() {
    assert_type(
        "fn main() {\n    let o = Some(1)\n    let p = match o { Some(v) => { return }, None => panic(\"none\") }\n}\n",
        "p",
        "!",
    );
    // It says nothing of the other branch's type.
    assert_type(
        "fn main() {\n    let o = Some(1)\n    let p = if no() { match o { Some(v) => { return }, None => panic(\"\") } } else { \"s\" }\n}\n",
        "p",
        "String",
    );
    // No value reaches the outer `match`, so no arm of it is missed.
    assert_type(
        "fn main() {\n    let o = Some(1)\n    match match o { Some(v) => { return }, None => panic(\"\") } { 1 => () }\n}\n",
        "o",
        "Option<Int>",
    );
}

#[test]
fn a_variable_that_met_never_first_takes_the_value_s_type() {
    let after = [
        ("Some(panic(\"x\"))", "Some(5)", "Option<Int>"),
        (
            "Some((panic(\"x\"), 1))",
            "Some((\"a\", 2))",
            "Option<(String, Int)>",
        ),
        ("Some([panic(\"x\"); 2])", "Some([5])", "Option<[Int]>"),
        ("Some([panic(\"x\")])", "Some([5])", "Option<[Int]>"),
        (
            "Some(|n: Int| panic(\"x\"))",
            "Some(|n: Int| \"s\")",
            "Option<fn(Int) -> String>",
        ),
    ];
    for (never, value, ty) in after {
        assert_type(
            &format!(
                "fn main() {{\n    let mut o = None\n    if no() {{ o = {never} }}\n    o = {value}\n}}\n"
            ),
            "o",
            ty,
        );
        assert_type(
            &format!("fn main() {{\n    let mut o = {never}\n    o = {value}\n}}\n"),
            "o",
            ty,
        );
    }
    assert_type(
        "fn main() {\n    let f = |g| { if no() { g(panic(\"x\")) } else { g(6) } }\n    let n = f(|k| k + 1)\n}\n",
        "k",
        "Int",
    );
    // The parameter's type is the later call's, though nothing the closure
    // given does with it says so.
    assert_type(
        "fn main() {\n    let f = |g| { if no() { g(panic(\"x\")) } else { g(6) } }\n    let n = f(|k| Some(k))\n}\n",
        "n",
        "Option<Int>",
    );
}

/// The function's own return type comes last, and is one more that gives a
/// type to what `!` met.
#[test]
fn a_variable_that_met_never_takes_the_return_type() {
    for (ret, met, ty) in [
        ("Option<Int>", "panic(\"x\")", "Option<Int>"),
        (
            "Option<fn(Int) -> Int>",
            "|x| panic(\"x\")",
            "Option<fn(Int) -> Int>",
        ),
        (
            "Option<Option<Int>>",
            "Some({ return None })",
            "Option<Option<Int>>",
        ),
    ] {
        let src = format!(
            "fn f() -> {ret} {{\n    let mut o = None\n    if no() {{ o = Some({met}) }}\n    o\n}}\nfn main() {{}}\n"
        );
        assert_type(&src, "o", ty);
    }
}

#[test]
fn a_variable_met_by_never_alone_falls_to_never() {
    for src in [
        "fn main() {\n    let mut o = None\n    if no() { o = Some(panic(\"x\")) }\n}\n",
        "fn main() {\n    let mut o = None\n    let q = None\n    if no() { o = q }\n    if no() { o = Some({ return }) }\n}\n",
        "fn main() {\n    let q = None\n    let mut o = q\n    if no() { o = Some({ return }) }\n}\n",
    ] {
        assert_type(src, "o", "Option<!>");
    }
    assert_type(
        "fn main() {\n    let f = |x: Int| panic(\"x\")\n}\n",
        "f",
        "fn(Int) -> !",
    );
}

/// What `!` met may have been given a type by a pattern, or by a value that
/// is empty, and hold a part nothing solved: that is `!` too.
#[test]
fn a_part_of_what_never_met_falls_to_never() {
    let load = "fn load<T>(f: fn() -> T) -> T { f() }\n";
    for (body, name, ty) in [
        (
            "let mut o = None\n    if no() { o = Some(panic(\"x\")) }\n    let r = match o { Some(p) => match p { Some(w) => 1, None => 2 }, None => 3 }",
            "o",
            "Option<Option<!>>",
        ),
        (
            "let r = load(|| panic(\"x\"))\n    match r { Ok(v) => (), Err(e) => () }",
            "r",
            "Result<!, !>",
        ),
        (
            "let xs = [panic(\"x\")]\n    for x in xs { match x { Some((a, _)) => (), None => () } }",
            "xs",
            "[Option<(!, !)>]",
        ),
        (
            "let mut o = Some(panic(\"x\"))\n    o = Some(None)",
            "o",
            "Option<Option<!>>",
        ),
        (
            "let mut o = Some(panic(\"x\"))\n    o = Some(|k| 1)",
            "o",
            "Option<fn(!) -> Int>",
        ),
    ] {
        let src = format!("{load}fn main() {{\n    {body}\n}}\n");
        assert_type(&src, name, ty);
    }
}

/// An arm that yields what no value ever gave a type, beside one that
/// diverges: `!` met the result, as an assignment's place.
#[test]
fn a_match_that_never_yields_falls_to_never() {
    let last = "fn main() {\n    let mut last = None\n    for i in 0..3 {\n        last = Some(match last { Some(v) => v, None => break })\n    }\n}\n";
    assert_type(last, "last", "Option<!>");
    for arms in [
        "Some(v) => v, None => panic(\"none\")",
        "None => { return }, Some(v) => v",
    ] {
        let src = format!("fn main() {{\n    let o = None\n    let p = match o {{ {arms} }}\n}}\n");
        assert_type(&src, "o", "Option<!>");
        assert_type(&src, "p", "!");
    }
}

/// What an arm leaves inside its value to be known is not given by an arm
/// that never returns, before it or after it.
#[test]
fn an_arm_that_diverges_gives_no_part_of_another_a_type() {
    for value in ["None", "[]", "|k| 1", "(1, None)", "Err(1)"] {
        for arms in [
            format!("0 => {{ return }}, _ => {value}"),
            format!("0 => {value}, _ => {{ return }}"),
            format!("0 => panic(\"x\"), 1 => {value}, _ => {{ return }}"),
        ] {
            let of = |rest: &str| {
                format!("fn f(n: Int) {{\n    let a = match n {{ {arms} }}\n{rest}}}\nfn main() {{ f(1) }}\n")
            };
            refused_as(&of(""), "E0011");
        }
    }
    for arms in ["0 => { return }, _ => None", "0 => None, _ => { return }"] {
        let src =
            format!("fn main() {{\n    let mut a = match 1 {{ {arms} }}\n    a = Some(5)\n}}\n");
        assert_type(&src, "a", "Option<Int>");
    }
}

#[test]
fn a_variable_nothing_met_is_still_e0011() {
    refused_as("fn main() {\n    let o = None\n}\n", "E0011");
    for body in [
        "let p = match None { Some(v) => Some(v), None => None }",
        "let p = match None { Some(v) => panic(\"some\"), None => None }",
        "let mut o = Some(panic(\"x\"))\n    let q = None",
        "let q = match Some(1) { Some(v) => { let r = None ; panic(\"x\") }, None => 1 }",
    ] {
        refused_as(&format!("fn main() {{\n    {body}\n}}\n"), "E0011");
    }
    refused_as(
        "fn main() {\n    let id = |v| match v { w => w }\n}\n",
        "E0011",
    );
}

/// The words name no `!` where the value has a type, only not yet.
#[test]
fn a_message_shows_no_never_for_something_with_a_value() {
    for use_ in ["\"${p}\"", "p.len(1)", "p.field"] {
        let all = errors(&format!(
            "fn main() {{\n    let mut o = None\n    let p = match o {{ Some(v) => v, None => return }}\n    let q = {use_}\n    o = Some(1)\n}}\n"
        ));
        assert!(!all.is_empty(), "{use_}");
        assert!(!all.iter().any(|e| e.contains('!')), "{use_}: {all:#?}");
    }
    // One that does have two types is refused, where its value was lost.
    refused_as(
        "fn main() {\n    let mut o = None\n    if no() { o = Some(panic(\"x\")) }\n    o = Some(5)\n    o = Some(\"s\")\n}\n",
        "E0010",
    );
}

/// A closure bound by `let` that never returns goes on standing where any
/// type is wanted, and an `Int` one takes the type it is given as.
#[test]
fn a_closure_that_never_returns_stands_where_any_type_is_wanted() {
    let die = "fn main() {\n    let die = |m| panic(m)\n    let a = if no() { die(\"a\") } else { 1 }\n    let b = if no() { die(\"b\") } else { \"s\" }\n    if no() { die(\"c\") }\n}\n";
    assert_type(die, "a", "Int");
    assert_type(die, "b", "String");
    assert_type(
        "fn app(f: fn(Int) -> Int) -> Int { f(1) }\nfn main() {\n    let stop = |x| panic(\"stop\")\n    if no() { stop(1) }\n    let n = app(stop)\n}\n",
        "stop",
        "fn(Int) -> Int",
    );
    assert_type(
        "fn main() {\n    let f = |x: Int| { if x > 0 { return panic(\"a\") }; panic(\"b\") }\n    if no() { f(1) }\n    let s = if no() { f(1) } else { \"s\" }\n}\n",
        "s",
        "String",
    );
    // One that can be assigned, or that returns somewhere, is no such.
    assert_type(
        "fn main() {\n    let mut h = |x| panic(\"none\")\n    h = |x| x + 1\n    let y = h(4)\n}\n",
        "y",
        "Int",
    );
    assert_type(
        "fn main() {\n    let f = |x: Int| { if x > 0 { return x }; panic(\"none\") }\n    let y = f(4)\n}\n",
        "y",
        "Int",
    );
}

/// A return type written on it is its type: such a closure is a value's
/// like any other, `todo`s and all.
#[test]
fn a_closure_with_a_return_type_has_that_type() {
    let f = "    let f = |x: Int| -> Int { panic(\"todo\") }\n";
    for (use_, ty) in [
        ("f(1)", "Int"),
        ("-f(1)", "Int"),
        ("\"${f(1)}\"", "String"),
        ("if no() { f(1) } else { 2 }", "Int"),
    ] {
        let src = format!("fn main() {{\n{f}    let y = {use_}\n}}\n");
        assert_type(&src, "y", ty);
    }
    assert_type(
        "fn main() {\n    let f = |x: Int| -> String { panic(\"todo\") }\n    let n = f(1).len()\n}\n",
        "n",
        "Int",
    );
    for (use_, code) in [
        ("let s: String = f(1)", "E0010"),
        ("let b = f(1) == \"x\"", "E0010"),
        ("if no() { f(1) }", "E0010"),
        ("match f(1) { 1 => () }", "E0020"),
    ] {
        refused_as(&format!("fn main() {{\n{f}    {use_}\n}}\n"), code);
    }
}

/// Nor does one that may return `()`, or whose `let` names its type, stand
/// for a value of any type.
#[test]
fn a_closure_with_one_type_stands_for_no_other() {
    refused_as(
        "fn pick(c: Bool) -> Int {\n    let f = |k: Int| { if k > 0 { return }; panic(\"neg\") }\n    let n: Int = if c { f(1) } else { 3 }\n    n\n}\nfn main() {}\n",
        "E0010",
    );
    refused_as(
        "fn main() {\n    let die: fn(String) -> Int = |m| panic(m)\n    let b: String = die(\"a\")\n}\n",
        "E0010",
    );
}

/// A pattern takes what never returns for a value of its own type: what it
/// binds has the type of the value it later stands beside, and no other.
#[test]
fn what_a_pattern_binds_in_what_never_returns_has_a_type() {
    let main = |body: &str, after: &str| {
        format!(
            "type Res = | Good(Int) | Bad(Int)\ntype Opt<T> = | Has(T) | Not\nfn main() {{\n    let mut o = None\n    if no() {{ {body} }}\n{after}}}\n"
        )
    };
    for body in [
        "o = Some(match panic(\"x\") { Has(a) => a, Not => panic(\"y\") })",
        "match { return } { Has((a, _)) => { o = Some(a) }, _ => () }",
        "o = Some(match panic(\"x\") { (a, _) => a })",
        "let q = panic(\"x\")\n match q { Has(a) if no() => { o = Some(a) }, _ => () }",
        "let (a, b) = panic(\"x\")\n o = Some(a)",
        "let (Has(a), _) | (_, Has(a)) = { return }\n o = Some(a)",
    ] {
        assert_type(&main(body, ""), "a", "!");
        assert_type(&main(body, "    o = Some(5)\n"), "a", "Int");
        refused_as(
            &main(body, "    o = Some(5)\n    o = Some(\"s\")\n"),
            "E0010",
        );
    }
    for (body, code) in [
        (
            "let n = match panic(\"x\") { Has(a) => 1, 3 => 2, _ => 3 }",
            "E0010",
        ),
        (
            "let s = match panic(\"x\") { Has(a) => \"${a}\", Not => \"\" }",
            "E0013",
        ),
    ] {
        refused_as(&main(body, "    o = Some(5)\n"), code);
    }
    // There is no value that no arm covers, as before.
    for body in [
        "match panic(\"x\") { Good(a) => () }",
        "match panic(\"x\") { 1 => () }",
        "match panic(\"x\") { a if no() => () }",
        "match panic(\"x\") { }",
        "let Has(a) = panic(\"x\")",
    ] {
        assert_type(&main(body, "    o = Some(5)\n"), "o", "Option<Int>");
    }
}
