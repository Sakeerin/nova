# Phase 6.7c0: fixes before the references

- **Date:** 2026-12-25. **Status:** approved by the user on
  2026-12-25, with this spec's own recommendations, R1 to R24 (§11).
- **The user's decisions** that bind 6.7c0: Q1 to Q4 of 2026-12-24, from
  6.7c's first brainstorm, and P1 to P4 of 2026-12-25, from 6.7c0's. Each
  is quoted in §11 and stated by what its option said. **The name 6.7c0,
  and its place before 6.7c and 6.7c2, are the main session's,** told to
  the user on 2026-12-24, not a choice of the user's.
- **What 6.7c0 is:** the fourth of 6.7's pull requests, now six: 6.7a (ADR
  0070), 6.7b (ADR 0071), 6.7b2 (ADR 0072), **6.7c0**, then 6.7c (the
  command and `nova.toml` references) and 6.7c2 (the language reference),
  by Q4. The research for 6.7c found that Nova accepts programs a
  reference could not describe honestly, and gives some of them a
  different answer in a release build. From `1.0.0` a program that one
  release accepts is accepted by every later one and does what it did
  (`docs/stability.md:10-11`), so what is wrong is refused, or fixed, now.
- **Branch:** `claude/loving-archimedes-frtf5q-67c0`, from `main` at
  `f42ebda2` (6.7b2 merged, Sakeerin/nova#169, ADR 0072). Nothing is
  pushed without the user's word.
- **The records' rule:** every record this pull request writes names
  `main`'s commits only, by 8 characters; pull requests as
  `Sakeerin/nova#N`; no local or scratch path, no person's name or email,
  no model identifier; the user is "the user".
- **Names:** S0 is the Rust compiler under `crates/`; N the Nova compiler
  under `selfhost/`; "both" is S0 and N. `MIN` is the smallest `Int`,
  -9223372036854775808. "B1" and the like are the research's numbers for
  the behaviours it found.
- **Inputs:** `docs/phase-6-plan.md`'s 6.7 (`:808-832`) and its dated
  notes (`:834-919`); 6.3's spec and ADR 0065, whose shape (fixes before
  the freeze, in both compilers) this one keeps; ADR 0008 §2; ADR 0039
  item 8 (`:89-92`); ADR 0056 §16; ADR 0060; `CONTRIBUTING.md:58-75`;
  `docs/stability.md`; `docs/errors/`; `nova-spec/10-LEXER.md`,
  `11-PARSER.md`, `12-TYPESYSTEM.md`, `14-CODEGEN.md` and
  `20-STDLIB.md:2423-2434`; and the research of 2026-12-24 at `f42ebda2`.
  For this spec the built debug `nova` and a built N were run again on
  small programs; no compiler was changed and no test was run. What was
  not checked is marked "unverified here", and §6 says who checks it.

## 1. What 6.7c0 delivers

In S0 and in N, each change in both in one commit (ADR 0056 §16,
`CONTRIBUTING.md:58-71`):
1. **Integer division never goes on** (Q1, P1): `/` and `%` by zero, and
   `MIN / -1`, panic with a message on every backend, `nova: panic: divide
   by zero`; `MIN % -1` is `0` on every backend (§3.1).
2. **A shift's amount is taken modulo 64** in a release build too, as
   everywhere else (Q1; §3.2).
3. **`main` returns nothing** (Q2): a `main` of any other type is E0601,
   and so is a constant named `main` (§3.3).
4. **A name declared twice in one list is E0403** (Q2, P3): parameters,
   fields, a pattern's bindings, an `impl`'s methods (§3.4).
5. **`self` is a method's first parameter, once, with no type** (P2),
   else P0001 (§3.5).
6. **A range pattern has both its ends** (Q2), else P0001 (§3.6).
7. **Malformed text is refused** (Q2): nine forms the parser reads today
   as if they were whole, each P0001 (§3.7).
8. **The remaining odd programs of P4** are refused: a number run into a
   word, `1e400`, `pub` on an `import`, `impl`, `module` or `extern`,
   `\u{+41}`, a lone carriage return, `fn f<>()` (§3.8).
9. **The pages and records:** E0403, E0601, L0001 and P0001 in
   `docs/errors/`; notes in five `nova-spec` files; ADR 0073; the
   CHANGELOG, which says for each refusal what to write instead (§3.9,
   §8).

**What does not change:** the grammar for text that is well formed, std,
any signature in std's snapshots, any `--help`, the runtime's ABI, the
lock, the crates. **No new error code:** four pages change. No new crate,
dependency, CI job or network reach.

**What a user meets:** a program that divides by zero says so, with exit
status 134 on Unix where it was 132 or 136; and the programs §3.3 to §3.8
name stop building. The research's search of the 2,037 tracked `.nova`
files, 576 documentation blocks and 3,679 strings in tests found none of
them in `std/`, `selfhost/`, `examples/`, `docs/` or the golden programs,
but in the tests of today's behaviour that §5 lists.

## 2. The starting point

Read at `f42ebda2`. Every program below that is marked ✓ was run again for
this spec, by `nova` and by N (WASM and the documentation example by
`nova` alone, which N has not); `nova build`'s column is the research's.
S0 and N agree on each, accepted or refused, with the same codes and
places, as they did on the research's 212 programs. So each bug is in both
compilers, and each fix is two fixes of one shape.

### 2.1 Arithmetic (B1, B2)

`z()` is a function that returns 0, `m()` one that returns `MIN`, `n()`
one that returns -1, `s()` one that returns 65.

| Program | `nova run`, `nova build` | WASM under Node | `nova build --release` |
|---|---|---|---|
| `1 / z()` ✓ | stops, SIGILL (132), no message | `nova: trap: divide by zero`, 132 | **prints a number that looks like an address, goes on, exit 0** |
| `7 % z()` ✓ | stops, SIGFPE (136), no message | `nova: trap: remainder by zero`, 132 | **the same: a number, exit 0** |
| `a[1] /= z()`, `a[1]` 7 ✓ | stops, 132 | trap, 132 | **`7`, exit 0** |
| `1 / 0`, `1 % 0` ✓ | stops | trap | **a number, exit 0** |
| `m() / n()` ✓ | stops, 136 | `divide result unrepresentable`, 132 | **a number, exit 0** |
| `m() % n()` ✓ | `0` | `0` | `0` here; in the research's forms, garbage, or SIGFPE |
| `1 << 65`, `1 << -1` ✓ | `2`, `MIN` | the same | **one address-like number, new on each run** |
| `1 << s()` ✓ | `2` | `2` | **`1`** |

**Which wrong answer a release build gives depends on what LLVM can see.**
The research's forms of `7 % z()` and `m() / n()` stopped with SIGFPE, the
CPU's own fault, and its run-time shifts were right; this spec's, small
enough to be inlined, went on or were wrong. Nothing about a run-time
operand is safe today. The cause is one: LLVM's `sdiv` and `srem` are
undefined for a zero divisor and for `MIN` by -1, and `shl` and `ashr`
give poison for an amount past 63.

**The sites.**
- **MIR is one place.** Every `/`, `%`, `<<` and `>>` in a source, a
  compound assignment's included (the checker desugars it,
  `crates/nova-typeck/src/check.rs:7451`, `:7665-7667`), is one
  `Stmt::Bin` that `lower_binary` pushes
  (`crates/nova-mir/src/lower.rs:1000-1077`; N
  `selfhost/src/lower_call.nova:298-346`). `bin_i64` pushes the others
  (`lower.rs:1280-1290`; `lower_call.nova:458-462`), only comparisons and
  `+` today. Both compilers have `panic_if(bad, "message")`, a branch to a
  block that calls `RtFunc::Panic` (`lower.rs:1252-1277`;
  `lower_call.nova:442-454`), which `[x; n]`'s length checks use
  (`lower.rs:1202`, `:1207`).
- **LLVM text:** `binop` in both emitters
  (`crates/nova-codegen-llvm/src/lib.rs:661-718`, `sdiv`, `srem`, `shl`,
  `ashr` at `:706-712`; `selfhost/src/emit_ll.nova:591-635`).
- **Cranelift** (`crates/nova-codegen-cranelift/src/lib.rs:913-963`):
  `sdiv` and `srem` check and trap; it masks a shift's amount by
  definition, and its `srem` gives 0 for `MIN % -1`.
- **WASM** (`crates/nova-codegen-wasm/src/lib.rs:1315-1352`):
  `i64.div_s` and `i64.rem_s` trap, shifts are modulo 64, and `i64.rem_s`
  of `MIN` by -1 is 0, by WebAssembly's rules. The words are the engine's
  (`crates/nova-codegen-wasm/src/shim/run.js:77-79`).
- **Nova folds no constant.** A `const` is a function called at each use
  (`crates/nova-typeck/src/check.rs:3532`); LLVM's `-O2` does all the
  folding.

**What depends on the silence.** `nova test` tells a panic from a trap by
the line `nova: panic:` on standard error
(`crates/nova-cli/src/cmd/test.rs:120-136`), so a division by zero is
`TRAPPED` and does not satisfy `@test(should_panic)`: ADR 0008 §2,
`nova-spec/20-STDLIB.md:2423-2434`, and the tests §3.1 lists.

### 2.2 `main` (B4)

`fn main() -> Result<(), String> { Err("disk full") }` ✓ checks clean,
prints nothing and exits 0. So do `-> Int`, `async fn main() -> Int`, and
`fn main() -> Future<()> { go() }` ✓, whose future never runs. `-> ()`
and `async fn main() -> ()` ✓ are right and stay.

**A constant can be the program:** `const main: Int = 3` ✓ alone in a file
is accepted and does nothing, `const main: () = ()` ✓ too. **And another
module's can** ✓: a file with no `main` that imports a module holding a
private `const main: Int = 3` checks clean, where it should be E0601.
MIR's search is by name (`crates/nova-mir/src/mono.rs:103`), and
`keep_the_entry_main`, which renames other modules' `main`s first, looks
at functions alone (`crates/nova-driver/src/lib.rs:992-1009`; its copy in
`crates/nova-playground/src/lib.rs:327-344`; N
`selfhost/src/mono.nova:574-590`).

**The site:** one test a compiler, beside the one that refuses parameters
and generics (`mono.rs:110-116`; `selfhost/src/mono.nova:58-69`).

**A documentation example** whose `main` returns a value passes as a doc
test ✓, on purpose: its module calls `let _ = main()`
(`crates/nova-doc/src/doctest.rs:271-281`; ADR 0035 `:49`), held by
`an_example_whose_main_returns_a_value_passes`
(`crates/nova-cli/tests/doc_test.rs:355-372`) and
`a_main_that_returns_a_value_runs_as_a_program_would`
(`crates/nova-doc/src/doctest.rs:547`).

### 2.3 Names twice (B8)

| Declared twice in one list | Today ✓ |
|---|---|
| a parameter of a function, a method, a trait's method, an `extern` function, a component, a closure | accepted, the last wins: `f(1, 2)` gives 2 |
| a record's field | accepted, the first wins, and the second can never be set |
| a binding in one pattern: a tuple, nested, inside one alternative | accepted, the last wins |
| a method in one `impl`, inherent or a trait's | accepted, the first wins |
| `fn a()` and `fn a(self)` in one `impl` | accepted, and **both work**: `R::a()` is 1, `r.a()` is 2 |
| a generic parameter; a trait's method or associated type, `fn a()` beside `fn a(self)` included; an associated type bound twice | E0403 already |
| a method in two overlapping inherent `impl`s, `fn a()` beside `fn a(self)` included | E0074 already |

Right as they are, and tested so: `_` any number of times (`fn f(_: Int,
_: Int)`, `let (_, _)`) ✓; a field and a method of one name ✓; the
alternatives of an or-pattern, `(a, 1) | (1, a)` ✓; a `let` or a pattern
that shadows an outer name.

