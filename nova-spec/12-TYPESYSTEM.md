# 12 — Type System Specification

> Crate: `nova-typeck`, `nova-resolver`
> Phase: 1
> Depends on: `nova-ast`, `nova-diagnostics`

---

## 1. Goals

- **Sound** static typing (no runtime type errors from compiled code, except `panic!`)
- **Inferred** locally; explicit at item boundaries
- **Generics** via monomorphization
- **Traits** for polymorphism (no inheritance)
- **Sum types** with exhaustive pattern matching

Algorithm: **Hindley-Milner** core + **trait constraints** (similar to Rust's HM-like inference, simplified).

---

## 2. Pipeline Position

```
AST → [Resolver] → resolved AST → [TypeCheck] → typed AST (HIR)
```

**Resolver** (`nova-resolver`):
- Resolves names: `foo` → `module::path::foo`
- Builds module graph
- Reports `unresolved name`, `duplicate definition`, `private item access`
- Outputs: `ResolvedAst` where every `Path` is fully qualified

**Amended 2026-11-02 (branch `claude/loving-archimedes-frtf5q-52a`):**
what the resolver builds is item-level only: one merged item list, the
definitions with their ids (methods named `Type.Trait.method`), each
module's three namespaces (values, types, traits) with the builtins
seeded and std's exports globbed in last, the exports and the tests.
Paths, locals and types are resolved inside the type checker, which
reports "cannot find `x`", and HIR is the type checker's output. The
self-hosted compiler ports the loader and this resolver first (Phase
5.2,
`docs/superpowers/specs/2026-11-02-phase-5-2-the-loader-and-the-resolver-design.md`;
ADR 0053) and HIR with the type checker (5.3).

**TypeChecker** (`nova-typeck`):
- Walks ResolvedAst
- Generates type variables and constraints
- Solves constraints via unification
- Resolves trait method calls
- Outputs: `TypedHir` where every expression has a `Type`

**Amended 2026-11-11 (branch `claude/loving-archimedes-frtf5q-53a`, ADR
0055):** the checker runs in two stages. The item stage
(`nova_typeck::check_items`) rejects a generic parameter named `Self`,
then collects the record and sum arities, the supertraits, records, sums,
traits, impls (with conformance, the method signatures against the
trait's, coherence, std's methods hiding a trait's, supertrait impls and
cyclic associated types), every function's, method's and constant's
signature and the externs, in that order, which is the order of its
diagnostics; the bodies follow. The self-hosted compiler ports the item
stage first (5.3a, `selfhost hir`, compared with the hidden `nova check
--dump-hir`) and the bodies in 5.3b.

**Amended 2026-11-13 (branch `claude/loving-archimedes-frtf5q-53b`, ADR
0056):** the bodies come in a fixed order: the program's functions, then
its methods by their ids, which is their declaration order, then its
constants, and then std's in the same order; the constant cycles (E0081)
and the newline splits (E0103) follow, and the closures and wrappers are
lifted in the order met, the program's before std's. Inference variables
are numbered in the order the checker makes them, which `?N` in a
message shows. The self-hosted compiler checks the bodies in the same
order, word for word (5.3b, `selfhost hir`, compared with
`nova check --dump-hir`'s full dump).

---

## 3. Core Type Representation

In `crates/nova-typeck/src/types.rs`:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Ty {
    // Primitives
    Int,         // i64 default
    Int8, Int16, Int32, Int64,
    UInt8, UInt16, UInt32, UInt64,
    Float,       // f64 default
    Float32, Float64,
    Bool,
    Char,
    String,
    Unit,        // ()

    // Composite
    Tuple(Vec<Ty>),
    Array(Box<Ty>),
    Ref { is_mut: bool, inner: Box<Ty> },
    Fn { params: Vec<Ty>, ret: Box<Ty>, is_async: bool },

    // User-defined
    Record { def_id: DefId, args: Vec<Ty> },
    Sum { def_id: DefId, args: Vec<Ty> },

    // Generics
    Param(TypeParamId),       // T
    Var(TypeVarId),           // ?T (inference variable)

    // Special
    Never,                    // ! (return, panic, infinite loop)
    Error,                    // type error placeholder, suppresses cascading errors
}
```

**Amended 2026-10-27 (branch `claude/loving-archimedes-frtf5q-50b`):**
`Ty::Tuple(Vec<Ty>)` is built
(`docs/superpowers/specs/2026-10-26-phase-5-0-the-language-and-std-a-compiler-needs-design.md`
§4.1), as `nova-hir`'s `Ty::Tuple`, for one element or more: `()` stays
`Unit`, and `(T)` is `T`. **Tuples are anonymous records** (the user's
decision 3, 2026-10-26): two tuple types are the same when their element
types are, element by element and of the same arity; they unify, substitute,
normalize and match an impl's self type through their elements, and serve as
type arguments, in generic functions, closures, `Option`, `Vec` and across
`.await`. **A tuple has no impls:** it has no `TyHead`, so no `impl` can name
one (E0010, "impl blocks are only supported on named types"), no method
resolves on one (E0014), and `==`, interpolation and a `Hash`, `Eq` or
`Display` bound refuse it (E0013, with a note that a tuple has no impls); so
a tuple is not a `Map` key. `extern "C"` refuses it, as any type but `Int`,
`Float` and `Bool` (E0900). It displays as written: `(Int, String)`, and
`(Int,)` for a tuple of one. `t.N` reads element `N`, counted from 0, and
`t.N = e` and `t.N op= e` write it through a mutable binding, by a record
field's rule.

---

## 4. Inference Algorithm

### 4.1 Type Variables
- Allocated fresh from a counter: `TypeVarId(u32)`
- Stored in `InferContext` with possible substitution

### 4.2 Constraint Generation
Walk AST, generate:
- **Equality:** `T1 = T2` (e.g. binding to value type)
- **Subtype/Coerce:** rare — only for references and never-type
- **Trait bound:** `T: Trait`

### 4.3 Unification
Standard Robinson:
- `Var(v) = T` → substitute (with occurs check)
- `Record(d, args1) = Record(d, args2)` → unify args pairwise
- Otherwise → mismatch error

**Amended 2027-01-01 (branch `claude/loving-archimedes-frtf5q-67c0`, ADR
0073):** `!` unifies with every type and binds no variable. `Var(v) = !`
leaves `v` to the value that comes later, and marks it when it is wholly
unsolved; §4.5 says what becomes of a marked one. An element of a tuple or
an array, or an argument of a call through a value, that never returns
goes into the larger type as a new marked variable, so no type is built
with `!` inside it. A `match` has the type `!` only when every arm
diverges; an arm that diverges is left out of the arms' unification, and
after the last arm, if any diverged, `!` meets the result once, so the
arms' order says nothing. The patterns of a `match` and of a `let` whose
value never returns see a marked variable too; whether they cover every
value is still asked of `!`. A closure literal that never returns, bound by
a `let` with neither `mut` nor a type, and given no return type by an
annotation or a `return`, stands where any type is wanted when it is called
by its name; any other closure has one type.

### 4.4 Generalization (limited)
- Functions are explicitly generic (no let-polymorphism for closures)
- Top-level fn signatures fully annotated
- Local `let` does NOT generalize (avoids ML-style let-polymorphism complications)

### 4.5 Defaulting
After unification, unresolved numeric variables default:
- Integer literal var → `Int`
- Float literal var → `Float`
- Otherwise unresolved → "cannot infer type" error with annotation suggestion

**Amended 2027-01-01 (branch `claude/loving-archimedes-frtf5q-67c0`, ADR
0073):** before that error, at the function's end, a variable that `!` met
(§4.3) and that nothing solved becomes `!`, and so does each unsolved part
of what a marked variable was solved to: no value has such a type. A
variable `!` never met is E0011 as above. A message made before the
function's end may show an unsolved variable as `?0`.

---

## 5. Traits & Resolution

### 5.1 Trait Definition
```nova
trait Display {
    fn fmt(self) -> String
}
```

Stored as `TraitDef { id, methods: Vec<MethodSig>, supers: Vec<TraitRef> }`.

### 5.2 Impl Lookup
- Build `ImplTable: Map<(TraitId, TyHead), Vec<ImplId>>` indexed by trait + type head
- For trait method call `x.fmt()`:
  1. Resolve `Display::fmt` to method
  2. Get receiver type `Ty(x)`
  3. Look up impl in table
  4. If multiple match → ambiguity error
  5. If none match → "no impl of `Display` for `Ty(x)`" error

**Amended 2026-10-29 (branch `claude/loving-archimedes-frtf5q-50c`):** an
array's head is `TyHead::Array`, whatever its element type, so an inherent
impl may name `[T]` (`impl<T> [T]`, or `impl [Int]`), where every impl on
an array was E0010 before, and `match_args` tells the two apart by the
element type; a trait impl on an array stays E0010, "a trait cannot be
implemented for an array" (the user's ruling on 5.0c's first fact-check)
(`docs/superpowers/specs/2026-10-26-phase-5-0-the-language-and-std-a-compiler-needs-design.md`
§5.5). An array's built-in `len` is looked up first, then its impls'
methods; a tuple, a function type and a future still have no head.

### 5.3 Coherence (Orphan Rules)
- An `impl Trait for Type` is allowed only if either `Trait` or `Type` is defined in current package
- Prevents conflicting impls across packages

### 5.4 Trait Bounds in Generics
```nova
fn print_all<T: Display>(items: [T]) { ... }
```
- During monomorphization, check that concrete `T` has `Display` impl in scope
- Otherwise error at call site with span pointing to argument

---

## 6. Sum Types & Pattern Exhaustiveness

### 6.1 Representation
```nova
type Option<T> = | Some(T) | None
```
→ `Sum { def_id: Option, variants: [Some(T), None], args: [T] }`

### 6.2 Match Exhaustiveness
Algorithm: Maranget's "Compiling Pattern Matching to Good Decision Trees" (also used in Rust).

For `match expr { ... }`:
1. Build matrix of patterns
2. Check `usefulness` of each row (warn dead arms)
3. Check that an empty matrix after specialization → exhaustive
4. If not, generate witness pattern showing missing case

Examples:
```nova
match opt {
    Some(x) => x,
    // ERROR: missing `None`
    // suggestion: add arm `None => /* ... */,`
}
```

**Amended 2027-01-01 (branch `claude/loving-archimedes-frtf5q-67c0`, ADR
0073):** an arm with a guard covers nothing, whatever the value's type. A
`match` whose arms all have guards is E0020 also on a value whose type is
a type parameter, or is not known where the `match` ends: it was accepted,
and a program died there when every guard was false. One arm with no guard
covers such a value, since its pattern can only be `_`, a name or an
or-pattern of these. What never returns needs no arm.

### 6.3 Refutability
- `let pattern = expr` requires irrefutable pattern (or `let else` form — v2)
- `match` arms can be refutable

---

## 7. Built-in Trait Hierarchy

Implement these in std/core during Phase 2:

```
Copy        — bitwise copyable types (Int, Bool, Float, etc.)
Clone       — explicit duplicate
Eq, Ord     — equality, ordering
Hash        — hashable
Display     — user-facing string
Debug       — debug string
Iterator    — iter protocol
IntoIter, FromIter
Default     — has default value
Drop        — destructor (custom cleanup, GC interaction)
Add, Sub, Mul, Div, Rem, Neg
BitAnd, BitOr, BitXor, Shl, Shr, Not
Index, IndexMut
Future      — async result
```

`Copy` and `Clone` are auto-derivable: `@derive(Copy, Clone)` attribute.

**Amended 2026-10-26 (branch `claude/loving-archimedes-frtf5q-50`):** the
operator traits above are not std's yet: `binary_result_ty` decides each
operator by its operands' types. 5.0a adds `String + String`, a new `String`
holding `a` then `b`, which MIR lowers to the runtime's concatenation; `+=`
follows on a local, a field or an element. `String + Char` and `String +
Int` stay E0010, with a note that suggests interpolation
(`docs/superpowers/specs/2026-10-26-phase-5-0-the-language-and-std-a-compiler-needs-design.md`
§3.6).

**Amended 2026-10-26 (branch `claude/loving-archimedes-frtf5q-50`):** `e?`
works on std/core's `Option` and `Result`, found by their `DefId`s, not by
the names in scope
(`docs/superpowers/specs/2026-10-26-phase-5-0-the-language-and-std-a-compiler-needs-design.md`
§3.3). On `Option<T>`, `Some(v)` gives `v` and `None` returns `None`; on
`Result<T, E>`, `Ok(v)` gives `v` and `Err(x)` returns `Err(x)`, re-wrapped.
**Nothing is converted:** the enclosing function, the nearest `fn` or
closure, must return the same sum with the same `E`, and `map_err` converts.
There is no `From` trait, since generic traits do not exist. The checker
desugars `e?` to a flat `match`, so no backend changes. Its errors are
E0098, E0099, and E0010 with a note pointing at `map_err` when the error
types differ.

---

## 8. Error Catalog (sample — full list grows)

| Code | Title |
|---|---|
| E0001 | Cannot find name in scope |
| E0002 | Duplicate definition |
| E0003 | Private item access |
| E0004 | An import names both a module of the package and a dependency (added 2026-10-08, Phase 3.3a, ADR 0030) |
| E0010 | Type mismatch |
| E0011 | Cannot infer type |
| E0012 | Generic argument count mismatch |
| E0013 | Trait bound not satisfied |
| E0014 | No method `m` on type `T` |
| E0015 | Ambiguous method call |
| E0020 | Non-exhaustive match |
| E0021 | Unreachable pattern |
| E0022 | Refutable pattern in `let`, or in `for` (`for` added 2026-10-27, Phase 5.0b) |
| E0030 | Recursive type without indirection |
| E0031 | Cycle in trait inheritance |
| E0040 | Cannot return reference to local |
| E0050 | Async/await mismatch |
| E0098 | `?` needs an `Option` or a `Result` (added 2026-10-26, Phase 5.0a) |
| E0099 | `?` cannot return from this function (added 2026-10-26, Phase 5.0a) |
| E0100 | The alternatives of an or-pattern bind different names, or a name at different types (added 2026-10-27, Phase 5.0b) |
| E0101 | This range pattern matches nothing (added 2026-10-27, Phase 5.0b) |
| E0102 | A variant hides one of std's; a warning (added 2026-10-26, Phase 5.0a) |
| E0103 | This value is not used, or a line break ended a statement; a warning (added 2026-10-26, Phase 5.0a) |
| E0104 | A pattern binds a name that starts with an upper-case letter, not a plain `let X` or `for X`; a warning (added 2026-10-28, Phase 5.0b) |
| E0105 | One of std's inherent methods hides a program's trait method of the same name; a warning (added 2026-10-29, Phase 5.0c) |
| E0106 | A use, outside its module, of an item marked `@deprecated`, the note in the message; a warning (added 2026-12-03, Phase 6.3) |
| E0107 | `@deprecated` where it cannot go, twice, on an item that is not public, or without one non-empty string as its note (added 2026-12-03, Phase 6.3) |
| E0403 | A name declared twice in one list (row added 2027-01-01, Phase 6.7c0; the code is older) |
| E0601 | A missing or invalid `main` function (row added 2027-01-01, Phase 6.7c0; the code is older) |
| L0001 | Any lexical error: an unexpected character, an unterminated string, interpolation or block comment, an invalid escape or numeric literal (row added 2026-10-31, Phase 5.1b; the code is older) |
| P0001 | Any syntax error but P0002: expected one thing, found another; an unexpected end of file; chained comparisons (row added 2026-10-31, Phase 5.1b; the code is older) |
| P0002 | This is nested too deeply (more than 128 levels): a parser code, beside P0001, any other syntax error, and L0001, any lexical error (added 2026-10-31, Phase 5.1b; `11-PARSER.md` §5) |

Each gets a fully detailed error in `nova-diagnostics::messages` with example, suggestion, and link.

**Amended 2026-10-26 (branch `claude/loving-archimedes-frtf5q-50`):** the
four codes 5.0a adds
(`docs/superpowers/specs/2026-10-26-phase-5-0-the-language-and-std-a-compiler-needs-design.md`
§6). E0098 is `?` on any other type, a program's own sum named `Option`
included; a note names the type. E0099 is `?` in a function whose return
type is neither sum, or the other of the two; a note suggests `.ok_or(err)?`
for an `Option` in a function that returns a `Result`, and another says that
`main` and `@test` functions return `()`, another that the function's
`Option` or `Result` is the program's own; `?` in a constant's initializer
is E0099 too, since a constant is no function. E0102 warns at a variant of the
package's own sum, or a path dependency's, whose name is also a variant std
brings into every module; std's own modules are never warned about. E0103
warns at a statement, not a block's tail, whose value can only be discarded:
a unary or binary operator other than an assignment, `&&` or `||`, a
literal, a name, or a parenthesised, tuple or array expression; and at each
place the newline rule (`11-PARSER.md` §2) ends a statement the parser
before it would have continued, unless a `;` is written there. E0100,
E0101 and E0104 are 5.0b's.

**Amended 2026-10-27 (branch `claude/loving-archimedes-frtf5q-50b`):** tuples
(`docs/superpowers/specs/2026-10-26-phase-5-0-the-language-and-std-a-compiler-needs-design.md`
§4.1, §4.2) take no new code. E0010 is a tuple of the wrong arity or
element type, and an `impl` on a tuple; E0011 an element whose type cannot
be inferred, and `t.N` on a value whose type is not yet known; E0013 `==`,
interpolation, or a `Hash`, `Eq`, `Display`, `Debug` or other bound on a
tuple, with the note that a tuple has no impls; E0014 an index past the
end ("no field `2` on `(Int, Int)`"), a name on a tuple, `.N` on a type
that is not a tuple, or a method on a tuple. P0001 is an index that is not
plain decimal digits (`11-PARSER.md` §2).

**Amended 2026-10-27 (branch `claude/loving-archimedes-frtf5q-50b`):** the
codes 5.0b's patterns add
(`docs/superpowers/specs/2026-10-26-phase-5-0-the-language-and-std-a-compiler-needs-design.md`
§4.3, §4.4, §6), and the codes they reuse. **E0100,** "the alternatives
bind different names": every alternative of an or-pattern binds the same
names, which are the same locals, at the same types. The label names the
binding: "`x` is missing from this alternative", on the alternative that
lacks it, or "`y` is not bound in the first alternative", on the name; a
name at two types is E0100 too, "the alternatives bind `x` at different
types", with both types in the label. **E0101,** "this range matches
nothing": `lo > hi`, or `lo >= hi` with `..`, in an `Int` or `Char` range.
**E0010** is a pattern of the wrong type or arity, a tuple pattern of the
wrong arity ("this pattern has 3 elements but the matched value is a tuple
of 2, `(Int, Int)`"), a range over a type that is not `Int` or `Char`, and
a guard that is not a `Bool`. **E0020** names nested witnesses
(`Some(Err(_))`, `(None, false)`), and a range in a `Char` column as
`Char`s, `'a'..='z'`; an empty `match` names every variant, as before 5.0b.
**E0021** is an unreachable arm, as before, and an unreachable alternative
of an or-pattern in a reachable arm, "unreachable alternative", on the
alternative alone: taken in the order the test chain tries them, every value
that matches the arm with it is matched by an earlier arm or takes an
earlier alternative; one inside an alternative already reported is not
reported again. In a guarded arm, an alternative that only a false guard
could lead to gets a note that the guard runs once. **E0022** is a refutable
pattern in a `let` or a `for`, decided by usefulness, with the
values it misses ("`None` is not matched"). Usefulness takes a tuple as a
type with one constructor, expands or-patterns, and takes each `Int`,
`Char` and `String` literal and each range as a constructor of its own:
ranges are not split, so a match on them needs `_` or a name, and an arm
that earlier ranges cover is not reported. **E0001** inside a pattern: a
bare name that resolves to a variant is that variant at any depth, as at the
top of a pattern before 5.0b, so `Some(None)` is `Some` of `None`; a name
that is a variant of another type is E0001, "`Eof` is not a variant of the
matched type", with the note "a name inside a pattern that names a variant
matches that variant; to bind a value, use a lower-case name", and a bare
variant that has fields, `Some(Leaf)`, is E0016. **E0104,** a warning: a
pattern binding whose name starts with an upper-case letter, "`Rde` binds a
value: no variant of that name is in scope", with a note that such a name
reads as a variant and that a lower-case name binds, or, for a constant's
name, that a pattern cannot match a constant and a guard can, and "did you
mean `Empty`?" with its fix for a name near a variant of a sum the matched
value's type unifies with; for a variant of the matched sum that is not in
scope, a note to write `Tok::Eof` or import it. A name that starts
with `_` is not warned about, nor a plain `let X = …` or `for X in …`,
which binds a name and not a pattern (the user's ruling of 2026-10-28). An
arm whose pattern was an error is not read for reachability or
exhaustiveness, so no second diagnostic follows the first.

**Amended 2026-10-27 (branch `claude/loving-archimedes-frtf5q-50b`):**
E0103 at a newline-rule split, narrowed by the user's ruling of 2026-10-27
for 5.0b onward: before a `(`, `[` or `-`, it warns only where the old
reading could have been well typed, by the type of the operand the old
reading would have extended (the previous statement's value, its rightmost
operand of a binary operator, read through a `return`, an assignment, a
compound assignment to an element or a field, and a closure, whose body the
old reading extended; a `let`'s value): a function before `(`, an array
before `[`, an `Int` or a `Float` before `-`, or a type not yet known. So
`g()` returning `Int`, then `(a, b)` on the next line, does not warn. A
split after a bare `return` or `break` warns as before.

**Amended 2026-10-29 (branch `claude/loving-archimedes-frtf5q-50b`), after
the review:** a guard on an or-pattern runs once, with the bindings of the
first alternative that matches, and when it is false, matching goes on with
the next arm
(`docs/superpowers/specs/2026-10-26-phase-5-0-the-language-and-std-a-compiler-needs-design.md`
§4.6). Rust instead tries the later alternatives when the guard is false,
so `match (1, 9) { (a, _) | (_, a) if a > 5 => "big", _ => "small" }` gives
`small` in Nova and `big` in Rust. E0021 marks the alternative a guard
cannot reach, `(_, a)` here, with that note.

**Amended 2026-10-29 (branch `claude/loving-archimedes-frtf5q-50c`):** 5.0c,
std
(`docs/superpowers/specs/2026-10-26-phase-5-0-the-language-and-std-a-compiler-needs-design.md`
§5, §6; `docs/adr/0050-the-std-a-compiler-needs.md`), takes one new code.
**E0105,** a warning, is a program's trait method, defined in its impl or
taken from the trait's default, that one of std's inherent methods on an
overlapping type also defines: a method call takes the inherent method,
as in Rust, so the trait's is never reached by `x.m()`, and a path takes
an inherent function, so a static trait function is never reached by
`Vec::from_array(…)`; the note says to call it through a function generic
over the trait, or to rename it. A pair of which only one takes `self`
never meets, and is not reported; any std method a program can call
counts, older or private.
**E0092** is `std/process`'s `run`, `status`, `env`, `current_exe` and
`ProcessOutput` on WASM, where the module is not compiled, as for `args`.
**E0074** is a program's inherent impl that defines one of std's new
inherent methods again: `iter` or `slice` on arrays, or their built-in
`len`, on which no impl at all was accepted before 5.0c, and `byte_len`,
`to_int`, `to_bits`, `last` and the rest on `String`, `Char`, `Float`
and `Vec`, which compiled before. Between two inherent impls it now labels both, the program's
impl first where the other is std's. **E0010** is a trait impl on an
array, and **E0013** an interpolated array, without the advice to
implement `Display`. **E0001** at a call of a std-only
builtin that std now wraps, `char_to_int` and the like, notes the public
form, `c.to_int()`, in place of "did you mean". **E0014** is an unknown
method on an array, its fix offering std's array methods with `len`.
**E0013** is an `OrderedMap` method instantiated with a key type that is
not `Hash` and `Eq`, as for `Map`, and **E0060** an `insert` or `remove`
on an `OrderedMap`, or a `push` on a `StringBuilder`, through a binding
that is not `mut`.

**Amended 2026-12-04 (branch `claude/loving-archimedes-frtf5q-63`, ADR
0065):** 6.3's two codes
(`docs/superpowers/specs/2026-12-01-phase-6-3-before-the-freeze-design.md`
§3.1.4, §3.1.5). **E0106,** a warning, from the type checker: a use of
an item marked `@deprecated`, outside the item's own module and outside
std's modules, "`old_add` is deprecated: use `add` instead", with one
label, at the use, and nothing else. A use is a name written in the
program that resolves to the item, a function, constant, record, sum,
trait, inherent method or trait method, in any position; an `import` and
a call the compiler writes are not uses; one warning a span. **E0107,**
an error, from the resolver: an `@deprecated` where it cannot go, a
second one on an item, one on an item that is not public, or one without
exactly one non-empty string as its note, the first of these that
applies. **std's bodies see std's impls alone** (§3.3): while a std
module's body is checked, method and associated-function lookup skips
the program's impls, so a program's impl on a std type neither makes one
of std's calls ambiguous, E0015 inside std before, nor takes it over;
the checks between impls (coherence, E0074, E0105), monomorphisation and
the normalisation of projections still see every impl.

**Amended 2026-12-22 (branch `claude/loving-archimedes-frtf5q-67b`, ADR
0071):** the full list is the error index, `docs/errors/`
(`docs/superpowers/specs/2026-12-20-phase-6-7b-the-error-index-design.md`
§3.1): a page for each of the 75 codes a diagnostic carries, with its
title, its explanation, an example that gives it and the fix, and
E0088's, marked retired; `docs/errors/README.md` lists them. The
`nova-diagnostics::messages` module this section names was never
written; the pages hold what it would have, and each rendered diagnostic
ends with a link to its code's page. E0003, E0030, E0031, E0040 and
E0050 in the table above were never emitted by any release, so they
have no page.

**Amended 2027-01-01 (branch `claude/loving-archimedes-frtf5q-67c0`, ADR
0073):** two codes older than their rows
(`docs/superpowers/specs/2026-12-25-phase-6-7c0-fixes-before-the-references-design.md`
§3.3, §3.4). **E0403** was for generic parameters, a trait's members and
an associated type bound twice; it is now for each later name of one
spelling in any one list: the parameters of a function, a method, a
component, an `extern` function or a closure, a record's fields, an
`impl`'s methods (`fn a()` beside `fn a(self)` included), and the names
one pattern binds. `_` among parameters and in a pattern binds nothing
and is never one; the alternatives of an or-pattern are each a list of
their own. Nothing else changes: the checker goes on with the last
parameter and the first field. **E0601** is a program with no `fn main`, a
constant of that name not being one; a `main` that is generic or takes
parameters; and, new, one whose type is not `()`, an `async fn main`'s
being the type inside its `Future`.

---

## 9. Examples — Test Cases

### 9.1 Should pass
```nova
fn add<T: Add<T, Output = T>>(a: T, b: T) -> T { a + b }

let x = add(1, 2)        // x: Int
let y = add(1.0, 2.0)    // y: Float
```

### 9.2 Should fail with E0010
```nova
let x: Int = "hello"
// type mismatch: expected Int, found String
```

### 9.3 Should fail with E0020
```nova
match opt {
    Some(x) => x,
}
// non-exhaustive: pattern `None` not covered
```

### 9.4 Should fail with E0013
```nova
fn print_it<T: Display>(x: T) { println(x.fmt()) }

record Foo { a: Int }
print_it(Foo { a: 1 })
// trait bound `Foo: Display` not satisfied
// suggestion: implement `Display` for `Foo`
```

---

## 10. Implementation Order

1. `Ty` definition + `InferContext`
2. Unification (with occurs check)
3. Walk literals, locals, simple fn calls
4. Generic instantiation (fresh vars per call)
5. Records and field access
6. Sum types and pattern matching (start non-exhaustive)
7. Trait resolution + impl lookup
8. Exhaustiveness algorithm
9. Async/await typing (`async fn` returns `Future<T>`, `.await` unwraps)
10. Error type & error recovery (suppress cascading)

Each step ships with snapshot tests in `tests/typecheck/`.
