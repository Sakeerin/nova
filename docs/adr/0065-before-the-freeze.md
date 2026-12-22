# ADR 0065 — Before the freeze

## Status

Accepted (2026-12-04). Branch `claude/loving-archimedes-frtf5q-63`
(`docs/superpowers/specs/2026-12-01-phase-6-3-before-the-freeze-design.md`,
which the user approved on 2026-12-01 as drafted, with its dated
amendment of 2026-12-03, and its plan
`docs/superpowers/plans/2026-12-02-phase-6-3-before-the-freeze.md`),
written as 6.3's prototype was built, from `main` at `f9fba95e` (6.2,
#156). It carries out ADR 0062 decision 10's first four items, the
plan's P9 and P10 for them. There was no draft pull request, by the
spec's own recommendation; the figures here are local (§12), and name
no CI run of this pull request, as 6.2's records named none of theirs
(§13). It names `main`'s commits only.

The user's decisions of 2026-12-01, after "เริ่ม 6.3 ได้เลย" ("start
6.3"), quoted in the spec's §11; each option's name ends "(แนะนำ)",
"recommended", and the words after it say what was chosen:
- **D1** "@deprecated("note") บังคับ 1 string (แนะนำ)": exactly one
  string, required, no interpolation, in both ASTs and parsers (§1).
  **D2** "top-level + method (แนะนำ)": top-level items, inherent methods
  and trait methods, attributes opened inside impl and trait bodies (§1,
  §2). **D3** "error ใหม่ E0107 (แนะนำ)": a resolver error for a
  misplaced or malformed `@deprecated` (§2). **D4**
  "E0106, ทุกจุดใช้นอก module (แนะนำ)": the warning at each use outside
  the item's module, never inside std, not at an import (§3).
- **D5** "tag DEPRECATED + note ใน hover (แนะนำ)": E0106 tagged, the
  note on hover (§4). **D6**
  "หน้า doc มี "Deprecated: note", outline นำหน้าด้วย @deprecated (แนะนำ)":
  the page shows the note, the outline prefixes the line (§4). **D7**
  "ไม่ deprecate อะไร (แนะนำ)": std deprecates nothing (§5).
- **D8** "binding + method (+67 บรรทัด) (แนะนำ)": a trait impl's
  bindings and methods under its type-side line (§6). **D9**
  "ต่อท้าย " { ... }" (แนะนำ)": a provided method's line ends ` { ... }`
  (§6).
- **D10** "กรอง lookup ใน body ของ std + ลบ fallback (แนะนำ)": std's
  bodies see std's impls alone, the fallback gone (§7). **D11**
  "แก้ทั้งสาม backend (แนะนำ)": float `%` on all three backends (§8).
  **D12** "dlopen libm.so.6 บน Linux (แนะนำ)": the JIT opens libm on
  Linux, "Fixes #3" (§9).
- **D13** "PR เดียวตามแผน (แนะนำ)": one spec, prototype, plan and pull
  request. **D14** "แก้ให้ตรงของจริง (แนะนำ)": `docs/stability.md`'s
  bullet names the form and the code (§5).
- **The spec,** "อนุมัติตามร่าง (แนะนำ)", approved as drafted with its
  23 recommendations; ADR 0064's R1, "บันทึกใน ADR, ปิดใน 6.3 (แนะนำ)",
  put the outline's blind spots here.

