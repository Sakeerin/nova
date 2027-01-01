//! Pipeline tests: source → lex → parse → resolve → typeck → MIR.

use nova_diagnostics::FileId;
use nova_lexer::lex;
use nova_mir::lower_module;
use nova_parser::parse;
use nova_resolver::resolve;
use nova_typeck::check;

fn mir_for(src: &str) -> nova_mir::Module {
    let file_id = FileId::DUMMY;
    let (tokens, lex_errors) = lex(src, file_id);
    assert!(lex_errors.is_empty(), "lex errors: {lex_errors:?}");
    let (ast, parse_errors) = parse(&tokens, file_id);
    assert!(parse_errors.is_empty(), "parse errors: {parse_errors:?}");
    let ast = ast.expect("no AST");
    let resolved = resolve(&ast);
    assert!(
        resolved.diagnostics.is_empty(),
        "resolve: {:?}",
        resolved.diagnostics
    );
    let checked = check(&resolved.file, &resolved.definitions);
    assert!(
        checked.diagnostics.is_empty(),
        "typeck: {:?}",
        checked.diagnostics
    );
    lower_module(&checked.module).expect("MIR lowering failed")
}

fn function_names(mir: &nova_mir::Module) -> Vec<&str> {
    mir.functions.iter().map(|f| f.name.as_str()).collect()
}

/// Every statement of the function named `name`, or of its one
/// monomorphised instance (`name.0`, ...), which is how lowering names a
/// top-level function.
fn stmts_of<'m>(mir: &'m nova_mir::Module, name: &str) -> Vec<&'m nova_mir::Stmt> {
    let instance = format!("{name}.");
    let f = mir
        .functions
        .iter()
        .find(|f| f.name == name || f.name.starts_with(&instance))
        .unwrap_or_else(|| panic!("no function `{name}`: {:?}", function_names(mir)));
    f.blocks.iter().flat_map(|b| &b.stmts).collect()
}

fn count_rt(stmts: &[&nova_mir::Stmt], want: nova_mir::RtFunc) -> usize {
    stmts
        .iter()
        .filter(|s| matches!(s, nova_mir::Stmt::CallRuntime { func, .. } if *func == want))
        .count()
}

/// An interpolation of three or more parts lowers to one array of the parts
/// and one n-ary concatenation, not a chain of pairwise ones.
#[test]
fn an_interpolation_of_three_or_more_parts_lowers_to_one_nary_concat() {
    let mir = mir_for(
        "fn s(a: Int, x: String, y: String) -> String { \"a=${a} x=${x} y=${y}\" }\n\
         fn main() { println(s(1, \"p\", \"q\")) }",
    );
    let stmts = stmts_of(&mir, "s");
    assert_eq!(
        count_rt(&stmts, nova_mir::RtFunc::StrConcatN),
        1,
        "{stmts:?}"
    );
    assert_eq!(
        count_rt(&stmts, nova_mir::RtFunc::StrConcat),
        0,
        "{stmts:?}"
    );
    assert_eq!(
        stmts
            .iter()
            .filter(|s| matches!(s, nova_mir::Stmt::MakeArray { .. }))
            .count(),
        1,
        "{stmts:?}"
    );
}

/// Exactly two parts keep the single pairwise call: an array there would
/// cost three objects where the pairwise call costs two. A guard, which
/// passes before and after the change; the mutation that applies the n-ary
/// path to two parts is what shows its power.
#[test]
fn an_interpolation_of_two_parts_keeps_the_pairwise_concat() {
    let mir = mir_for(
        "fn s(x: String, y: String) -> String { \"${x}${y}\" }\n\
         fn main() { println(s(\"p\", \"q\")) }",
    );
    let stmts = stmts_of(&mir, "s");
    assert_eq!(
        count_rt(&stmts, nova_mir::RtFunc::StrConcat),
        1,
        "{stmts:?}"
    );
    assert_eq!(
        count_rt(&stmts, nova_mir::RtFunc::StrConcatN),
        0,
        "{stmts:?}"
    );
}

/// An `.await` inside one part of a three-part interpolation still splits
/// the body, and the interpolation still lowers to the n-ary call. The
/// existing `.await`-inside-interpolation test uses a one-part
/// interpolation, which never reaches the n-ary branch.
#[test]
fn an_await_inside_a_three_part_interpolation_suspends_and_lowers_to_one_nary_concat() {
    let mir = mir_for(
        "async fn g() -> Int { 1 }\n\
         async fn f() -> String { \"a${g().await}b\" }\n\
         fn main() { let x = f() }",
    );
    assert_eq!(
        resume_states(&mir, "f"),
        2,
        "an `.await` inside a three-part interpolation suspends"
    );
    let all: Vec<&nova_mir::Stmt> = mir
        .functions
        .iter()
        .filter(|f| f.name.starts_with("f."))
        .flat_map(|f| f.blocks.iter().flat_map(|b| &b.stmts))
        .collect();
    assert_eq!(count_rt(&all, nova_mir::RtFunc::StrConcatN), 1, "{all:?}");
    assert_eq!(count_rt(&all, nova_mir::RtFunc::StrConcat), 0, "{all:?}");
}

#[test]
fn hello_world_lowers() {
    let mir = mir_for("fn main() { println(\"hi\") }");
    assert_eq!(function_names(&mir), vec!["main"]);
}

#[test]
fn fibonacci_lowers() {
    let mir = mir_for(
        "fn fib(n: Int) -> Int {\n\
             if n <= 1 { n } else { fib(n - 1) + fib(n - 2) }\n\
         }\n\
         fn main() { println(\"${fib(10)}\") }",
    );
    let names = function_names(&mir);
    assert!(names.contains(&"main"));
    assert!(
        names.iter().any(|n| n.starts_with("fib.")),
        "names: {names:?}"
    );
}

#[test]
fn generics_monomorphize_per_instance() {
    let mir = mir_for(
        "fn identity<T>(x: T) -> T { x }\n\
         fn main() {\n\
             let n = identity(1)\n\
             let s = identity(\"s\")\n\
             println(\"${n}${s}\")\n\
         }",
    );
    let names = function_names(&mir);
    assert!(
        names
            .iter()
            .any(|n| n.starts_with("identity.") && n.ends_with("$i")),
        "names: {names:?}"
    );
    assert!(
        names
            .iter()
            .any(|n| n.starts_with("identity.") && n.ends_with("$s")),
        "names: {names:?}"
    );
    // Two instances + main.
    assert_eq!(mir.functions.len(), 3);
}

#[test]
fn match_on_enum_lowers_to_switch() {
    let mir = mir_for(
        "type Shape = | Circle(Int) | Rect(Int, Int) | Empty\n\
         fn area(s: Shape) -> Int {\n\
             match s { Circle(r) => 3 * r * r, Rect(w, h) => w * h, Empty => 0, }\n\
         }\n\
         fn main() { println(\"${area(Circle(10))}\") }",
    );
    let area = mir
        .functions
        .iter()
        .find(|f| f.name.starts_with("area."))
        .expect("area lowered");
    let has_switch = area
        .blocks
        .iter()
        .any(|b| matches!(b.term, nova_mir::Terminator::Switch { .. }));
    assert!(has_switch, "match should lower to a Switch terminator");
}

#[test]
fn records_lower_to_make_and_field() {
    let mir = mir_for(
        "record Point { x: Int, y: Int }\n\
         fn main() {\n\
             let p = Point { x: 3, y: 4 }\n\
             println(\"${p.x}\")\n\
         }",
    );
    let main = mir
        .functions
        .iter()
        .find(|f| f.name == "main")
        .expect("main");
    let has_make = main.blocks.iter().any(|b| {
        b.stmts
            .iter()
            .any(|s| matches!(s, nova_mir::Stmt::MakeRecord { .. }))
    });
    let has_field = main.blocks.iter().any(|b| {
        b.stmts
            .iter()
            .any(|s| matches!(s, nova_mir::Stmt::RecordField { .. }))
    });
    assert!(has_make, "record literal should lower to MakeRecord");
    assert!(has_field, "field access should lower to RecordField");
}

#[test]
fn field_assignment_lowers_to_set_field() {
    let mir = mir_for(
        "record Point { x: Int, y: Int }\n\
         fn main() {\n\
             let mut p = Point { x: 3, y: 4 }\n\
             p.y = 5\n\
             println(\"${p.y}\")\n\
         }",
    );
    let main = mir
        .functions
        .iter()
        .find(|f| f.name == "main")
        .expect("main");
    let stmts: Vec<&nova_mir::Stmt> = main.blocks.iter().flat_map(|b| b.stmts.iter()).collect();
    let sets: Vec<&nova_mir::Stmt> = stmts
        .iter()
        .copied()
        .filter(|s| matches!(s, nova_mir::Stmt::SetField { .. }))
        .collect();
    assert_eq!(sets.len(), 1, "one field store, got {sets:?}");
    let nova_mir::Stmt::SetField { index, ty, .. } = sets[0] else {
        unreachable!("filtered to SetField")
    };
    // `y` is the second field, so the store offset is 8*1 — the same offset
    // `RecordField` loads it from.
    assert_eq!(*index, 1);
    assert_eq!(*ty, nova_mir::MirTy::I64);
}

#[test]
fn generic_record_monomorphizes_field_types() {
    // A generic record used at two element types compiles without error;
    // the point is that lowering handles Record args after substitution.
    let mir = mir_for(
        "record Box<T> { value: T }\n\
         fn main() {\n\
             let a = Box { value: 1 }\n\
             let b = Box { value: \"hi\" }\n\
             println(\"${a.value} ${b.value}\")\n\
         }",
    );
    assert!(mir.functions.iter().any(|f| f.name == "main"));
}

#[test]
fn unreferenced_functions_are_not_emitted() {
    let mir = mir_for("fn unused() { }\nfn main() { }");
    assert_eq!(function_names(&mir), vec!["main"]);
}

#[test]
fn std_core_types_used_without_methods_emit_no_symbols() {
    // `std/core` is compiled into every program as the implicit prelude (ADR
    // 0004), and it grows every phase (already ~20 methods across
    // Option/Result/Display/Debug/Eq/Ord/Clone/Default), so reachability
    // pruning rooted at `main` (`crates/nova-mir/src/mono.rs`) is the only
    // reason a Nova binary isn't bloated by the whole standard library.
    //
    // This is materially stronger than `hello_world_lowers`: that test's
    // `main` never mentions `Option`/`Result` at all, so it can't tell "no
    // std/core symbol leaked" apart from "typeck/lowering never even touched
    // a std/core generic" — a much easier bar to clear. Here `main` binds a
    // `None`, a `Some`, an `Ok`, and an `Err` (all four Option/Result
    // variants) and pattern-matches one of them, so both typeck and MIR
    // lowering must handle std/core's generic sum types directly.
    // Constructing a variant lowers to `MakeVariant` and matching lowers to
    // a `Switch` — neither is a call — and `main` calls none of
    // `Option`/`Result`'s methods (`is_some`, `is_none`, `map`, `and_then`,
    // `unwrap`, `unwrap_or`, `ok_or`, `is_ok`, `is_err`, `map_err`, ...), so
    // pruning must still emit `main` alone.
    let mir = mir_for(
        "fn main() {\n\
             let none_val: Option<Int> = None\n\
             let some_val = Some(1)\n\
             let ok_val: Result<Int, String> = Ok(2)\n\
             let err_val: Result<Int, String> = Err(\"e\")\n\
             match some_val {\n\
                 Some(_) => println(\"some\"),\n\
                 None => println(\"none\"),\n\
             }\n\
         }",
    );
    let names = function_names(&mir);
    assert_eq!(
        names,
        vec!["main"],
        "constructing std/core types without calling their methods leaked a \
         symbol into the module: {names:?}"
    );
}

/// The `std/collections` half of the same guarantee (Phase 2.2a, Task 9).
/// `std/collections` is compiled into every program alongside `std/core`, and
/// it is now ~20 methods across `Vec`/`Map`/`Set` — plus, through `Map`, the
/// `Hash`/`Eq` impls and `mix64` those pull in from `std/core`. Reachability
/// pruning rooted at `main` (`crates/nova-mir/src/mono.rs`) is the only reason
/// a program that never touches a collection does not pay for all of it.
///
/// The program below is deliberately *not* trivial: it uses a repeat-array
/// literal (`[0; n]`, the feature `Vec` and `Map` are built on), a record with
/// an inherent method, a generic function, and an `Option` it matches on. So
/// typeck and MIR lowering both run over the same machinery the collections
/// use — it is only the collections themselves that are absent.
///
/// The marker list is checked for non-vacuity in the same test: a second
/// program that *does* use `Vec`, `Map` and `Set` must contain every marker.
/// Without that control, a typo'd marker (or a mangling-scheme change) would
/// make the first assertion pass for the wrong reason. Together they are what
/// makes this test fail if pruning broke: were the whole std module emitted,
/// the first program's symbols would look like the second's.
#[test]
fn std_collections_unused_emit_no_symbols() {
    // Every collection symbol is mangled from its impl's nominal head, so
    // these four substrings cover the module: `Vec_T.*`, `Map_K_V.*`,
    // `Set_T.*`, and `Map`'s private `mix64` dependency in std/core.
    const MARKERS: [&str; 4] = ["Vec_T", "Map_K_V", "Set_T", "mix64"];

    let mir = mir_for(
        "record P { v: Int }\n\
         impl P { fn scaled(self, k: Int) -> Int { self.v * k } }\n\
         fn first<T>(xs: [T], fallback: T) -> T {\n\
             if xs.len() == 0 { fallback } else { xs[0] }\n\
         }\n\
         fn main() {\n\
             let n = 3\n\
             let a = [7; n]\n\
             let p = P { v: first(a, 0) + a.len() }\n\
             let o: Option<Int> = Some(p.scaled(2))\n\
             match o { Some(x) => println(\"${x}\"), None => println(\"none\"), }\n\
         }",
    );
    let names = function_names(&mir);
    for marker in MARKERS {
        assert!(
            !names.iter().any(|n| n.contains(marker)),
            "a program that touches no collection emitted a `{marker}` symbol — \
             std/collections is no longer pruned and every Nova binary just \
             grew: {names:?}"
        );
    }

    // Control: the markers are real, so the assertion above is not vacuous.
    let used = mir_for(
        "fn main() {\n\
             let mut v = Vec::new()\n\
             v.push(1)\n\
             let mut m = Map::new()\n\
             let _ = m.insert(1, 2)\n\
             let mut s = Set::new()\n\
             let _ = s.insert(3)\n\
             println(\"${v.len()} ${m.len()} ${s.len()}\")\n\
         }",
    );
    let used_names = function_names(&used);
    for marker in MARKERS {
        assert!(
            used_names.iter().any(|n| n.contains(marker)),
            "marker `{marker}` matches no symbol even when the collections are \
             used, so the pruning assertion above proves nothing: {used_names:?}"
        );
    }
}

