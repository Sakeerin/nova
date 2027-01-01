# ADR 0073 — Fixes before the references

## Status

Accepted (2027-01-01). Branch `claude/loving-archimedes-frtf5q-67c0`
(`docs/superpowers/specs/2026-12-25-phase-6-7c0-fixes-before-the-references-design.md`,
which the user approved on 2026-12-25 with R1 to R24, as drafted; plan
`docs/superpowers/plans/2026-12-25-phase-6-7c0-fixes-before-the-references.md`),
from `main` at `f42ebda2`, where 6.7b2 is merged (ADR 0072,
Sakeerin/nova#169). It mends, before the language reference is written,
what the reference could not have described honestly. There is no draft
pull request, by the spec's R22; the figures here are local, measured in
the prototype on one Linux machine from 2026-12-25 to 2026-12-29, and
name no CI run of this pull request: CI's figures come with the pull
request (§13). It names `main`'s commits only.

"S0" is the Rust compiler under `crates/`, "N" the Nova compiler under
`selfhost/`; `MIN` is the smallest `Int`, -9223372036854775808. "B1" and
the like are the numbers the research for the references gave the
behaviours it found.

The user's decisions, quoted in the user's words, as the spec's §11
quotes them; each option's name ends "(แนะนำ)", "recommended", and the
words after it say what the option read:
- **From 6.7c's first brainstorm, 2026-12-24:** **Q1** "แก้ก่อนเขียน reference (แนะนำ)"
  ("fix them before writing the reference"), on division by zero (B1)
  and a shift past 63 bits (B2) in a release build, in both compilers and
  in a small pull request of its own (§1, §2). **Q2** "ให้เป็น error ก่อน 1.0 (แนะนำ)"
  ("make them errors before 1.0"), on `main` returning a value (B4),
  names twice (B8), open range patterns (B16) and malformed text (B17)
  (§3, §4, §6, §7). **Q3** "บันทึกไว้ใน backlog (แนะนำ)" ("record them in
  the backlog"), on B3, B15 and B19: the reference states the limits
  (§10). **Q4** "สอง PR (แนะนำ)" ("two pull requests"), on 6.7c, the
  fixes' own not counted: 6.7c, the command and `nova.toml` references,
  and 6.7c2, the language reference.
- **From 6.7c0's brainstorm, 2026-12-25:** **P1** "panic พร้อมข้อความ (แนะนำ)"
  ("a panic, with a message"), on how a division by zero stops, on every
  backend, which `@test(should_panic)` accepts; `MIN / -1` panics too,
  and `MIN % -1` is 0 (§1). **P2** "ปฏิเสธใน 6.7c0 (แนะนำ)" ("refuse it in
  6.7c0"), on `self` not first, twice, or with a type (B9) (§5). **P3**
  "ขยาย E0403 (แนะนำ)" ("widen E0403"), on B8's code (§4). **P4**
  "ปฏิเสธทั้งหมดนี้ (แนะนำ)" ("refuse all of these"), on numbers run into
  words, `1e400`, `pub` where it does nothing, `\u{+41}`, a lone carriage
  return and `fn f<>()` (§8), while `let self`, `module any::thing` and
  what `nova check` reads are stated in the reference as they are (§10).
- **From the spec's review, 2026-12-25,** three questions asked by
  themselves, since each refuses a program that works today: **R11**
  "ปฏิเสธ (แนะนำ)" ("refuse"), on `fn a()` beside `fn a(self)` in one
  `impl` (§4); **R9** "ปฏิเสธด้วย (แนะนำ)" ("refuse it too"), on a
  documentation example whose `main` returns a value (§3); **R12**
  "ปฏิเสธทุกแบบ (แนะนำ)" ("refuse every form"), on a method's `self` with a
  type written, the right one included (§5). And the spec: "อนุมัติ (แนะนำ)"
  ("approve").
- **During the prototype, 2026-12-26:** "ขยาย CHILD_LIMIT เป็น 300 วินาทีได้เลย"
  ("go ahead and extend `CHILD_LIMIT` to 300 seconds") (§12).
- **From the prototype's reviews,** three questions (§9): the first and the
  third on faults older than this change, the second on programs that ran
  right and that the first's mend refuses. **2026-12-26:** "แก้ต้นเหตุใน 6.7c0
  (แนะนำ)" ("mend the cause in 6.7c0"), on a `match` that had the type `!`
  though an arm gives a value: the type inference mended in both
  compilers, with tests on every backend, in this pull request, which
  grows by it, and with one more section in the spec. **2026-12-28:**
  "ยอมให้ปฏิเสธ (แนะนำ)" ("let them be refused"), on a closure that never
  returns, used at two types through `let mut`, a copy, an array or two
  arguments, which ran and is now E0010; `let die = |m| panic(m)` and `fn
  die<T>(m: String) -> T { panic(m) }` still work. **2026-12-28:**
  "แก้ใน 6.7c0 (แนะนำ)" ("mend it in 6.7c0"), on a `match` with guarded arms
  alone on a value whose type is a type parameter or is not yet known:
  E0020, where the program died of an illegal instruction.
- **After the records were read again, 2026-12-29,** two questions.
  "ยอมให้ปฏิเสธทั้งสองแบบ (แนะนำ)" ("let both kinds be refused"), on a closure
  that never returns, used at two types through a tuple, a `Some`, a block
  or an `if`, and on a `Vec`, an `Option` or a `Result` that only
  `panic(..)` was put in, used at two types: both ran, and are now E0010
  (§9). And "PR เดียว แยก commit (แนะนำ)" ("one pull request, separate
  commits"), on a change four to five times the size the spec estimated
  (§11).
- **On the prototype's figures, 2026-12-29:** "ยอมรับ และบันทึกเหตุผล (แนะนำ)"
  ("accept it, and record the reason"), on the spec's stop for a lexer
  over 5% slower, which its benchmark reached: the time to lex real files,
  2% to 3% longer, decides, and the benchmark, which measures another
  thing, goes to the backlog (§10, §13).
- **On the finished change's review, 2027-01-01:** "ให้ปฏิเสธ และบันทึกให้ตรง
  (แนะนำ)" ("refuse them, and record it as it is"), on `p * p`, `p == p`
  and `-p` over a value whose type is found later: the operand is taken
  for an `Int`, and what comes as a `Float` or a `String` is E0010 (§9).

That the first of the reviews' three covers a pattern against what never
returns too, whose value could be lost in the same way, was a reading of it
made while building, not a further word of the user's. The other refusals
of §9 follow from its rule, and were not asked about one by one.

The name 6.7c0, and its place before 6.7c and 6.7c2, were made while
planning and told to the user on 2026-12-24; they are not a choice of
the user's.

## Context

From `1.0.0` "a program that one 1.x release accepts is accepted by every
later 1.x release, and does what it did" (`docs/stability.md:10-11`). The
research for 6.7c's references found that Nova accepts programs a
reference could not describe honestly, and gives some of them another
answer in a release build. 6.7c0's own research then read both compilers
and ran 212 small programs on each: S0 and N accepted and refused the same
ones, with the same codes, so each fault was in both.

At `f42ebda2`:
- **`1 / 0`** stopped under `nova run` and `nova build` with an illegal
  instruction and no message, stopped in WebAssembly with the engine's
  words, and in `nova build --release` **went on, with a meaningless
  value,** where LLVM could see enough of it. `MIN / -1` and `7 % 0` were
  alike, but natively their signal was an arithmetic fault's, SIGFPE (136),
  not an illegal instruction's (132). `MIN % -1` was 0 everywhere but in a
  release build, where it could be wrong or stop.
- **`1 << 65`** was 2 everywhere but in a release build, which printed 1 or
  a number that looked like an address, new on each run.
- **`fn main() -> Result<(), String> { Err("disk full") }`** printed
  nothing and exited 0; `const main: Int = 3` was a whole program.
- **A name declared twice** in one list of parameters, fields, methods or
  pattern bindings was accepted, one of the two in silence out of reach.
- **`fn m(a: Int, self)`** swapped its two arguments in silence; `fn
  m(self, self)` passed `nova check` and broke code generation; the type
  in `self: String` was ignored.
- **`1.. =>`** was the pattern `1`, not "1 and up".
- **Nine forms of malformed text** were read as if they were whole, one of
  which dropped an `impl` and all the text to the next item.
- `0b12` was `0b1`, then `2`; `1e400` was infinite; a `//` comment hid all
  the code after it in a file whose lines end in a lone carriage return.
- **A value whose type was not yet known** could be taken for one that
  never comes, and lost: a loop that should print 4 printed 0, in every
  build (§9). The prototype's reviews found this one, not the research.

LLVM's `sdiv` and `srem` are undefined for a zero divisor and for `MIN`
by -1, and `shl` and `ashr` give poison for an amount past 63: that is
the one cause of the first two.

## Decision

Everything here is in S0 and in N alike, each change in both in one
commit (ADR 0056 §16), but for the documentation tests, the formatter,
the language server, the renderer and the playground, which are S0's
alone. No new error code: five pages of `docs/errors/` change, and the
codes stay 75.

### 1. An integer division never goes on (Q1, P1, R2 to R7)

For `/`, `%`, `/=` and `%=` on `Int`, on every backend:
- by zero: a panic, `divide by zero` or `remainder by zero`;
- `MIN / -1`: a panic, `divide overflow`;
- `MIN % -1`: 0, the mathematical remainder;
- anything else as before: `/` truncates toward zero, `%` takes the left
  operand's sign; `+`, `-`, `*` and unary `-` wrap; `Float` never panics.

**The checks are in MIR** (R2): `check_division`, called by
`lower_binary` between the operands and the operation, so one place in
each compiler gives one message on every backend. `/` has two branches:
`r == 0`, and `(l ^ MIN) | (r ^ -1) == 0`, which holds for `MIN / -1`
alone; `%` has the first. A divisor written as a literal other than 0 has
no check (R4), since a literal is never negative; `1 / 0` compiles, and
panics when it runs. The panic is `RtFunc::Panic`'s, by the `panic_if`
that `[x; n]`'s length checks use.

**`MIN % -1`** is right in Cranelift and in WebAssembly. LLVM's `srem` is
undefined there, so both `.ll` emitters give it a divisor of 1 when it is
-1, by a `select`, with no branch (R5).

**So a division by zero is a checked panic:** `nova: panic: divide by
zero` on standard error, and an abort's exit status, 134 on Unix and
under Node, where it was 132 or 136. `@test(should_panic)` accepts it,
with no change to how `nova test` classifies a result. A hard trap is
still `TRAPPED`; the fixtures that need one call C's `abort` (R6). The
WASM shim's trap path stays, for a compiler's bug, and has a test of its
own (R7).

*Rejected:* a check in each of four backends (four places to keep
alike); in MIR for native code alone, with WebAssembly's own trap kept
(two answers to one mistake); a bare trap in the release text (silent;
P1 decided against it); a check for every literal too (Cranelift and
WebAssembly have no optimizer that would drop it); Rust's words, "attempt
to divide by zero" (WebAssembly's users already knew the engine's).

### 2. A shift's amount is taken modulo 64 (Q1, R5)

As three of the four builds had it, a negative amount included: `1 << 65`
is 2, `1 << -1` is `MIN`. Both `.ll` emitters write `and i64 …, 63`
before `shl` and `ashr`; MIR, Cranelift and WebAssembly do not change.

### 3. `main` returns nothing (Q2, R8, R9)

**A `main` whose type is not `()` is E0601,** "`main` cannot return a
value", for an `async fn main` too, whose type is the one inside its
`Future`. One note says what to write: `eprintln` and `exit(1)` to report
a failure; for a `main` that returns a `Future` and is not `async`,
`async fn main()` and `.await`; for a `component main()`, whose view
nothing would show, another name, mounted from `fn main()`. It is given
where the E0601 for parameters and generics is, when there is no other
error.

**A constant named `main` is not the program** (R8): it is renamed out of
the way with the `main`s of other modules, so the search finds the
entry's `fn main` or says that there is none.

**A documentation example is a program** (R9): one whose `main` returns a
value is refused, at its line in the source file. This undoes ADR 0035's
"what `main` returns is dropped".

*Rejected:* the check in the type checker (an error for a library's
`main` too); a new code; a warning; giving the value a meaning now,
which stays possible in 1.x, since no program can rely on its being
dropped.

### 4. A name declared twice in one list is E0403 (Q2, P3, R10, R11)

E0403 widens from generic parameters and a trait's members to the
parameters of a function, a method, a component, an `extern` function and
a closure; a record's fields; an `impl`'s methods; and the names bound in
one pattern. One error for each later name, at that name, with no note
and no fix. The alternatives of an or-pattern each bind the same names,
so `(a, 1) | (1, a)` is right and `(a, a) | (a, a)` is two errors.

**The error changes nothing after it:** the checker goes on as it did,
with the last parameter and the first field, and a `match`, a `let` or a
`for` whose pattern has a name twice is still checked for what it misses
(E0020, E0021, E0022).

**`_`** is right any number of times among parameters and in a pattern,
where it binds nothing. As a field, a method or a generic parameter `_`
is a name like any other, which `r._` reads, so twice there is E0403.

**`fn a()` beside `fn a(self)` in one `impl` is refused** (R11), though
it worked and was no fault by itself: a trait refuses the pair already,
and so do two `impl`s (E0074).

*Rejected:* a new code; a second label at the first name (the older
E0403s would want it too).

### 5. `self` comes first, once, and has no type (P2, R12)

In a method, of an `impl` or a trait, P0001 at that `self`: "`self` comes
first: write it before the other parameters"; "a method has one `self`";
"`self` takes no type: it is always the type the method is for". A
function, a component, an `extern` function and a closure may still have a
parameter named `self`, a name like any other there. The tree keeps the
`self` as it was written, for an editor; a second `self` is the parser's
error alone, not E0403 too.

*Rejected:* the rule in the checker; `self: R` allowed where `R` is the
method's type; the rule for every function.

### 6. A range pattern has both its ends (Q2, R13)

`1..`, `1..=`, `'a'..=` and `1..N` are P0001, "a range pattern needs a
number or a character at both ends: write `1..=9`, or `n if n >= 1` for
no upper end"; `1.. =2`, with a space, is no longer read as `1..=2`. The
text left after the range is still read, so `1..N` and `1.. =2` in a
`match` give "expected `=>`" too.

**An upper end that starts with `-`,** `1..-1`, has one error of its own,
at the `-`, wherever the pattern stands: "a pattern has no negative
numbers: use a guard, such as `n if n >= -5 && n <= -1`". In a `match` it
was "expected `=>`", and in `let 1..-1 = n` the parser said nothing: it
read `let 1` and then `-1 = n`, and `nova fmt` wrote the file so. A lower
end that starts with `-` is refused as before, "expected pattern".

*Rejected:* giving a range with one end its meaning, several hundred
lines in the two compilers; it can still be added.

### 7. Malformed text is refused (Q2, R14 to R16)

Each P0001, the tree kept as it was and the parser going on from the same
token, so that most of these give one error. Text left after the place is
still read, and can give more: `Vec::<Int>::new()` has the two errors it
had beside the new one.

| Text | Message |
|---|---|
| `fn f<T(x: T)` | expected `>` (in type parameters), found … |
| `<T:>` | expected a trait (after `:`), found … |
| `<T: A +>` | expected a trait (after `+`), found … |
| `Int::`, `x::` | expected a name (after `::`), found … |
| `Int<>` | expected a type (in type arguments), found `>` |
| `x: Vec<Int>>` | this `>` closes no list of type arguments |
| `\| X(Int \| Y` | expected `)` (in variant fields), found … |
| `impl A<Int> for B` | a trait takes no type arguments: write `impl A for B` |
| `impl [A] for B` | expected a trait's name before `for` |
| `fn f<>()`, `record R<>` | expected identifier (in type parameter), found `>` |

`nova fmt` refuses each of these files, where it rewrote them in silence;
`impl Into<String> for Name`, which it formatted, is among them. Of
`impl [A] for B` that holds for one with no closing `}`, which it dropped;
a closed one was refused already, with an error at its `}`.

*Rejected:* a code of its own; dropping the item from the tree (more
errors after one mistake, and the editor's outline would lose it); the
trait's arguments refused by the checker (truer words, about 80 lines
more); `<>` refused on `fn` alone.

### 8. Numbers, escapes, carriage returns and `pub` (P4, R17 to R19)

- **A number run into a word,** a letter, a digit that is not one of its
  own or a `_` straight after it, is one L0001 over the whole run:
  `0b12`, `5i64`, `1.5e`, and `1.0e1_0`, since an exponent's digits take
  no `_`. **A number too large** for a `Float`, `1e400`, or for an `Int`
  says so over the whole number; the `Int`'s was "unexpected character
  `9`" (B5). The number stays a token, with the value of what came before
  the word, or the largest `Int` or infinity.
- **`\u{+41}`** is an invalid escape: the braces take hex digits alone.
- **A lone carriage return** outside a string's or a character's text is
  L0001, at the first in the file alone; `//` and `///` comments end at
  one, so the text after is read. One inside a `/* */` comment counts too.
  A raw string's broken start has words of its own.
- **`pub`** on an `import`, an `impl`, a `module` or an `extern` block is
  P0001 at the `pub`, each with its message.

*Rejected:* one error for each lone carriage return (a thousand for one
wrong setting); refusing one in a string too (a program that holds one
works today); one message for every `pub`; quick fixes, which the
parser's and the lexer's errors have no way to carry (R20).

### 9. What never returns, and a `match` of guarded arms alone

Outside the spec's design. The prototype's review found that an operation
with an operand that never returns broke a build, and a second review
found the cause beneath it, older than this change, which could lose a
value with no message.

**At `f42ebda2`** a value whose type was not yet known could be taken for
one that never comes. The checker gave a `match` the type `!`, that of
`panic("x")` and `return`, when no arm had yet shown another type, though
an arm gave a value; and a variable of inference that met `!` first kept
it for good. What read such a value was then compiled as code that is
never reached:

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

This printed 0 under `nova run`, under `nova build --release` and in
WebAssembly; it prints 4. Other programs of the same cause died of an
illegal instruction, `s = f(7)` with `let f = |v| match v { w => w }`
among them, or did not build. And a pattern with a variant against what
never returns, `match panic("x") { Some(v) => v, None => .. }`, gave `v`
the type that stands for an error already reported, so that a value put
later in the same place could be lost, silently under `--release`.

**The rule,** in both compilers:
- **A `match` is `!` only when every arm diverges.** An arm that diverges
  has no part in what the others' types must agree on. After the last
  arm, if any diverged, `!` meets the result once, so the order of the
  arms tells nothing.
- **`!` binds no variable.** One that is wholly unsolved when `!` meets it
  is marked, and the value that comes later gives it its type. One that
  was solved is not marked, nor are its parts: `[panic("x"), None]` is
  accepted, since `!` comes while the elements' type is unknown, and
  `[None, panic("x")]` is E0011, since it comes when that is an `Option`
  of something. An element of a tuple or an array, or an argument of a call
  through a value, that never returns is a new variable, marked. An `if`
  marks nothing.
- **At the function's end,** once all its types are known, a variable still
  unsolved that was marked, or that is a part of what a marked one was
  solved to, is `!`. One that `!` never met is E0011, as before.
- **A pattern against what never returns** takes it for a value of the
  pattern's own type: what it binds has the type of the value it later
  stands beside, or `!` when none comes. Whether the arms cover every
  value is still asked of `!`, which has none, so no arm is missed.
- **A closure literal** bound by a `let` with no `mut` and no type, that
  never returns, stands where any type is wanted at each call by its name,
  as before: `let die = |m| panic(m)`. So it is only when nothing gave it
  a return type: none is written on it, and no `return` in it is bare or
  gives a value. Any other closure has one type, and one with a return type
  written, `|x: Int| -> Int { panic("todo") }`, has that type.
- **MIR leaves out what cannot happen:** a binary operation with an operand
  that never returns, and a call, of a function, a method or a closure,
  with such an argument. What is left of the dead path has a temp of the
  result's type. A record's field and an annotated `let` whose value never
  returns are not read. So `a / panic("no")`, `g(a, panic("no"))` and `let
  n: Int = { println("b"); panic("no") }` run in every build, where each
  was an internal error under `nova run` at least.

Nothing is lost by the third rule: a value's own type would have solved
the variable, so at the function's end no value of such a type exists, and
whatever had asked for the type before then was refused, as a method or a
field is, or had given it one, as an operator does.

**Refused now,** where `nova check` accepted it:

| Program | Code | Write instead |
|---|---|---|
| a closure that never returns, used at two types in any way but calls by the name of a plain `let` that binds it: through `let mut`, a copy, an array, a tuple, a `Some`, a block or an `if`, or as arguments of two types | E0010 | a generic function, `fn die<T>(m: String) -> T { panic(m) }`, or calls by the name of a plain `let` |
| over a value whose type comes later, read by a `match` with an arm that never returns, such as `match prev { Some(p) => p, None => panic("none") }`: an `if` with no `else`, an outer `match` with a `()` arm, `else { "q" }` where it is an `Int`, `+ 1` where it is a `String` | E0010 | the value's type, `let mut prev: Option<Int> = None`, and what that type asks for, such as `Some(_) => ()` |
| a `match` with no arm, or one that misses values, or a `let` whose pattern misses some, on such a value | E0020, E0022 | the arms it misses, or a `match` for the `let` |
| two types for one binding of a pattern against what never returns, or two such patterns, `Some(v)` and `3` | E0010 | one type |
| two types for one holder that only `!` had met: `o = Some(5)` and `o = Some("s")` after `o = Some(panic("x"))`, or a vector that only `xs.push(panic("x"))` names a type for, given as a `Vec<Int>` and as a `Vec<String>` | E0010 | two values, each with its type |
| on such a binding, whose type nothing gives: `"${v}"`, `v.len()`, `for i in v`, `v.a`, `v?`, `v.await` | E0013, E0011, E0900, E0014, E0098, E0087 | the type of what is matched, `let r: Option<Int> = panic("x")` |
| a `match` or a `let` that misses values, on such a binding or on a value only `!` met, once a pattern gives it a type | E0020, E0022 | the arms it misses |
| a `match` of guarded arms alone, below | E0020 | a last arm with no guard |
| arithmetic or a comparison whose every operand is such a value as the second row's, `p * p`, `p + p`, `p == p`, `p < p` or `-p`, where the type that comes later is not `Int` but has the operator | E0010, at what gives the other type | the value's type, `let mut prev: Option<Float> = None` |

Those of the second and third rows `f42ebda2` refuses too, once the
value's type is written: the error was there, and hidden. The closure's
row is of programs that ran right, with nothing wrong in them, and the
user decided it, on 2026-12-28 and, for the other forms, on 2026-12-29.
Those of the fourth, the sixth and the seventh could run right only in
code that is never reached.

**The fifth row's could run right too,** also in code that is reached,
where no value of either type was read out of the holder. `f42ebda2` took
them only because `!` hid the holder's type. Without the line that puts
`panic("x")` in, `let xs = Vec::new()`, given to a function of a
`Vec<Int>` and to one of a `Vec<String>`, is E0010 there too. The user
decided this kind on 2026-12-29.

**The last row's have nothing wrong in them,** and are accepted once the
value's type is written. An operand that nothing has given a type is taken
for an `Int`, in both compilers and before this change: `|a, b| a * b` is
a function of two `Int`s. At `f42ebda2` the operand had the type `!`, so
`nova check` accepted such a program; but of nine, by `*`, `+`, `<`, `==`
and the unary `-`, none built, with `--release` or without, and the four
tried in WebAssembly did not start. Only in a function that nothing calls
did it do no harm, and there too it is refused now. The user let them be
refused on 2027-01-01.

**Accepted now,** where it was refused:
- an empty value, or a closure with a parameter nothing gives a type, put
  where only `!` had been: `o = Some(panic("x"))`, then `o = Some(None)`,
  `Some(Vec::new())` or `Some(|k| 1)`;
- a `match` with an arm that diverges and no arm that gives its result a
  type: one that gets it later, as in `let t: Int = match x { 0 => {
  return }, _ => make() }`, and one that nothing ever gives, as on `o`,
  a bare `None`, in `match o { Some(v) => v, None => panic("none") }`, or
  on `xs.pop()` of an empty `Vec::new()`;
- `let (a, b) = panic("x")`, and `for (a, b) in [panic("x")]`;
- a closure that only panics, given another body later: `let mut f = |x|
  panic("none")`, then `f = |x| x + 1`, whose result had been `!`.

**A limit, left.** A result that is itself the type parameter of a call,
where that parameter has a bound, falls to `!`: `match x { 0 => { return },
_ => make() }`, with `fn make<T: Mk>() -> T`, is E0013 at `make`'s
declaration and not at the `match`, and no error in a function that
nothing calls; both were E0011. A type written on the result mends it.

**A message may show** `?0`, or another number, for a type that is not
known where the message is made, in the place of `!`: "expected `String`,
found `(?0, Int)`" for `(panic("x"), 1)`.

**A `match` whose arms all have guards is E0020** (the user's second decision
of 2026-12-28), "non-exhaustive match: pattern `_` not covered", also when the
value's type is a type parameter or is not known where the `match` ends, as in
`fn f<T>(x: T, c: Bool) -> Int { match x { w if c => 1 } }`. It was accepted,
and when every guard was false the program died: of an illegal instruction,
with no message, in a native build, and in WebAssembly with `nova: trap:
unreachable`. The rule is exact but in one place. A literal, a range, a variant
and a tuple each give such a value a type, or are refused against a type
parameter, so the patterns left are `_`, a name and an or-pattern of these, and
one arm of them with no guard covers every value. The one place is a value
whose type falls to `!` only at the function's end, as `never.unwrap()` where
`never` was given nothing but `Some(panic("x"))`: guarded arms alone on it are
E0020, though it has no value. A `match` on `panic("x")` itself needs no arm.

*Rejected:* `!` meeting a `match`'s result at each arm that diverges (the
same arms would be accepted in one order and refused in the other, and a
type the author forgot would go unreported beside such an arm); never
letting a variable with a bound fall to `!` (it refuses calls in code that
is never reached, which run today), or a `match`'s result alone (25 to 35
lines a compiler, for the limit above alone).

### 10. What stays accepted, and what waits

**Stated in 6.7c2's reference as they are,** by P4 `self` as a name
outside a method, `module any::thing`, which does nothing, and what `nova
check` reads; and by the research comments that do not nest; `007` and
`1_`; `| X()` for a variant with no fields; `import a {b}`; two statements
on one line; a repeated bound, and `@test` twice.

**The backlog,** none of it changed here:
- **B3** (Q3): a private trait of one module can make another module's
  method call ambiguous. **B15:** `nova check` does not end on a program
  that calls a generic function that calls itself at an ever larger type.
  **B19:** a closure's parameter does not take its type from where the
  closure is passed.
- **An operand that never returns, in the places §9 leaves:** of a unary
  operator, `-panic("no")`; the value that is indexed, `panic("no")[0]`; as
  an index, `a[panic("no")]`; as an array's length, `[0; panic("no")]`; and
  as the callee, `let n: Int = panic("no")(1)`. Each passes `nova check` and
  fails with an internal error in a native build. In WebAssembly the first
  two run, and the other three run with `{ return 7 }` in the place of
  `panic("no")` and fail with `panic("no")`. All are older than this change.
- **A local is read in place, not copied, when an expression first names
  it.** With `a` 1, `a + { a = 5; a }` is 10, where left to right gives 6;
  and a guard that assigns the local being matched changes what the later
  arms read, so that `match o { Some(v) => 1, None if { o = Some(3); false
  } => 2, None => 3 }` on `None` finds no arm to run, and dies: of an
  illegal instruction in a native build, and in WebAssembly with `nova:
  trap: unreachable`. A `match` on an `Int` takes an arm that is not its
  value's, in silence. It is so on every backend, and of one cause. Which of
  the two readings is Nova's is to be decided before 6.7c2 describes the
  order of evaluation.
- **`for 1..-1 in xs`** gives more errors than the one at the `-`, for the
  statements after the loop and the `}` that ends the function, as it did.
- **`let v: Vec<Int>= e`,** with no space before the `=`, is refused with
  an error at the `<`: the `>=` is one token.
- **In an editor,** a method's body pairs its parameters with their types
  in order, and the signature has `self` first. So a `self` that is not
  first, or a second one with a parameter after it, can show an E0001, an
  E0010 or an E0014 beside the P0001; these are older than it. After a lone
  carriage return the language server counts no new line, where its protocol
  does: what follows can be marked on the wrong line until the file has LF
  or CRLF line ends. A
  second refused number in one `match` can show E0021, where the two keep
  one value, as `0b12` and `0b13` both keep 1.
- **After a `.`,** a number run into a word, `t.5x`, gives a second error
  from the parser.
- **`cargo bench -p nova-lexer`** lexes the lexer's own `lib.rs`, a Rust
  text that gives a hundred errors and changes with the lexer, in a loop
  whose time is as much the allocator's as the lexer's (§13).
- **A function with thousands of divisions by a variable** reaches
  WebAssembly's 50,000 locals (ADR 0039 item 9) sooner; only generated
  code has one.
- **Two blocks of `nova-spec`** that never parsed fail with other words
  now: the fifth of `12-TYPESYSTEM.md` and the fourth of
  `60-EXAMPLES.md`.

### 11. Departures and corrections

**From earlier records:**
1. **ADR 0008 §2 is reversed on one point:** a division by zero is a
   checked panic, not a trap (P1). Its classification stands.
2. **ADR 0039 item 8's example** of a trap, a division by zero, and its
   note on `MIN / -1` no longer hold.
3. **ADR 0035's** "what `main` returns is dropped": there is nothing to
   drop (R9).
4. **ADR 0005's** reason for scanning every parameter for `self`, that
   the parser accepts a misplaced one, no longer holds; the scan stays.
5. **6.7 is six pull requests,** where ADR 0071 §1 has four (Q4, and
   6.7c0).
6. **The size:** Q1's option says "a small pull request", and the spec
   estimated 1,400 to 1,700 lines.
   The code, tests and pages alone are four to five times that (§13); it
   stays one pull request, by the user's word of 2026-12-29.

**From the spec,** which the prototype corrected:
7. **The documentation examples' check** is not in
   `build_test_program_with`, as §3.3 has it: by then every `main` but the
   first example's has been renamed. It is `doc_mains_that_return`, in the
   driver's `FrontendContext::check`, just before that renaming.
8. **`async fn main() -> Future<()>`** is E0601, with the note on
   `eprintln` and `exit(1)`; the spec does not name it.
9. **`_` twice** as a field or an `impl`'s method is E0403, as it was for a
   generic parameter; the spec says "`_` is never a duplicate" (§4).
10. **`1.0e1_0` is an error;** the spec says of a number only that "`_` is
    one of its digits", which holds before an exponent.
11. **A lone carriage return in a block comment counts;** the spec names
    line comments and white space.
12. **What never returns, and guarded arms alone** (§9), are no part of the
    spec's design. An operation or a call with an operand or an argument
    that never returns is left out, by the review; the type checker's rule
    of `!` and E0020 are the user's decisions of 2026-12-26 and 2026-12-28.
13. **"LLVM drops the `and`"** of a shift by a run-time amount holds only
    where the amount can be any value: in a loop that it unrolls, where it
    knows the amount's low bits, it keeps a smaller mask, one instruction.
14. **One mistake, one error** needed more than the spec's design: an
    error for something missing is the one "expected …" error at its
    token, before or after.
15. **The language server checks a file that has a P0001,** which the
    spec's §3.5 overlooks: a method's second `self` is left out of E0403's
    check.
16. **A `>>` after an expression's `as`** may be a shift, so there it
    closes no list alone: `x as Int < b >> 1` is a comparison with a shift,
    refused only for its `as` (E0900). In an `if` or in brackets it was
    P0001 before.
17. **A negative upper end** of a range pattern has a message of its own
    (§6), where the spec's §3.6 has one message for whatever follows the
    `..`; "write `1..=9`" does not help whoever wrote `1..-1`.
18. **The pages and notes** are more than the spec's §3.9 lists: E0020's
    page says that guarded arms alone cover nothing, and
    `nova-spec/12-TYPESYSTEM.md` has notes in §4.3, §4.5 and §6.2.
19. **What N changes** is more than the spec's §3.11 lists. For §9:
    `infer.nova`, `lower.nova`, `typeck_body.nova`, `typeck_call.nova`,
    `typeck_expr.nova` and `typeck_method.nova`. For the parser's errors:
    `parse_expr.nova` and `parse_stmt.nova`. For a name twice in a `for`'s
    pattern: `typeck_for.nova`. For `component main()`'s note: `hir.nova`
    and `splice.nova`.

**Mended beyond the decisions:** the words for a large `Int` and for a
raw string's broken start (R17); the operations and the calls that §9
leaves out, which came before the user's word on their cause, and the
pattern against what never returns, by a reading of it; the words for a
negative upper end (§6); `Vec<Vec<Int>>?`, whose `?` went to the inner
list, so that `nova fmt` wrote another type; `component main()`'s own
note, a third beside the spec's two, for which `hir::Function` has a new
field, `is_component`, in both compilers and in neither HIR dump; and a
lone carriage return in a line that a diagnostic shows, now drawn as a
space, where it sent a terminal back over the line.

### 12. The differential's limit on a child process

`CHILD_LIMIT`, how long one process that `selfhost.rs` starts may run, is
300 s, where it was 120 s, by the user's word of 2026-12-26. The test of
the HIR dumps starts about ten processes at once, each of which checks
much of N; on the prototype's machine, with four CPUs and slower that day
than before, they took up to 105 s with N as it was at `f42ebda2`, and
often passed 120 s beside S0's own. No dump differed, and the count
of instructions has hardly moved (§13): the limit was near, not the change
slow. It is there to stop a compiler that loops forever, which 300 s does
too. ADRs 0051, 0056 and 0057 give 120 s as the limit of their day.

### 13. The figures

All local, on one Linux machine with four CPUs; CI's figures, Windows'
and macOS's among them, come with the pull request. "Before" is
`f42ebda2`.

**Instructions executed,** counted by `valgrind`, which the machine's
load does not move; two runs each, the mean given, but where said. Both
builds read the same text, N's source and std as at `f42ebda2`, so the
growth of N itself is not in these figures, nor in the times below:

| | before | after | |
|---|---|---|---|
| N, `--release`, checking its own source | 9,479,466,432 | 9,500,246,268 | +0.22% |
| N, `--release`, building it, to the `.ll` | 12,791,223,306 | 12,645,691,567 | -1.1% |
| N by `nova build`, unoptimised, checking its own source | 61,376,989,435 | 61,516,636,102 | +0.23% |
| `std/json`'s `parse`, 5,000 times | 270,614,593 | 270,576,175 | -0.01% |
| `std/http`'s request heads, six runs | 90,916,705 | 91,111,893 | +0.21% |
| a loop of `x % y` alone, in `gcd` | 96,189,699 | 118,526,308 | +23.2% |
| a loop of `i / d`, `d` fixed | 215,343,368 | 215,343,557 | level |
| a loop of `i % 1000003` | 305,343,600 | 305,343,586 | level |
| loops of `<<` and `>>`, by a variable, by a literal | 175,343,293, 130,343,594 | 175,343,081, 130,343,381 | level |
| S0's lexer, all of N's source | 108,662,311 | 111,090,235 | +2.2% |
| S0's lexer, all of std | 45,440,902 | 47,335,694 | +4.2% |
| N's lexer, all of N's source | 2,180,060,647 | 2,191,116,945 | +0.5% |
| N's lexer, all of std | 855,324,321 | 868,302,502 | +1.5% |

- Two runs of one build differ by up to 0.01% for N, 0.2% for `parse`
  and 2.1% for the request heads, whose maps are seeded anew each run.
  Why N builds in fewer instructions was not looked into.
- **`gcd`'s loop** is the worst case, nothing but remainders by a
  variable: three instructions more for each. No program in the
  repository has such a loop. Where the divisor does not change in the
  loop, LLVM moves the check out of it.
- **A loop whose divisor or amount is a literal** compiles to the same
  object file, byte for byte, for negative literals and for AArch64 too.
- **S0's lexer,** with the reading of the file taken off, executes 2.4%
  more on N's source and 4.8% more on std. The spec's stop of 5% is of
  time, which follows.

**Time,** before and after, nothing else running:
- **N, `--release`,** 20 runs of each build, interleaved, in seconds.
  Checking its own source, the minimum 1.297 and 1.323 (+2.0%), the median
  1.352 and 1.347 (-0.4%); building it, to the `.ll`, 1.827 and 1.755
  (-3.9%), 1.895 and 1.904 (+0.5%). One build against itself differs by
  1.6% and 0.4%, and by 0.4% and 0.5%. The whole build, with clang, ten runs
  of each: 12.829 and 12.832, 13.399 and 13.496 (+0.7%). No stop.
- **S0's lexer takes 2% to 3% longer** on real files, each lexed by a
  fresh process, as `nova` does. The median lap is 2.6% longer on std, in
  two series of 500 rounds, and 1.8% and 2.8% longer on N's source, in two
  of 250: about 0.2 ms, and 0.4 to 0.6. One build against itself differs
  by at most 0.6%.
- **Its benchmark is over the spec's stop of 5%,** and is accepted, on the
  user's word of 2026-12-29. `cargo bench -p nova-lexer`, both sides lexing
  the text of `f42ebda2`, gives 238 to 249 µs before and 355 to 388 µs
  after, 46% to 59% more in each of 13 pairs; an earlier three, on the
  same code, were level.
  - **It measures the allocator,** which gives the end of the heap back
    to the system after a lap, and takes it again in the next, or does
    not, by where the heap's blocks happen to lie. With one block of small
    allocations held before the loop, of ten sizes from none to 120,000
    bytes, the lexer as it was at `f42ebda2` takes from 262 to 377 µs a
    lap, and the new one from 316 to 382. At the three sizes where both
    take 97 to 100 page faults a lap, the old takes 333 to 342 µs and the
    new 331 to 338.
  - **Told to keep its memory,** the allocator costs neither a page fault,
    and the benchmark gives 254 and 251 µs before, 237 and 239 after, 5% to
    7% less. Fresh processes with the same setting still take 3.1% longer
    on std, 3.5% on N's source and 7.4% on the benchmark's text.
  - **The text is Rust,** and gives 103 errors before and 104 after, each
    now of 40 bytes for 20, since three kinds hold the number's text. N's
    source and std give none.
- **The loops,** 20 runs of each, the minimum: `gcd` 29.8 and 35.7 ms
  (+20%), `i / d` 38.6 and 38.6, the shifts by a variable 22.4 and 22.3.
  The request heads take 8.1 and 8.4 ms (+2.7%; +3.3% in 40 runs more),
  one build against itself 0.8%. The other twelve of the 16 programs,
  nine JSON and HTTP goldens among them, are the same bytes from both
  compilers.
- **HTTP,** by `docs/benchmarks/README.md`'s procedure, three runs of
  each, in requests a second: 49,521, 49,221 and 49,980 before, 50,055,
  49,375 and 50,161 after, with no error; the generator's own ceiling is
  342,642. Level: the two servers are the same bytes.

**Sizes,** in bytes, before and after:
- hello world for WASM, `app.wasm`: 4,120 to 4,516; with `app.js`, gzipped:
  5,124 to 5,332 (the gate is 30 KB, the spec's stop 8).
- the counter's `app.wasm`: 40,491 to 41,972.
- N's `.ll`: 13,046,383 to 13,212,082.
- N's binary, its new code in it: 7,651,248 to 7,669,048.
- the playground's module, `wasm-opt` not run: 2,381,223 to 2,392,627;
  gzipped, 736,257 to 741,226, against the 5,000,000 limit.

**The suite,** against 3,026 passed, 1 failed and 9 ignored in 121
binaries and doc-test sets at 6.7b2: 3,111, 1 and 9, in 121. The one
failure, on this machine alone, is an IPv6 test, red before too.
- `selfhost.rs`, the differential, counted by itself: 73 passed, 3
  ignored.
- The differential's cases, more than before: 69.
- N's own tests, 124 before: 156.

fmt, both Clippy commands, rustdoc under `-D warnings`, `nova fmt --check`
over `std`, `examples` and `selfhost`, Rust 1.78's check of the workspace,
and the playground for wasm32 with its Clippy and its Node test: clean.
`Cargo.lock` unchanged. The bootstrap holds: S1 == S2 == S3, byte for
byte, and S1 builds the golden suite.

**What never returns** (§9): programs were made at random that put `!`
where a value's type comes later, the values worked out beforehand. At the
last change to the rule, 341 functions gave those values, and of 2,100
others, none of a kind in §9's table, none that `f42ebda2` accepts is
refused.

**Every program in the repository** was checked, formatted and, where it
has a `main`, run, natively and as WASM, by the build before and the build
after, the documentation's blocks among them: 2,891 checked by both, 2,784
formatted, 969 run. What newly fails, or fails with other words, does so by
a rule above, and each is a test of the old behaviour or a block that never
parsed, but for one program that WebAssembly refuses before and after, now
with five errors fewer (§9). No source of `std/`, `examples/`, `selfhost/`
or `docs/` had to change for a refusal.

**The size,** lines added and removed from `f42ebda2`, before these
records and `docs/superpowers` aside:
- S0's sources, unit tests among them: 1,828 and 342.
- N's sources: 768 and 211.
- S0's other tests: 1,605 and 84.
- N's tests: 729 and 22.
- the differential's cases: 1,041 and 12.
- the golden programs: 899 and 23.
- the pages of `docs/errors/` and their index: 79 and 38.
- in all: 6,949 and 732.

### 14. The mutants

Each run in the prototype by a script that applies it, runs the checks
named, and restores the tree, clean after each. **117 mutants, in 259
runs:** 115 in S0 alone, 113 in N alone and 31 in both compilers at once,
which only a test of behaviour can catch. 255 are caught, each by a named
test; the other four, of two mutants, change nothing that can be seen.
- **The spec's §5.3,** its 28 in 63 forms, 132 runs, all caught. In one
  compiler, by the differential's dumps of the MIR, the HIR or the tree,
  and nearly always by that compiler's own tests; but the shim's, the
  playground's and the documentation tests', which S0 alone has, by their
  own tests. In both, by the panics' own tests, `int_arithmetic_edges`,
  `run_drives_an_async_main` for an `async fn main` and, for the `select`
  and the masks, `release_golden_suite`. Of the 24 rows the spec marks
  "both", 9 were run in both at once. The other 15, the literal rule
  dropped, `main`'s check and every refusal of the checker, the parser and
  the lexer, were not: S0's own tests catch each in S0 alone, so they would
  catch it in both.
- **The review's fixes and the parser's inner rules,** 16, 34 runs: an
  operand that never returns, E0403 beside a pattern's other errors, `>>`
  after `as`, `Vec<Vec<Int>>?`, one mistake for one error. 33 are caught.
- **What never returns, and guarded arms alone** (§9), 38, 93 runs: when a
  type falls to `!`, each place where a part of a value is met, a `match`'s
  arms, a closure, the calls left out, E0020. 90 are caught.

**The two not caught:**
- **A method's second `self` given E0403 too,** in N alone: every command
  of N stops at the parser's error before names are checked. In S0 the
  language server goes on, and its test catches it.
- **A trait method's call that does not ask whether its receiver never
  returns,** in S0, in N and in both: `!` has no such method, so the
  lowering has given E0013 and returned before the question. The question
  is redundant in both compilers, and stays.

**Ten runs found a gap,** each now closed by a test, with no change to a
compiler: a lone carriage return in a block comment, which every test had
beside another; the memory of an error given, kept after the parser goes
back; the fall to `!` made before the body meets the return type; a trait
method's call with an argument that never returns; and, in both compilers
at once, an array's repeat and a call through a value.

**Held by one kind of test:** in N, 21 of those caught are caught by the
differential alone, among them the division's checks. So the same fault
put into both compilers there is for S0's tests and the goldens to find.

### 15. The rule

An operation of Nova's has one result on every backend, and in every
build, or a panic that names it; a backend whose own operation is
undefined for a value is given one that is not. What the parser reads as
a program is whole: text it would have to guess at is refused, with an
error that says what to write. A name in one list means one thing. A type
that is not known is not `!`: only what cannot return is compiled as code
that is never reached, and a `match` whose arms all have guards is refused,
unless its value never comes. (One `match` can still find no arm: §10's
guard that assigns the local being matched.) A refusal is made in both
compilers in one commit, with a case for the differential, and the
CHANGELOG says what to write instead. The records name `main`'s commits
only, by 8 characters; no local path, no person's name or email, no model
identifier.

## Consequences

- **6.7c2's reference** says one thing about arithmetic and `main` for
  every backend, and its grammar is what the parser holds to.
- **Programs that built stop building,** each by a rule of §3 to §9 that
  the CHANGELOG names. Nova is at 0.x, where a minor release may
  (`docs/stability.md`, "Before 1.0.0").
- **§9 refuses programs that ran right,** beside those that lost a value:
  a closure that never returns, used at two types, for which a generic
  function is what to write; a holder that only `!` had met, used at two
  types, for which two values are; a branch of the wrong type over a value
  whose type is found later; and dead code that reads what a pattern binds
  in what never returns. It refuses `p * p`, `p == p` and `-p` too, where `p`
  is found later to be no `Int`; what ran them did not build. A type written
  on the value shows the error where it is, or mends it.
- **`@test(should_panic)` accepts a division by zero,** for good.
- **A division by a variable costs a compare and a branch,** beside a
  64-bit division. One by a literal other than 0 has no check; one by a
  negative literal, `x / -3`, has the checks, since its divisor is a `-`
  and a literal: LLVM folds them away, and Cranelift and WebAssembly keep
  them.
- **Free to come later,** each now an addition: a range pattern with one
  end, re-exports, type arguments on a trait, number suffixes, a `main`
  that returns a `Result`.
- **An editor shows P0001** on a path being typed, `Shape::`, beside the
  completions it offered before.
- **6.7c follows,** on the user's word, then 6.7c2.

## References

- Spec: `docs/superpowers/specs/2026-12-25-phase-6-7c0-fixes-before-the-references-design.md`
- Plan: `docs/superpowers/plans/2026-12-25-phase-6-7c0-fixes-before-the-references.md`
- `docs/phase-6-plan.md` §4's 6.7
- `crates/nova-mir/src/lower.rs` and `mono.rs`,
  `crates/nova-codegen-llvm/src/lib.rs`, `crates/nova-lexer/src/lib.rs`,
  `crates/nova-parser/src/grammar.rs`, `crates/nova-typeck/src/check.rs`
  and `infer.rs`, and their counterparts in `selfhost/src/`
- `docs/errors/E0020.md`, `E0403.md`, `E0601.md`, `L0001.md`, `P0001.md`
- `nova-spec/12-TYPESYSTEM.md` §4.3, §4.5 and §6.2
- `docs/stability.md`, `CONTRIBUTING.md` (the two compilers' rule)
- ADRs 0005, 0008, 0035 and 0039 (each amended here), 0056 §16, 0060 (the
  bootstrap), 0065 (the fixes before the freeze), 0071 §1 (6.7's pull
  requests)