**The sites** (S0 in `crates/nova-typeck/src/check.rs` unless said):
`check_duplicate_generics` (`:470-487`; N `selfhost/src/typeck.nova:629`)
is the model. Parameters: `collect_signatures` (`:2446`), `collect_externs`
(`:2521`), `collect_traits` (`:786`), `collect_impls`' loop over methods
(`:1403`), `check_closure` (`:5631`). Fields: `collect_records` (`:549`).
Methods: the same loop at `:1403`. Bindings: `bind_pattern_name`
(`crates/nova-typeck/src/check/patterns.rs:127-207`). In N:
`selfhost/src/typeck_ty.nova:334` and `:383`,
`selfhost/src/typeck_traits.nova:58` and `:415`,
`selfhost/src/typeck_closure.nova:29`, `selfhost/src/typeck.nova:668`,
`selfhost/src/typeck_pattern.nova:602`.

### 2.4 `self` (B9)

- **Not first** ✓: `trait T { fn m(a: Int, self) -> Int }`, implemented for
  `Int` with the body `a * 10 + self`: `7.m(1)` is **71**, not 17. The
  signature puts the receiver first wherever it was written
  (`check.rs:1475-1477`), the body pairs parameters by position
  (`:3470-3479`), and the two are swapped in silence.
- **Twice** ✓: `fn m(self, self)` checks clean; `nova run` says "internal
  codegen error (this is a compiler bug)". A comment knows it
  (`check.rs:1469-1474`).
- **Typed** ✓: `fn m(self: String)` on a method of `R` is accepted, the
  type ignored: `self.v` works. `fn m(self: R)` is ignored alike, and
  happens to be right.
- **Outside a method** ✓ `self` is a name like any other:
  `fn f(self: Int) -> Int { self }`, `|self: Int| self` and `let self = 1`
  compile, and mean what they say. Written bare in a free function,
  `fn f(self)`, it is E0900.

**The sites:** `parse_params` and `parse_param`
(`crates/nova-parser/src/grammar.rs:1006-1039`;
`selfhost/src/parse_item.nova:385-413`), which functions, methods, trait
methods, `extern` functions and components share. A closure's parameters
have a reader of their own (`grammar.rs:2948-2969`).

### 2.5 Range patterns (B16)

`1.. =>`, `1..= =>` and `'a'..= =>` ✓ read as `1` and `'a'`: `match 5 {
1.. => …, _ => … }` takes the `_` arm, where a reader of Rust expects "1
and up"; `nova fmt` rewrites the first to `1 =>`. `1.. =2` ✓, with a
space, reads as `1..=2`, a leftover (`grammar.rs:3225`). `1..N` ✓ is
P0001 already, "expected `=>` (in match arm), found identifier". The
sites: `parse_pattern_atom` (`grammar.rs:3214-3285`;
`selfhost/src/parse_pattern.nova:40-118`).

### 2.6 Malformed text (B17)

Found by reading every function of the parser for an `eat` or a loop that
gives no error, and by 146,675 one-token changes of 27 small programs, of
which `nova` accepts 8,748. All of these are accepted by both compilers ✓:

| # | Form | Site in S0; N |
|---|---|---|
| 1 | a type parameter list with no `>`: `fn f<T(x: T)`, `record R<T {` | `parse_generics_opt`, `grammar.rs:1041-1063`; `parse_item.nova:413` |
| 2 | no bound after `:`: `<T:>`, `trait A: {`, `where T: {`, `type I:` | `parse_trait_bounds`, `:1065-1079`; `:431` |
| 3 | a last `+`: `<T: A +>`, `trait A: B + {` | the same |
| 4 | a last `::` in any path: `Int::`, `x::`, `T: A::`, `import regex::`, `Vec::<Int>` | `try_parse_path`, `:3553-3584`; `parser.nova:575` |
| 5 | empty type arguments, `Int<>` | `parse_generic_args_opt`, `:1779-1814`; `parse_type.nova:183` |
| 6 | one `>` too many, `x: Vec<Int>>`: the second half of `>>` is kept and closes the *next* list early | `eat_generic_close`, `:1743-1760`; `parse_type.nova:144` |
| 7 | a variant's fields with no `)`: `\| X(Int \| Y` | `parse_type_decl`, `:1183-1196`; `parse_item.nova:537-546` |
| 8 | type arguments to a trait, which takes none: `impl A<Int, String> for Int` | `parse_impl_block`, `:1305-1321`, through `type_to_path`, `:3607`; `parse_item.nova:654` |
| 9 | what is not a trait before `for`: `impl [A] for Int {`. Closed, the only error is a misleading "found `}`"; **unclosed, the `impl` and all the text to the next item vanish** ✓ | the same, a `?` on `None`, `:1315` |

The changes the checker flagged beyond these and §2.5's were tuple indexes
such as `.1.5.`, which are right.

### 2.7 The rest of P4

| Program ✓ | Today | Site in S0; N |
|---|---|---|
| `let x = 0b12`, then a new line | `0b1`, then the statement `2`: x is 1, with the warning E0103 | the token rules, `crates/nova-lexer/src/lib.rs:832-843`; `lex_number`, `selfhost/src/lexer.nova:844` |
| `1abc`, `5i64` | `1` then the name: E0001 and E0103 | the same |
| `1e400`, `-1e400` | `inf`, `-inf`; `1e-400` is `0` | `lex_float`, `:877-879`; `:898` |
| `9223372036854775808` | L0001 "unexpected character `9`", at one digit (B5) | `next_token`, `:537-548`; `lex_number`'s `None` |
| `"\u{+41}"` | `A`: `from_str_radix` takes a `+`, which N copies on purpose | `:390`; `hex_u32`, `:560-573` |
| a file whose lines end in a lone CR | compiles up to its first `//`, which hides the rest: `fn g() -> Int { "no" }` after such a comment is never read | `skip_trivia`, `:210-262`; `:382-429` |
| `pub import`, `pub impl`, `pub module`, `pub extern "C"` | the `pub` is dropped (`grammar.rs:836-871` never pass it on) | `try_parse_item`, `:803-917`; `parse_item.nova:164` |
| `fn f<>()`, `record R<>` | as without the `<>` | `parse_generics_opt` |

A lone CR does count as a line break for the newline rule
(`crates/nova-lexer/src/tokens.rs:19-20`, `:46`) ✓; only `//` and `///`
disagree.

### 2.8 The tests that hold both compilers

The differential (`crates/nova-cli/tests/selfhost.rs`) compares S0's and
N's dumps byte for byte: AST over `cases/*.nova`, resolution, HIR over
`cases/check/`, MIR and `.ll` over `cases/mir/`, and its fuzzers. Its
lists must each occur: `ITEM_CODES`, 17, and `BODY_CODES`, 23
(`:4068-4080`), `LL_BINS` (`:6168`), `MIR_CODES`, 7 (`:5872-5880`). A case
holds no expected text, so one that starts to fail still passes if both
compilers change alike. The bootstrap asserts S1 == S2 == S3 (ADR 0060).

## 3. The design

### 3.1 Division and remainder (B1: Q1, P1)

**The rule,** the same on every backend, for `/`, `%`, `/=` and `%=` on
`Int`:
- by zero: a panic, `divide by zero` or `remainder by zero`;
- `MIN / -1`: a panic, `divide overflow`;
- `MIN % -1`: `0`, the mathematical remainder, with no panic;
- everything else as today: `/` truncates toward zero, `%` takes the left
  operand's sign. `+`, `-`, `*` and unary `-` wrap, and `Float` never
  panics, as today.

So a user sees, in `nova run`, `nova build`, `nova build --release` and
under `--target wasm`:

```text
nova: panic: divide by zero
```

and an abort's exit status, 134 on Unix and from the WASM shim under Node,
as for any panic (R3 for the words).

**Where the check goes: in MIR, for every backend** (R2). `lower_binary`,
in both compilers, calls one new function between lowering the operands
and pushing the `Bin`, when `class` is `Int` and `op` is `Div` or `Rem`:

```rust
    /// The checks before an `Int` `l / r` or `l % r`: a panic where the
    /// divisor is zero, and for `/` where the quotient, `MIN / -1`, does
    /// not fit (6.7c0, ADR 0073). `MIN % -1` is 0, which each backend
    /// gives. A divisor written as a literal other than 0 needs none: a
    /// literal is never negative.
    fn check_division(&mut self, op: hir::BinOp, l: Temp, r: Temp, rhs: &hir::Expr) {
        if matches!(rhs.kind, hir::ExprKind::IntLit(n) if n != 0) {
            return;
        }
        let is_div = matches!(op, hir::BinOp::Div);
        let zero = self.new_temp(MirTy::I64);
        self.push(Stmt::ConstInt(zero, 0));
        let by_zero = self.bin_i64(hir::BinOp::Eq, r, zero, MirTy::I8);
        let words = if is_div { "divide by zero" } else { "remainder by zero" };
        self.panic_if(by_zero, words);
        if !is_div {
            return;
        }
        // `(l ^ MIN) | (r ^ -1)` is 0 for `MIN / -1` alone: one branch.
        let min = self.new_temp(MirTy::I64);
        self.push(Stmt::ConstInt(min, i64::MIN));
        let minus_one = self.new_temp(MirTy::I64);
        self.push(Stmt::ConstInt(minus_one, -1));
        let a = self.bin_i64(hir::BinOp::BitXor, l, min, MirTy::I64);
        let b = self.bin_i64(hir::BinOp::BitXor, r, minus_one, MirTy::I64);
        let both = self.bin_i64(hir::BinOp::BitOr, a, b, MirTy::I64);
        let overflows = self.bin_i64(hir::BinOp::Eq, both, zero, MirTy::I8);
        self.panic_if(overflows, "divide overflow");
    }
```

N's is the same in `lower_call.nova`, `MIN` written as
`-9223372036854775807 - 1`, its temps and blocks numbered alike, since the
MIR dump compares them. Both operands are evaluated first, as today: `l() /
r()` prints what each prints, then panics.

**Why no backend needs more for `/`.** After the two checks no `Int`
division that is undefined, or that traps, can run: LLVM's `sdiv` has its
preconditions, and Cranelift's and WebAssembly's own traps are never
reached. Those stay in the generated code, unreached.

**`MIN % -1`** is right in Cranelift and WASM. LLVM's `srem` alone is
undefined there, so both `.ll` emitters give it a divisor of 1 when it is
-1, which has the same remainder, with no branch (R5):

```text
  %r7 = icmp eq i64 %r6, -1
  %r8 = select i1 %r7, i64 1, i64 %r6
  %r9 = srem i64 %r5, %r8
```

**Constant folding.** Nova folds nothing, so nothing is refused at compile
time: `1 / 0` compiles, and panics when it runs, as `const D: Int = 1 / 0`
does at each use of `D`, and never if `D` is not used. LLVM may still fold
a division whose operands it knows, after the checks, where the result is
defined. A warning at a literal `/ 0` may come later; a warning never
breaks a program.

**`std` and N** are lowered by the same code. `std/rt`, the WASM build's
runtime, divides by something that is not a literal at 15 places, the
research counted, none of which can be zero; each gains the checks. Its
allocator already calls `panic` (`std/rt/lib.nova:85`), which on WASM is a
host function, its message static data, so nothing is allocated. Hello
world is 5.1 KB gzipped against a gate of 30 KB
(`crates/nova-cli/tests/wasm_tests.rs:1068-1088`). §6 measures both.

**WASM's trap text goes** for divisions: `nova: trap: divide by zero`,
`remainder by zero` and `divide result unrepresentable`, with status 132,
become the panics above, with 134, since the panic's branch comes first.
The shim's trap path (`run.js:77-79`) stays: it is what a compiler's bug
shows. No Nova program is known to reach it now, so its test,
`a_trap_exits_132` (`wasm_tests.rs:1106-1121`), becomes
`a_division_by_zero_exits_134_with_its_message`, and a unit test in
`crates/nova-codegen-wasm/src/shim.rs`, under Node as its neighbours are,
gives `fail` a `WebAssembly.RuntimeError` and expects `nova: trap:` and
132 (R7).