#[test]
fn trait_method_dispatches_to_impl() {
    let mir = mir_for(
        "record P { v: Int }\n\
         trait Show { fn name(self) -> String }\n\
         impl Show for P { fn name(self) -> String { \"p\" } }\n\
         fn label<T: Show>(x: T) -> String { x.name() }\n\
         fn main() { println(label(P { v: 1 })) }",
    );
    // The impl method function must be emitted and reachable.
    assert!(
        mir.functions.iter().any(|f| f.name.contains("name")),
        "impl method should be monomorphized: {:?}",
        function_names(&mir)
    );
}

#[test]
fn generic_impl_method_monomorphizes_per_element_type() {
    // `impl<T> Box<T> { fn get(self) -> T }` used at Int and String must
    // produce two distinct monomorphized method instances.
    let mir = mir_for(
        "record Box<T> { value: T }\n\
         impl<T> Box<T> { fn get(self) -> T { self.value } }\n\
         fn main() {\n\
             let a = Box { value: 1 }\n\
             let b = Box { value: \"s\" }\n\
             println(\"${a.get()} ${b.get()}\")\n\
         }",
    );
    let names = function_names(&mir);
    assert!(
        names.iter().filter(|n| n.contains("get")).count() >= 2,
        "expected two `get` instances, got {names:?}"
    );
}

#[test]
fn generic_trait_impl_dispatches_to_instance() {
    // A trait method resolved through a generic impl must reach a
    // monomorphized impl-method instance.
    let mir = mir_for(
        "record Box<T> { value: T }\n\
         trait Tag { fn tag(self) -> String }\n\
         impl<T> Tag for Box<T> { fn tag(self) -> String { \"b\" } }\n\
         fn main() { let b = Box { value: 1 }\n println(b.tag()) }",
    );
    assert!(
        mir.functions.iter().any(|f| f.name.contains("tag")),
        "impl method should be monomorphized: {:?}",
        function_names(&mir)
    );
}

#[test]
fn conditional_generic_impl_unsatisfied_reports_e0013() {
    // `Wrap<Bool>` is not `Show` (Bool is not) even though a generic impl of
    // Show for Wrap<T> exists — monomorphization must reject it.
    let codes = diagnostics_for(
        "trait Show { fn show(self) -> String }\n\
         record Wrap<T> { inner: T }\n\
         impl Show for Int { fn show(self) -> String { \"i\" } }\n\
         impl<T: Show> Show for Wrap<T> { fn show(self) -> String { self.inner.show() } }\n\
         fn present<X: Show>(x: X) -> String { x.show() }\n\
         fn main() { println(present(Wrap { inner: true })) }",
    );
    assert!(codes.contains(&"E0013".to_string()), "codes: {codes:?}");
}

#[test]
fn method_generic_monomorphizes_per_instance() {
    // `Box<T>::map<U>` used at U=Int and U=String produces two distinct
    // monomorphized method instances (the method's own generic, not the impl's).
    let mir = mir_for(
        "record Box<T> { value: T }\n\
         impl<T> Box<T> {\n\
             fn map<U>(self, f: fn(T) -> U) -> Box<U> { Box { value: f(self.value) } }\n\
         }\n\
         fn twice(n: Int) -> Int { n * 2 }\n\
         fn label(n: Int) -> String { \"${n}\" }\n\
         fn main() {\n\
             let a = Box { value: 5 }\n\
             let b = a.map(twice)\n\
             let c = a.map(label)\n\
             println(\"${b.value} ${c.value}\")\n\
         }",
    );
    let names = function_names(&mir);
    assert!(
        names.iter().filter(|n| n.contains("map")).count() >= 2,
        "expected two `map` instances, got {names:?}"
    );
}

#[test]
fn method_generic_bound_unsatisfied_reports_e0013() {
    // `tag<U: Show>` called with a `Bool` (no `Show for Bool`) — the method's
    // own generic bound must be checked at monomorphization.
    let codes = diagnostics_for(
        "record Box<T> { value: T }\n\
         trait Show { fn show(self) -> String }\n\
         impl Show for Int { fn show(self) -> String { \"i\" } }\n\
         impl<T> Box<T> { fn tag<U: Show>(self, x: U) -> String { x.show() } }\n\
         fn main() { let a = Box { value: 1 }\n println(a.tag(true)) }",
    );
    assert!(codes.contains(&"E0013".to_string()), "codes: {codes:?}");
}

#[test]
fn where_clause_bound_unsatisfied_reports_e0013() {
    // A `where`-clause bound is enforced at monomorphization exactly like an
    // inline bound: `label<T> where T: Show` called with a `Bool` -> E0013.
    let codes = diagnostics_for(
        "trait Show { fn show(self) -> String }\n\
         impl Show for Int { fn show(self) -> String { \"i\" } }\n\
         fn label<T>(x: T) -> String where T: Show { x.show() }\n\
         fn main() { println(label(true)) }",
    );
    assert!(codes.contains(&"E0013".to_string()), "codes: {codes:?}");
}

#[test]
fn generic_trait_method_monomorphizes_per_instance() {
    // A generic trait method (here a default body) called at U=Int and U=String
    // produces two distinct monomorphized instances.
    let mir = mir_for(
        "trait Mapper { fn raw(self) -> Int\n \
             fn remap<U>(self, f: fn(Int) -> U) -> U { f(self.raw()) } }\n\
         record C { n: Int }\n\
         impl Mapper for C { fn raw(self) -> Int { self.n } }\n\
         fn dbl(n: Int) -> Int { n * 2 }\n\
         fn lbl(n: Int) -> String { \"${n}\" }\n\
         fn main() { let c = C { n: 1 }\n println(\"${c.remap(dbl)} ${c.remap(lbl)}\") }",
    );
    let names = function_names(&mir);
    assert!(
        names.iter().filter(|n| n.contains("remap")).count() >= 2,
        "expected two `remap` instances, got {names:?}"
    );
}

#[test]
fn generic_trait_method_bound_unsatisfied_reports_e0013() {
    // A method-generic bound on a trait method is enforced at monomorphization.
    let codes = diagnostics_for(
        "trait Show { fn show(self) -> String }\n\
         impl Show for Int { fn show(self) -> String { \"i\" } }\n\
         trait Tagger { fn tag<U: Show>(self, x: U) -> String }\n\
         record T { v: Int }\n\
         impl Tagger for T { fn tag<U: Show>(self, x: U) -> String { x.show() } }\n\
         fn main() { let t = T { v: 1 }\n println(t.tag(true)) }",
    );
    assert!(codes.contains(&"E0013".to_string()), "codes: {codes:?}");
}

#[test]
fn repeated_param_trait_impl_mismatch_reports_e0013() {
    // A trait impl on `Pair<T, T>` must not satisfy a bound for
    // `Pair<Int, String>` — structural matching, not just head, gates the
    // monomorphization bound check. (A *direct* call on such a receiver is
    // rejected earlier at typeck as E0014; here the mismatch reaches mono
    // through a generic bound.)
    let codes = diagnostics_for(
        "record Pair<A, B> { first: A, second: B }\n\
         trait Same { fn same(self) -> Int }\n\
         impl<T> Same for Pair<T, T> { fn same(self) -> Int { 1 } }\n\
         fn use_it<X: Same>(x: X) -> Int { x.same() }\n\
         fn main() { let p = Pair { first: 1, second: \"x\" }\n println(\"${use_it(p)}\") }",
    );
    assert!(codes.contains(&"E0013".to_string()), "codes: {codes:?}");
}

/// Build a program that wraps `core` in `depth` layers of `Wrap` and requires
/// the whole thing to be `Display` (only true if `core`'s type is `Display`).
fn deep_wrap_program(core: &str, depth: usize) -> String {
    let mut inner = core.to_string();
    for _ in 0..depth {
        inner = format!("Wrap {{ inner: {inner} }}");
    }
    format!(
        "trait Display {{ fn fmt(self) -> String }}\n\
         record Wrap<T> {{ inner: T }}\n\
         impl Display for Int {{ fn fmt(self) -> String {{ \"i\" }} }}\n\
         impl<T: Display> Display for Wrap<T> {{ fn fmt(self) -> String {{ \"w\" }} }}\n\
         fn describe<T: Display>(x: T) -> String {{ x.fmt() }}\n\
         fn main() {{ let w = {inner}\n println(describe(w)) }}"
    )
}

#[test]
fn deeply_nested_unsatisfiable_bound_is_rejected() {
    // Regression: a depth cap in the bound check once accepted this past ~17
    // levels. `Bool` is never `Display`, so it must be E0013 at any depth.
    let codes = diagnostics_for(&deep_wrap_program("true", 20));
    assert!(codes.contains(&"E0013".to_string()), "codes: {codes:?}");
}

#[test]
fn deeply_nested_satisfiable_bound_is_accepted() {
    // The mirror: an `Int` core is `Display`, so a deep `Wrap` nest must still
    // compile (the fix must not turn the cap into a false rejection).
    let codes = diagnostics_for(&deep_wrap_program("0", 20));
    assert!(codes.is_empty(), "unexpected diagnostics: {codes:?}");
}

#[test]
fn non_overlapping_concrete_impls_lower_to_distinct_functions() {
    // Two concrete impls of one trait for the same head, both called: each must
    // become its own monomorphized function. A prior bug named both
    // `Pair.Foo.foo` (head only), so they collided and one call miscompiled to
    // the other's body.
    let mir = mir_for(
        "record Pair<A, B> { first: A, second: B }\n\
         trait Foo { fn foo(self) -> String }\n\
         impl Foo for Pair<Int, Bool> { fn foo(self) -> String { \"b\" } }\n\
         impl Foo for Pair<Int, Int> { fn foo(self) -> String { \"i\" } }\n\
         fn main() {\n\
             let pb = Pair { first: 1, second: true }\n\
             let pii = Pair { first: 1, second: 2 }\n\
             println(pb.foo())\n\
             println(pii.foo())\n\
         }",
    );
    let foo_fns = mir
        .functions
        .iter()
        .filter(|f| f.name.contains("foo"))
        .count();
    assert_eq!(
        foo_fns,
        2,
        "both concrete impl methods must be emitted as distinct functions: {:?}",
        function_names(&mir)
    );
}

#[test]
fn trait_associated_function_through_bound_lowers_without_a_receiver() {
    // `make<T: Zero>() -> T` at `T = Int` must monomorphize to the `Int` impl's
    // `zero`, and — the point of the test — the lowered call must pass *no*
    // receiver argument. `lower_trait_call` unconditionally prepended the
    // receiver temp, which for a receiver-less callee is the exact shape that
    // makes Cranelift reject the module ("mismatched argument count: got 1,
    // expected 0"), so asserting only that the program lowers is not enough.
    let mir = mir_for(
        "trait Zero { fn zero() -> Self }\n\
         impl Zero for Int { fn zero() -> Int { 0 } }\n\
         fn make<T: Zero>() -> T { T::zero() }\n\
         fn main() { let n: Int = make()\n println(\"${n}\") }",
    );
    let names = function_names(&mir);
    assert!(
        names.iter().any(|n| n.contains("zero")),
        "the Int impl's `zero` must be monomorphized: {names:?}"
    );
    // Every call to a `zero` instance, wherever it was lowered, passes no args.
    let mut zero_calls = 0;
    for f in &mir.functions {
        for b in &f.blocks {
            for s in &b.stmts {
                if let nova_mir::Stmt::Call { callee, args, .. } = s {
                    if callee.contains("zero") {
                        zero_calls += 1;
                        assert!(
                            args.is_empty(),
                            "`{callee}` is receiver-less but was called with \
                             {} argument(s) from `{}`",
                            args.len(),
                            f.name
                        );
                    }
                }
            }
        }
    }
    assert_eq!(zero_calls, 1, "expected exactly one call to `zero`");
}

fn diagnostics_for(src: &str) -> Vec<String> {
    let file_id = FileId::DUMMY;
    let (tokens, _) = lex(src, file_id);
    let (ast, _) = parse(&tokens, file_id);
    let ast = ast.expect("no AST");
    let resolved = resolve(&ast);
    let checked = check(&resolved.file, &resolved.definitions);
    match lower_module(&checked.module) {
        Ok(_) => Vec::new(),
        Err(diags) => diags.into_iter().map(|d| d.code).collect(),
    }
}

#[test]
fn unsatisfied_trait_bound_reports_e0013() {
    // `label` requires `T: Show`, but `Q` has no `Show` impl.
    let codes = diagnostics_for(
        "record Q { v: Int }\n\
         trait Show { fn name(self) -> String }\n\
         fn label<T: Show>(x: T) -> String { \"x\" }\n\
         fn main() { println(label(Q { v: 1 })) }",
    );
    assert!(codes.contains(&"E0013".to_string()), "codes: {codes:?}");
}

/// `Map`'s key contract is `K: Hash + Eq`, and a record implementing neither
/// cannot be a key. The bound lives on the *inherent* `impl<K: Hash + Eq, V>
/// Map<K, V>` in `std/collections`, so this also pins that an impl-level bound
/// on an inherent impl is discharged at all.
///
/// This is the pipeline stage that enforces it: `nova-typeck`'s `check` reports
/// nothing for this program, because every trait bound in Nova is verified
/// during monomorphization (`12-TYPESYSTEM.md` §5.4). `diagnostics_for` runs
/// `check` + `lower_module`, which is exactly the pair `nova check` runs
/// (`nova_driver::check_file`), so the code asserted here is the code a user
/// actually sees.
#[test]
fn map_key_without_hash_reports_e0013() {
    let codes = diagnostics_for(
        "record Unhashable { v: Int }\n\
         fn main() {\n\
             let mut m = Map::new()\n\
             let k = Unhashable { v: 1 }\n\
             let p = m.insert(k, 1)\n\
             println(\"${m.len()}\")\n\
         }",
    );
    assert!(codes.contains(&"E0013".to_string()), "codes: {codes:?}");
}