The user's rulings of 2026-12-02 on the prototype's second part:
- **P1,** "เก็บตามที่ทำ + บันทึกใน ADR (แนะนำ)" ("keep what was built,
  and record it in the ADR", recommended): a float `%` beside a
  program's own `extern "C"` `fmod` of another signature is refused, a
  known limit (§8).
- **P2,** "PR เดียวต่อไป (แนะนำ)" ("one pull request still",
  recommended): D13 stands, though code and tests are 3,813 lines
  added against the spec's 1,500 to 2,900 (§11, §12).
- **P3,** "แก้ใน PR นี้ด้วย (แนะนำ)" ("fix it in this pull request too",
  recommended): the attribute's two parse errors that said "in in" say
  "in" once (§1).

The user's rulings of 2026-12-02 on the prototype's third part:
- **P4,** "เพิ่ม probe เทียบ check (แนะนำ)" ("add a probe that
  compares check", recommended): a test in `selfhost.rs` runs N's full
  `check` on every `std_bodies_*` case and compares it with S0's, seen
  failing first under each of N's two lookups that no test held (§7,
  §12).
- **P5,** "เก็บตัวกรอง + บันทึก ADR (แนะนำ)" ("keep the filters,
  and record it in the ADR", recommended): the filter stays at all seven
  of S0's sites and six of N's, as the spec has it, and the five mutants
  no command observes are recorded as equivalent (§12).

The prototype was built in three parts on one Linux machine: part 1 the
JIT's libm, float `%`, the impls fix and the outline (§6 to §9); part 2
the fmod corner, `@deprecated` in both compilers, the language server
and `nova doc`, and the stability page's bullet (§1 to §5, §8); part 3
P3's fix, the mutants, P4's check and these records.

## Context

The plan's P9 puts before the freeze what a later fix could bring only
as a break: an `@deprecated` attribute, the two S0 bugs ADR 0061 keeps,
and issue #3 (`docs/phase-6-plan.md:115-120`); its 6.3 entry asks them in
S0 and N with differential cases (`:529-548`). `docs/stability.md`
promised a deprecation warning that nothing could give, and named its
arrival "before `1.0.0`". ADR 0061 kept std's bodies seeing a program's
impls, worked around by the fallback, and float `%` failing (ADR 0061
`:391-393`). Issue #3, open since 2026-08-12: under `nova run` on Linux
an `extern "C"` call of `sqrt` was E0902, since glibc keeps libm's
functions in `libm.so.6`, which the `nova` process does not load. At
`f9fba95e` an attribute took identifiers only, at the top level only
(ADR 0008 §1); a float `%` type-checked and every backend refused it,
Cranelift and WASM as well as LLVM, which the records had not said; and
ADR 0064 §12 left the outline's two blind spots to 6.3.

## Decision

### 1. The attribute, its grammar, AST and members (D1, D2, P3)

**The grammar** is the master grammar's narrowed again: `attr_arg =
ident | STRING_LIT`, a plain or raw string with no `${…}`; `ident "="
literal` and other literals stay unbuilt, which is additive later.
**S0's AST** (`crates/nova-ast/src/item.rs:10-30`): `Attribute { name,
args: Vec<AttrArg>, span }`, `AttrArg::Ident` or `AttrArg::Str`, its
text with escapes read, spanned over its quotes; `deprecation(attrs)`,
the note of the first `@deprecated` whose one argument is a string,
read by the type checker, `nova doc` and the language server
(`:41-49`); `impl_type_name` (`:51-65`); `FunctionSig` gains `attrs`,
empty for an `extern` block's function. **N** has the same
(`selfhost/src/ast.nova:202-218`). The AST dumps print a string as
`Str:` and its quoted text, and a `FunctionSig`'s attributes.

**The parsers** (`crates/nova-parser/src/grammar.rs:690-801`;
`selfhost/src/parse_item.nova:62-156`) take an identifier or a string,
`StrStart`, its parts and `StrEnd`, or one `RawStr`. Two new P0001s: a
`${` inside the string, "an attribute's string cannot interpolate;
write the note as plain text", at the `${`, the string skipped to its
end and left out of the AST, the attribute kept; and any other token,
"expected identifier or string (in attribute arguments), found …". By
P3 the two older words a context doubled, "expected identifier (in in
attribute name)" and "expected `)` (in in attribute arguments)", say
"in" once, the contexts written as every other caller writes its own;
a unit test on each side and two AST cases hold them.

**Members** (D2): both parsers take docs and attributes interleaved
before a trait's and an impl's members (`grammar.rs:1232`, `:1337`;
`parse_item.nova:578`, `:679`), so a method, an `async` method, an
impl's const and a trait's required or provided method carry them, `pub`
after them. Before an associated type, which no AST node lets hold one,
P0001 "an attribute cannot go on an associated type" at the first `@`,
the member then parsed as usual (`grammar.rs:566-577`), never a silent
drop (ADR 0008). Attributes with nothing after them before a body's `}`
get the words a stray token gets there. Fields, variants and an
`extern` block's functions take docs only, as before. **The formatter**
(`crates/nova-fmt/src/print/item.rs:72-95`) prints a string from its
source text, escapes and a raw string as written; a member starts at
its first doc or attribute; its only rewrite is `@deprecated()` to
`@deprecated`. N has no formatter.

### 2. Where `@deprecated` goes, and E0107 (D2, D3)

`KNOWN_ATTRIBUTES` is `["test", "deprecated"]`
(`crates/nova-resolver/src/lib.rs:3354`; `selfhost/src/resolver.nova:1269`),
so E0082 lists both; its fix stays on a function. A member's attributes
are validated after the item's own, in source order
(`crates/nova-resolver/src/lib.rs:3554`, `:3574`): `@test` is E0083 ("a
method", "an associated const", "a trait method"), an unknown name
E0082 with no fix, and `@test` with a string argument E0085.

**It goes on** a public function (a component too), record, sum type,
trait or const; an inherent impl's method or associated function; a
trait's method, required or provided, as public as its trait. Each
`@deprecated` gets at most one **E0107**, an error, from the first rule
that applies (`deprecated_misuse`, `:3475-3537`;
`selfhost/src/resolver.nova:1342`):

| Rule | Words | Label |
|---|---|---|
| 1. It cannot go there: an impl block, an import, a module declaration, an extern block, an associated const, a method of a trait impl | "`@deprecated` cannot be applied to {kind}", with a note naming where it goes, and on a trait impl's method "deprecate the trait's method instead" | "cannot be deprecated", at its name |
| 2. A second one | "`{name}` is marked `@deprecated` twice" | "a second `@deprecated`" |
| 3. Not public | "`@deprecated` needs a public item, and `{name}` is not `pub`" (a trait's method: "the trait `{trait}`") | "not public" |
| 4. No note: `@deprecated`, `@deprecated()` | "`@deprecated` needs a note saying what to use instead", note "write `@deprecated(\"...\")`" | "no note" |
| 5. Not one string | "`@deprecated` takes one argument, a string" | "not a string" at the first identifier, else "a second argument" |
| 6. An empty note | "`@deprecated`'s note is empty" | "say what to use instead", at the string |

Rule 6's whitespace is std's `String.trim` set
(`crates/nova-resolver/src/lib.rs:3539-3548`), so N, which
trims with std, agrees. `{name}` is a method's as E0106 gives it. A
program with an E0107 stops at the resolver, as with E0082. The name
fuzzer's `@deprecated(soon)` now gives E0107, and a well-formed seventh
attribute joins it.

### 3. The warning E0106 (D4)

**The tables:** `ItemTables` gains `deprecated`, by `DefId`, and
`deprecated_trait_methods`, by trait and method index
(`crates/nova-typeck/src/check/items.rs:38-43`), each holding a
`Deprecation`, the name E0106 prints and the note
(`crates/nova-typeck/src/check.rs:138-141`), so std's methods keep
their names on the shared path; std's part is rebased as `sigs` is. N
keeps the same, the second as a nested `Map`.

**The rule:** `note_deprecated_use` (`check.rs:8367-8400`;
`selfhost/src/typeck.nova:383-415`) gives E0106 at a use of a deprecated
definition or trait method unless the use is in one of std's modules,
or in the item's own module, at most once a span. **A use** is a name
written in the program that resolves to it: a value path to a function
or const, called or not; a type path to a record, sum or trait anywhere
a type is written (a signature, an annotation, a type argument, a
literal, a pattern, a bound, an impl's header), a variant naming its
sum; `Type::f(…)`; and `x.m(…)` resolving to a deprecated inherent or
trait method, on a concrete type or through a bound. S0 calls it from
`note_use` (`check.rs:8356-8358`), which every resolved definition and
trait method passes, and from five sites of a bare variant; N ports each
site. **Not a use:** the declaration, an `import`, a call the compiler
writes (a `for` loop's `next`, an interpolation's `fmt`), a method of a
deprecated trait that is not itself deprecated. A use inside another
deprecated item warns, and so do a test's and a doc test's.

**The words,** in both: "`{name}` is deprecated: {note}", one label,
"deprecated", at the use, and nothing more, so a registry dependency's
own warning, every label in its files, stays hidden. `{name}` is the
item's; `Type::name` for an inherent method, `Type` the self type's last
segment without arguments (`Counter::incr`, `Box::get`, `[T]::total`);
`Trait::name` for a trait's method. Every command prints it, `check`,
`run`, `build`, `build --release`, `--target wasm` and `test`, and none
fails by it; N's `build` and `check` print it. E0106 joins the
differential's item and body codes. The review found three of N's sites
that no case held, `Type::Variant(…)` as an expression, a deprecated
type qualifying `Type::f()` and a qualified unit variant in a pattern;
the differential's case `deprecated_uses` now holds all three (§12).

### 4. The language server, `nova doc` and the outline (D5, D6)

Both diagnostic conversions tag an E0106 `DEPRECATED`
(`crates/nova-lsp/src/convert.rs:201-205`), so an editor strikes the use
through. Hover puts `**Deprecated:** NOTE` after the declaration, before
the docs (`crates/nova-lsp/src/hover.rs:22-25`), the note read from the
merged AST. `nova doc`'s `Item` and `Member` keep the note
(`crates/nova-doc/src/model.rs:131-133`, `:176-177`); the page prints
`<p class="note">Deprecated: NOTE</p>` after the signature, the note
escaped (`crates/nova-doc/src/render.rs:255-263`); the outline starts the
line `@deprecated `, the note left out, since a reworded note is docs
(`crates/nova-doc/src/outline.rs:97-106`). No completion tag,
semantic-token modifier or quick fix.

### 5. std deprecates nothing (D7), and the stability page (D14)

No std file changes; programs and packages of their own test the
mechanism, under every backend (`tests/runtime/deprecated/`), and a
modified copy of std tests "never inside std", in S0's unit test and in
N's harness. `docs/stability.md`'s bullet
(`docs/stability.md:154-158`) names `@deprecated("...")` and E0106, and
"(which arrives before `1.0.0`)" goes, as §3.1.10 of the spec has it,
approved with the spec.

### 6. The outline's blind spots closed (D8, D9, ADR 0064's R1)

`nova-doc`'s `Impl` gains `bindings` and `trait_methods`, filled on a
trait impl's type-side copy, and `Member` gains `provided`
(`crates/nova-doc/src/model.rs:175`, `:190-193`), read by the outline
alone: under each impl's header a trait impl's bindings, then its
methods, each sorted, and a provided method's line ends ` { ... }`.
The HTML pages do not change: in the prototype's part 1, std's (34
files) and the blog example's (45) were identical under `diff -r`, the
base's own binary's against part 1's, and in its part 2, after the one
later change to the pages' code, the note's paragraph (§4), they were
part 1's again. **The snapshots,** counted with `Site::outline` itself:
67 lines added in 8 files (`std` 43, `std_collections` 6, `std_core` 4,
`std_fs` 4, `std_http` 1, `std_io` 5, `std_net` 3, `std_strings` 1; 5
bindings and 62 methods) and 8 changed (`std_core` 7, `std_io` 1),
exactly the spec's count.

### 7. std's bodies see std's impls alone (D10)

**The filter:** `visible_impls(from)`
(`crates/nova-typeck/src/check.rs:6471-6485`) yields every impl, but
std's own while a std module's body is checked. Seven lookups take it:
`resolve_method_on`'s trait branch (`:6517`), `find_inherent_method`
(`:6560`), `find_assoc_fns` (`:6601`), `find_trait_assoc_fns`
(`:6678`), the E0011 probe (`:4442`), the completion probe's
`probe_members` (`:6185`, `:6197`) and the fixes' method names
(`crates/nova-typeck/src/check/fixes.rs:431`).
N's `visible_impl(k)` (`selfhost/src/typeck.nova:494-501`) guards its
six: `resolve_method_on`, `find_inherent_method` and
`find_trait_assoc_fns` (`selfhost/src/typeck_method.nova:366`, `:420`,
`:462`), `find_assoc_fns` and the fixes' names
(`selfhost/src/fixes.nova:403`, `:141`), and the E0011 probe
(`selfhost/src/typeck_call.nova:325`). **What does not change:** the
item passes' impl checks (coherence, E0074, conformance, E0105) pair
every impl with every other; a std generic function instantiated at a
program's type reaches the program's impl in monomorphisation; bound
discharge stays monomorphisation's; projection normalisation keeps the
whole table.

**The fallback goes:** `check_program_shared` returns `Checked`
(`crates/nova-typeck/src/check/items.rs:206-221`), every program taking
the shared path; `implements_on_a_type_it_does_not_own`, the driver's
`fallbacks` and N's trigger and its test are gone, and N's `mir_of` and
`hir_of` return their dump. The driver's guard checks every root on the
shared path against the full check, the 14 probes and the golden among
them (`crates/nova-driver/src/lib.rs:2135-2140`). The differential's
dumps of the 14 take the shared path, so N's full check of them is held
by P4's `n_checks_stds_bodies_beside_a_programs_impls_as_s0_does`
(`crates/nova-cli/tests/selfhost.rs:8199-8239`): S0's `nova check` and
N's `check` with std, on each case copied alone into a fresh directory,
give the same exit code and stdout, and N's stderr is S0's headers and
loci. **The behaviour changes,** under "Fixed": a program implementing
a trait of its own on a std type, with a method std's bodies call on it,
compiles where it got E0015 inside std; a program's inherent method on a
std type no longer takes over std's call (`ui::ssr`'s
`stdout().flush()`); the 14 `std_bodies_*` cases dump no diagnostic of
std's. The golden `std_bodies_keep_their_impls` prints `7` where it was
E0015 at `<std/ui.ssr>:306`.

### 8. Float `%` on every backend (D11, P1)

**The semantics:** `a % b` is C's `fmod(a, b)`, `a - n × b` with `n`
truncated toward zero, exactly: the sign of `a`; NaN when either is NaN,
`a` is infinite or `b` is zero, with no panic; `a` when `b` is infinite;
a zero keeps its sign; `%=` follows. **LLVM:** both `.ll` emitters write
`frem double` (`crates/nova-codegen-llvm/src/lib.rs:694-696`;
`selfhost/src/emit_ll.nova:615`), no `declare`; `clang-18 -O2` folds
the golden's constant lines and keeps two calls of `fmod`, which the
link's `-lm` resolves. **Cranelift** declares `fmod` as an import only
when the module holds a float `Rem`
(`crates/nova-codegen-cranelift/src/lib.rs:177-194`, `:291-298`).
**WASM** imports the shim's `env.float_rem`, JS's `%`, only for a
module that holds a float `%`, its index in a `Layout` slot of its own
(`crates/nova-codegen-wasm/src/lib.rs:148-150`, `:296-303`;
`crates/nova-codegen-wasm/src/shim.rs:78`). **The JS side:** `app.js`
holds only the host functions its module imports, so a program without
a float `%` builds the same `dist/`: of 224 WASM candidates, 166 built
byte-identical `dist/` files with the base's own binary and at the tip
(§12), 56 failed on both, and `float_remainder` and `deprecated/` build
only now. 6.2's promise is untouched.

**P1's known limit:** a program declaring its own `extern "C"` `fmod`
of another signature, called, beside a float `%` cannot have both on
Cranelift; `declare_externs` refuses with words naming the clash
(`crates/nova-codegen-cranelift/src/lib.rs:307-330`), still under the
driver's "internal codegen error (this is a compiler bug)" prefix, as
a float `%` was before 6.3. One of C's signature is the same import and
works; `--release` builds it, the program's own call taking its wrong
ABI as without the `%`; WASM refuses any `extern "C"` (E0090).

**The golden** `tests/runtime/float_remainder.nova`, each line labelled:
`5.5 % 2.0` 1.5, `-5.5 % 2.0` -1.5, `5.5 % -2.0` 1.5, `-5.5 % -2.0`
-1.5, `0.75 % 0.5` 0.25, `100000000000000000.0 % 3.0` 1 (exact, where
`a - trunc(a / b) * b` gives 0), `1.0 % 0.0` NaN, `-0.0 % 1.0` -0, `3.0
% inf` 3, `inf % 2.0` NaN, and 10.5 after `%= 4.0` 2.5, under `nova
run`, `nova build`, `--release`, S1's build and Node.

### 9. Issue #3: libm under `nova run` on Linux (D12)

`nova_runtime::jit::lookup` (`crates/nova-runtime/src/jit.rs:33-39`),
Linux only, searches the process as cranelift-jit's default does,
`dlsym(RTLD_DEFAULT, name)`, then `libm.so.6`, opened once with
`RTLD_NOW | RTLD_LOCAL` and kept (`:52-65`); `compile_jit` adds it after
the runtime's symbols (`crates/nova-codegen-cranelift/src/lib.rs:91`).
cranelift-jit tries its lookup functions last added first, so whatever
resolved before resolves to the same address. **When the open fails**
(musl, or no `libm.so.6`) only the first search is made, and a name
nothing holds stays E0902 with its words (a throwaway build with a wrong
file name showed it). The `unsafe` is the two calls, each commented, for
6.6's inventory; no new crate. **The tests:** `extern_ffi_run` runs on
Linux again (`crates/nova-cli/tests/run_tests.rs:475`), in the Test
job's main step; the golden `extern_libm` prints `fmod`, `sin`,
`floor`, `exp`, `log` and `cbrt` at inputs every system's libm answers
alike, as the spec's §3.5 asks: `fmod` and `floor` are exact, and C's
Annex F fixes `sin(+0)`, `exp(0)`, `log(1)` and `cbrt(+0)`, so it
prints `cbrt(0.0)` (`:501`, `:515`); `nova-runtime`'s unit tests find
`sqrt` and `llabs` and give `None` for a name nothing holds or with a
NUL. The advisory step's comment no longer names the test, the only
workflow edit. ADR 0025's lines on issue #3
(`docs/adr/0025-phase-2-boundary.md:107`, `:312-314`) and ADR 0037's
(`docs/adr/0037-phase-3-boundary.md:455-456`) stay as history.

### 10. `nova build`'s libm functions: a known difference

`nova build` takes `fmod`, `sqrt`, `floor`, `cbrt` and their kin not
from libm but from the weak definitions Rust's `compiler_builtins` puts
in `libnova_runtime.a`, which the link reaches first. So `nova run`,
through glibc's libm, and `nova build` can differ in the last bit for a
function that is not correctly rounded: `cbrt(27.0)` is
3.0000000000000004 under `nova run` on glibc 2.39 and 3 under `nova
build`. No standard makes `cbrt(8.0)` exact either, and Windows' C
runtime is unseen here, so `extern_libm` prints `cbrt(0.0)`, which C's
Annex F fixes as +0 on every system. Float `%` is unaffected, `fmod`
being exact. The difference predates 6.3, and `docs/stability.md`
promises nothing about a float's last bit.

### 11. Departures from the spec, and decisions it does not settle

**From the spec's §3.7,** as the spec records them: float `%` on
Cranelift and WASM, not only the `.ll` emitters (D11); the outline in
`nova-doc` (ADR 0064's R1); hover's note beside the tag (D5); ADR 0008
§1's identifier-only, item-level arguments, now strings and members,
"always an error" kept (D1); ADR 0064 §12's blind spots closed and
"What fails" grown, by dated notes; the size; and
`docs/stability.md:154`'s promise text, edited by D14.

**From the prototype,** each in the spec's dated amendment:
- **The size** (P2): code and tests 3,813 lines added (S0 2,954, N 856,
  the workflow's comment 3), cases 510 (519 at the tip, after the
  review's fixes), goldens 169, snapshots 76, against 1,500 to 2,900.
- **The fmod corner** (P1, §8), which the spec's §3.4 covered for the
  same signature only.
- **P3's words** (§1), which the spec changed only for the argument.
- **The mutants** (P4, P5, §12): the spec's §5 has each caught; five are
  equivalent, the filter kept at their sites, and P4's check, which §5
  does not list, catches the two of N's that no test held.
- **Facts the spec had wrong:** `cbrt(27.0)` is not exact on glibc 2.39
  (§10); `nova build` takes libm's functions from the runtime archive
  (§10); a new golden reshuffles the body fuzzer, so one seed moved from
  503 to 539; the spec's site
  `crates/nova-typeck/src/check/patterns.rs:213` is not a use, being
  E0104's check of a binding named like a constant, and is not hooked; core's one top-level `pub fn` is called
  by no other std module, so S0's std test deprecates
  `bytes::bytes_from_ints` and `Display::fmt`; `==` on a program's record
  is not defined, so an interpolation's `fmt` is the compiler-written
  call tested; record patterns are E0900, so no record pattern is tested
  as a use; 88 roots took the fallback at the end, not ADR 0056's 78
  (§12); the registry tests cannot see a second label (§12, the mutants).

**Decisions the spec does not settle,** each cheap to change: S0's
`visible_impls` takes the module, the completion probe having its own,
and N's helper takes an impl's index; the float golden labels each line;
the guard expects 15 `std_bodies_` roots; N's filter has a test of its
own; attributes before a body's `}` reuse the words a stray token gets;
an interpolated string is left out of the AST, the attribute kept;
E0107's rules 3 and 4 label at the attribute's name; members are
validated after the item's attributes, an impl's merged in source order;
rule 6's whitespace is std's `trim` set; `impl_type_name` says `Self`
for a self type no impl can name; E0085 for a string argument on a
function only; the tables hold the name with the note; S0 warns from
`note_use` and five bare-variant sites, a qualified variant at its type
segment; `nova_resolver::parse_std_from`, for the std test.

### 12. The figures

Locally, on one Linux machine (glibc 2.39, `clang-18` 18.1.3, Node
required), each suite run once, at `f9fba95e` and at the tip (the tree
this pull request's tasks end with, before the review, as the plan's
replay ran it); a figure from a part of the prototype or from this
branch's own runs says so:

| Measure | Figure |
|---|---|
| The suite, `cargo test --workspace` | 2,860 passed, 1 failed, 10 ignored at `f9fba95e`; 2,903, 1, 9 at the tip, 116 result lines; the failure the IPv6 test (no IPv6 on this machine); `extern_ffi_run` no longer ignored |
| `selfhost.rs` | 71 passed, 3 ignored, at `f9fba95e`: 208.63 s in the prototype's run, 210.93 s in the plan's replay, 208.26 s in this branch's own; 73 passed, 3 ignored, at the tip, P4's check among them: 188.72 s in the plan's replay, 206.05 s and 224.90 s in this branch's own before and after the review's fixes, one run each on one machine (the prototype's: 174.69 s, 182.24 s and 190.66 s after its parts 1, 2 and 3, 195.99 s at its end); the fallback's removal saves time and the new cases spend it again; N's own tests 120 to 124 |
| The guard, the fallback | the prototype's part 1: 88 roots took the fallback before (86 native, 1 for WASM, 1 under test mode; ADR 0056 says 78), none after; the guard 86.9 and 88.5 s before, 75.6 and 77.9 s after, about 11 s saved |
| The impls fix's reach | the prototype's part 1: 5 of the 14 cases' dumps change, 67 diagnostics to 9 (58 inside std gone); at the tip, against the base's own binary (built from `f9fba95e`): of the 159 goldens with a `.stdout`, 155 print the same under `nova run` and 4 differ as meant (`extern_ffi`, `extern_libm`, `float_remainder`, `std_bodies_keep_their_impls`: the base exits 1), and the 9 examples build the same, with the same MIR |
| The differential's cases | AST 279 to 287; resolution 131 to 145, test mode 92 to 93, WASM 30; HIR 825 to 829, test mode 5 to 6, WASM 2 to 3; MIR and `.ll` 102 to 103 |
| The fuzzers | the name fuzzer gives E0107 21 times (E0082 29) in the prototype's part 2; the body fuzzer's seeds [501, 502, 539] hold every aimed code at the tip |
| The snapshots | 67 lines added and 8 changed in 8 of std's (§6); the help snapshots unchanged |
| The bootstrap | S1 == S2 == S3, 14,341,152 bytes each on the debug runtime, N's `.ll` 13,023,224 bytes; S1 builds the golden suite, 150 passed, 9 excluded |
| `dist/` | of 224 WASM candidates, 166 byte-identical with the base's own binary, 56 failing on both, 2 differing as meant, `float_remainder` and `deprecated/` (the base refuses, the tip builds) (§8) |
| The size | §11 |

**The mutants,** the plan's 38 and the three the review added after
them, 41, each a throwaway edit run at the tip by the plan's own
commands, `nova` rebuilt after applying and after restoring it, the tree
clean after each: 34 are caught, each by exactly its expected tests; 5
are equivalent (P5); the one that must pass and the one that may pass
both pass:

| Mutant | Caught by |
|---|---|
| S0's filter dropped from `resolve_method_on`, `find_inherent_method`, `find_assoc_fns`, `find_trait_assoc_fns`, one at a time | the guard; the first two also the shared-path unit test, the first the golden |
| N's filter dropped from `resolve_method_on`, `find_inherent_method` | N's `std_bodies_see_stds_impls_alone` and P4's check |
| N's filter dropped from `find_assoc_fns`, `find_trait_assoc_fns` | P4's `n_checks_stds_bodies_beside_a_programs_impls_as_s0_does`, on `std_bodies_map_new` and `std_bodies_trait_assoc` |
| S0's filter dropped from the E0011 probe, the fixes' names, `probe_members`; N's from the E0011 probe, the fixes' names | none: equivalent, kept by P5 (below) |
| The filter's test reversed, in S0; in N | S0's guard, unit test and golden; N's own tests, the probes, the HIR differential and P4's check |
| E0106 inside std, in S0; in N | `std_never_warns_of_its_own_deprecated_items`; N's harness test on a std copy |
| E0106 in the item's own module, in S0; in N | the checker's unit tests, the `deprecated/` golden and its WASM test; N's own test and the HIR differential |
| A secondary label at the item | the checker's unit tests, `deprecated/`, the HIR differential; not the registry tests, all three passing |
| A registry dependency's warnings shown, the red of the registry's hiding test (not 6.3's code, which passes before E0106 exists) | the registry's `a_dependencys_own_deprecated_use_is_neither_shown_nor_counted` |
| The note dropped from N's words | the HIR differential, N's own test and its harness test on a std copy |
| N's E0106 dropped at `Type::Variant(…)` as an expression, at a deprecated type qualifying `Type::f()`, at a qualified unit variant in a pattern, one at a time (the review's three) | the HIR differential, on `deprecated_uses`, which held none of the three forms before the review's fixes |
| E0107's rule 3 removed | the resolver's unit test, the resolution differential |
| An attribute before an associated type dropped silently | the parser's unit test, the AST differential |
| A string argument printed from its value | the formatter's test |
| ` { ... }`, a trait impl's methods left out of the outline | the outline's unit tests and the stability snapshots |
| The `@deprecated ` prefix left out | the outline's unit test |
| The tag left out | the language server's unit and end-to-end tests |
| `frem` as `fdiv` in N alone; in both | the `.ll` differential and N's emitter test; the release golden suite, the LLVM backend's `a_float_remainder_is_frem`, the driver's `.ll` test and N's emitter test |
| `fmod` declared in every module | Cranelift's unit tests |
| `float_rem` as `a - Math.trunc(a / b) * b` | the WASM gate's `float_remainder` (its `1e17`, `-0` and infinity lines) and the shim's test |
| `jit::lookup` without libm | `extern_ffi_run`, `extern_libm_run`, `float_remainder_runs`, the runtime's unit test |
| The fmod refusal removed (P1) | its unit test |
| P3's words reverted in S0 | the parser's unit test and the AST differential |

**The five equivalent** are seen by no command with std as shipped:
S0's and N's E0011 probe and fixes' names matter only when a std body
has an error, which std does not have, and fixes never edit std; S0's
`probe_members` matters only for the language server's probe in a std
file beside a program's impl, and the language server answers in a std
file with std alone. By P5 the filter stays at all seven of S0's sites
and six of N's, as the spec has it. **N's other two,** `find_assoc_fns`
and `find_trait_assoc_fns` without the filter, were caught by no test
in part 3, though N's `check` of `std_bodies_map_new` then gives E0015
on `Map::new` inside `<std/http>`, 20 times, and of
`std_bodies_trait_assoc` fails with E0015 on `Limits::default` there,
the differential's dumps taking the shared path. P4's check, seen
failing under each, catches both. **The one that must
pass,** a reworded note, passes: the outline's tests read the same
outline. **The one that may,** libm searched before the process,
passes, finding the same addresses.

**Verification** at the tip: `cargo fmt`, both of CI's clippy commands
(on Rust 1.97 and 1.100), `nova fmt --check std examples selfhost` and
1.78's `cargo check --locked --workspace` clean; no `Cargo.toml`,
`Cargo.lock`, workflow step or std file changed; the stability snapshots
as §6 has them.

### 13. What this pull request's CI runs first

No draft pull request ran, so this pull request's own CI is the first
run of 6.3 on macOS and Windows, of `extern_ffi_run` in the Test job's
main step on ubuntu-24.04, and of the Selfhost job's lines with the new
cases and P4's check. Its figures are the pull request's, not this
record's: they are in its body and its checks, and this record keeps
§12's local ones. Its first run on Windows found two of the new tests
assuming Linux, a warning's lines without colour and std's text with LF
line endings, both fixed in this pull request (`NO_COLOR` set as the
other tests set it; std's CRLF normalised before the test's
replacement).

### 14. The rule

A part both compilers have changes in both, in one pull request: the
parser, the resolver, the type checker and the `.ll` emitter, held by
the differential; where N's full check differs from its dumps, N's own
tests or a probe of both compilers' `check` (§7, §12). The JIT,
`nova doc` and the outline, the language server, the formatter and WASM
are S0's alone. A deprecation lands by pull request with its snapshot
diff (ADR 0064 §8); its warning is E0106's, one label at the use, never
inside std.

## Consequences

- **The freeze has its remedy:** from `1.0.0` a std item that is to go
  is marked `@deprecated("...")` and warns at each use for two minor
  releases before a major or an edition removes it, as
  `docs/stability.md` says.
- **6.5 may deprecate rather than break** the handler type, when it
  decides its handler change.
- **6.6's `unsafe` inventory** gains `jit.rs`'s `dlopen` and `dlsym`.
  **Amended 2026-12-18 (branch `claude/loving-archimedes-frtf5q-66`, ADR
  0069):** it does: `crates/nova-runtime/src/jit.rs`'s two
  blocks are a row of `docs/security/unsafe.md`, whose arguments point to
  §9 here.
- **6.7a's error index** gains E0106 and E0107.
  **Amended 2026-12-22 (branch `claude/loving-archimedes-frtf5q-67b`, ADR
  0071):** it does, in 6.7b, which 6.7's split gave the index:
  `docs/errors/E0106.md` and `docs/errors/E0107.md`, each with an example
  that gives its code and a fix that compiles clean.
- **std's bodies check alike in every program,** so the shared path
  serves all of them, and the guard ran about 11 s faster without the
  fallback (§12, the prototype's part 1); the Selfhost job's time, with
  the new cases, is about what it was (§12, this branch's runs).
- **Every filtered lookup a command can reach is held by a test,** N's
  last two by P4's check; the five that none reaches keep the filter,
  recorded as equivalent mutants (P5, §12).

## References

- Spec: `docs/superpowers/specs/2026-12-01-phase-6-3-before-the-freeze-design.md`,
  with its dated amendment of 2026-12-03, and its plan,
  `docs/superpowers/plans/2026-12-02-phase-6-3-before-the-freeze.md`
- `docs/phase-6-plan.md` §1's P9 and P10, §4's 6.3
- ADRs 0008 (§1, attributes), 0025 and 0037 (issue #3, as history),
  0056 (§4, the fallback), 0058 (§5, the emitter's errors), 0061 (the
  kept bugs), 0062 (decisions 10 and 12) and 0064 (§5, §12)
- `nova-spec/11-PARSER.md`, `12-TYPESYSTEM.md` §8 (E0106 and E0107),
  `14-CODEGEN.md`; `docs/stability.md`'s "Deprecation"
- Issue #3