**`@test(should_panic)` accepts a division by zero.** It is a checked
panic now, with the marker `classify` reads; the runner's code does not
change, only its comments (`cmd/test.rs:91-101`, `:139-144`). A hard trap
is still `TRAPPED`, and three tests need another way to make one. They
call C's `abort` (R6), which ends the process with nothing on standard
error; run for this spec on Linux, it is reported `TRAPPED`, with what the
test printed first:

```nova
extern "C" { fn abort() }

@test(should_panic)
fn aborts() { abort() }
```

- `a_hard_trap_is_reported_as_a_trap_and_does_not_satisfy_should_panic`
  (`crates/nova-cli/tests/run_tests.rs:5359`) and
  `a_trapping_tests_captured_output_is_shown_not_discarded` (`:6391`), and
  their two extracted cases in `cases/resolve-test/`;
- `tests/runtime/nova_test.nova` and its `.stdout`: `division_by_zero_traps`
  becomes `an_abort_traps`, and a new `division_by_zero_panics` beside it
  is `ok`, five tests for four; the header comment (`:32-43`) is
  rewritten. The file now has an `extern` block, so WASM refuses it with
  E0090 before E0601, and its line in `LEFT_OUT` (`wasm_tests.rs:3118`)
  says so.

### 3.2 Shifts (B2: Q1)

Q1's option says "shifts give `nova run`'s result on every backend", which
is the amount modulo 64, a negative amount included: `1 << 65` is 2, `1
<< -1` is `MIN`. Three of four builds do it. Both `.ll` emitters mask the
amount, for `Shl` and `Shr`:

```text
  %r7 = and i64 %r6, 63
  %r8 = shl i64 %r5, %r7
```

four lines a compiler. MIR, Cranelift and WASM do not change. x86-64 and
AArch64 mask in the instruction, so LLVM drops the `and` for a run-time
amount **[general knowledge; §6 reads the code]**.

### 3.3 `main` returns nothing (B4: Q2)

**The check** goes beside the one for parameters and generics, in
`lower_module_with` in both compilers. The type is the function's return
type, or, for an `async fn main`, the type inside its `Future`; if it is
not `()`:

```text
error[E0601]: `main` cannot return a value
  ┌─ main.nova:1:4
  │
1 │ fn main() -> Result<(), String> { Err("disk full") }
  │    ^^^^ invalid `main` signature
  │
  = when `main` returns, the program has succeeded: to report a failure, print it with `eprintln` and call `exit(1)`
```

The label, at `main`, is the other E0601's. For a `main` that is not
`async` and returns a `Future`, the note is instead: "to run a future,
write `async fn main()` and `.await` it there". One of the two notes,
never both.

E0601 comes, as today, after every other check and only when there is no
other error; every command gives it, on both targets, and so do the
playground and the language server. A `?` in such a `main` type-checks
first (E0099 is for a `main` that returns `()`), so a program gets E0601
alone and, once its return type is gone, E0099 at each `?`, whose page
says what to do.

**A constant is not `main`** (R8). `keep_the_entry_main` renames a
constant named `main`, in any module, as it renames another module's
function; the search then finds the entry's `fn main`, or gives the E0601
of today, "no `main` function found". That is true of the program, needs
no flag on `hir::Function`, and so changes no HIR dump. Three copies: the
driver's, the playground's, N's.

**A documentation example is a program** (R9). One whose `main` returns a
value is refused, as the program it shows would be. The harness keeps its
wrapper, `let _ = main()`, and N, which has no doc tests, does not change.
`build_test_program_with` (`crates/nova-driver/src/lib.rs:1090`), before
it renames each `main` out of the way (`:1108-1112`), runs MIR's own check
on every `main` of a documentation test's module (`Loaded::doc`), and
renders what it gives through the `MapDiagnostic`, which moves the label
to the example's line in its source file. The check is one public function
of `nova-mir`, `main_returns_a_value(&hir::Function) ->
Option<Diagnostic>`, that both callers use. About 40 lines with its tests;
the two tests of §2.2 change, from passing to E0601. No example in std,
`examples/` or `docs/` is touched.

`nova test` on a package whose own `src/main.nova` has such a `main` still
runs its tests, since the test program has a `main` of its own; `nova
check`, `build` and `run` refuse it.

### 3.4 A name twice in one list (B8: Q2, P3)

**E0403 widens** to every list where each name must mean one thing. Its
words keep their shape, "the name `a` is already used for …":

| At the second | Message |
|---|---|
| parameter of a function or component | the name `a` is already used for a parameter of this function (component) |
| parameter of a method, in an `impl` or a trait, required or provided | … for a parameter of this method |
| parameter of an `extern` function | … for a parameter of this function |
| parameter of a closure | … for a parameter of this closure |
| field | … for a field of this record |
| method or associated function in one `impl` | … for a method of this impl |
| binding | the name `a` is already bound in this pattern |

One label, "here", at the later name, as E0403's are today, one error for
each later name, no note and no fix (R10, R20). `_` is never a duplicate;
`_a` twice is.

**What it does not change:** the error is reported and the checker goes on
exactly as it does today (the last parameter wins, the first field), so no
other diagnostic comes or goes, and the dumps differ by the new line
alone. `check` stops at the errors, so no backend sees the program.

**The order,** the same in both: a declaration's parameters are checked
where its generic parameters are, after them and before any type is
converted; an `impl`'s method names at the head of the loop over them; a
record's fields after its generics; a closure's and a pattern's as each
name is bound.

**A pattern** cannot be read by its text alone, since a bare name may be a
variant (`(None, None)`), so the check sits in `bind_pattern_name`, where a
name is known to bind. `PatState` gains the names bound so far in the
pattern: cleared where a `let`, a `for` or an arm begins its pattern;
`or_pattern` takes the list's length when it starts, cuts it back to that
before each alternative, and after the last leaves the first
alternative's names. So `(a, 1) | (1, a)` is right, `((a, 1) | (1, a), a)`
is E0403 at the last `a`, and `(a, a) | (a, a)` twice, once an
alternative. E0100 is not touched.

**`fn a()` beside `fn a(self)` in one `impl`** is refused with the rest
(R11). **To be plain: this refuses a program that works today, and that
is not a bug in itself:** `R::a()` and `r.a()` each reach their own.
A trait refuses the pair already, with E0403, and so do two `impl`s of
one type, with E0074 (§2.3), because the name would mean two things by the
way it is called. Nothing in `std/`, `selfhost/`, `examples/` or the tests
writes it. No earlier decision of the user's named it, so it was put to the
user by itself, who chose to refuse it (§11).

**E0403 becomes a code of bodies too,** given by closures and patterns:
`BODY_CODES` gains it, 24 (`selfhost.rs:4076`). The checker's codes stay
39; the two comments that say 38 (`:72`, `:4481`) are corrected. The type
fuzzer's `TYPE_ITEMS` (`selfhost/fuzz.rs:1061`) gains a repeated parameter
and a repeated field, 26.

### 3.5 `self` (B9: P2)

Three errors, P0001, from both parsers (R12):

| Program | Message, at that `self` |
|---|---|
| `fn m(a: Int, self)` | `self` comes first: write it before the other parameters |
| `fn m(self, self)`, `fn m(self, a: Int, self)` | a method has one `self` |
| `fn m(self: String)`, `fn m(self: R)` | `self` takes no type: it is always the type the method is for |

At most one for each `self`, the first that applies in the order twice,
not first, typed. `mut self` is as `self`.

**Where:** a helper that the two loops which read members, an `impl`'s
body and a trait's, call on each function they have read. So the rule is
for methods alone. **A function, a component, an `extern` function and a
closure keep a parameter named `self`,** as `let self = 1` is kept by P4:
there it is a name like any other, given the type written, and nothing is
swapped or ignored (§2.4). The reference states it (§3.10).

`self: R`, the right type, is refused with the wrong one: the type is
never read, and a rule that compared it would bring type names into the
parser, or a second check into the checker. No source in the repository
writes a type on a method's `self`.

The tree is unchanged. A program with a P0001 does not reach the checker
in any command, so the crash of §2.4 cannot be reached; the comment that
describes it (`check.rs:1469-1474`) is rewritten. One unit test,
`misplaced_mut_self_receiver_is_still_a_mutator`
(`crates/nova-typeck/src/check.rs:11622-11636`), and its extracted case
hold today's reading: both become the parser's test and case, and ADR 0005
(`:60-68`), which describes it, gets a dated note.

### 3.6 Range patterns (B16: Q2)

Where a literal is followed by `..` or `..=` and no literal of its kind
follows, P0001, at the token found there:

> a range pattern needs a number or a character at both ends: write
> `1..=9`, or `n if n >= 1` for no upper end

It covers `1..`, `1..=`, `'a'..=`, and `1..N`, whose error today says only
"expected `=>`". The leftover `eat(Eq)` goes, so `1.. =2` is refused too.
The literal is kept as the pattern, as today, so what follows is read as
before; `1..N` then gives its "expected `=>`" second.

**Refuse, not support.** `11-PARSER.md:308-311` has closed ranges alone.
A half-open range would touch the tree, both dumps, usefulness, lowering
and the formatter in both compilers; refusing it leaves it open as an
addition for a 1.x release (R13).

### 3.7 Malformed text (B17: Q2)

Every form of §2.6 is P0001 (R14):

| # | Message |
|---|---|
| 1 | expected `>` (in type parameters), found … |
| 2 | expected a trait (after `:`), found … |
| 3 | expected a trait (after `+`), found … |
| 4 | expected a name (after `::`), found … |
| 5 | expected a type (in type arguments), found `>` |
| 6 | this `>` closes no list of type arguments |
| 7 | expected `)` (in variant fields), found … |
| 8 | a trait takes no type arguments: write `impl A for Int` |
| 9 | expected a trait's name before `for` |

**The tree is kept as it is today** in each case: the error is pushed and
the parser goes on from the same token. So a formatter's or an editor's
recovery does not change, and one mistake gives one error. The points that
need care:
- **Form 1:** when a parameter's own name is missing, that error has been
  given and the missing `>` is not a second one.
- **Form 4:** `import a::{b}` is right. `try_parse_path` is told when it
  reads an import's path, and there alone a `{` after `::` ends the path
  with no error. `R:: { … }` is refused. `let a = x::` with a call on the
  next line still reads as `x::println(…)`: a line break does not end a
  path, and does not in 6.7c0.
- **Form 6:** the parser counts the lists of type arguments that are open
  as `parse_generic_args_opt` enters and leaves; `>>` with one list open is
  the error, at its second half, and leaves nothing pending. The count is
  set by entering and leaving, so `roll_back` has nothing more to restore.
  `pending_gt` can then never outlive its list, which also closes the
  hole where a trait method, read twice, kept it.
- **Form 8:** at the trait's type. The checker is not the place (R15): the
  arguments are dropped as the tree is made (`type_to_path`), so refusing
  them there would first put them in the tree, both AST dumps and the
  resolver. When generic traits come, the parser gives them back. `nova
  fmt` no longer formats `impl Into<String> for Name`:
  `an_impl_keeps_its_traits_type_arguments`
  (`crates/nova-fmt/tests/layout.rs:227-233`) becomes a test that it is
  refused, and the comment in `impl_block`
  (`crates/nova-fmt/src/print/item.rs:406-409`) goes, the trait's text
  still printed as written.
- **Form 9:** the `impl`'s body is still read, for its own errors and so
  that its `}` is not an error, and the `impl` is then left out of the
  tree, as today.