#[test]
fn fn_as_value_lowers_to_closure_and_indirect_call() {
    let mir = mir_for(
        "fn double(n: Int) -> Int { n * 2 }\n\
         fn apply_twice<T>(f: fn(T) -> T, x: T) -> T { f(f(x)) }\n\
         fn main() { println(\"${apply_twice(double, 5)}\") }",
    );
    let names = function_names(&mir);
    assert!(
        names.iter().any(|n| n.starts_with("double.")),
        "names: {names:?}"
    );
    assert!(
        names
            .iter()
            .any(|n| n.starts_with("apply_twice.") && n.ends_with("$i")),
        "names: {names:?}"
    );
    // A bare fn used as a value becomes a fat-pointer wrapper (MakeClosure).
    let main = mir.functions.iter().find(|f| f.name == "main").unwrap();
    let has_make = main.blocks.iter().any(|b| {
        b.stmts
            .iter()
            .any(|s| matches!(s, nova_mir::Stmt::MakeClosure { .. }))
    });
    assert!(has_make, "bare-fn value should lower to MakeClosure");
    let apply = mir
        .functions
        .iter()
        .find(|f| f.name.starts_with("apply_twice.") && f.name.ends_with("$i"))
        .expect("instance exists");
    let has_indirect = apply.blocks.iter().any(|b| {
        b.stmts
            .iter()
            .any(|s| matches!(s, nova_mir::Stmt::CallIndirect { .. }))
    });
    assert!(has_indirect, "call through fn param should be indirect");
}

#[test]
fn arrays_lower_with_bounds_check() {
    let mir = mir_for(
        "fn main() {\n\
             let mut xs = [1, 2, 3]\n\
             xs[0] = xs[1]\n\
             println(\"${xs.len()} ${xs[2]}\")\n\
         }",
    );
    use nova_mir::{RtFunc, Stmt};
    let main = mir.functions.iter().find(|f| f.name == "main").unwrap();
    let stmts: Vec<&Stmt> = main.blocks.iter().flat_map(|b| b.stmts.iter()).collect();
    assert!(
        stmts.iter().any(|s| matches!(s, Stmt::MakeArray { .. })),
        "MakeArray"
    );
    assert!(
        stmts.iter().any(|s| matches!(s, Stmt::ArrayGet { .. })),
        "ArrayGet"
    );
    assert!(
        stmts.iter().any(|s| matches!(s, Stmt::ArraySet { .. })),
        "ArraySet"
    );
    assert!(
        stmts.iter().any(|s| matches!(s, Stmt::ArrayLen { .. })),
        "ArrayLen"
    );
    // Every index access is preceded by a bounds-check runtime call.
    assert!(
        stmts.iter().any(|s| matches!(
            s,
            Stmt::CallRuntime {
                func: RtFunc::CheckBounds,
                ..
            }
        )),
        "bounds check"
    );
}

#[test]
fn repeat_array_lowers_to_alloc_plus_fill_loop() {
    use nova_mir::{RtFunc, Stmt};
    let mir = mir_for("fn main() { let n = 3\n let a = [7; n]\n println(\"${a[0]}\") }");
    let main = mir
        .functions
        .iter()
        .find(|f| f.name == "main")
        .expect("main exists");
    let stmts: Vec<&Stmt> = main.blocks.iter().flat_map(|b| b.stmts.iter()).collect();
    assert!(
        stmts.iter().any(|s| matches!(s, Stmt::ArrayAlloc { .. })),
        "expected an ArrayAlloc"
    );
    assert!(
        stmts.iter().any(|s| matches!(s, Stmt::ArraySet { .. })),
        "expected the fill loop's ArraySet"
    );
    // The fill loop needs more than one block, unlike a static array literal.
    assert!(
        main.blocks.len() > 1,
        "expected a loop, got {} block(s)",
        main.blocks.len()
    );
    // A negative length is guarded, not clamped: the lowering emits a
    // comparison and a `panic` call it can branch to, so `[x; -1]` aborts at
    // the allocation rather than silently producing an empty array.
    assert!(
        stmts.iter().any(|s| matches!(
            s,
            Stmt::CallRuntime {
                func: RtFunc::Panic,
                ..
            }
        )),
        "expected the negative-length guard's panic call"
    );
}

/// Both ends of the length range are guarded, not just the negative one.
///
/// Both backends compute the allocation size as `8 * len + 8` with *wrapping*
/// arithmetic, so at `len = 2^60` the size wraps to `i64::MIN + 8`,
/// `gc::alloc`'s `size.max(8)` clamps that to an **8-byte** block, the huge
/// length is stored into that block's header, and the fill loop — which carries
/// no bounds check by design — writes far past the end. Before the upper guard
/// existed, `[7; 1 << 60]` segfaulted (exit 139) with no output at all.
#[test]
fn repeat_array_guards_both_ends_of_the_length_range() {
    use nova_mir::{Stmt, MAX_ARRAY_LEN};
    let mir = mir_for("fn main() { let n = 3\n let a = [7; n]\n println(\"${a[0]}\") }");
    let main = mir
        .functions
        .iter()
        .find(|f| f.name == "main")
        .expect("main exists");
    let stmts: Vec<&Stmt> = main.blocks.iter().flat_map(|b| b.stmts.iter()).collect();
    let messages: Vec<&str> = stmts
        .iter()
        .filter_map(|s| match s {
            Stmt::ConstStr(_, m) => Some(m.as_str()),
            _ => None,
        })
        .collect();
    assert!(
        messages.contains(&"array length must not be negative"),
        "expected the negative-length message, got {messages:?}"
    );
    assert!(
        messages.contains(&"array length is too large"),
        "expected the overlong-length message, got {messages:?}"
    );
    // The threshold is the exact largest `len` whose `8 * len + 8` still fits in
    // an `i64`; pin both the constant and the fact that the guard compares
    // against it, so neither can drift without this failing.
    assert_eq!(MAX_ARRAY_LEN, 1_152_921_504_606_846_974);
    assert!(
        stmts
            .iter()
            .any(|s| matches!(s, Stmt::ConstInt(_, v) if *v == MAX_ARRAY_LEN)),
        "expected the guard to materialize MAX_ARRAY_LEN"
    );
}

#[test]
fn static_array_literal_still_lowers_without_a_loop() {
    // The repeat form's fill loop must not leak into the static literal path:
    // `[1, 2, 3]` stays a single `MakeArray` in one block.
    use nova_mir::Stmt;
    let mir = mir_for("fn main() { let a = [1, 2, 3]\n println(\"${a[0]}\") }");
    let main = mir
        .functions
        .iter()
        .find(|f| f.name == "main")
        .expect("main exists");
    let stmts: Vec<&Stmt> = main.blocks.iter().flat_map(|b| b.stmts.iter()).collect();
    assert!(
        stmts.iter().any(|s| matches!(s, Stmt::MakeArray { .. })),
        "expected a MakeArray"
    );
    assert!(
        !stmts.iter().any(|s| matches!(s, Stmt::ArrayAlloc { .. })),
        "a static literal should not use the runtime-length ArrayAlloc"
    );
    assert_eq!(main.blocks.len(), 1, "a static literal needs no branching");
}

#[test]
fn break_and_continue_lower_to_gotos() {
    // A while loop with break and continue lowers without panicking and the
    // body contains the extra control flow.
    let mir = mir_for(
        "fn main() {\n\
             let mut i = 0\n\
             while i < 10 {\n\
                 i = i + 1\n\
                 if i == 3 { continue }\n\
                 if i == 7 { break }\n\
             }\n\
             println(\"${i}\")\n\
         }",
    );
    let main = mir.functions.iter().find(|f| f.name == "main").unwrap();
    // A loop produces multiple Goto/Branch terminators; just assert the
    // function has several blocks (header, body, branches, exit, dead).
    assert!(
        main.blocks.len() >= 6,
        "expected several blocks for break/continue, got {}",
        main.blocks.len()
    );
}

#[test]
fn closure_lowers_to_env_taking_function() {
    let mir = mir_for(
        "fn main() {\n\
             let base = 10\n\
             let f = |n| n + base\n\
             println(\"${f(5)}\")\n\
         }",
    );
    // The lifted closure function takes an env and captures one value.
    let closure = mir
        .functions
        .iter()
        .find(|f| f.takes_env && f.capture_count == 1)
        .expect("a closure with one capture was lifted");
    // Its entry loads the captured value from the environment.
    let loads_capture = closure.blocks.iter().any(|b| {
        b.stmts
            .iter()
            .any(|s| matches!(s, nova_mir::Stmt::RecordField { .. }))
    });
    assert!(loads_capture, "closure should load its capture from env");
}

// === Supertraits (`trait B: A`) at monomorphization ===

#[test]
fn supertrait_derived_bound_is_discharged() {
    // A bound `T: B` expands to `[B, A]` in typeck, so monomorphizing `sum` at
    // `T = R` makes `impl_satisfies` check `A` as well. Typeck's E0072 guarantees
    // the `impl A for R` that discharges it, and both dispatched methods must
    // reach monomorphized instances.
    let mir = mir_for(
        "trait A { fn a(self) -> Int }\n\
         trait B: A { fn b(self) -> Int }\n\
         record R { v: Int }\n\
         impl A for R { fn a(self) -> Int { 1 } }\n\
         impl B for R { fn b(self) -> Int { 2 } }\n\
         fn sum<T: B>(x: T) -> Int { x.a() + x.b() }\n\
         fn main() { let r = R { v: 0 }\n println(\"${sum(r)}\") }",
    );
    let names = function_names(&mir);
    assert!(
        names.iter().any(|n| n.contains("A.a")),
        "the supertrait method must be monomorphized: {names:?}"
    );
    assert!(
        names.iter().any(|n| n.contains("B.b")),
        "the subtrait method must be monomorphized: {names:?}"
    );
}

#[test]
fn conditional_impl_discharges_derived_supertrait_bound() {
    // The case that decides whether `impl_satisfies` needs to know about
    // supertraits: every impl here is *conditional* (`impl<T: B> … for W<T>`), so
    // discharging `W<R>: A` recurses into the impl's own bounds — which are
    // themselves supertrait-expanded to `[B, A]`. If either the outer or the
    // recursive step could not discharge a supertrait-derived bound, this would
    // fail with E0013 instead of lowering.
    let mir = mir_for(
        "trait A { fn a(self) -> Int }\n\
         trait B: A { fn b(self) -> Int }\n\
         record R { v: Int }\n\
         record W<T> { inner: T }\n\
         impl A for R { fn a(self) -> Int { 1 } }\n\
         impl B for R { fn b(self) -> Int { 2 } }\n\
         impl<T: B> A for W<T> { fn a(self) -> Int { self.inner.a() } }\n\
         impl<T: B> B for W<T> { fn b(self) -> Int { self.inner.b() } }\n\
         fn sum<U: B>(x: U) -> Int { x.a() + x.b() }\n\
         fn main() {\n\
             let w = W { inner: R { v: 0 } }\n\
             println(\"${sum(w)}\")\n\
         }",
    );
    let names = function_names(&mir);
    assert!(
        names.iter().filter(|n| n.contains("A.a")).count() >= 2,
        "`a` should be monomorphized for both `W<R>` and `R`: {names:?}"
    );
}

#[test]
fn supertrait_impl_with_a_narrower_bound_reports_e0013() {
    // Typeck's supertrait check matches self types structurally, so
    // `impl<T: Show> A for W<T>` counts as covering `impl<T> B for W<T>` even
    // though it is conditional on a bound the subtrait impl does not require.
    // The gap is closed at monomorphization rather than left to miscompile:
    // `W<Bool>` satisfies `B` but not `A`, which is E0013 (a diagnostic, not an
    // ICE and not silent acceptance).
    let codes = diagnostics_for(
        "trait Show { fn show(self) -> String }\n\
         trait A { fn a(self) -> Int }\n\
         trait B: A { fn b(self) -> Int }\n\
         record W<T> { inner: T }\n\
         impl Show for Int { fn show(self) -> String { \"i\" } }\n\
         impl<T: Show> A for W<T> { fn a(self) -> Int { 1 } }\n\
         impl<T> B for W<T> { fn b(self) -> Int { 2 } }\n\
         fn sum<U: B>(x: U) -> Int { x.b() }\n\
         fn main() {\n\
             let w = W { inner: true }\n\
             println(\"${sum(w)}\")\n\
         }",
    );
    assert!(codes.contains(&"E0013".to_string()), "codes: {codes:?}");
}

#[test]
fn supertrait_default_body_dispatches_at_monomorphization() {
    // `B`'s default body calls `self.a()` through the supertrait-expanded `Self`
    // bound; monomorphizing it at `Self = R` must resolve that call to `impl A
    // for R`'s method rather than fail to find an impl.
    let mir = mir_for(
        "trait A { fn a(self) -> Int }\n\
         trait B: A { fn b(self) -> Int { self.a() + 1 } }\n\
         record R { v: Int }\n\
         impl A for R { fn a(self) -> Int { 1 } }\n\
         impl B for R { }\n\
         fn main() { let r = R { v: 0 }\n println(\"${r.b()}\") }",
    );
    let names = function_names(&mir);
    assert!(
        names.iter().any(|n| n.contains("A.a")),
        "the supertrait method called from the default body must be \
         monomorphized: {names:?}"
    );
}