`nova fmt` refuses each of these files, with exit 2, where it silently
rewrote them.

### 3.8 The rest of P4

**Numbers** (R17). A number's token is followed at once by a letter, a
digit or `_`: `0b12`, `0xfg`, `1abc`, `5i64`, `1.5e`, `0XFF`. One L0001
over the whole run:

> invalid number `0b12`: it has a character that is not one of its digits

`t.0.1`, `1..5`, `1.max(2)` and `1_000` are as today: `.` ends a number and
`_` is one of its digits. `1e400`, a `Float` that is not finite: "the
number `1e400` is too large for a `Float`". `1e-400` stays 0. **And a
large `Int` says the same thing** (B5): "the number `9223372036854775808`
is too large for an `Int`", over the whole number, where today's words,
"unexpected character `9`", name one digit; the code does not change. In
all three the number stays a token, so that the parser gives no second
error.

`InvalidNumberLiteral`, which today means only a raw string's broken start
(`crates/nova-lexer/src/error.rs:38-41`), takes the first; the two "too
large" are new variants of `LexError`; and a raw string's start gets its
own, `InvalidRawString`, "expected `"` after the `#`s of a raw string",
since "invalid numeric literal" would now mislead. `LexError` is a crate's
API, outside the promise (`docs/stability.md:66-67`).

**`\u{+41}`:** `InvalidUnicodeEscape`, "invalid unicode escape
sequence", L0001, as for `\u{zz}`: the braces take hex digits alone,
any number of them, with leading zeros, as today. N drops the line that
copied Rust's `+`.

**A lone CR,** one not followed by LF, outside a string's or a
character's text (R18):

> a carriage return with no line feed after it: save the file with LF or
> CRLF line ends

L0001, at the first in the file alone: a file from an old editor has one a
line. A `//` comment and a `///` line then end at it, so the text after is
read and nothing is hidden. Inside a string it stays the string's text.
CRLF files are as today, and no file in the repository holds a lone CR.

**`pub` where it does nothing** (R19), P0001 at the `pub`, the item then
read as today:

| Item | Message |
|---|---|
| `import` | an import cannot be `pub`: Nova has no re-exports |
| `impl` | an impl block cannot be `pub`: mark its methods `pub` |
| `module` | a module declaration cannot be `pub` |
| `extern` | an extern block cannot be `pub`: write a `pub fn` that calls its function |

The words follow "an associated type binding in an impl cannot be `pub`"
(`grammar.rs:1380-1383`). Re-exports could then be added in 1.x.

**An empty `<>`** on any declaration that takes type parameters (R16):
`fn f<>()`, `record R<> {`, `type T<> =`, `trait A<> {`, `impl<> R {`:
"expected identifier (in type parameter), found `>`", the error any other
wrong token gets there. A trailing comma, `<T,>`, stays.

### 3.9 The pages and the spec notes

**`docs/errors/`,** each page in the commit that changes its code:
- **E0403:** the title "A name declared twice in one list", in the page
  and in `README.md`'s row, which a test holds equal; the list of lists
  grows by parameters, fields, methods and bindings, with `_`, an
  or-pattern and shadowing named as right; the example becomes a repeated
  parameter, `fn area(w: Int, w: Int)`, and its fix.
- **E0601:** the title stays; "two cases" become three: a `main` that
  returns a value, with what to write (`eprintln` and `exit(1)`; on
  WebAssembly, which has no `exit`, `panic`); a constant named `main` is
  not one.
- **L0001:** an invalid number is no longer "given today only for a raw
  string's broken start"; the too large numbers, the lone CR and the raw
  string's start join the list.
- **P0001:** its "other forms" name a range pattern with one end, `self`
  out of place, `pub` where it does nothing, and an `impl`'s trait.
- **E0099** (`:15`, "in `main` or a `@test` function, which return `()`")
  was wrong for a `main` with a return type and is now right. E0002,
  E0074 and E0085 were read: no change.

**`nova-spec`,** dated notes, never edits:
- `10-LEXER.md` §2.3 and §6: a number ends where its digits end; the new
  errors; the lone CR; `\u` takes hex digits;
- `11-PARSER.md` §2, after its last note (`:331-354`): what the parser
  refuses now, form by form, and that the grammar as written already
  refused it; `param`, with `self` as built;
- `12-TYPESYSTEM.md` §8: rows for E0403 and E0601, which its table never
  had (`:289-322`), and a note on both;
- `14-CODEGEN.md`, after the note of 2026-12-04 (`:90-100`): the checks
  in MIR, the two forms in the `.ll`, and every backend's one result;
- `20-STDLIB.md`, after `:2423-2434`: a division by zero is a checked
  panic, and satisfies `should_panic`.

### 3.10 What stays accepted, and what waits

**Stated in 6.7c2's reference as they are,** by P4's option and the
research; 6.7c0 changes none:
- `self` as a name outside a method's parameters: `let self = 1`, a
  function's or closure's parameter, a field (B12);
- `module any::thing`, which does nothing, whatever its name;
- what `nova check` reads: not a `@test` body, `tests/`, `src/server.nova`
  or a file nothing imports (B25);
- comments that do not nest; `"a $ b"`; `007`, `1_`; `| X()` and `X()` for
  a variant with no fields; `import a {b}` without `::`, and `import
  a::{}`; two statements, arms or fields on one line with nothing between;
- a repeated bound, `T: A + A`, and `@test` twice, both harmless.

**In the backlog,** by Q3, their limits stated in the reference: B3, a
private trait of one module making another's method call ambiguous; B15,
`nova check` not ending on a generic function that calls itself at an
ever larger type; B19, a closure's parameter not taking its type from
where it is passed. Each can be mended after `1.0.0` without breaking the
promise, since a program that compiles now still will.

### 3.11 What N changes, and the bootstrap

- **N changes:** `lexer.nova`, `parser.nova`, `parse_item.nova`,
  `parse_type.nova`, `parse_pattern.nova`, the `typeck` files of §2.3,
  `mono.nova`, `lower_call.nova` and `emit_ll.nova`, and its tests. **Not:**
  the documentation tests, the formatter, the language server, the
  playground and WASM, which are S0's alone.
- **There is no committed or released input to the bootstrap.** S1 is N
  built by S0 from the same tree, S2 by S1, S3 by S2 (ADR 0060 §1), so S0
  and N at this pull request's tip must accept N's own sources, and std's.
  The search found none of the refused forms in either. The released
  `nova` 0.5.0 builds no part of it.
- **S1 == S2 == S3 must hold.** N's text gains the checks at its one
  division by a variable (`selfhost/src/lexer.nova:888`) and the masks at
  its two shifts, beside the new code, so S1, S2 and S3 all change, and
  alike, since both emitters write one `.ll`.

### 3.12 Departures, in one place

Each recorded in ADR 0073 (§8):
1. **ADR 0008 §2 is reversed on one point:** a division by zero is a
   checked panic, not a trap (P1). Its classification, by the line on
   standard error, stands.
2. **ADR 0039 item 8's example** of a trap, "such as a division by zero",
   and its note on `MIN / -1`, no longer hold.
3. **ADR 0035's** "what `main` returns is dropped" (`:49`): there is
   nothing to drop (R9).
4. **6.7 is six pull requests,** where ADR 0071 §1 has four.
5. **The size:** Q1's option says "a small pull request". With P1 to P4 it
   is about 1,400 to 1,700 lines, tests and records included (estimate).
6. **Words mended beyond the decisions:** a large `Int`'s L0001 (B5) and a
   raw string's broken start, both in functions 6.7c0 changes (R17).

## 4. CI

**No new job, step, tool or workflow line.** `ci.yml` runs on this pull
request. No path of `release.yml`'s list (`release.yml:15-27`) changes: no
manifest, lock, build script, script or `tools/vscode-nova/`. Each job's
expected result:
- **Test** (three systems, `ci.yml:83-88`): green. The workspace's tests
  up by about 30 (§5; the prototype counts them), no new test binary: at
  6.7b2, 3,026 passed, 9 ignored, in 121 binaries and doc-test sets (ADR
  0072 §9). New goldens under `nova run` and `nova build` on three
  systems; on Linux, `release_golden_suite` builds the new one with
  `clang-18`, and the three panics' release test runs. The WASM tests run
  the new programs under Node. `nova fmt --check std examples selfhost`
  reads N's new code.
- **Selfhost** (three systems): green, with about 55 new cases; on Linux,
  S1 builds the golden suite with the new program, and the bootstrap, S1
  == S2 == S3.
- **Clippy and rustdoc, Rustfmt, MSRV (1.78):** the new Rust uses nothing
  newer than 1.78: `matches!` with a guard is old, and `is_none_or` (1.82)
  is not used.
- **Playground:** its compiler holds the front end, MIR, the WASM backend
  and WASM's std, so it grows by the new code, far under ADR 0063's
  5,000,000 bytes (736,257 gzipped at 6.7b2).
- **Browser, Installed nova, Packaged nova, VS Code, Dependencies:** as
  before.
- **Benchmarks** run on `main` after the merge, `cargo bench` alone, which
  reads the lexer (§6 item 7).

**Time (estimated).** Most new cases are a few lines, checked in the
batches the differential already runs, both line endings. The Selfhost
job's lines are 80 s on Linux, 100 on macOS and 110 on Windows for
`selfhost.rs`, and 75 s for the bootstrap (ADR 0063 §12, §14). If the pull
request's run is over one, the user is asked with the merge question.

**First seen in CI:** macOS and Windows, among them C's `abort` under
`nova test` on Windows (§9 risk 3) and AArch64, macOS's runner, where a
division by zero by the CPU's instruction gives 0 with no fault, so that
today's release build would go on there for a run-time divisor too
**[general knowledge]**.

## 5. Testing

Test first: each test is seen to fail before its code. A program that must
not be accepted is red today because it is accepted; one that must panic
is red because its message is missing. No test touches the internet; no
`unwrap()` outside tests; 1.78's forms.

### 5.1 New and changed tests, and their reds

1. **nova-mir** (`crates/nova-mir/tests/lower_tests.rs`): a division by a
   name has the two checks before its `Bin`, a remainder one; by a
   literal `3`, none; by a literal `0`, both; `a /= b`, a field's and an
   element's, the same. `main_returns_a_value`: `Result`, `Int`, an
   `async` `Int`, a `Future` with its own note, each E0601; `()` and
   `async` `()` clean. *Red:* no panic block; no diagnostic.
2. **The emitters:** `crates/nova-codegen-llvm/tests/ir_tests.rs` and
   `selfhost/src/emit_ll_tests.nova`: the `select` before `srem`, the
   `and` before `shl` and `ashr`, none before `frem`. *Red:* the lines are
   not there.
3. **Goldens.**
   - `tests/runtime/int_arithmetic_edges.nova` and `.stdout`: `MIN % -1`,
     `MIN / 1`, `7 / -1`, `-7 / 2`, `-7 % 2`, shifts by 63, 64, 65, -1 and `<<=`,
     `>>=`, each with constant operands, with operands from a function,
     and in an `async fn`. Three ways natively, `--release`, S1's build and
     WASM. *Red:* `--release` alone, on the constants, and on run-time
     operands that are inlined.
   - `divide_by_zero.nova`, `remainder_by_zero.nova`,
     `divide_overflow.nova`: each prints `before`, then panics, once by a
     function's result; the constant forms are run from text in the same
     tests. Under `nova run`, `nova build`, and `--release` under
     `NOVA_REQUIRE_CLANG=1` as `deprecated_build_release` is, and WASM by
     `gate_panics` (`wasm_tests.rs:1993`). The message is compared, the
     exit status only as failure, but under Node (ADR 0008 §2).
     *Red:* no message.
4. **`nova test`'s fixtures** (§3.1): *red* for `division_by_zero_panics`,
   `TRAPPED` today.
5. **The shim's trap path** under Node (§3.1): green before and after; its
   red is mutant 7.
6. **nova-driver and nova-playground:** a constant named `main`, in the
   entry and in an imported module, is E0601. *Red:* accepted.
7. **Documentation tests:** the two of §2.2 turned round; the error is at
   the example's line in the source file. *Red:* they pass.
8. **nova-typeck:** E0403 for each row of §3.4, words included, one each
   for three of a name; clean for `_`, or-patterns, shadowing, a field and
   a method of one name, `(None, None)`.
9. **nova-parser:** each row of §3.5, §3.6, §3.7 and §3.8's `pub` and `<>`,
   words and span, with one error and no more but where §3 says two; and
   what stays right: `import a::{b}`, `Vec<Vec<Int>>`, `Vec<Vec<Vec<Int>>>`,
   `<T,>`, `where T: A,`, `|self|`, `fn f(self: Int)`.
10. **nova-lexer:** each row of §3.8, with the tokens after it; CRLF text
    clean; a CR in a string kept; two lone CRs, one error.
11. **nova-fmt:** `impl Into<String> for Name` refused.
12. **The language server** (`crates/nova-cli/tests/lsp.rs`): completion
    after `Shape::` with nothing after it still offers the variants, now
    beside a P0001. Green before and after but for the P0001; it holds
    that the tree did not change.
13. **The error index** (`crates/nova-cli/tests/errors.rs`): the pages'
    titles, rows and examples. *Red* for E0403's new example.
14. **N's own tests:** `parser`, `lexer`, `typeck` and `emit_ll`'s, where
    N tests what S0 does.

### 5.2 The differential's cases

A case for each form, since a case is what shows N's words and order equal
S0's:
- **`cases/`** (AST and errors): the nine forms of §3.7, two or three for
  forms 1 to 4 and 9 (about 18); range patterns (4); `self` (4); `pub` (4);
  `<>` (2); numbers (4), `\u{+41}`, a lone CR in white space, after
  `//`, after `///` and in a string (4).
- **`cases/check/`:** E0403, one a row of §3.4, one that is all right, and
  one whose declaration has another error beside it, for the order (10).
- **`cases/mir/`:** E0601 for a `Result`, an `async` `Int`, a `Future` and
  a constant (4), with `MIR_CODES` gaining "`main` cannot return a value",
  8; a division, a remainder and shifts by names, literals and constants,
  compound and in an `async fn` (2).
- **The `.ll`'s forms:** `every_form_the_emitter_handles_occurs_in_the_compared_ll`
  gains two, a remainder's `select` and a shift's `and … 63`.

**Cases that change meaning:** `integers_at_the_edges.nova`,
`floats_and_exponents.nova` and `float_underscore_after_zero.nova`, whose
comments are rewritten with them, and the unit tests they come from;
`check__misplaced_mut_self_receiver_is_still_a_mutator.nova` (§3.5); the
two of `cases/resolve-test/` (§3.1). `doc_test__main_value` stays: it is a
resolution case. Every MIR and `.ll` dump with a division changes, on both
sides at once.

**The CRLF run.** The differential runs each case with both line endings,
turning LF to CRLF; a file that holds a `\r` already is left as it is
(`selfhost.rs:772-790`), so the lone CR cases are run as written.

### 5.3 The mutants

Each once, in the prototype, by a script that applies one, runs the named
check and restores the tree, recorded in ADR 0073. **Each check is removed
in S0 alone and in N alone, which the differential must catch,** and, where
"both" is said, in both, which only a test of behaviour can.

| # | Mutant | Caught by |
|---|---|---|
| 1 | the zero check dropped, for `/`, for `%`; both | the MIR differential; both: the goldens |
| 2 | the overflow check dropped; both | the same; `divide_overflow` |
| 3 | the overflow test as `r == -1` alone, both | `int_arithmetic_edges` (`7 / -1`) |
| 4 | the literal rule taking `0` too, both | the constant forms of `divide_by_zero` |
| 5 | the literal rule dropped; both | the differential; nova-mir's literal test |
| 6 | the panic back to a trap: `check_division` branching to a block that only traps, both | the goldens' message; `nova_test`; `gate_panics` |
| 7 | the shim's trap arm dropped | the shim's unit test |
| 8 | the `select` dropped; both | the `.ll` differential; the edges, `--release` |
| 9 | the mask dropped, for `shl`, for `ashr`; both | the same |
| 10 | the mask 31 for 63, both | the edges |
| 11 | `main`'s check dropped; both | the differential; nova-mir's |
| 12 | an `async fn main()` refused (its `Future` not opened), both | nova-mir's, and every `async` golden |
| 13 | the constant's rename dropped, in the driver, the playground, N | each one's test; the differential |
| 14 | the doc tests' check dropped | the two of §2.2 |
| 15 | each of E0403's rows dropped, 7; both | the differential; nova-typeck's |
| 16 | `_` counted as a name, both | nova-typeck's; `std/` and N stop building if they use it twice |
| 17 | the names of an earlier alternative kept, both | nova-typeck's `(a, 1) \| (1, a)` |
| 18 | the first alternative's names lost after the or-pattern, both | nova-typeck's `((a, 1) \| (1, a), a)` |
| 19 | each of `self`'s three rules dropped; both | the differential; nova-parser's |
| 20 | `self`'s rules applied to every function, both | nova-parser's `fn f(self: Int)` |
| 21 | a range pattern's error dropped at each of the three literals; both | the differential; nova-parser's |
| 22 | each of the nine forms dropped; both | the same |
| 23 | the import's `{` not excepted, both | nova-parser's; every `import a::{b}` in the repository |
| 24 | form 6's count never lowered, both | `Vec<Int>` twice in one signature |
| 25 | each of the lexer's four dropped; both | the differential; nova-lexer's |
| 26 | a lone CR refused in a string, both | nova-lexer's |
| 27 | each `pub` rule dropped, 4; both | the differential; nova-parser's |
| 28 | one word of one message changed in N | the differential |

If one is not caught, it is recorded with its reason, or a test is added.

### 5.4 The review

Two fresh reviewers (R23): one reads the arithmetic, `main` and MIR in both
compilers, the emitters, the goldens and the figures; the other the lexer,
the parsers, the checkers, every message against §3 for whether it says
the fix, and the pages. Both read ADR 0073. One pass of fixes.

## 6. The prototype

A local branch from the spec's commit, never pushed, offline, before the
plan, as 6.3's and 6.7b2's were. It finds out, in this order:
1. **What breaks when everything is built.** The refusals in both
   compilers, then every `.nova` file in `std/`, `examples/`, `selfhost/`,
   `tests/` and the documentation, checked, formatted and, where it has a
   `main`, built, native and WASM, against a build of `f42ebda2`: outputs
   and exit statuses equal but for what §3 changes. The search read the
   sources; this runs them. A break nobody foresaw goes to the user.
2. **The arithmetic,** on the programs of §2.1 and the research's 13, on
   four routes: one answer on all four. The checks as MIR has them; the
   research proved them only on rewritten `.ll`.
3. **The async transform** with the new blocks: `/` by a variable before,
   between and after two awaits, in a loop, under `NOVA_GC_STRESS`.
4. **The pages' examples,** and the messages as a terminal shows them,
   among them the lone CR's, whose line is the whole file.
5. **The differential and the bootstrap:** `selfhost.rs` whole; the golden
   suite built by S1; S1 == S2 == S3, run again after the last change.
6. **The cost of the checks** (R21), before and after, on the same machine:
   - *Exactly:* the instructions executed, by `valgrind`'s counter, which
     does not vary with the machine's load, for N, built `--release`,
     checking its own source and building it; for the JSON and HTTP
     parsing programs of the examples and goldens; and for the five loops
     of the research. The machine code of a loop that divides by a
     literal, disassembled: the same bytes but for the `%`'s and shift's
     dead lines, which must fold away.
   - *By time:* the same, the minimum of 20 runs, the two builds
     interleaved; and `docs/benchmarks/`'s HTTP procedure, which is
     loopback alone, three runs each.
   - *Unoptimised:* Cranelift folds little, so N built by `nova build`,
     checking its own source, counted alike; recorded, with no stop.
   - *By size:* N's `.ll` and binary; hello world on WASM, gzipped, and
     `app.wasm` for the counter example; the playground's module.
7. **The lexer's speed:** `cargo bench -p nova-lexer`, before and after.
8. **Green on Linux:** the workspace's build and tests, both Clippy
   commands, rustdoc under `-D warnings`, `cargo fmt --check`, `nova fmt
   --check std examples selfhost`, the playground's build and its Node
   test; `cargo +1.78 check --locked --workspace` under `-D warnings`.
9. **§5.3's mutants.**
10. **The lines a part** takes, for the plan and ADR 0073.

**What stops the work and goes to the user** (R21): N checking or building
itself executes over 3% more instructions, or takes over 5% longer, beyond
the noise of two runs of one build; a loop whose divisor is a literal
changes at all; hello world on WASM passes 8 KB gzipped, from 5.1; the
lexer is over 5% slower; or a program in the repository would have to
change for a reason §3 does not give. A loop of nothing but divisions by a
variable may be slower, and its figure is recorded: the research measured
between 13% and 21% more on such loops, with differences under about a
third not to be trusted on that machine.

## 7. The cut