/// Two of the std-only builtins behind `Hash` lower to a runtime call and one
/// lowers to nothing: `str_hash` and `int_hash_seed` become calls, while
/// `char_to_int` becomes no call at all — `Char` and `Int` are both
/// `MirTy::I64`, so the conversion is a register move (`lower_call`'s `None`
/// arm). Pinned here because nothing else distinguishes "lowered to a move"
/// from "lowered to a call that the linker happens to resolve": the end-to-end
/// fixture would pass either way, and the difference is a permanent runtime ABI
/// symbol.
///
/// So `Char.Hash.hash` is not call-free as a whole. `impl Hash for Char` is
/// `mix64(char_to_int(self) ^ int_hash_seed())`, which reaches the runtime once
/// — for the seed draw, not for the conversion. The `assert_eq!` on the whole
/// call vector below is what keeps the move half pinned: it fails if
/// `char_to_int` ever starts lowering to a call, which checking only for
/// `StrHash`'s absence would not.
#[test]
fn hash_builtins_lower_to_a_runtime_call_and_a_move() {
    use nova_mir::{RtFunc, Stmt};
    let mir = mir_for("fn main() { println(\"${('a').hash()} ${(\"s\").hash()}\") }");
    let find = |prefix: &str| {
        mir.functions
            .iter()
            .find(|f| f.name.starts_with(prefix))
            .unwrap_or_else(|| panic!("no `{prefix}*`: {:?}", function_names(&mir)))
    };
    let rt_calls = |f: &nova_mir::Function| -> Vec<RtFunc> {
        f.blocks
            .iter()
            .flat_map(|b| &b.stmts)
            .filter_map(|s| match s {
                Stmt::CallRuntime { func, .. } => Some(*func),
                _ => None,
            })
            .collect()
    };
    assert_eq!(
        rt_calls(find("String.Hash.hash")),
        vec![RtFunc::StrHash],
        "`impl Hash for String` reaches the runtime exactly once"
    );
    let char_hash = find("Char.Hash.hash");
    assert_eq!(
        rt_calls(char_hash),
        vec![RtFunc::IntHashSeed],
        "`impl Hash for Char` reaches the runtime only for the seed draw"
    );
    assert!(
        char_hash
            .blocks
            .iter()
            .flat_map(|b| &b.stmts)
            .any(|s| matches!(s, Stmt::Copy { .. })),
        "`char_to_int` lowers to a `Copy`"
    );
}

/// `http_parse_request` is `STD_ONLY`. When this test was written it had no
/// real Nova caller in the tree: `std/http`, the module that would call it,
/// did not exist yet. That was a property of the day this test was written,
/// not a permanent one, and it has since ended — `std/http` now ships
/// (`std/http/lib.nova`, a later task in this same plan), with its own
/// `parse_offsets` wrapping this same intrinsic under a different name. This
/// file's stub is kept anyway, deliberately, rather than switched to resolve
/// through the real module: a synthetic single-function module isolates this
/// test from every unrelated change to `std/http`'s much larger surface, and
/// the naming-collision risk the next paragraph warns about is exactly why
/// the stub below was never named `parse_offsets`. A synthetic module
/// stands in for the caller here via `resolve_program`'s `extra_std`
/// parameter — the same mechanism `nova test` uses to give ordinary test
/// fixtures `std/test`'s helpers — so the wrapper's `pub fn` is glob-imported
/// into `main` exactly as a real `STD_MODULES` entry would be, with no
/// `import` needed.
///
/// The wrapper is deliberately NOT named `parse_offsets`, which is the name
/// the real `std/http` wrapper does in fact carry, now that it exists
/// (`std/http/lib.nova`). `import_std_module`
/// (`crates/nova-resolver/src/lib.rs`) merges every std module's exports
/// into every other module's scope with
/// `scope.values.entry(n.clone()).or_insert(*r)` — first writer wins,
/// silently, and nothing on this path reports a collision — and
/// `resolve_program`'s `std_entries` chains `extra_std` after `STD_MODULES`
/// unconditionally, no matter where the real `std/http` entry sits in that
/// array. Had this stub been named `parse_offsets` too, `std/http`'s own
/// export would reach `main`'s scope first, this stub's same-named export
/// would be silently dropped, `main`'s call would resolve to the real
/// function instead of this stub, and this test would keep passing — for a
/// reason that has nothing to do with the paragraph above it, with no
/// failure and nothing forcing a revisit. Naming the stub
/// `lower_tests_http_parse_request_stub` instead avoided that collision
/// before it could happen; the mechanism above is why the choice mattered,
/// not merely a caution. Whatever this wrapper is named, it has to be a
/// name no real `std/http` export would plausibly use.
///
/// The point pinned is the same as `IntHashSeed`'s above: a Nova call
/// reaches its runtime function exactly once.
#[test]
fn http_parse_request_lowers_to_a_runtime_call() {
    use nova_mir::{RtFunc, Stmt};
    use nova_resolver::{resolve_program, ModuleSource, STD_MODULES};

    let wrapper_src =
        "pub fn lower_tests_http_parse_request_stub(buf: Bytes) -> [Int] { http_parse_request(buf) }\n";
    let file_id = FileId::DUMMY;
    let (tokens, lex_errors) = lex(
        "fn main() {\n\
             let buf = bytes_from_string(\"x\")\n\
             let offsets = lower_tests_http_parse_request_stub(buf)\n\
             println(\"${offsets.len()}\")\n\
         }",
        file_id,
    );
    assert!(lex_errors.is_empty(), "lex errors: {lex_errors:?}");
    let (ast, parse_errors) = parse(&tokens, file_id);
    assert!(parse_errors.is_empty(), "parse errors: {parse_errors:?}");
    let ast = ast.expect("no AST");

    let sources = [ModuleSource::new("main", &ast)];
    let std_files: Vec<FileId> = STD_MODULES.iter().map(|_| FileId::DUMMY).collect();
    let resolved = resolve_program(
        &sources,
        &std_files,
        Some((("$test.http_stub", wrapper_src), FileId::DUMMY)),
    );
    assert!(
        resolved.diagnostics.is_empty(),
        "resolve: {:?}",
        resolved.diagnostics
    );
    let checked = check(&resolved.file, &resolved.definitions);
    assert!(
        checked.diagnostics.is_empty(),
        "typeck: {:?}",
        checked.diagnostics
    );
    let mir = lower_module(&checked.module).expect("MIR lowering failed");

    let find = |prefix: &str| {
        mir.functions
            .iter()
            .find(|f| f.name.starts_with(prefix))
            .unwrap_or_else(|| panic!("no `{prefix}*`: {:?}", function_names(&mir)))
    };
    let rt_calls = |f: &nova_mir::Function| -> Vec<RtFunc> {
        f.blocks
            .iter()
            .flat_map(|b| &b.stmts)
            .filter_map(|s| match s {
                Stmt::CallRuntime { func, .. } => Some(*func),
                _ => None,
            })
            .collect()
    };
    assert_eq!(
        rt_calls(find("lower_tests_http_parse_request_stub")),
        vec![RtFunc::HttpParseRequest],
        "a Nova call to `http_parse_request` reaches `RtFunc::HttpParseRequest` exactly once"
    );
}

/// `crypto_hash`, `crypto_random_bytes`, `crypto_random_int`,
/// `crypto_pbkdf2_sha256` and `crypto_pbkdf2_sha256_verify` are all
/// `STD_ONLY` (`crates/nova-resolver/src/lib.rs`), so pinning that a Nova call
/// reaches each one's `RtFunc` needs the same `resolve_program`/`extra_std`
/// machinery as `http_parse_request_lowers_to_a_runtime_call` above — read
/// that test's own comment before touching this one, since it is the
/// authority on why the shape below is not optional.
///
/// The naming trap it documents applies here unchanged: `import_std_module`
/// merges every std module's exports into every other module's scope with
/// `scope.values.entry(n.clone()).or_insert(*r)` — first writer wins,
/// silently, and nothing on that path reports a collision. A stub sharing a
/// name with a real `std/crypto` export would be dropped without a
/// diagnostic, the call in `main` would resolve to the real function
/// instead, and this test would keep passing while pinning nothing. That is
/// why each stub below is named `lower_tests_crypto_*_stub` rather than
/// `hash`, `random_bytes`, `random_int`, `pbkdf2_sha256` or
/// `pbkdf2_sha256_verify` — the names `std/crypto` itself is expected to
/// export.
///
/// Separate `resolve_program` calls, each under its own `$test.*` key,
/// rather than one wrapper module holding all the stubs: the point of the
/// synthetic module is to isolate this test from everything unrelated to the
/// one builtin it is checking, and folding them into one module would let a
/// change to one intrinsic's wrapper affect the others' resolution.
#[test]
fn crypto_builtins_reach_their_runtime_functions() {
    use nova_mir::{RtFunc, Stmt};
    use nova_resolver::{resolve_program, ModuleSource, STD_MODULES};

    fn assert_stub_reaches(
        wrapper_key: &str,
        wrapper_src: &str,
        main_src: &str,
        stub_prefix: &str,
        expected: RtFunc,
    ) {
        let file_id = FileId::DUMMY;
        let (tokens, lex_errors) = lex(main_src, file_id);
        assert!(lex_errors.is_empty(), "lex errors: {lex_errors:?}");
        let (ast, parse_errors) = parse(&tokens, file_id);
        assert!(parse_errors.is_empty(), "parse errors: {parse_errors:?}");
        let ast = ast.expect("no AST");

        let sources = [ModuleSource::new("main", &ast)];
        let std_files: Vec<FileId> = STD_MODULES.iter().map(|_| FileId::DUMMY).collect();
        let resolved = resolve_program(
            &sources,
            &std_files,
            Some(((wrapper_key, wrapper_src), FileId::DUMMY)),
        );
        assert!(
            resolved.diagnostics.is_empty(),
            "resolve: {:?}",
            resolved.diagnostics
        );
        let checked = check(&resolved.file, &resolved.definitions);
        assert!(
            checked.diagnostics.is_empty(),
            "typeck: {:?}",
            checked.diagnostics
        );
        let mir = lower_module(&checked.module).expect("MIR lowering failed");

        let names: Vec<&str> = mir.functions.iter().map(|f| f.name.as_str()).collect();
        let f = mir
            .functions
            .iter()
            .find(|f| f.name.starts_with(stub_prefix))
            .unwrap_or_else(|| panic!("no `{stub_prefix}*`: {names:?}"));
        let rt_calls: Vec<RtFunc> = f
            .blocks
            .iter()
            .flat_map(|b| &b.stmts)
            .filter_map(|s| match s {
                Stmt::CallRuntime { func, .. } => Some(*func),
                _ => None,
            })
            .collect();
        assert_eq!(
            rt_calls,
            vec![expected],
            "a Nova call to `{stub_prefix}` reaches `{expected:?}` exactly once"
        );
    }

    assert_stub_reaches(
        "$test.crypto_hash_stub",
        "pub fn lower_tests_crypto_hash_stub(op: Int, key: Bytes, data: Bytes, tag: Bytes) -> Int { crypto_hash(op, key, data, tag) }\n",
        "fn main() {\n\
             let key = bytes_from_ints([])\n\
             let data = bytes_from_ints([])\n\
             let tag = bytes_from_ints([])\n\
             let _ = lower_tests_crypto_hash_stub(0, key, data, tag)\n\
         }",
        "lower_tests_crypto_hash_stub",
        RtFunc::CryptoHash,
    );

    assert_stub_reaches(
        "$test.crypto_random_bytes_stub",
        "pub fn lower_tests_crypto_random_bytes_stub(n: Int) -> Int { crypto_random_bytes(n) }\n",
        "fn main() { let _ = lower_tests_crypto_random_bytes_stub(8) }",
        "lower_tests_crypto_random_bytes_stub",
        RtFunc::CryptoRandomBytes,
    );

    assert_stub_reaches(
        "$test.crypto_random_int_stub",
        "pub fn lower_tests_crypto_random_int_stub(min: Int, max: Int) -> Int { crypto_random_int(min, max) }\n",
        "fn main() { let _ = lower_tests_crypto_random_int_stub(0, 9) }",
        "lower_tests_crypto_random_int_stub",
        RtFunc::CryptoRandomInt,
    );

    assert_stub_reaches(
        "$test.crypto_pbkdf2_sha256_stub",
        "pub fn lower_tests_crypto_pbkdf2_sha256_stub(p: Bytes, s: Bytes, n: Int, len: Int) -> Int { crypto_pbkdf2_sha256(p, s, n, len) }\n",
        "fn main() {\n\
             let p = bytes_from_ints([])\n\
             let s = bytes_from_ints([])\n\
             let _ = lower_tests_crypto_pbkdf2_sha256_stub(p, s, 1, 32)\n\
         }",
        "lower_tests_crypto_pbkdf2_sha256_stub",
        RtFunc::CryptoPbkdf2Sha256,
    );

    assert_stub_reaches(
        "$test.crypto_pbkdf2_sha256_verify_stub",
        "pub fn lower_tests_crypto_pbkdf2_sha256_verify_stub(p: Bytes, s: Bytes, n: Int, e: Bytes) -> Int { crypto_pbkdf2_sha256_verify(p, s, n, e) }\n",
        "fn main() {\n\
             let p = bytes_from_ints([])\n\
             let s = bytes_from_ints([])\n\
             let _ = lower_tests_crypto_pbkdf2_sha256_verify_stub(p, s, 1, p)\n\
         }",
        "lower_tests_crypto_pbkdf2_sha256_verify_stub",
        RtFunc::CryptoPbkdf2Sha256Verify,
    );
}

/// How many resume states `<name>`'s poll function dispatches between; 1 when
/// its entry block is not a tag dispatch at all, which is what an await-free
/// body gets.
fn resume_states(mir: &nova_mir::Module, name: &str) -> usize {
    let prefix = format!("{name}.");
    let poll = mir
        .functions
        .iter()
        .find(|f| f.name.starts_with(&prefix) && f.name.ends_with("$poll"))
        .unwrap_or_else(|| panic!("no `$poll` for `{name}`: {:?}", function_names(mir)));
    match &poll.blocks[0].term {
        nova_mir::Terminator::Switch { arms, .. } => arms.len(),
        _ => 1,
    }
}

/// An `async fn` whose body contains `.await` is now COMPILED rather than
/// rejected -- Phase 2.3a Task 6 replaced the last `.await`-shaped half of the
/// `E0088` rejection with the resumable transform. `g` awaits `f`, so `g`'s poll
/// function is a two-state machine dispatched by a `Switch` on the resume tag,
/// and `f` -- which used never to be reached, because a rejected function is
/// skipped before its body is lowered and so never enqueues its callees -- is
/// transformed too.
///
/// At `Float`, for the same register-class reason the await-free case is: `Int`
/// and every pointer-like type share `MirTy::I64`, so an awaited value moved
/// through the wrong one of them is invisible there.
#[test]
fn a_reachable_async_fn_containing_await_becomes_a_resumable_poll_fn() {
    let mir = mir_for(
        "async fn f() -> Float { 1.5 }\n\
         async fn g() -> Float { f().await }\n\
         fn main() { let x = g() }",
    );
    let names = function_names(&mir);
    for name in ["f", "g"] {
        let wrapper = mir
            .functions
            .iter()
            .find(|f| f.name.starts_with(&format!("{name}.")) && !f.name.ends_with("$poll"))
            .unwrap_or_else(|| panic!("no wrapper for `{name}`: {names:?}"));
        assert_eq!(
            wrapper.ret,
            nova_mir::MirTy::Ptr,
            "`{name}`'s original symbol must return a future"
        );
    }
    assert_eq!(
        resume_states(&mir, "g"),
        2,
        "one await means an entry state plus one resume state: {names:?}"
    );
    assert_eq!(
        resume_states(&mir, "f"),
        1,
        "`f` is await-free, so it needs no dispatch: {names:?}"
    );
}

/// The same program `nova check` sees: no diagnostic at all, since `nova check`
/// runs this exact lowering stage.
#[test]
fn an_async_fn_containing_await_produces_no_diagnostics() {
    let diags = diagnostics_for(
        "async fn f() -> Float { 1.5 }\n\
         async fn g() -> Float { f().await }\n\
         fn main() { let x = g() }",
    );
    assert!(diags.is_empty(), "{diags:?}");
}

/// A `.await` buried under each expression form real code puts one in.
///
/// This replaces `nova-mir`'s deleted `contains_await_looks_inside_nested_expressions`
/// (the predicate it tested went with the rejection), which asserted the same
/// shapes were *found* so the function could be rejected; now they must be split
/// instead. Asserted as "the poll function
/// dispatches on a resume tag", which is exactly what a body whose await was
/// missed does not get -- and which no shallower check can fake, since
/// `lower_expr` has to visit the subexpression to emit the marker at all.
///
/// The last case has two awaits in one expression, so it also pins that the
/// state count follows the await count rather than being a fixed two.
#[test]
fn an_await_buried_in_any_expression_form_still_splits_the_body() {
    for (body, states) in [
        ("if true { g().await } else { 0 }", 2),
        ("let mut i = 0\n while i < 1 { i = g().await }\n i", 2),
        ("g().await + 1", 2),
        ("match g().await { _ => 0 }", 2),
        ("return g().await", 2),
        ("let a = [g().await, 2]\n a[0]", 2),
        ("g().await + g().await", 3),
    ] {
        let src = format!(
            "async fn g() -> Int {{ 1 }}\n\
             async fn f() -> Int {{ {body} }}\n\
             fn main() {{ let x = f() }}"
        );
        let mir = mir_for(&src);
        assert_eq!(
            resume_states(&mir, "f"),
            states,
            "a buried `.await` must still split the body: {src}"
        );
    }
    // A `String`-typed body, kept separate because its return type differs.
    let mir = mir_for(
        "async fn g() -> Int { 1 }\n\
         async fn f() -> String { \"${g().await}\" }\n\
         fn main() { let x = f() }",
    );
    assert_eq!(
        resume_states(&mir, "f"),
        2,
        "an `.await` inside a string interpolation suspends too"
    );
}

/// An `.await` inside a `match` ARM, which is the one position that puts the
/// suspend point in a block reached through a `Switch`.
///
/// A `Switch`'s targets are a `Vec` the split has to walk, unlike `Goto`'s and
/// `Branch`'s named fields, so it is the terminator whose renumbering can be
/// missed on its own. Asserted here from real source as well as on a hand-built
/// fixture, because only the real lowering decides which terminator a `match`
/// actually produces -- a wildcard-only match over a primitive lowers to
/// something else entirely.
#[test]
fn an_await_inside_a_match_arm_splits_a_block_reached_through_a_switch() {
    let mir = mir_for(
        "type Choice = | Left | Right\n\
         async fn g() -> Int { 1 }\n\
         async fn f(c: Choice) -> Int { match c { Left => g().await, Right => 0, } }\n\
         fn main() { let x = f(Left) }",
    );
    let prefix = "f.";
    let poll = mir
        .functions
        .iter()
        .find(|f| f.name.starts_with(prefix) && f.name.ends_with("$poll"))
        .unwrap_or_else(|| panic!("no `$poll` for `f`: {:?}", function_names(&mir)));
    assert_eq!(
        resume_states(&mir, "f"),
        2,
        "the arm's `.await` must still split the body"
    );
    // The body's own `Switch` has to have survived, or this program never
    // exercised the arm-renumbering path it was written for.
    let body_switches = poll
        .blocks
        .iter()
        .skip(1)
        .filter(|b| matches!(b.term, nova_mir::Terminator::Switch { .. }))
        .count();
    assert!(
        body_switches >= 2,
        "expected the match's own tag Switch alongside the await's status \
         Switch, found {body_switches}: {:?}",
        poll.blocks
    );
}

/// An await-free `async fn`, reachable from `main`, is now COMPILED rather
/// than rejected -- Phase 2.3a Task 5 replaced this half of the `E0088`
/// rejection with the real transform. Instantiated at `Float`, which is where
/// the failure this replaced actually showed: an async fn's declared MIR
/// return class used to come from `ret_ty` (`Future<T>`, always `MirTy::Ptr`)
/// while its body produces `T`, and the two only conflict visibly when `T`
/// isn't ALSO pointer-class -- at `Float` (`MirTy::F64`) Cranelift's verifier
/// rejected the function ("result 0 has type f64, must match function
/// signature of i64"), and at `Int` it silently compiled.
///
/// So this asserts the *shape that fixes it*, not merely that lowering
/// succeeded: the wrapper keeps the original symbol and returns a pointer (a
/// future), and the body moved to a `$poll` sibling that returns an i64
/// status. A transform that emitted only one function under the original
/// symbol, still returning `F64`, would pass an `is_ok()` assertion here and
/// then hit exactly the old verifier error in codegen.
#[test]
fn an_await_free_async_fn_is_transformed_at_float() {
    let mir = mir_for("async fn f() -> Float { 1.5 }\nfn main() { let x = f() }");
    let names = function_names(&mir);
    let wrapper = mir
        .functions
        .iter()
        .find(|f| f.name.starts_with("f.") && !f.name.ends_with("$poll"))
        .unwrap_or_else(|| panic!("no wrapper for `f`: {names:?}"));
    assert_eq!(
        wrapper.ret,
        nova_mir::MirTy::Ptr,
        "the original symbol must return a future, not the body's Float"
    );
    let poll = mir
        .functions
        .iter()
        .find(|f| f.name == format!("{}$poll", wrapper.name))
        .unwrap_or_else(|| panic!("no `$poll` for `f`: {names:?}"));
    assert_eq!(
        poll.ret,
        nova_mir::MirTy::I64,
        "the poll fn returns a status, so the Float never crosses an i64 return"
    );
    assert!(poll.takes_env, "the poll fn's env is its state object");
    assert_eq!(poll.params, 1, "poll's one real parameter is task_ctx");
}

/// The same program `nova check` sees: no diagnostic at all. Separate from the
/// shape assertion above because `nova check` runs this exact lowering stage,
/// so a rejection that only fired here would make `nova check` disagree with
/// `nova run` about a well-formed program.
#[test]
fn an_await_free_async_fn_produces_no_diagnostics() {
    let diags = diagnostics_for("async fn f() -> Float { 1.5 }\nfn main() { let x = f() }");
    assert!(diags.is_empty(), "{diags:?}");
}

/// The mirror image, pinning `lower_module`'s existing reachability
/// semantics so the guard above cannot over-reject: an async fn that is
/// merely DECLARED and never called from `main` is never enqueued by the
/// monomorphization worklist, so the guard never runs on it and it must not
/// appear in the output or in any diagnostic -- exactly like any other
/// unreferenced function today.
#[test]
fn unreached_async_fn_compiles_cleanly() {
    let mir = mir_for("async fn f() -> Int { 1 }\nfn main() { }");
    assert_eq!(function_names(&mir), vec!["main"]);
}

/// Pins a shape covered so far only at the typeck level
/// (`async_inherent_method_is_accepted` in `nova-typeck`, which never
/// reaches `lower_module`): an async INHERENT METHOD, called on an instance
/// from `main`, must be transformed the same as a free async fn. Worth its own
/// test because a method's `hir::Function.name` is qualified with its owning
/// type -- `` `W.get` ``, not `` `get` ``, which the symbol prefix asserted
/// below pins rather than merely assumes -- and it takes `self` as a real
/// parameter, so it exercises the wrapper's parameter seeding on a dispatch
/// path no free-fn test touches.
#[test]
fn a_reachable_async_inherent_method_is_transformed() {
    let mir = mir_for(
        "record W { v: Int }\n\
         impl W { async fn get(self) -> Int { self.v } }\n\
         fn main() { let w = W { v: 1 }\n let y = w.get() }",
    );
    let names = function_names(&mir);
    let wrapper = mir
        .functions
        .iter()
        .find(|f| f.name.starts_with("W.get.") && !f.name.ends_with("$poll"))
        .unwrap_or_else(|| panic!("no wrapper for `W.get`: {names:?}"));
    assert_eq!(wrapper.ret, nova_mir::MirTy::Ptr);
    assert_eq!(
        wrapper.params, 1,
        "the wrapper keeps `self` as its own parameter, since an async fn's \
         arguments arrive at the wrapper and not at poll"
    );
    assert!(
        names.contains(&format!("{}$poll", wrapper.name).as_str()),
        "no `$poll` for `W.get`: {names:?}"
    );
}

/// Pins the other shape covered so far only at the typeck level
/// (`generic_async_fn_instantiates_at_float`, same gap): a GENERIC async fn,
/// reached through one concrete instantiation, must be transformed too.
/// Monomorphization produces a fresh, specialized `hir::Function` per
/// instantiation (see `Specializer::function`), so a transform that ran
/// before specialization, or inspected the wrong copy, could see an
/// unspecialized (still-generic) `Ty`.
///
/// Instantiated at `Float`, and here that IS load-bearing rather than
/// precautionary: `id`'s body returns its parameter, so the value makes a
/// full round trip through the wrapper's parameter seeding, a state slot, and
/// the output slot -- every one of which would still typecheck, and silently
/// mis-store, at a class that shares a register bank with a pointer.
#[test]
fn a_reachable_generic_async_fn_instantiation_is_transformed() {
    let mir = mir_for("async fn id<T>(x: T) -> T { x }\nfn main() { let y = id(1.5) }");
    let names = function_names(&mir);
    let wrapper = mir
        .functions
        .iter()
        .find(|f| f.name.starts_with("id.") && !f.name.ends_with("$poll"))
        .unwrap_or_else(|| panic!("no wrapper for `id`: {names:?}"));
    assert!(
        wrapper.name.contains("$f"),
        "the wrapper keeps the instantiation's mangled name, so two \
         instantiations cannot collide on one symbol: {}",
        wrapper.name
    );
    assert_eq!(wrapper.ret, nova_mir::MirTy::Ptr);
    let poll = mir
        .functions
        .iter()
        .find(|f| f.name == format!("{}$poll", wrapper.name))
        .unwrap_or_else(|| panic!("no `$poll` for `id`: {names:?}"));
    assert_eq!(poll.ret, nova_mir::MirTy::I64);
    assert_eq!(
        poll.temps[..2],
        [nova_mir::MirTy::Ptr, nova_mir::MirTy::Ptr],
        "the instantiated poll fn still has PollFn's `(state, task_ctx)` ABI, \
         not the Float parameter its pre-transform self had at temp 0"
    );
}

/// `std/task`'s `block_on<T>` at `T = Float`: the output arrives as a typed
/// load off the future's own state object, not as the executor's `i64`.
///
/// Instantiated at `Float` because that is the only class where the difference
/// is visible in the MIR at all. `mir_ty` collapses `Int`, `Char` and every
/// pointer-like type onto one 64-bit class, so at any of them a load typed
/// `I64` and a load typed correctly are the same load; `F64` crosses register
/// banks, so a `block_on` that routed its result through
/// `nova_rt_task_block_on`'s return value would be handing an f64's bit pattern
/// to code expecting a float, with exit 0 and no diagnostic.
///
/// Each of these defects needs its own assertion, and none of them implies
/// another: driving the executor at all; not *also* taking the output through
/// the runtime (which would unroot the state object the load below reads);
/// loading at the output's own class rather than at `I64`; and chaining the two
/// loads, since reading the output slot straight off the fat pointer would
/// silently read word 1 of the *future* — the state object's address — instead.
#[test]
fn block_on_reads_its_output_from_the_state_object_at_the_outputs_own_class() {
    let mir = mir_for(
        "async fn half(x: Float) -> Float { x / 2.0 }\n\
         fn main() { println(\"${block_on(half(7.0))}\") }",
    );
    let names = function_names(&mir);
    let block_on = mir
        .functions
        .iter()
        .find(|f| f.name.starts_with("block_on."))
        .unwrap_or_else(|| panic!("no `block_on` instance: {names:?}"));
    let stmts: Vec<&nova_mir::Stmt> = block_on.blocks.iter().flat_map(|b| &b.stmts).collect();

    assert!(
        stmts.iter().any(|s| matches!(
            s,
            nova_mir::Stmt::CallRuntime {
                func: nova_mir::RtFunc::TaskBlockOn,
                dst: None,
                ..
            }
        )),
        "`block_on` must drive the executor and discard its `i64` return: {stmts:?}"
    );
    assert!(
        !stmts.iter().any(|s| matches!(
            s,
            nova_mir::Stmt::CallRuntime {
                func: nova_mir::RtFunc::TaskTakeOutput,
                ..
            }
        )),
        "the output must not also be taken through the runtime, which would \
         unroot the state object this instance then reads: {stmts:?}"
    );

    let loads: Vec<(nova_mir::Temp, nova_mir::Temp, u32, nova_mir::MirTy)> = stmts
        .iter()
        .filter_map(|s| match s {
            nova_mir::Stmt::RecordField {
                dst,
                record,
                index,
                ty,
            } => Some((*dst, *record, *index, *ty)),
            _ => None,
        })
        .collect();
    assert_eq!(
        loads.len(),
        2,
        "exactly two loads: the future's state word, then that state's output \
         slot: {stmts:?}"
    );
    assert_eq!(
        loads[0].3,
        nova_mir::MirTy::Ptr,
        "the state object's address is a pointer: {stmts:?}"
    );
    assert_eq!(
        loads[1].3,
        nova_mir::MirTy::F64,
        "the output must be loaded AS an f64, not through the executor's i64: \
         {stmts:?}"
    );
    assert_eq!(
        loads[1].1, loads[0].0,
        "the output load must go through the state object the first load \
         produced, not straight off the future: {stmts:?}"
    );
}