One pull request, "Phase 6.7c0: fixes before the references", in tasks,
test first, each a commit that changes both compilers together and leaves
the workspace's tests, the differential, Clippy, rustdoc, `nova fmt
--check` and the snapshots passing; merged by rebase on the user's word
(R22):
1. `docs: the Phase 6.7c0 spec is approved`;
2. `Plan Phase 6.7c0: fixes before the references, and the spec's dated
   amendment`;
3. `fix: integer division by zero panics on every backend` (§3.1: the MIR
   checks, `MIN / -1`, the `select`; the goldens; `nova test`'s fixtures;
   the shim's test);
4. `fix: a shift's amount is taken modulo 64 in a release build` (§3.2);
5. `main returns nothing, and is not a constant (E0601)` (§3.3, with the
   doc tests and E0601's page);
6. `A name declared twice in one list is E0403` (§3.4, with its page);
7. `The parser refuses malformed text and half-open ranges` (§3.6, §3.7,
   `<>`, with P0001's page);
8. `self comes first, once and untyped, and pub goes where it means
   something` (§3.5, §3.8's `pub`);
9. `The lexer refuses a number run into a word, one too large, and a lone
   CR` (§3.8, with L0001's page);
10. `docs: ADR 0073, and the notes for 6.7c0` (§8), before the review, so
    that the review reads the records too;
11. `6.7c0: the review's fixes`.

Tasks 3 to 9 do not need one another, but 4 after 3, which writes the
golden both extend. The bootstrap runs after task 9 and again after 11.

**Size** (the research's estimate, from reading, no compiler changed): the
arithmetic 120 lines in S0 and N together, `main` 30 and the doc tests 40,
E0403 200, ranges 60, malformed text 150, the rest 150; tests and cases 400
to 600; pages, ADR and notes 300: 1,400 to 1,700 in all. §6 item 10
measures.

## 8. Records

- **ADR 0073, `docs/adr/0073-fixes-before-the-references.md`** (R1):
  Status, with Q1 to Q4 and P1 to P4 quoted and the spec's approval;
  Context (what the research for the references found); Decision, a
  section for each of §3.1 to §3.8, tagged with the labels; what stays and
  what waits (§3.10); §3.12's departures; the figures; the mutants; the
  rule. Consequences: 6.7c2's arithmetic and `main` sections say one thing
  for every backend; `should_panic` accepts a division by zero for good;
  the codes stay 75; half-open ranges, re-exports, number suffixes and
  generic traits are free to come later. References.
- **`CHANGELOG.md`'s `[Unreleased]`,** each entry ending "(6.7c0, ADR
  0073)". **Changed** (`:156`), one bullet for each refusal, with what to
  write instead: a `main` that returns a value (`eprintln` and `exit(1)`);
  a name twice (another name; a method's pair, another name for one); the
  three of `self`; a range pattern with one end (`1..=9`, or a guard);
  malformed text (the missing token; no type arguments on a trait); a
  number run into a word, `1e400`, `pub` where it did nothing, `<>`,
  `\u{+41}`, a lone CR (save the file with LF). And: an integer division
  by zero is a panic under every command, so `@test(should_panic)` accepts
  it, and exit status 134 where it was 132 or 136. **Fixed** (`:213`): in
  `nova build --release`, a division by zero and `MIN / -1` went on with a
  meaningless value, `MIN % -1` could stop or be wrong, and a shift past 63
  bits gave a value that could be an address of the program's memory.
- **The plan's 6.7 entry:** a dated note after 6.7b2's (`:901-919`): 6.7
  is six pull requests, by Q4 and the main session's 6.7c0, in order; what
  6.7c0 did, and its figures. "This plan's `path:line`s stay `4fe11d55`'s."
- **ADR 0008 §2:** a dated note after its Decision: since 6.7c0 `1 / 0` is
  a checked panic, by P1; its figures are history; the classification
  stands. **ADR 0039,** under item 8 (`:89-93`); **ADR 0035,** under `:49`;
  **ADR 0005,** under `:60-68`; **ADR 0071 §1,** after its last note.
- **`nova-spec/00-MASTER-SPEC.md`:** a Phase 6 note after 6.7b2's
  (`:1074`). **The five `nova-spec` notes and four pages:** §3.9.
- **`docs/stability.md`:** read, unchanged (R24): it lets a 0.x release
  break things through an approved spec and an ADR ("Before 1.0.0"), and
  leaves a panic's words unpromised (`:76-77`).

Each note and the ADR take the day of the commit that writes them; the
user's decisions keep theirs.

## 9. Risks

1. **The two compilers part** in a word, an order or a place. The
   differential finds it, if a case exists: §5.2 has one for each form,
   and mutant 28 shows it looks at words.
2. **Zero mended and -1 forgotten:** `MIN % -1` is the case a check for
   zero alone leaves, and only a release build shows it. Its own golden,
   and mutant 8.
3. **C's `abort` on Windows** may print, or show a dialog, where it does
   neither on Linux; the fixtures would then need another trap. Seen first
   in CI; the runner reports its code as any other's.
4. **A refusal reaches a program nobody searched.** 1,740 of the search's
   6,292 sources do not parse, on purpose or as fragments, and were
   searched only for a last `::`, empty bounds and open ranges. Programs
   outside this repository are not known. §6 item 1 builds all that is
   here; the CHANGELOG says what to write.
5. **`>>`:** the count of open lists beside speculative reading, and
   `Vec<Vec<Vec<Int>>>`, whose `>>>` is `>>` and `>`. Tests for both, and
   mutant 24.
6. **The editor:** a path being typed, `Shape::`, now has an error beside
   its completions. The tree does not change, and §5.1 item 12 holds the
   completions; "Organize imports" removes nothing while a file has a
   P0001 (`crates/nova-lsp/src/organize.rs:56-63`), as for any other.
7. **The checks' cost** in a program that divides by a variable in a hot
   loop. None in the repository does. §6 item 6, and its stop.
8. **WASM's runtime** has no optimizer to fold the checks at its divisions
   by a named constant (`PAGE`, `std/rt/lib.nova:56`), in the allocator.
   §6 measures size and the WASM suite's time; if it matters, the literal
   rule can look through a constant whose value is a literal (R4).
9. **A form that needs two mistakes at once** is not found by one-token
   changes. Reading the parser is the other half of the evidence.
10. **The bootstrap proves nothing if run too early:** it runs after the
    last change (§7).
11. **Hidden order:** an E0403 before an E0001 in one signature. Both
    compilers check names before types (§3.4), and a case holds two errors
    in one declaration.

## 10. Not in 6.7c0

- **The references** (6.7c, 6.7c2), and the grammar they hold.
- **B3, B15 and B19,** the backlog's (Q3).
- **B10** (`(r.f)(2)`), **B11** (a `;` that does not discard) and **B7**
  (no `Int` to `Float`): not put to the user, stated in the reference.
- **Refusing `let self`, `module`,** or widening `nova check` (P4's option
  keeps them).
- **Half-open range patterns, re-exports, generic traits, number
  suffixes:** features, additions for later.
- **Checked `+`, `-` and `*`:** they wrap, on every backend.
- **A compile-time warning** for `/ 0` or a shift past 63.
- **An error's line for a panic:** a panic has none today.
- **A `main` that may return a `Result`:** refused now, and could be given
  a meaning in 1.x, since no program may then rely on its being dropped.

## 11. Decisions

The user's, quoted as given: each option's name in Thai ends "(แนะนำ)",
"recommended"; the words after it say what the option read.

**From 6.7c's first brainstorm, 2026-12-24:**
- **Q1** "แก้ก่อนเขียน reference (แนะนำ)" ("fix them before writing the
  reference"), on division by zero (B1) and a shift past 63 bits (B2) in a
  release build: `--release` stops on a division by zero; shifts give `nova
  run`'s result on every backend; in S0 and N; in a small pull request of
  its own (§3.1, §3.2).
- **Q2** "ให้เป็น error ก่อน 1.0 (แนะนำ)" ("make them errors before 1.0"),
  on `main` returning a value (B4), names twice (B8), open range patterns
  (B16) and malformed text (B17): both compilers refuse all four groups,
  with an error that says the fix, and a page for any new code; in the
  fixes' pull request, before 6.7c (§3.3, §3.4, §3.6, §3.7).
- **Q3** "บันทึกไว้ใน backlog (แนะนำ)" ("record them in the backlog"), on
  B3, B15 and B19: the reference states the limits (§3.10).
- **Q4** "สอง PR (แนะนำ)" ("two pull requests"), on 6.7c, the fixes' own
  not counted: 6.7c, the runner of code blocks with the command and
  `nova.toml` references; 6.7c2, the language reference with its coverage
  and grammar tests.

**From 6.7c0's brainstorm, 2026-12-25:**
- **P1** "panic พร้อมข้อความ (แนะนำ)" ("a panic, with a message"), on how a
  division by zero stops: `nova: panic: divide by zero` on every backend,
  which `@test(should_panic)` accepts; `MIN / -1` panics too; `MIN % -1` is
  0; this reverses ADR 0008 §2 (§3.1).
- **P2** "ปฏิเสธใน 6.7c0 (แนะนำ)" ("refuse it in 6.7c0"), on `self` (B9): not
  first, twice, and `self: T`, whose type is ignored (§3.5).
- **P3** "ขยาย E0403 (แนะนำ)" ("widen E0403"), on B8's code (§3.4).
- **P4** "ปฏิเสธทั้งหมดนี้ (แนะนำ)" ("refuse all of these"), on the rest: `0b12`
  and numbers run into words, `1e400`, `pub import`, `impl`, `module` and
  `extern`, `\u{+41}`, a lone CR, `fn f<>()`; while `let self`, `module
  any::thing` and what `nova check` reaches are stated in the reference as
  they are (§3.8, §3.10).

**From this spec's review, 2026-12-25,** three questions asked by themselves,
since each refuses a program that works today, and the approval:
- **R11** "ปฏิเสธ (แนะนำ)" ("refuse"), on `fn a()` beside `fn a(self)` in one
  `impl` (§3.4).
- **R9** "ปฏิเสธด้วย (แนะนำ)" ("refuse it too"), on a documentation example
  whose `main` returns a value, which undoes a choice of ADR 0035's (§3.3).
- **R12** "ปฏิเสธทุกแบบ (แนะนำ)" ("refuse every form"), on `self` with a type
  written, the right type included, in methods alone; a parameter named
  `self` in a function that is not a method stays (§3.5).
- **The spec:** "อนุมัติ (แนะนำ)" ("approve"): this spec is committed on the
  local branch, then the prototype is made in both compilers, with the
  speed measured and the bootstrap checked; nothing is pushed yet.

**Made in this spec, each a recommendation, approved with it,** with its
alternatives and their costs.

- **R1. Names:** this spec,
  `docs/superpowers/specs/2026-12-25-phase-6-7c0-fixes-before-the-references-design.md`;
  the plan, the same name under `plans/`, without `-design`; ADR 0073,
  `fixes-before-the-references`; the labels Q, P and R. *Alternatives:*
  any; a slug that names the largest change, `integer-division-panics`
  (half of the record is not about it).
- **R2. The division checks in MIR, for every backend.** P1's option says
  "on every backend", and one place then gives one message, on WASM too.
  *Alternatives:* in each of four backends (four places to keep alike, N's
  a fifth); in MIR natively alone, WASM keeping `nova: trap: divide by
  zero` (nothing added to a WASM build, but two answers to one mistake, and
  not what P1 says); the release `.ll` alone with a bare trap (cheapest,
  silent; P1 decided against it).
- **R3. The words** "divide by zero", "remainder by zero" and "divide
  overflow". They are WebAssembly's engine's first two, which WASM's users
  see today. A panic's words are not promised. *Alternatives:* "attempt to
  divide by zero", as Rust's; the operands' values, as an index's panic
  shows (`MIN / -1` has one form, and a zero says itself).
- **R4. No check for a divisor written as a literal other than 0.** It
  keeps `n / 10` free on every backend, and MIR's dumps small.
  *Alternatives:* a check always (simplest; Cranelift and WASM have no
  optimizer that would drop it); looking through a constant to its literal
  too (six lines more a compiler; taken if §6 shows WASM's allocator
  needs it).
- **R5. `MIN % -1` and the shift's mask in the two `.ll` emitters alone,**
  where the undefined behaviour is. *Alternative:* in MIR (every backend
  then pays for what three do right already).
- **R6. The fixtures' trap is C's `abort`.** *Alternatives:* no fixture, the
  `TRAPPED` outcome held by a unit test of `classify` alone (the end to end
  path untested); a program that breaks the compiler's own rules (none is
  known, and it would be a bug to fix).
- **R7. The shim keeps its trap path,** tested by itself. *Alternative:*
  removing it (a compiler's bug would then show as an uncaught exception
  of JavaScript's).
- **R8. A `main` that returns a value is E0601 in MIR, its note saying
  `eprintln` and `exit(1)`; a constant named `main` is not found.**
  *Alternatives:* in the type checker (an error for a library's `main` too,
  and beside other errors; a third place beside E0601's two); a new code
  (E0601's title says "invalid `main`" already); a flag on
  `hir::Function` for constants (a field in both HIR dumps, for the same
  answer).
- **R9. A documentation example whose `main` returns a value is refused,**
  with E0601 at its line (§3.3): an example shows a program, and this one
  no longer is one. About 40 lines, S0's alone. The harness was designed to
  take it, so this undoes a decision of ADR 0035's. *Alternatives:* leave
  it passing (no code; `nova test --doc` would pass an example that a
  reader cannot compile); the check in the harness's text, by a `->` after
  `main()` (10 lines, by tokens, and wrong for `-> ()`).
- **R10. E0403's errors have one label and change nothing after them.**
  *Alternative:* a second label at the first declaration, as E0002 has
  (kinder; the older E0403s would want it too, about 40 lines more in the
  two compilers).
- **R11. `fn a()` beside `fn a(self)` in one `impl` is refused.** **It works
  today, and is no bug by itself;** refusing it breaks a program that does
  what it says. For: a trait refuses it, two `impl`s refuse it, and one rule
  is easier to state and to keep. After `1.0.0` it cannot be refused, while
  it could always be allowed again. *Alternative:* keep it, and compare
  methods by name and `self` together (two lines; the reference then says
  that one `impl` allows what a trait and two `impl`s do not).
- **R12. `self`'s three errors come from the parser, for methods alone,
  and refuse every written type, the right one included.** *Alternatives:*
  in the checker, as E0403 is (the tree goes further, into code that pairs
  parameters by position; no gain); allowing `self: R` where it is the
  method's type (the checker compares two types; one more way to write the
  same thing); the rules for every function (`fn f(self: Int)`, which works
  and which no decision names, would stop).
- **R13. An open range pattern is refused, not given its meaning.**
  *Alternative:* supporting it (several hundred lines in the two
  compilers, by the research's estimate; open as an addition).
- **R14. Every form of §3.7 is P0001, with the tree kept.** *Alternatives:*
  a code of its own (nothing a reader would look up apart from "a syntax
  error"); dropping the bad item (more errors after one mistake, and the
  editor's outline would lose it).
- **R15. `impl A<Int> for B` is refused by the parser.** *Alternative:* by
  the checker, with E0900 "generic traits" (truer words, and `nova fmt`
  still formats the file; the arguments must then be in the tree, both AST
  dumps and the resolver, about 80 lines more).
- **R16. `<>` is refused on every declaration,** not on `fn` alone, since
  one function reads them all. *Alternative:* `fn` alone (a rule with an
  exception nobody would guess).
- **R17. The numbers' words,** one error over the whole number, the number
  kept as a token; **and a large `Int` and a raw string's start given words
  that say what is wrong.** The last two are beyond P4, 10 to 15 lines in
  code that changes anyway. *Alternatives:* `1e400` as "unexpected character
  `1`", as a large `Int` is today (no new words, and no fix said, which Q2
  asks for elsewhere); a warning (P4 says refuse).
- **R18. One lone CR error a file, outside string and character text; a
  comment ends at it.** *Alternatives:* one for each (a thousand errors for
  one wrong setting); in strings too (a string's text would depend on the
  file's line ends, but a program that holds one works today, and P4's
  option speaks of the lone CR that hides code); taking it as a line's end
  everywhere (P4 says refuse).
- **R19. `pub`'s four messages,** at the `pub`. *Alternative:* one message
  for all (shorter; only the first three words would say what to do).
- **R20. No quick fix.** The parser's and lexer's errors have no way to
  carry one (`crates/nova-parser/src/error.rs:9-55`), and for a name twice
  the compiler cannot know which to rename. *Alternative:* fixes on parse
  errors (a new field in `ParseError`, both dumps and the language server:
  a change of its own).
- **R21. The cost is measured by executed instructions first, time
  second,** with the stops of §6. *Alternatives:* time alone (the
  research's machine could not see a difference under a third); no stop
  (the user learns of a cost at the merge).
- **R22. One pull request of eleven commits, no draft.** *Alternatives:* the
  arithmetic apart from the front end (each half reviewable alone, two
  rounds of CI and of the user's word; they share the ADR and nothing
  else); a draft first for Windows' `abort` (one more CI round for one
  fixture).
- **R23. Two fresh reviewers,** the back half and the front half of the
  compilers (§5.4). *Alternative:* one, as for 6.7b2 (about 1,500 lines in
  two languages and four places is more than one reading holds well).
- **R24. `docs/stability.md` unchanged; the refusals under Changed, the
  release build's arithmetic under Fixed.** *Alternative:* all under Fixed
  (they were bugs, but a user whose program stops building looks under
  Changed).

## 12. Gate

6.7c0 is done when its pull request is merged by rebase on the user's word,
CI green on it and on `main`'s merged commit, and:
- **Q1 and P1:** every program of §2.1 gives one answer under `nova run`,
  `nova build`, `nova build --release` by S0 and by N, and `--target wasm`;
  the three panics say what they are; `@test(should_panic)` accepts a
  division by zero, and a hard trap is still `TRAPPED`;
- **Q2 and P3:** `main` with a value, a name twice in each list of §3.4, a
  range pattern with one end and the nine forms of §3.7 are refused by both
  compilers, each message saying what to write;
- **P2 and P4:** the three of `self` and each program of §3.8 are refused by
  both;
- **both compilers agree** on every new case, and S1 == S2 == S3;
- **what §3.10 keeps** still compiles, and nothing in `std/`, `selfhost/`,
  `examples/` or the documentation needed a change;
- **the cost** is within §6's stops, or the user has accepted it;
- **each mutant of §5.3** was caught, or is recorded with its reason;
- **CI is green on three systems:** Test, Clippy with rustdoc, Selfhost,
  Installed nova; Playground and Browser; MSRV 1.78; Rustfmt and the
  package gate;
- **the pages, ADR 0073 and §8's notes** are merged, and the CHANGELOG says
  for every refusal what to write instead.

6.7c then starts, on the user's word: its references state one arithmetic,
one `main` and a grammar the parser holds to. Gate item 3's references
(`docs/phase-6-plan.md:54-58`) are 6.7c's and 6.7c2's.

## Amendment (2026-12-31)

What the prototype (local, from 2026-12-25 to 2026-12-29) found where this
spec is wrong, incomplete or departed from, section by section, and one
section it did not have, "What never returns", which the user asked for on
2026-12-26. The text above stays as the user approved it. The plan,
`docs/superpowers/plans/2026-12-25-phase-6-7c0-fixes-before-the-references.md`,
carries each item out; ADR 0073 has the reasons, the rejected alternatives
and the figures. Every figure is local, from one Linux machine with four
CPUs; "before" is `f42ebda2`.

1. **LLVM does not always drop a shift's `and`** (§3.2, marked there as
   general knowledge). It does where the amount can be any value. In a loop
   that it unrolls on x86-64, where it knows the amount's low bits, it keeps
   a smaller mask, one instruction. An amount written as a literal costs
   nothing, so §6's stop is not touched.
2. **The documentation examples' check is in another place** (§3.3). By the
   time `build_test_program_with` runs, every `main` but the first example's
   has been renamed, so only the first would be refused. The check is
   `doc_mains_that_return`, in the driver's `FrontendContext::check`, just
   before that renaming.
3. **`main` has two forms §3.3 does not name.** `async fn main() ->
   Future<()>` is E0601, with the note on `eprintln` and `exit(1)`.
   `component main()` is E0601 with a note of its own, a third beside
   §3.3's two: give the component another name, and mount it from `fn
   main()`. For it `hir::Function` has a new field, `is_component`, in both
   compilers and in neither HIR dump.
4. **E0403's message does not say what to write** (§12, "each message saying
   what to write"). §3.4 gives its words, "no note and no fix", and they are
   those: its page and the CHANGELOG say what to write. **And `_` twice can be
   E0403** (§3.4, "`_` is never a duplicate"). That holds for parameters and
   in a pattern, where `_` binds nothing. As a field or an `impl`'s method `_`
   is a name like any other, which `r._` reads, so twice there is E0403, as it
   was for a generic parameter.
5. **A file with a P0001 does reach the checker in an editor** (§3.5, "does
   not reach the checker in any command"): the language server goes on. So
   a method's second `self`, the parser's error already, is left out of
   E0403's check.
6. **A negative upper end has a message of its own** (§3.6, one message for
   whatever follows the `..`). "Write `1..=9`" does not help whoever wrote
   `1..-1`. At the `-` it is P0001: "a pattern has no negative numbers: use
   a guard, such as `n if n >= -5 && n <= -1`". In a `match` and in a `let`
   it is the one error; `let 1..-1 = n` gave no syntax error before, and
   `nova fmt` split it in two. `for 1..-1 in xs` gives it and then, as
   before, errors for what follows the loop. The other forms §3.6 lists keep
   its words, but its rule, "a literal is followed by `..` or `..=`", is too
   wide: it holds for an integer, and for a character before `..=` alone. As
   in the grammar, a character before `..`, and a `Float` or a string before
   either, begins no range, so `'a'..`, `'a'..'c'` and `'a'..-1` in a `match`
   are "expected `=>` (in match arm), found `..`", as before.
7. **One mistake, one error, needs more than §3.7 designs.** The parser gives
   no second "expected ..." error at a token where it has said that a `>`, a
   `)`, a trait, a type or a name is missing (forms 1 to 5 and 7), or at item
   6's `-`. `1..N` in a `match` keeps the two errors that §3.6 gives it. The
   count of open lists (form 6) starts again at 0 inside `(...)`, `[...]` and
   the parameters of a `fn(...)` type. An `impl` left out of the tree (form 9)
   no longer makes the parser skip what follows. Text left after the place is
   still read and can give more: `Vec::<Int>::new()` has the two errors it had
   beside the new one. A `>>` after an expression's `as` may be a shift, so
   there it closes no list alone: `x as Int < b >> 1` is a comparison with a
   shift, refused only for its `as` (E0900). Form 8's message names the trait
   and the type as they are written, and a type that is not a plain name is `…`
   in it: "write `impl A for …`". §3.7's last sentence, that `nova fmt`
   silently rewrote each of these files, holds for `impl [A] for B` only with
   no closing `}`, when the `impl` was dropped; a closed one was refused
   already, at its `}`. Mended beside them: `Vec<Vec<Int>>?`, whose `?` went to
   the inner list, so that `nova fmt` wrote another type.
8. **Five points on numbers and carriage returns** (§3.8). `1.0e1_0` is an
   invalid number: `_` is one of a number's digits only before the exponent.
   The number that stays a token has the value of what came before the word, or
   the largest `Int`, or infinity. After a `.` the parser does give a second
   error, where §3.8 has none: `t.5x` gives its words on a tuple index too. A
   lone carriage return in a block comment counts too. And a diagnostic of
   S0's that shows a line holding one draws it as a space, where it sent a
   terminal back over the line. That is S0's renderer alone, one more beside
   §3.11's list and outside §1's "each change in both": N shows no line of
   the source.
9. **Five pages change, not four** (§1, §3.9). E0020's says that guarded
   arms alone cover nothing. `nova-spec/12-TYPESYSTEM.md` has notes in
   §4.3, §4.5 and §6.2 beside the one in §8.
10. **N changes in eleven files more** (§3.11). For what never returns:
    `infer.nova`, `lower.nova`, `typeck_body.nova`, `typeck_call.nova`,
    `typeck_expr.nova` and `typeck_method.nova`. For the parser's errors:
    `parse_expr.nova` and `parse_stmt.nova`. For a name twice in a `for`'s
    pattern: `typeck_for.nova`; in a `let`'s, `typeck_body.nova` again. For
    `component main()`'s note: `hir.nova` and `splice.nova`, and
    `typeck_body.nova` again.
11. **Two departures more** (§3.12). ADR 0005's reason for scanning every
    parameter for `self`, that the parser accepts a misplaced one, no longer
    holds; the scan stays. And what never returns, below, is no part of
    §3's design.
12. **More tests than §4 and §5 estimate.** The suite grows by 85 tests
    (§4: about 30), to 3,111 passed and 9 ignored in the same 121 binaries
    and doc-test sets, with one IPv6 test that fails on this machine alone,
    before too; the differential by 69 cases (§4: about 55); N's own tests
    from 124 to 156. Nine more golden programs change two counts in
    `crates/nova-driver/tests/index_complete.rs`, which §5 does not name.
13. **The differential's limit on a child is 300 s, where it was 120 s**
    (`CHILD_LIMIT` in `crates/nova-cli/tests/selfhost.rs`; no section names
    it), by the user's word of 2026-12-26: "ขยาย CHILD_LIMIT เป็น 300
    วินาทีได้เลย" ("go ahead and extend `CHILD_LIMIT` to 300 seconds"). The
    HIR dumps' test took longer than 120 s on the prototype's machine, where
    N as it was before comes near that too; no dump differed (ADR 0073 §12).
14. **§5.3's rows marked "both" were not all run in both.** Of the 24, nine
    were run with the check removed from both compilers at once: 1 to 4, 6,
    8 to 10 and 12. The other 15 were run in S0 alone and in N alone: 5, 11
    and 15 to 27, that is the literal rule dropped, `main`'s check, and the
    refusals of the checker, the parser and the lexer. S0's own tests catch
    each of them in S0 alone, so they would catch it in both. Every run of
    §5.3's 28 is caught; those of a lone carriage return accepted in a block
    comment (row 25), only since a test was added for it in each compiler.
    With those of the reviews' fixes and of what never returns there are 117
    mutants in 259 runs. Ten runs found a gap in the tests, each now closed
    by a test. Two mutants are not caught, and change nothing that can be
    seen (ADR 0073 §14).
15. **§6's results, in short;** ADR 0073 §13 has them all. Nothing in `std/`,
    `examples/`, `selfhost/` or `docs/` had to change for a refusal, and the
    programs of §2.1 give one answer on every route. N executes 0.22% more
    instructions to check its own source (the stop is 3%). Loops whose
    divisor or amount is a literal compile to the same bytes. Hello world on
    WASM is 5.3 KB gzipped (the stop is 8), so the literal rule does not look
    through a constant (R4). Size alone decided that: the WASM suite's time,
    which §9 risk 8 says §6 measures, is not in §6's list and was not
    compared. A loop of nothing but remainders by a variable, the worst case,
    executes 23% more.

    **One stop was reached:** "the lexer is over 5% slower", by the measure
    §6 item 7 names: `cargo bench -p nova-lexer` is 46% to 59% slower. The
    user, on 2026-12-29: "ยอมรับ และบันทึกเหตุผล (แนะนำ)" ("accept it, and
    record the reason"). The reason: S0's lexer takes 2% to 3% longer on real
    files, which is under 5%, and is what decides. The benchmark lexes a Rust
    text that gives a hundred errors, in a loop whose time is as much the
    allocator's as the lexer's: the old lexer alone goes from 262 to 377 µs
    by where the heap's blocks lie. No code changes for it, and the
    benchmark goes to the backlog.
16. **The cut is twelve tasks, and the review's halves follow it** (§5.4, §7,
    R22, R23). One reader has the parsers, the lexers, `main` and names twice,
    the other the arithmetic, what never returns, guarded arms and the
    records; each reads S0 against N. It is still one pull request, by the
    user's word of 2026-12-29, given with item 17's size: "PR เดียว แยก commit
    (แนะนำ)" ("one pull request, separate commits"). Each task is a commit
    that is green by itself. In place of §7's items 3 to 10:
    1. `test: the differential's children may run for 300 seconds` (item
       13);
    2. `fix: integer division by zero panics on every backend` (§3.1);
    3. `fix: a shift's amount is taken modulo 64 in a release build`
       (§3.2);
    4. `main returns nothing, and is not a constant (E0601)` (§3.3, with
       the documentation tests, `component main()`'s note and the page);
    5. `A name declared twice in one list is E0403` (§3.4, with its page);
    6. `The parser refuses malformed text and half-open ranges` (§3.6,
       §3.7, `<>`, the negative end, `>>` after `as`, `Vec<Vec<Int>>?`,
       with P0001's page);
    7. `self comes first, once and untyped, and pub goes where it means
       something` (§3.5, §3.8's `pub`);
    8. `The lexer refuses a number run into a word, one too large, and a
       lone CR` (§3.8, with the CR drawn as a space and L0001's page);
    9. `fix: an operation or a call with an operand that never returns`
       (below: what MIR leaves out);
    10. `fix: a value whose type is not yet known is a value` (below: the
        rule of `!`, and patterns against what never returns);
    11. `fix: guarded arms alone cover no value (E0020)` (below, with
        E0020's page);
    12. `docs: ADR 0073, and the notes for 6.7c0` (§8).

    They are made in this order, in place of "Tasks 3 to 9 do not need one
    another": task 3 extends task 2's golden program, 6 and 7 both add to
    P0001's page, and 2, 9 and 10 each move the counts of
    `index_complete.rs`.

    This spec and the plan come before them, and the review's fixes after:
    fifteen commits, where R22 has eleven. The bootstrap runs after task 8,
    after task 11, and again after the review's fixes.
17. **The size is four to five times the estimate** (§3.12 item 5, §7: 1,400
    to 1,700 lines in all). The code, tests and pages alone, with no
    records, add 6,949 lines and remove 732: S0's sources, with their unit
    tests, 1,828 added, N's 768, the pages 79, and the other tests, the
    cases and the golden programs 4,274, for which §7 has 400 to 600.
18. **The records say more** (§8, and §3.1 on traps). The CHANGELOG also has
    the refusals of the section below, and under Fixed the values that were
    lost, what broke a build, and the programs now accepted. The faults found
    and left are in ADR 0073 §10. One must be settled before 6.7c2 describes
    the order of evaluation: a local is read in place, not copied, so with `a`
    1, `a + { a = 5; a }` is 10. By the same fault a guard that assigns the
    local being matched can leave a `match` with no arm to run: `match o {
    Some(v) => 1, None if { o = Some(3); false } => 2, None => 3 }` on `None`
    dies of an illegal instruction in a native build, and in WebAssembly with
    `nova: trap: unreachable`. So §3.1's "No Nova program is known to reach"
    the shim's trap path does not hold. That path's test runs a module written
    by hand, whose `main` is `unreachable`, where §3.1 has it give `fail` an
    error.
19. **The gate has one point more** (§12): the program that opens the next
    section prints 4 under `nova run`, `nova build`, `nova build --release`
    and `--target wasm`, and both compilers refuse what that section says
    they refuse. "Or the user has accepted it" is met by item 15.

### What never returns

**Asked for by the user.** The prototype's reviews found that an operation
with an operand that never returns, `a * panic("no")`, broke a build, and
then the cause beneath it, older than this change, which could lose a value
with no message. The user, on 2026-12-26: "แก้ต้นเหตุใน 6.7c0 (แนะนำ)" ("mend
the cause in 6.7c0"). As the option read: the type inference is mended in
both compilers, with tests on every backend, in this pull request, which
grows by it, and this spec gets one more section. What MIR leaves out,
below, is not in that option: the operation was mended by the review, before
the answer, and the call in the commit that mended the cause.

**The fault.** `!` is the type of `panic("x")` and of `return`. A value
whose type was not yet known could be taken for one that never comes, and
what read it was compiled as code that is never reached:

```nova
fn main() {
    let mut prev = None
    let mut last = 0
    for x in [1, 4, 6].iter() {
        if prev.is_some() {
            last = match prev { Some(p) => p, None => panic("none") }
        }
        prev = Some(x)
    }
    println("${last}")
}
```

This printed 0 in every build; it prints 4. A `match` had the type `!` when
no arm had yet shown another type, though an arm gave a value; and a variable
of inference that met `!` first kept it for good. Other programs of the same
causes died of an illegal instruction, or did not build. A binding in a
pattern against `panic("x")` could lose a later value in the same way; that
the user's answer covers it was a reading of it, not a further word.

**The rule,** built alike in S0 and N (ADR 0073 §9 has it in full):
- a `match` is `!` only when every arm diverges. An arm that diverges has no
  part in the others' type, and the arms' order says nothing;
- `!` binds no variable. It marks one that is wholly unsolved, and the value
  that comes later gives that one its type;
- at the function's end a marked variable that nothing solved is `!`, and so
  is each unsolved part of what a marked one was solved to. A variable that
  `!` never met is E0011, as before;
- a pattern against what never returns takes it for a value of the
  pattern's own type. No arm is missed, since there is no value;
- a closure literal that never returns, with no return type of its own,
  bound by a `let` with no `mut` and no type, stands where any type is
  wanted when it is called by its name, as before. Any other has one type;
- MIR leaves out a binary operation with an operand that never returns, and
  a call with such an argument;
- **a `match` whose arms all have guards is E0020,** also when the value's
  type is a type parameter or is not yet known. One arm with no guard
  covers such a value, since its pattern can only be `_`, a name or an
  or-pattern of these. A `match` on `panic("x")` itself needs no arm.

**Refused now,** where `nova check` accepted it; ADR 0073 §9 has the table,
with each code and what to write:
- a closure that never returns, used at two types otherwise than by calls
  by its `let`'s name (E0010);
- a holder that only `!` had met, used at two types (E0010);
- a branch, an operator or a missing arm that does not fit a value whose
  type comes later (E0010, E0020, E0022). It was refused already once the
  type was written; the error was hidden;
- arithmetic or a comparison whose every operand is such a value, `p * p`,
  `p == p` or `-p`, where the type that comes is not `Int` but has the
  operator (E0010). An operand that nothing has given a type is an `Int`, a
  rule older than this change. Nothing is wrong in the program, and it is
  accepted once the type is written. `nova check` accepted it before; what
  ran it did not build, and in a function that nothing calls it did no harm;
- what a pattern binds in what never returns, used at two types, or used
  where its type must be known; and two patterns of different types against
  it, `Some(v)` and `3` (E0010, E0011, E0013 and others);
- a `match` or a `let` that misses values, on such a binding or on a value
  that only `!` met, once a pattern gives it a type (E0020, E0022);
- a `match` of guarded arms alone (E0020).

**The user's decisions on them:**
- 2026-12-28, "ยอมให้ปฏิเสธ (แนะนำ)" ("let them be refused"): a closure that
  never returns, used at two types through `let mut`, a copy, an array or
  two arguments. It ran, with nothing wrong in it. `let die = |m| panic(m)`
  and `fn die<T>(m: String) -> T { panic(m) }` still work.
- 2026-12-28, "แก้ใน 6.7c0 (แนะนำ)" ("mend it in 6.7c0"): a `match` of
  guarded arms alone on a value whose type is a type parameter or is not yet
  known. When every guard was false, a native build died of an illegal
  instruction, with no message. It is E0020.
- 2026-12-29, "ยอมให้ปฏิเสธทั้งสองแบบ (แนะนำ)" ("let both kinds be refused"):
  the same closure through a tuple, a `Some`, a block or an `if`; and a
  `Vec`, an `Option` or a `Result` that only `panic(..)` was put in, used at
  two types. Both ran.
- 2027-01-01, at the finished change's review, "ให้ปฏิเสธ และบันทึกให้ตรง
  (แนะนำ)" ("refuse them, and record it as it is"): `p * p`, `p == p` and `-p`
  over a value that is found later to be no `Int`.

The other refusals follow from the rule, and were not asked about singly.

**Accepted now,** where it was refused: an empty value put where only `!`
had been, `o = Some(panic("x"))` and then `o = Some(None)`; a `match` with an
arm that diverges whose result gets its type later, or never; `let (a, b) =
panic("x")`; and a closure that only panics, in a `let mut`, given another
body later.

**Left as it is:**
- a call's result that is itself a type parameter with a bound falls to `!`
  beside an arm that diverges: E0013 at the callee's declaration, not at
  the `match`, and no error where nothing calls the function. A type written
  on the result mends it; mending the rule takes 25 to 35 lines a compiler;
- guarded arms alone on a value found to be `!` only at the function's end
  are E0020, though it has no value;
- a unary operator, an index, the value indexed, an array's length and a
  callee that never return still break a native build (ADR 0073 §10).

**Tests:** five golden programs, run natively, with `--release` and as WASM,
`match_before_its_type_is_known`, `never_before_a_value`,
`operands_that_never_return`, and two that must panic, `operand_that_panics`
and `argument_that_panics`; S0's units, most of them in
`crates/nova-typeck/src/check/never_tests.rs`, and N's own for the same
rules; six cases of the differential, five under `cases/check/` and one
under `cases/mir/`; and 38 of item 14's mutants, in 93 runs. In the
prototype alone, programs made at random put `!` where a value's type comes
later, and their values were worked out beforehand (ADR 0073 §13).