/// An `async fn main` gets the shim, and the shim is what owns the symbol
/// `main`.
///
/// This is the shape that would otherwise compile and run NO user code at all:
/// the transform gives the wrapper the symbol its callers were compiled
/// against, and the wrapper allocates a state object, returns a future and
/// never polls it, while both backends call `main` for its effects and discard
/// what it returns. So the assertions are specifically that `main` is *not*
/// the wrapper -- it must not return a pointer, it must contain the executor
/// call, and the wrapper must exist under a mangled name for it to call.
///
/// A `main` with no `.await` in it is used deliberately: the wrapping is keyed
/// on being the async entry point and nothing else, so a `main` that awaited
/// something would also pass against an implementation that keyed on suspend
/// points instead.
#[test]
fn an_async_main_is_wrapped_in_a_shim_that_drives_it() {
    let file_id = FileId::DUMMY;
    let src = "async fn main() { println(\"hi\") }";
    let (tokens, _) = lex(src, file_id);
    let (ast, _) = parse(&tokens, file_id);
    let ast = ast.expect("no AST");
    let resolved = resolve(&ast);
    let checked = check(&resolved.file, &resolved.definitions);
    assert!(
        checked.diagnostics.is_empty(),
        "typeck should accept this program: {:?}",
        checked.diagnostics
    );
    let mir = lower_module(&checked.module).unwrap_or_else(|diags| {
        panic!(
            "an `async fn main` must lower, got {:?}",
            diags.iter().map(|d| &d.code).collect::<Vec<_>>()
        )
    });
    let names = function_names(&mir);
    let main = mir
        .functions
        .iter()
        .find(|f| f.name == "main")
        .unwrap_or_else(|| panic!("no `main`: {names:?}"));
    assert_eq!(
        main.ret,
        nova_mir::MirTy::Unit,
        "`main` must be the shim, not the future-returning wrapper: {names:?}"
    );
    let drives: Vec<&str> = main
        .blocks
        .iter()
        .flat_map(|b| &b.stmts)
        .filter_map(|s| match s {
            nova_mir::Stmt::CallRuntime { func, .. } => Some(func.symbol()),
            nova_mir::Stmt::Call { callee, .. } => Some(callee.as_str()),
            _ => None,
        })
        .collect();
    assert!(
        drives.contains(&"nova_rt_task_block_on"),
        "the shim must hand the future to the executor: {drives:?}"
    );
    let wrapper = drives
        .iter()
        .find(|s| s.starts_with("main."))
        .unwrap_or_else(|| panic!("the shim must call the mangled wrapper: {drives:?}"));
    assert!(
        mir.functions.iter().any(|f| f.name == **wrapper),
        "the wrapper the shim calls must exist: {names:?}"
    );
    assert!(
        mir.functions
            .iter()
            .any(|f| f.name == format!("{wrapper}$poll")),
        "the user's body must still have been split into a poll fn: {names:?}"
    );
}

/// `src` lowered for WASM (spec
/// `docs/superpowers/specs/2026-10-14-phase-4-0-foundations-design.md`
/// §5.4): resolved against WASM's std, with `std/rt`'s functions found by
/// name as the driver finds them.
fn wasm_mir_for(src: &str) -> Result<nova_mir::Module, Vec<nova_diagnostics::Diagnostic>> {
    wasm_mir_without(src, &[])
}

/// [`wasm_mir_for`], as if `std/rt` lacked the functions named in `missing`.
fn wasm_mir_without(
    src: &str,
    missing: &[&str],
) -> Result<nova_mir::Module, Vec<nova_diagnostics::Diagnostic>> {
    use nova_resolver::{CompileTarget, Def, DefKind, ModuleSource};
    let (tokens, lex_errors) = lex(src, FileId::DUMMY);
    assert!(lex_errors.is_empty(), "lex errors: {lex_errors:?}");
    let (ast, parse_errors) = parse(&tokens, FileId::DUMMY);
    assert!(parse_errors.is_empty(), "parse errors: {parse_errors:?}");
    let ast = ast.expect("no AST");
    let mut sources = [ModuleSource::new("main", &ast)];
    nova_resolver::name_imports(&mut sources);
    let std_files: Vec<FileId> = CompileTarget::Wasm
        .std_modules()
        .iter()
        .map(|_| FileId::DUMMY)
        .collect();
    let resolved =
        nova_resolver::resolve_program_for(CompileTarget::Wasm, &sources, &std_files, None);
    assert!(
        resolved.diagnostics.is_empty(),
        "resolve: {:?}",
        resolved.diagnostics
    );
    let checked = check(&resolved.file, &resolved.definitions);
    assert!(
        checked.diagnostics.is_empty(),
        "typeck: {:?}",
        checked.diagnostics
    );
    let defs = &resolved.definitions;
    let mut impls = nova_mir::RuntimeImpls::default();
    for f in &checked.module.functions {
        if let Some(Def {
            kind: DefKind::Fn { item_index },
            ..
        }) = defs.defs().get(f.def_id.0 as usize)
        {
            if defs.module_name(defs.module_of(*item_index)) == "$std.rt"
                && !missing.contains(&f.name.as_str())
            {
                impls.functions.insert(f.name.clone(), f.def_id);
            }
        }
    }
    nova_mir::lower_module_with(
        &checked.module,
        &nova_mir::Options {
            runtime: Some(&impls),
            ..Default::default()
        },
    )
}

/// On WASM, a runtime function `std/rt` implements is a direct call to it,
/// and the module gains that function; the shim's stay `CallRuntime`s; the
/// allocator is a root, named in `runtime_alloc` (spec 4.0 §5.4).
#[test]
fn a_wasm_build_calls_std_rt_where_a_native_build_calls_the_runtime() {
    let src = "fn main() { println(\"n = ${7}\") }";
    let mir = wasm_mir_for(src).expect("lowers for WASM");
    let main = stmts_of(&mir, "main");
    assert_eq!(count_rt(&main, nova_mir::RtFunc::IntToStr), 0);
    assert_eq!(count_rt(&main, nova_mir::RtFunc::StrConcat), 0);
    assert_eq!(count_rt(&main, nova_mir::RtFunc::Println), 1);
    let calls: Vec<&str> = main
        .iter()
        .filter_map(|s| match s {
            nova_mir::Stmt::Call { callee, .. } => Some(callee.as_str()),
            _ => None,
        })
        .collect();
    assert!(
        calls.iter().any(|c| c.starts_with("rt_int_to_str.")),
        "{calls:?}"
    );
    assert!(
        calls.iter().any(|c| c.starts_with("rt_str_concat.")),
        "{calls:?}"
    );
    let names = function_names(&mir);
    for f in [
        "rt_int_to_str.",
        "rt_str_concat.",
        "rt_str_alloc.",
        "rt_alloc.",
    ] {
        assert!(names.iter().any(|n| n.starts_with(f)), "{f}: {names:?}");
    }
    let alloc = mir
        .runtime_alloc
        .as_deref()
        .expect("the allocator is named");
    assert!(alloc.starts_with("rt_alloc."), "{alloc}");
    assert!(names.contains(&alloc), "{names:?}");
    // The shim's leaf allocator is a root too, exported (spec 4.1 §6.3).
    let exports: Vec<(&str, &str)> = mir
        .runtime_exports
        .iter()
        .map(|(e, f)| (*e, f.as_str()))
        .collect();
    assert_eq!(exports.len(), 1, "{exports:?}");
    assert_eq!(exports[0].0, "nova_alloc_leaf");
    assert!(exports[0].1.starts_with("rt_alloc_leaf."), "{exports:?}");
    assert!(names.contains(&exports[0].1), "{names:?}");

    // Natively, nothing changes.
    let native = mir_for(src);
    assert_eq!(
        count_rt(&stmts_of(&native, "main"), nova_mir::RtFunc::IntToStr),
        1
    );
    assert_eq!(native.runtime_alloc, None);
    assert!(native.runtime_exports.is_empty());
}

/// Only what the program reaches joins it: a literal needs no `Int` text.
#[test]
fn a_wasm_build_holds_only_the_runtime_functions_it_reaches() {
    let mir = wasm_mir_for("fn main() { println(\"hi\") }").expect("lowers for WASM");
    let names = function_names(&mir);
    assert!(
        names.iter().any(|n| n.starts_with("rt_alloc.")),
        "{names:?}"
    );
    assert!(
        !names.iter().any(|n| n.starts_with("rt_int_to_str.")),
        "{names:?}"
    );
}

/// A runtime function WASM lacks is E0091, naming it (spec 4.0 §3.3).
/// After 4.1 every one a program can reach through WASM's std is there, so
/// the test takes one away.
#[test]
fn a_runtime_function_wasm_lacks_is_e0091() {
    let diags = wasm_mir_without("fn main() { println(\"n = ${7}\") }", &["rt_int_to_str"])
        .expect_err("refused");
    let messages: Vec<(&str, &str)> = diags
        .iter()
        .map(|d| (d.code.as_str(), d.message.as_str()))
        .collect();
    assert_eq!(
        messages,
        [(
            "E0091",
            "this program needs `int_to_str`, which target wasm does not have"
        )]
    );
}

/// An `async fn main` lowers for WASM: its shim calls `std/rt`'s entry
/// to the event loop, not `block_on`, and the module exports the turn
/// (spec 4.1 §4.4, §5).
#[test]
fn a_wasm_build_of_an_async_main_holds_the_event_loop() {
    let mir = wasm_mir_for("async fn main() { println(\"a\") }").expect("lowers for WASM");
    // The shim, which keeps the bare name; the wrapper is `main.N`.
    let shim: Vec<&nova_mir::Stmt> = mir
        .functions
        .iter()
        .filter(|f| f.name == "main")
        .flat_map(|f| f.blocks.iter().flat_map(|b| &b.stmts))
        .collect();
    assert_eq!(count_rt(&shim, nova_mir::RtFunc::TaskBlockOn), 0);
    let calls: Vec<&str> = shim
        .iter()
        .filter_map(|s| match s {
            nova_mir::Stmt::Call { callee, .. } => Some(callee.as_str()),
            _ => None,
        })
        .collect();
    assert!(
        calls.iter().any(|c| c.starts_with("rt_task_main.")),
        "{calls:?}"
    );
    let names = function_names(&mir);
    assert!(
        !names.iter().any(|n| n.starts_with("rt_task_block_on.")),
        "{names:?}"
    );
    let exports: Vec<&str> = mir.runtime_exports.iter().map(|(e, _)| *e).collect();
    assert_eq!(
        exports,
        ["nova_alloc_leaf", "nova_turn", "nova_gc_switches"]
    );
    for (_, f) in &mir.runtime_exports {
        assert!(names.contains(&f.as_str()), "{f}: {names:?}");
    }
}

/// A std module's `extern "js"` block on WASM: its functions take and
/// return `Int`, `Float`, `Bool` and `String`, and anything else, a record
/// here, is E0900; the checker records each one with the JS ABI. Natively,
/// std's `"js"` is E0900 as a user's would be (spec 4.2 §3.1). The std
/// module is a stand-in passed as `extra_std`, the mechanism `nova test`
/// uses for `std/test`.
#[test]
fn a_std_extern_js_block_is_wasms_alone() {
    use nova_resolver::{resolve_program_for, CompileTarget, ModuleSource};

    let stub = "extern \"js\" {\n    fn lower_tests_js_text(s: String, n: Int, f: Float, b: Bool) -> String\n}\n\
                pub fn lower_tests_js_call() -> String { lower_tests_js_text(\"x\", 1, 2.0, true) }\n";
    let bad = "pub record LowerTestsPair { a: Int }\n\
               extern \"js\" {\n    fn lower_tests_js_pair(p: LowerTestsPair)\n}\n\
               pub fn lower_tests_js_bad() { lower_tests_js_pair(LowerTestsPair { a: 1 }) }\n";
    let resolve = |target: CompileTarget, std_src: &'static str, main: &str| {
        let (tokens, _) = lex(main, FileId::DUMMY);
        let (ast, _) = parse(&tokens, FileId::DUMMY);
        let ast = ast.expect("no AST");
        let sources = [ModuleSource::new("main", &ast)];
        let std_files: Vec<FileId> = target.std_modules().iter().map(|_| FileId::DUMMY).collect();
        let resolved = resolve_program_for(
            target,
            &sources,
            &std_files,
            Some((("$test.js_stub", std_src), FileId::DUMMY)),
        );
        assert!(
            resolved.diagnostics.is_empty(),
            "{:?}",
            resolved.diagnostics
        );
        let checked = check(&resolved.file, &resolved.definitions);
        let codes: Vec<String> = checked.diagnostics.iter().map(|d| d.code.clone()).collect();
        (checked, codes)
    };

    let (ok, codes) = resolve(
        CompileTarget::Wasm,
        stub,
        "fn main() { println(lower_tests_js_call()) }",
    );
    assert!(codes.is_empty(), "{:?}", ok.diagnostics);
    let ext = ok
        .module
        .externs
        .iter()
        .find(|e| e.symbol == "lower_tests_js_text");
    assert_eq!(ext.map(|e| e.abi), Some(nova_hir::ExternAbi::Js));

    let (_, codes) = resolve(
        CompileTarget::Wasm,
        bad,
        "fn main() { lower_tests_js_bad() }",
    );
    assert_eq!(codes, ["E0900"]);

    let (native, codes) = resolve(
        CompileTarget::Native,
        stub,
        "fn main() { println(lower_tests_js_call()) }",
    );
    assert!(
        codes.contains(&"E0900".to_string()),
        "{:?}",
        native.diagnostics
    );
    assert!(
        native
            .diagnostics
            .iter()
            .any(|d| d.message.contains("only the C ABI is supported")),
        "{:?}",
        native.diagnostics
    );
}

/// `std/ui`'s state builtins (spec
/// `docs/superpowers/specs/2026-10-17-phase-4-3-std-ui-reactivity-and-views-design.md`
/// §4): natively each is a call of the runtime; on WASM each is a call of
/// `std/rt`'s function for it, and none is left to the shim. The std module
/// is a stand-in passed as `extra_std`, as `nova test` passes `std/test`; its
/// generic wrappers give the builtins their type, as `std/ui`'s do.
#[test]
fn the_ui_state_builtins_lower_to_the_runtime_or_std_rt() {
    use nova_mir::RtFunc::{UiStateLoad, UiStatePresent, UiStateStore};
    state_builtins_lower("ui", [UiStatePresent, UiStateLoad, UiStateStore]);
}

/// `std/ui/router`'s state builtins (spec
/// `docs/superpowers/specs/2026-10-18-phase-4-5-router-and-nova-dev-design.md`
/// §3.5) lower as `std/ui`'s do: to the runtime natively, to `std/rt` on
/// WASM.
#[test]
fn the_router_state_builtins_lower_to_the_runtime_or_std_rt() {
    use nova_mir::RtFunc::{RouterStateLoad, RouterStatePresent, RouterStateStore};
    state_builtins_lower(
        "router",
        [RouterStatePresent, RouterStateLoad, RouterStateStore],
    );
}

/// The state builtins `<kind>_state_present`, `_load` and `_store`, called
/// from a stand-in std module, are the runtime calls `rts` natively, and
/// calls of `std/rt`'s `rt_<kind>_state_*` on WASM.
fn state_builtins_lower(kind: &str, rts: [nova_mir::RtFunc; 3]) {
    use nova_resolver::{resolve_program_for, CompileTarget, Def, DefKind, ModuleSource};

    let stub = format!(
        "record LowerTestsState {{ n: Int }}\n\
         fn lower_tests_load<T>() -> T {{ {kind}_state_load() }}\n\
         fn lower_tests_store<T>(s: T) {{ {kind}_state_store(s) }}\n\
         pub fn lower_tests_state() -> Int {{\n\
             if !{kind}_state_present() {{ lower_tests_store(LowerTestsState {{ n: 7 }}) }}\n\
             let s: LowerTestsState = lower_tests_load()\n\
             s.n\n\
         }}\n"
    );
    let lower = |target: CompileTarget| {
        let (tokens, _) = lex(
            "fn main() { println(\"${lower_tests_state()}\") }",
            FileId::DUMMY,
        );
        let (ast, _) = parse(&tokens, FileId::DUMMY);
        let ast = ast.expect("no AST");
        let sources = [ModuleSource::new("main", &ast)];
        let std_files: Vec<FileId> = target.std_modules().iter().map(|_| FileId::DUMMY).collect();
        let resolved = resolve_program_for(
            target,
            &sources,
            &std_files,
            Some((("$test.state_stub", stub.as_str()), FileId::DUMMY)),
        );
        assert!(
            resolved.diagnostics.is_empty(),
            "{:?}",
            resolved.diagnostics
        );
        let checked = check(&resolved.file, &resolved.definitions);
        assert!(checked.diagnostics.is_empty(), "{:?}", checked.diagnostics);
        let defs = &resolved.definitions;
        let mut impls = nova_mir::RuntimeImpls::default();
        for f in &checked.module.functions {
            if let Some(Def {
                kind: DefKind::Fn { item_index },
                ..
            }) = defs.defs().get(f.def_id.0 as usize)
            {
                if defs.module_name(defs.module_of(*item_index)) == "$std.rt" {
                    impls.functions.insert(f.name.clone(), f.def_id);
                }
            }
        }
        let runtime = (target == CompileTarget::Wasm).then_some(&impls);
        nova_mir::lower_module_with(
            &checked.module,
            &nova_mir::Options {
                runtime,
                ..Default::default()
            },
        )
        .expect("lowers")
    };
    let [present, load, store] = rts;
    let native = lower(CompileTarget::Native);
    assert_eq!(
        count_rt(&stmts_of(&native, "lower_tests_state"), present),
        1
    );
    assert_eq!(count_rt(&stmts_of(&native, "lower_tests_load"), load), 1);
    assert_eq!(count_rt(&stmts_of(&native, "lower_tests_store"), store), 1);
    let wasm = lower(CompileTarget::Wasm);
    for (f, rt) in [
        ("lower_tests_state", format!("rt_{kind}_state_present.")),
        ("lower_tests_load", format!("rt_{kind}_state_load.")),
        ("lower_tests_store", format!("rt_{kind}_state_store.")),
    ] {
        let stmts = stmts_of(&wasm, f);
        for want in rts {
            assert_eq!(count_rt(&stmts, want), 0, "{f}");
        }
        assert!(
            stmts.iter().any(
                |s| matches!(s, nova_mir::Stmt::Call { callee, .. } if callee.starts_with(&rt))
            ),
            "{f} calls {rt}"
        );
    }
}

// --- Tuples (5.0 spec §4.1): anonymous records ---

/// A tuple lowers as a record does: one `MakeRecord` of its elements, with
/// each element's machine class, and `t.N` is a `RecordField` at index `N`.
/// So no backend sees a tuple.
#[test]
fn a_tuple_lowers_to_a_record() {
    let mir = mir_for(
        "fn f(a: Int, s: String) -> Bool {\n    let t = (a, s, true, 1.5)\n    t.2\n}\n\
         fn main() { println(\"${f(1, \"s\")}\") }",
    );
    let stmts = stmts_of(&mir, "f");
    let made: Vec<Vec<nova_mir::MirTy>> = stmts
        .iter()
        .filter_map(|s| match s {
            nova_mir::Stmt::MakeRecord { fields, .. } => {
                Some(fields.iter().map(|(_, ty)| *ty).collect())
            }
            _ => None,
        })
        .collect();
    use nova_mir::MirTy;
    assert_eq!(
        made,
        [vec![MirTy::I64, MirTy::Ptr, MirTy::I8, MirTy::F64]],
        "{stmts:?}"
    );
    let reads: Vec<(u32, MirTy)> = stmts
        .iter()
        .filter_map(|s| match s {
            nova_mir::Stmt::RecordField { index, ty, .. } => Some((*index, *ty)),
            _ => None,
        })
        .collect();
    assert_eq!(reads, [(2, MirTy::I8)], "{stmts:?}");
}

/// A write to an element is a `SetField` at its index.
#[test]
fn a_tuple_element_write_lowers_to_set_field() {
    let mir = mir_for(
        "fn f() -> Int {\n    let mut t = (1, \"s\")\n    t.0 = 5\n    t.1 = \"x\"\n    t.0\n}\n\
         fn main() { println(\"${f()}\") }",
    );
    let stmts = stmts_of(&mir, "f");
    let sets: Vec<(u32, nova_mir::MirTy)> = stmts
        .iter()
        .filter_map(|s| match s {
            nova_mir::Stmt::SetField { index, ty, .. } => Some((*index, *ty)),
            _ => None,
        })
        .collect();
    assert_eq!(
        sets,
        [(0, nova_mir::MirTy::I64), (1, nova_mir::MirTy::Ptr)],
        "{stmts:?}"
    );
}

/// A generic function instantiated at two tuple types, and at tuple types
/// whose nesting differs, is three instances with three symbols: one shared
/// mangling would send every call to the first instance's code, the shape
/// of two earlier miscompiles (5.0 spec §10 risk 3).
#[test]
fn a_generic_function_at_distinct_tuple_types_is_distinct_instances() {
    let mir = mir_for(
        "fn first<T>(x: T) -> T { x }\n\
         fn main() {\n    let a = first((1, (2, 3)))\n    let b = first(((1, 2), 3))\n    \
         let c = first((true, 1))\n    println(\"${a.0} ${b.1} ${c.1}\")\n}",
    );
    let mut names: Vec<&str> = function_names(&mir)
        .into_iter()
        .filter(|n| n.starts_with("first."))
        .collect();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), 3, "{names:?}");
}

/// A tuple is not a `Map` key: it has no `Hash` and no `Eq` (decision 3),
/// so instantiating `Map`'s methods with one is E0013, with the note that
/// says why.
#[test]
fn a_tuple_map_key_is_e0013_with_a_note() {
    let src = "fn main() {\n    let mut m: Map<(Int, Int), Int> = Map::new()\n    \
               let p = m.insert((1, 2), 3)\n    println(\"${m.len()}\")\n}";
    let file_id = FileId::DUMMY;
    let (tokens, _) = lex(src, file_id);
    let (ast, _) = parse(&tokens, file_id);
    let resolved = resolve(&ast.expect("an AST"));
    let checked = check(&resolved.file, &resolved.definitions);
    assert!(checked.diagnostics.is_empty(), "{:?}", checked.diagnostics);
    let diags = match lower_module(&checked.module) {
        Ok(_) => panic!("a tuple key lowered"),
        Err(d) => d,
    };
    assert!(!diags.is_empty());
    for d in &diags {
        assert_eq!(d.code, "E0013", "{d:?}");
        assert!(d.message.contains("`(Int, Int): "), "{d:?}");
        assert_eq!(d.notes, [nova_hir::TUPLE_HAS_NO_IMPLS], "{d:?}");
    }
    let traits: Vec<bool> = ["Hash", "Eq"]
        .iter()
        .map(|t| diags.iter().any(|d| d.message.contains(&format!(": {t}`"))))
        .collect();
    assert_eq!(traits, [true, true], "{diags:?}");
}

/// mono names a tuple of one with its comma in that E0013, as the checker
/// and the parser write it, so the message names the type the program has.
#[test]
fn a_tuple_of_one_in_a_bound_message_keeps_its_comma() {
    let src = "fn main() {\n    let mut m: Map<(Int,), Int> = Map::new()\n    \
               let p = m.insert((1,), 3)\n    println(\"${m.len()}\")\n}";
    let file_id = FileId::DUMMY;
    let (tokens, _) = lex(src, file_id);
    let (ast, _) = parse(&tokens, file_id);
    let resolved = resolve(&ast.expect("an AST"));
    let checked = check(&resolved.file, &resolved.definitions);
    assert!(checked.diagnostics.is_empty(), "{:?}", checked.diagnostics);
    let diags = match lower_module(&checked.module) {
        Ok(_) => panic!("a tuple key lowered"),
        Err(d) => d,
    };
    assert!(!diags.is_empty());
    for d in &diags {
        assert!(d.message.contains("`(Int,): "), "{d:?}");
    }
}

/// A flat `Char` match, which the checker takes from Task 3 on, switches on
/// its literals' code points, as an `Int` match switches on its literals.
#[test]
fn a_flat_char_match_switches_on_its_code_points() {
    let mir = mir_for(
        "fn f(c: Char) -> Int {\n    match c {\n        'a' => 1\n        'b' => 2\n        _ => 3\n    }\n}\n\
         fn main() { println(\"${f('b')}\") }",
    );
    let instance = "f.";
    let f = mir
        .functions
        .iter()
        .find(|f| f.name == "f" || f.name.starts_with(instance))
        .expect("f");
    let keys: Vec<i64> = f
        .blocks
        .iter()
        .find_map(|b| match &b.term {
            nova_mir::Terminator::Switch { arms, .. } => {
                Some(arms.iter().map(|(v, _)| *v).collect())
            }
            _ => None,
        })
        .expect("a switch");
    assert_eq!(keys, ['a' as i64, 'b' as i64]);
}

/// The instance of a std function whose name holds `part`, in `mir`.
fn std_fn(mir: &nova_mir::Module, part: &str) -> String {
    let names = function_names(mir);
    names
        .iter()
        .find(|n| n.contains(part))
        .unwrap_or_else(|| panic!("no function with `{part}`: {names:?}"))
        .to_string()
}

/// How many `CallRuntime`s and `Copy`s the function `name` makes.
fn calls_and_copies(mir: &nova_mir::Module, name: &str) -> (usize, usize) {
    let stmts = stmts_of(mir, name);
    let calls = stmts
        .iter()
        .filter(|s| matches!(s, nova_mir::Stmt::CallRuntime { .. }))
        .count();
    let copies = stmts
        .iter()
        .filter(|s| matches!(s, nova_mir::Stmt::Copy { .. }))
        .count();
    (calls, copies)
}

/// 5.0c's byte view (spec §5.2): `str_as_bytes`, in `String.byte_len`, is a
/// register move, a `Copy`, so `byte_len`'s one runtime call is `Bytes`'
/// own length, read on the view.
#[test]
fn byte_len_lowers_to_a_move_and_the_bytes_length() {
    let mir = mir_for("fn main() {\n    let n = \"abc\".byte_len()\n    println(\"${n}\")\n}");
    let name = std_fn(&mir, "byte_len");
    let (calls, copies) = calls_and_copies(&mir, &name);
    assert_eq!(calls, 1, "`{name}`: {:?}", stmts_of(&mir, &name));
    assert!(
        copies > 0,
        "`{name}` has no move: {:?}",
        stmts_of(&mir, &name)
    );
    assert_eq!(
        count_rt(&stmts_of(&mir, &name), nova_mir::RtFunc::BytesLen),
        1
    );
}

/// `int_to_char`, in `char_from_int`, is a register move too (spec §5.2):
/// `char_from_int` checks the range and moves, and calls nothing.
#[test]
fn char_from_int_checks_the_range_and_moves() {
    let mir =
        mir_for("fn main() {\n    let c = char_from_int(65)\n    println(\"${c.is_some()}\")\n}");
    let name = std_fn(&mir, "char_from_int");
    let (calls, copies) = calls_and_copies(&mir, &name);
    assert_eq!(calls, 0, "`{name}`: {:?}", stmts_of(&mir, &name));
    assert!(
        copies > 0,
        "`{name}` has no move: {:?}",
        stmts_of(&mir, &name)
    );
}

/// `Float.to_bits` is one call of the runtime's `float_to_bits` (spec
/// §5.4).
#[test]
fn to_bits_is_one_runtime_call() {
    let mir = mir_for("fn main() {\n    let b = (1.5).to_bits()\n    println(\"${b}\")\n}");
    let name = std_fn(&mir, "to_bits");
    assert_eq!(
        count_rt(&stmts_of(&mir, &name), nova_mir::RtFunc::FloatToBits),
        1
    );
}

/// `String.parse_float` asks `str_is_float` once (spec §5.3).
#[test]
fn parse_float_asks_str_is_float_once() {
    let mir = mir_for(
        "fn main() {\n    let f = \"2.5\".parse_float()\n    println(\"${f.is_some()}\")\n}",
    );
    let name = std_fn(&mir, "parse_float");
    assert_eq!(
        count_rt(&stmts_of(&mir, &name), nova_mir::RtFunc::StrIsFloat),
        1
    );
}

/// `impl<T> [T]`'s methods monomorphise per element type, as any generic
/// impl's do (spec §5.5).
#[test]
fn array_methods_monomorphise_per_element_type() {
    let mir = mir_for(
        "fn main() {\n\
             let a = [1, 2, 3].slice(0, 2)\n\
             let b = [\"x\", \"y\"].slice(1, 2)\n\
             println(\"${a.len()} ${b[0]}\")\n\
         }",
    );
    let names = function_names(&mir);
    let slices: Vec<&&str> = names.iter().filter(|n| n.contains("slice")).collect();
    assert_eq!(slices.len(), 2, "one `slice` per element type: {names:?}");
}

/// `std/process`'s wrappers call their builtins as the wire contract has
/// them (5.0 spec §5.7): `run` one `process_run` and one of each take, and
/// `status` one `process_run` and the status alone; `env` and
/// `current_exe` hand their text over through `fs_take_string`.
#[test]
fn std_process_wrappers_call_their_runtime_builtins() {
    let mir = mir_for(
        "fn main() {\n\
             let o = run(\"p\", [\"a\"])\n\
             let s = status(\"p\", [])\n\
             let e = env(\"HOME\")\n\
             let x = current_exe()\n\
             println(\"${o.is_ok()} ${s.is_ok()} ${e.is_some()} ${x.is_ok()}\")\n\
         }",
    );
    let names = function_names(&mir);
    let find = |part: &str| -> String {
        names
            .iter()
            .find(|n| n.starts_with(part))
            .unwrap_or_else(|| panic!("no function `{part}`: {names:?}"))
            .to_string()
    };
    use nova_mir::RtFunc as R;
    for (func, wants) in [
        (
            "run",
            &[
                (R::ProcessRun, 1),
                (R::ProcessTakeStatus, 1),
                (R::ProcessTakeStdout, 1),
                (R::ProcessTakeStderr, 1),
            ][..],
        ),
        (
            "status",
            &[
                (R::ProcessRun, 1),
                (R::ProcessTakeStatus, 1),
                (R::ProcessTakeStdout, 0),
                (R::ProcessTakeStderr, 0),
            ][..],
        ),
        ("env", &[(R::ProcessEnv, 1), (R::FsTakeString, 1)][..]),
        (
            "current_exe",
            &[(R::ProcessCurrentExe, 1), (R::FsTakeString, 1)][..],
        ),
    ] {
        let stmts = stmts_of(&mir, &find(func));
        for (rt, count) in wants {
            assert_eq!(count_rt(&stmts, *rt), *count, "`{func}`, {rt:?}: {stmts:?}");
        }
    }
}

/// `OrderedMap`'s methods need `K: Hash + Eq`, as `Map`'s do: a key type
/// without them is E0013 when the method is instantiated (5.0 spec §5.6).
#[test]
fn ordered_map_key_without_hash_reports_e0013() {
    let codes = diagnostics_for(
        "record Unhashable { v: Int }\n\
         fn main() {\n\
             let mut m = OrderedMap::new()\n\
             let k = Unhashable { v: 1 }\n\
             let p = m.insert(k, 1)\n\
             println(\"${m.len()}\")\n\
         }",
    );
    assert!(codes.contains(&"E0013".to_string()), "codes: {codes:?}");
}

/// The messages of the panics in the function named `name`, in block order,
/// after asserting that it holds one `Int` `op` and that every panic's block
/// comes before that operation's.
fn panics_before(src: &str, name: &str, op: nova_hir::BinOp) -> Vec<String> {
    let mir = mir_for(src);
    let instance = format!("{name}.");
    let f = mir
        .functions
        .iter()
        .find(|f| f.name == name || f.name.starts_with(&instance))
        .unwrap_or_else(|| panic!("no function `{name}`: {:?}", function_names(&mir)));
    let holds: Vec<usize> = (0..f.blocks.len())
        .filter(|&i| {
            f.blocks[i].stmts.iter().any(|s| {
                matches!(s, nova_mir::Stmt::Bin { op: o, class: nova_mir::OperandClass::Int, .. }
                    if *o == op)
            })
        })
        .collect();
    assert_eq!(holds.len(), 1, "one `{op:?}`: {f:?}");
    let mut messages = Vec::new();
    for (i, block) in f.blocks.iter().enumerate() {
        if !matches!(block.term, nova_mir::Terminator::Trap) {
            continue;
        }
        for s in &block.stmts {
            if let nova_mir::Stmt::ConstStr(_, words) = s {
                assert!(i < holds[0], "`{words}` comes after the `{op:?}`: {f:?}");
                messages.push(words.clone());
            }
        }
    }
    messages
}

/// An `Int` `/` or `%` has its checks before it (6.7c0, ADR 0073): a zero
/// divisor panics for both, and a quotient that does not fit, `MIN / -1`,
/// for `/` alone.
#[test]
fn a_division_is_checked_before_it_runs() {
    use nova_hir::BinOp::{Div, Rem};
    let zero_and_overflow = ["divide by zero", "divide overflow"];
    let main = "fn main() { println(\"${f(7, 2)}\") }";
    for (body, op, want) in [
        ("a / b", Div, &zero_and_overflow[..]),
        ("a % b", Rem, &["remainder by zero"]),
        // A literal divisor other than 0 needs no check; 0 needs both.
        ("a / 3", Div, &[]),
        ("a % 3", Rem, &[]),
        ("a / 0", Div, &zero_and_overflow),
        ("a % 0", Rem, &["remainder by zero"]),
        // `-1` is a literal's negation, not a literal.
        ("a / -1", Div, &zero_and_overflow),
    ] {
        let src = format!("fn f(a: Int, b: Int) -> Int {{ {body} }}\n{main}");
        assert_eq!(panics_before(&src, "f", op), want, "{body}");
    }
}

/// A compound assignment to a name, a field and an element divides through
/// the same checks.
#[test]
fn a_compound_division_is_checked_too() {
    use nova_hir::BinOp::{Div, Rem};
    for (stmts, result) in [
        ("let mut x = a\n x OP b", "x"),
        ("let mut r = R { v: a }\n r.v OP b", "r.v"),
    ] {
        for (op, bin, want) in [
            ("/=", Div, &["divide by zero", "divide overflow"][..]),
            ("%=", Rem, &["remainder by zero"]),
        ] {
            let stmts = stmts.replace("OP", op);
            let src = format!(
                "record R {{ v: Int }}\nfn f(a: Int, b: Int) -> Int {{\n {stmts}\n {result}\n}}\n\
                 fn main() {{ println(\"${{f(7, 2)}}\") }}"
            );
            assert_eq!(panics_before(&src, "f", bin), want, "{stmts}");
        }
    }
    let element = "fn f(a: Int, b: Int) -> Int {\n let mut xs = [a]\n xs[0] /= b\n xs[0]\n}\n\
                   fn main() { println(\"${f(7, 2)}\") }";
    assert_eq!(
        panics_before(element, "f", Div),
        ["divide by zero", "divide overflow"]
    );
}

/// A `Float`'s `/` and `%` are never checked: they give an infinity or a
/// NaN.
#[test]
fn a_float_division_is_not_checked() {
    let mir = mir_for(
        "fn f(a: Float, b: Float) -> Float { a / b + a % b }\n\
         fn main() { println(\"${f(1.0, 0.0)}\") }",
    );
    assert_eq!(
        count_rt(&stmts_of(&mir, "f"), nova_mir::RtFunc::Panic),
        0,
        "{mir:?}"
    );
}

/// A binary operation on an operand that never returns is not lowered: its
/// place is a dead one, and the operand's temp holds nothing to compute on
/// or to check (6.7c0).
#[test]
fn an_operand_that_never_returns_leaves_no_operation() {
    for body in [
        "a / panic(\"no\")",
        "a % { return 1 }",
        "a * panic(\"no\")",
        "{ return 1 } / a",
        "if a == panic(\"no\") { 1 } else { 2 }",
        "let mut n = a\n n /= panic(\"no\")\n n",
        "if \"s\" == panic(\"no\") { 1 } else { 2 }",
    ] {
        let mir = mir_for(&format!(
            "fn f(a: Int) -> Int {{ {body} }}\nfn main() {{ println(\"${{f(7)}}\") }}"
        ));
        let stmts = stmts_of(&mir, "f");
        let computes = stmts
            .iter()
            .any(|s| matches!(s, nova_mir::Stmt::Bin { .. }));
        assert!(!computes, "{body}: {stmts:?}");
        assert_eq!(count_rt(&stmts, nova_mir::RtFunc::StrEq), 0, "{body}");
    }
}

/// Nor does a call with an argument that never returns: a function's, a
/// builtin's, a closure's, an inherent or a trait method's. What stands
/// before the argument is still called. MIR asks the same of a trait
/// method's receiver, which no body here holds: no source is known to give
/// it one that never returns.
#[test]
fn an_argument_that_never_returns_leaves_no_call() {
    for body in [
        "g(h(), panic(\"no\"))",
        "g(h(), { return 1 })",
        "{ let f = |x: Int, y: Int| x + y\n f(h(), panic(\"no\")) }",
        "R { v: h() }.own(panic(\"no\"))",
        "R { v: h() }.its(panic(\"no\"))",
        "{ h()\n println(panic(\"no\"))\n 1 }",
    ] {
        let mir = mir_for(&format!(
            "record R {{ v: Int }}\ntrait T {{ fn its(self, n: Int) -> Int }}\n\
             impl R {{ fn own(self, n: Int) -> Int {{ self.v + n }} }}\n\
             impl T for R {{ fn its(self, n: Int) -> Int {{ self.v - n }} }}\n\
             fn g(a: Int, b: Int) -> Int {{ a + b }}\nfn h() -> Int {{ 3 }}\n\
             fn f(a: Int) -> Int {{ {body} }}\nfn main() {{ println(\"${{f(7)}}\") }}"
        ));
        let stmts = stmts_of(&mir, "f");
        let called: Vec<&str> = stmts
            .iter()
            .filter_map(|s| match s {
                nova_mir::Stmt::Call { callee, .. } => Some(callee.as_str()),
                nova_mir::Stmt::CallIndirect { .. } => Some("indirect"),
                _ => None,
            })
            .collect();
        assert_eq!(called.len(), 1, "{body}: {called:?}");
        assert!(called[0].starts_with("h."), "{body}: {called:?}");
        assert_eq!(count_rt(&stmts, nova_mir::RtFunc::Println), 0, "{body}");
        // The function that is not called is lowered all the same.
        let named = if body.starts_with("g(") {
            Some("g.")
        } else if body.contains(".own(") {
            Some("own.")
        } else {
            None
        };
        if let Some(named) = named {
            let names: Vec<&str> = mir.functions.iter().map(|f| f.name.as_str()).collect();
            assert!(names.iter().any(|n| n.contains(named)), "{body}: {names:?}");
        }
    }
}

/// `src`'s first MIR diagnostic, as `code: message | label | notes`; empty
/// when it lowers.
fn first_diagnostic(src: &str) -> String {
    let file_id = FileId::DUMMY;
    let (tokens, _) = lex(src, file_id);
    let (ast, _) = parse(&tokens, file_id);
    let resolved = resolve(&ast.expect("no AST"));
    let checked = check(&resolved.file, &resolved.definitions);
    assert!(checked.diagnostics.is_empty(), "{:?}", checked.diagnostics);
    match lower_module(&checked.module) {
        Ok(_) => String::new(),
        Err(diags) => {
            assert_eq!(diags.len(), 1, "{diags:?}");
            let d = &diags[0];
            let labels: Vec<String> = d
                .labels
                .iter()
                .map(|l| format!("{}..{} {}", l.span.start, l.span.end, l.message))
                .collect();
            format!(
                "{}: {} | {} | {}",
                d.code,
                d.message,
                labels.join(", "),
                d.notes.join(", ")
            )
        }
    }
}

/// `main` returns nothing (6.7c0 spec §3.3): its return type, or the type
/// in an `async fn main`'s `Future`, is `()`, or E0601 says how a program
/// reports a failure, or runs a future; one note, never both.
#[test]
fn a_main_that_returns_a_value_is_e0601() {
    let fails = "when `main` returns, the program has succeeded: to report a failure, \
                 print it with `eprintln` and call `exit(1)`";
    let future = "to run a future, write `async fn main()` and `.await` it there";
    for (src, start, note) in [
        (
            "fn main() -> Result<(), String> { Err(\"disk full\") }",
            3,
            fails,
        ),
        ("fn main() -> Int { 1 }", 3, fails),
        ("async fn main() -> Int { 1 }", 9, fails),
        (
            "fn main() -> Future<()> { go() }\nasync fn go() {}",
            3,
            future,
        ),
        (
            "async fn main() -> Future<()> { go() }\nasync fn go() {}",
            9,
            fails,
        ),
    ] {
        let end = start + 4;
        assert_eq!(
            first_diagnostic(src),
            format!(
                "E0601: `main` cannot return a value | \
                 {start}..{end} invalid `main` signature | {note}"
            ),
            "{src}"
        );
    }
    // A component returns a view, which it does not write: how to report a
    // failure is no answer to it.
    assert_eq!(
        first_diagnostic(
            "import ui\nimport ui::html::{div}\ncomponent main() { view { div { } } }"
        ),
        "E0601: `main` cannot return a value | 43..47 invalid `main` signature | a component is \
         not a program: give it another name, and mount it from `fn main()`"
    );
    for src in [
        "fn main() {}",
        "fn main() -> () {}",
        "async fn main() {}",
        "async fn main() -> () {}",
    ] {
        assert_eq!(first_diagnostic(src), "", "{src}");
    }
}
