# Phase 6.3: before the freeze (`@deprecated`, the two kept bugs and issue #3)

- **Date:** 2026-12-01. **Status:** approved by the user (2026-12-01), as
  drafted.
- **The user's decisions** of 2026-12-01, D1 to D14, are quoted in §11,
  with the spec's own. By D14 this spec carries the full new text of
  `docs/stability.md`'s deprecation bullet (§3.1.10): approving the spec
  approves the words, as 6.2's S1 did.
- **Branch:** `claude/loving-archimedes-frtf5q-63`, from `main` at
  `f9fba95e` (6.2 merged, #156, ADR 0064). Nothing is pushed without the
  user's word.
- **The records' rule:** every record this pull request writes names
  `main`'s commits only, by 8 characters; pull request numbers are
  allowed; no local or scratch path, no person's name or email, no model
  identifier; the user is "the user".
- **Inputs:** `docs/phase-6-plan.md` §1's P9 and P10 (`:115-123`), §3
  decisions 5, 11 and 12 (`:326-330`, `:360-378`), §4's 6.3
  (`:529-548`), risks 6 and 7 (`:788-794`); ADR 0062 decisions 5, 10
  and 12; ADR 0064 §2, §5, §8, §12 and its consequences (`:615-617`);
  `docs/stability.md`; ADRs 0008 §1, 0056 §4 and §16, 0058 §5 and §16,
  0061's kept bugs (`:391-393`); issue #3; the research of 2026-12-01
  at `f9fba95e`; the 6.1 and 6.2 specs.

## 1. What 6.3 delivers

The plan's 6.3 is "before the freeze": what `1.0.0` would lock in, and
what a later fix could only bring as a break. Its four items, as P9 and
ADR 0062 decision 10 name them, give the title. 6.3 delivers, in S0 and
N where both have the part:
1. **`@deprecated("note")`** on a public function, record, sum type,
   trait or constant, on an inherent method or associated function, and
   on a trait's method (§3.1). A wrong one is the new error **E0107**,
   from the resolver; each use of a deprecated item outside its own
   module is the new warning **E0106**, from the type checker, with the
   note, on every backend and in the playground, never inside std. The
   language server tags E0106 `DEPRECATED` and shows the note on hover;
   `nova doc` shows "Deprecated: note"; the outline prefixes the line
   with `@deprecated `. std deprecates nothing. `docs/stability.md`'s
   bullet names the form and the code.
2. **The outline's two blind spots closed** (ADR 0064 §12, R1): a trait
   impl's bindings and methods under its type-side line, and a provided
   trait method's line ending ` { ... }` (§3.2). S0 alone.
3. **std's bodies no longer see a program's impls,** in both type
   checkers; the fallback and its trigger gone, in both (§3.3).
4. **Float `%` on every backend:** `frem` in both `.ll` emitters, `fmod`
   from Cranelift, a host import on WASM (§3.4).
5. **Issue #3 fixed:** on Linux the JIT finds `sqrt` and the rest of
   libm, from `nova-runtime` (§3.5); the pull request says "Fixes #3".
6. **ADR 0065** and the notes (§8).

No new crate, `Cargo.lock` change, CI job, CI tool or rustup target
(plan §3 decision 12; 6.3 has no row in its table). Two error codes,
E0106 and E0107, which this spec allocates (ADR 0064 §2, `:141-150`).

## 2. The starting point

Read at `f9fba95e`; nothing built. S0 is the Rust compiler under
`crates/`, N the Nova compiler under `selfhost/`.

### 2.1 Attributes today

- **S0's AST:** `Attribute { name, args: Vec<Spanned<String>>, span }`,
  "Arguments are bare identifiers, not expressions ... Widening this to
  expressions later is additive; narrowing it would not be"
  (`crates/nova-ast/src/item.rs:10-20`); `span` is the `@` alone. Nine
  items carry `attrs` (`:51`, `:72`, `:103`, `:138`, `:194`, `:234`,
  `:248`, `:271`, `:282`); `RecordField` (`:81`), `Variant` (`:121`),
  `FunctionSig` (`:174`, a required trait method, and an `extern`
  block's function), `TraitItem::AssocType` (`:153-170`) and
  `AssocTypeBinding` (`:218`) do not.
- **S0's parser:** `parse_item_prefix` takes docs and attributes
  interleaved, at the top level only
  (`crates/nova-parser/src/grammar.rs:532-544`); `parse_attributes`
  takes `@name` or `@name(ident, ...)`, each argument through
  `parse_ident` (`:657-686`), so `@deprecated("x")` is a parse error
  today. A trait body (`:1104-1179`), an impl body (`:1181-1300`), record
  fields (`:1001-1050`) and variants (`:1052-1091`) take docs only: an
  `@` in an impl body is "expected fn or const inside impl" (`:1276`).
  A method cannot carry an attribute.
- **S0's resolver:** `collect_item` validates every item's attributes
  (`crates/nova-resolver/src/lib.rs:3007-3299`): `KNOWN_ATTRIBUTES =
  ["test"]` (`:3336`); E0082 "unknown attribute `@x`; known attributes
  are: test" (`:3366-3376`), with a fix on a function only
  (`:3431-3440`); E0083 `@test` off a function (`:3385-3399`); E0084 and
  E0085 (`:3424-3492`). An impl's methods and a trait's items are
  collected as definitions (`:3194-3250`); nothing reads their
  attributes, since none can be written.
- **The readers of `attrs`:** the formatter, which prints `@name(a, b)`
  from identifiers (`crates/nova-fmt/src/print/item.rs:72-86`), the AST
  dump (`crates/nova-ast/src/dump.rs:400-410`), and `@test`'s checks by
  name alone (`crates/nova-driver/src/lib.rs:1703`,
  `crates/nova-playground/src/lib.rs:253`, `check.rs:3434`), which 6.3
  leaves as they are.
- **N** mirrors S0: `Attribute` (`selfhost/src/ast.nova:200-201`);
  `parse_item_prefix` (`selfhost/src/parser.nova:520-529`);
  `parse_attributes`, identifiers only (`selfhost/src/parse_item.nova:50-78`);
  trait and impl bodies take docs only (`:483-492`, `:560-584`; "fn or
  const inside impl", `:649`); `KNOWN_ATTRIBUTES` and E0082, E0083
  (`selfhost/src/resolver.nova:1257-1300`), a function's attributes
  (`:1302-1364`); the AST dump's `Attr` (`selfhost/src/ast_dump.nova:155-165`).
- **The records:** the master grammar already allows a literal argument,
  `attr_arg = ident [ "=" literal ] | literal`
  (`nova-spec/11-PARSER.md:187-189`); ADR 0008 §1 narrowed it to bare
  identifiers, deferring the rest "until a real second argument shape is
  needed" (`docs/adr/0008-attributes-and-test-isolation.md:137-140`), and
  makes an unknown attribute always an error (`:56-86`). `deprecat`
  appears nowhere in `crates/*/src`, `std`, `selfhost/src`, `tests` or
  `examples`, but once: the name fuzzer's `"@deprecated(soon)"`, which
  expects E0082 (`crates/nova-cli/tests/selfhost/fuzz.rs:705-716`).

### 2.2 Warnings today

- A `Diagnostic` has a severity and a free-string code
  (`crates/nova-diagnostics/src/lib.rs:78-101`). The warnings are all E
  codes: E0021, E0102 (the resolver's), E0103, E0104, E0105; the
  catalog marks each "a warning" (`nova-spec/12-TYPESYSTEM.md:289-317`).
  E0105 is the highest E code; E0088 was used and retired in Phase 2. So
  **E0106 and E0107 are the next free codes.**
- **Every command prints them:** `check`, `run`, `build`, `build
  --release`, `build --target wasm` and `test` share `FrontendContext`
  (`crates/nova-driver/src/lib.rs:100-107`, `:1107-1117`, `:1349-1350`),
  whose `render` drops a warning every label of which is in a registry
  dependency's files (`:1460-1481`; `crates/nova-driver/src/program.rs:300-309`)
  and lets a doc test's `MapDiagnostic` hide one (`lib.rs:1077-1082`). A
  warning never fails a command (`program.rs:219-224`). The playground
  returns its warnings with a success
  (`crates/nova-playground/src/lib.rs:30-40`, `:85-89`).
- **The language server** publishes a warning with `severity`, `code`,
  `source` and `message`, no `tags` (`crates/nova-lsp/src/convert.rs:88-96`;
  `code_action.rs:117-124`); `lsp-types` 0.97.0 (`Cargo.lock:892-894`)
  has `Diagnostic::tags` and `DiagnosticTag::DEPRECATED`. Hover shows a
  declaration, then the docs (`crates/nova-lsp/src/hover.rs:15-36`).
- **N** has the same warnings (E0102 `selfhost/src/resolver.nova:891`;
  E0103 `typeck_body.nova:511`, `:591`; E0021, E0104
  `typeck_pattern.nova:187`, `:692`, `:1013`; E0105
  `typeck_traits.nova:586`, `:601`) and prints them in `build` and
  `check` (`selfhost/src/driver.nova:195`, `:249`).

### 2.3 The outline's blind spots

`Site::outline` (`crates/nova-doc/src/outline.rs:20-41`) prints one line
per item, member and impl, its docs left out. ADR 0064 §12 records two
blind spots, by the user's ruling R1 of 6.2, "บันทึกใน ADR, ปิดใน 6.3 (แนะนำ)"
("record it in the ADR, close it in 6.3", recommended) (`:58-60`,
`:404-412`):
1. **A trait impl's body:** `place` fills an impl's `methods` only when
   `block.trait_.is_none()` (`crates/nova-doc/src/model.rs:1055-1078`),
   and reads no binding (`ImplBlock::assoc_types`,
   `crates/nova-ast/src/item.rs:202-207`); the trait-side copy is a
   header (`model.rs:1102-1123`). std has 58 trait impls, 5 of them with
   a binding, holding 62 methods (heuristic, the research's scripts).
2. **A default body:** `trait_item` makes a `Member` alike of
   `TraitItem::Required` and `TraitItem::Provided` (`model.rs:913-930`),
   so `Eq::ne`, provided (`std/core/lib.nova:244`), prints as a required
   method (`crates/nova-cli/tests/snapshots/stability__std_core.snap:38`).
   std's 12 public traits have 8 provided methods: `Eq::ne`, six of
   `Iterator`'s, `Read::read_to_end`.

### 2.4 The first kept bug: std's bodies see a program's impls

```nova
trait Mine { fn flush(self) -> Int }
impl Mine for Stdout { fn flush(self) -> Int { 0 } }
fn main() {}
```

`nova check`, `run` and `build` give E0015 inside std's `ui/ssr`, whose
`stdout().flush()` (`std/ui/ssr/lib.nova:306`) now has two candidates,
std's `Write` (`std/io/lib.nova:323-325`) and the program's `Mine`:
method lookup scans every impl of the merged program, with no filter by
the module being checked (`resolve_method_on`,
`crates/nova-typeck/src/check.rs:6438-6481`, and the lookups §3.3
lists). With an inherent method instead,

```nova
async fn mine() -> Result<(), IoError> { Ok(()) }
impl Stdout {
    fn flush(self) -> Future<Result<(), IoError>> { mine() }
}
fn main() {}
```

the program compiles, and std's call binds to the program's method, an
inherent method being taken first (`check.rs:6464`). 14 cases hold these
probes (`crates/nova-cli/tests/selfhost/cases/check/std_bodies_*.nova`;
ADR 0056 `:410-426`, `:442-452`). `nova check`, `run` and `build` check
std's bodies with each program in full, in S0 and in N
(`selfhost/src/driver.nova:300-370`), so every command has the bug.

**The fallback** serves the hidden HIR and MIR dumps alone, which check
std's bodies once (`SharedItems`, `crates/nova-typeck/src/check/items.rs:55-101`):
`check_program_shared` returns `None` (`:200-220`) when
`implements_on_a_type_it_does_not_own` (`:527-562`), and the driver then
checks the root in full and lists it (`crates/nova-driver/src/lib.rs:382-414`);
its guard asserts that every `std_bodies_*` case falls back
(`:2044-2189`). In N: the trigger (`selfhost/src/typeck.nova:287-315`),
used by `mir_of` and `hir_of` (`selfhost/src/main.nova:483`, `:683`),
and its test (`selfhost/src/typeck_tests.nova:400-412`). ADR 0056 keeps
the bug "to be fixed later in both compilers at once" (`:1220-1221`).

### 2.5 The second kept bug: float `%`

```nova
fn main() {
    let a = 5.5
    let b = 2.0
    println("${a % b}")
}
```

The type checker admits `%` on `Float` (`check.rs:7225-7226`), and every
backend refuses it, not only `--release` as the records say: Cranelift,
for `nova run`, `build` and `test`, "float remainder (%) is not supported
yet by the Cranelift backend"
(`crates/nova-codegen-cranelift/src/lib.rs:862-866`); LLVM, for `build
--release`, "float remainder (%) is not supported by the LLVM backend"
(`crates/nova-codegen-llvm/src/lib.rs:694-696`); WASM, "... not
supported yet by the WASM backend"
(`crates/nova-codegen-wasm/src/lib.rs:1283-1285`); N's emitter with S0's
words (`selfhost/src/emit_ll.nova:615`). Each prints as an internal
compiler error. Its case, `cases/mir/ll_a_float_remainder_errs.nova`, is
the only input that dumps `(Ll error "…")` (ADR 0058 `:320-331`).

### 2.6 Issue #3: `sqrt` under `nova run` on Linux

```nova
extern "C" { fn sqrt(x: Float) -> Float }
fn main() { println("${sqrt(2.0)}") }
```

On Linux `nova run` gives "error[E0902]: cannot resolve external symbol
`sqrt` at run time; ..." (`crates/nova-driver/src/lib.rs:806-826`), while
`nova build` links it. The issue is open since 2026-08-12, label `bug`,
no comments. `compile_jit` registers `nova_runtime::symbols()` and
nothing else (`crates/nova-codegen-cranelift/src/lib.rs:79-84`); an
extern is an import "satisfied at run time by the JIT's dlsym fallback"
(`:257-270`). cranelift-jit 0.105.4 looks a name up in its table, then
in its lookup functions, the last added first; its own, added first and
so tried last, is `dlsym(RTLD_DEFAULT, name)` on Unix, the executable
and `ucrtbase.dll` on Windows (its source, read outside the
repository). On glibc, `sqrt`, `pow`, `fmod` and the rest of libm are
in `libm.so.6`, not `libc.so.6`, and `nova` does not load libm (the
research read a local build's `NEEDED` entries and glibc 2.39's
symbols; the prototype reads a build of `f9fba95e`), so every libm
function is missing on Linux; macOS's libSystem and Windows'
`ucrtbase.dll` hold them. `extern_ffi_run` is ignored on Linux only
(`crates/nova-cli/tests/run_tests.rs:468-500`); the Test job's advisory
step runs `-- --ignored` and its comment names that test
(`.github/workflows/ci.yml:114-121`).

### 2.7 The differential and the bootstrap

`crates/nova-cli/tests/selfhost.rs` compares S0's hidden dumps with
N's, byte for byte: AST over `cases/*.nova` (279), resolution over
`cases/resolve{,-test,-wasm}/` (131, 92, 30), HIR over
`cases/check{,-test,-wasm}/` (825, 5, 2), MIR and `.ll` over
`cases/mir/` (102), the fuzzers and the probes (`:8120`); its code
lists must each occur (`:3618-3624`, `:4009-4024`, `:6116-6148`). The
bootstrap asserts S1 == S2 == S3 (`:8560-8591`, ADR 0060). A change to
a ported part changes both compilers in one pull request (ADR 0056 §16,
ADR 0058 §16).

## 3. The design, part by part

### 3.1 `@deprecated`

#### 3.1.1 The grammar and the AST (D1)

The attribute's grammar is the master grammar's narrowed again, now to
an identifier or a string:

```text
attr      = "@" ident [ "(" attr_args ")" ] ;
attr_args = attr_arg { "," attr_arg } ;
attr_arg  = ident | STRING_LIT ;
```

`STRING_LIT` is a plain or raw string literal with no `${…}`. The
master's `ident "=" literal` and other literals stay unbuilt, which is
additive later. `@deprecated` takes exactly one, as in
`@deprecated("use add instead")`. **The AST, S0**
(`crates/nova-ast/src/item.rs:10-20`):

```rust
/// An `@name` or `@name(arg, ...)` attribute on an item or a member.
///
/// An argument is a bare identifier (`@test(should_panic)`) or a string
/// (`@deprecated("use g instead")`), never an expression. Widening it
/// later is additive; narrowing it would not be.
#[derive(Debug, Clone)]
pub struct Attribute {
    pub name: Spanned<String>,
    pub args: Vec<AttrArg>,
    pub span: Span,
}

/// One argument of an [`Attribute`].
#[derive(Debug, Clone)]
pub enum AttrArg {
    /// A bare identifier.
    Ident(Spanned<String>),
    /// A string literal: its text, escapes read, spanned over its
    /// quotes (a raw string's `r"…"` or `r#"…"#` whole).
    Str(Spanned<String>),
}

/// The note of the first `@deprecated` in `attrs` whose one argument is
/// a string: what the type checker, `nova doc` and the language server
/// read, once the resolver has accepted the attributes (6.3).
pub fn deprecation(attrs: &[Attribute]) -> Option<&str>;
```

`FunctionSig` (`:174-185`) gains `pub attrs: Vec<Attribute>` after
`docs`; an `extern` block's functions, which share it, keep it empty.
**N** (`selfhost/src/ast.nova:200-201`): `pub type AttrArg = |
AttrIdent(Spanned<String>) | AttrStr(Spanned<String>)`, `Attribute`'s
`args: Vec<AttrArg>`, `FunctionSig`'s `attrs`, and `deprecation(attrs)
-> Option<String>`.

**The parsers** (`crates/nova-parser/src/grammar.rs:657-686`;
`selfhost/src/parse_item.nova:50-78`) take each argument as an
identifier, as today, or a string: `StrStart`, its `StrPart`s joined,
`StrEnd`, or one `RawStr` token. Two new P0001s, in both:
- an `InterpOpen` inside the string: "an attribute's string cannot
  interpolate; write the note as plain text", at the `${`; the parser
  skips to the string's `StrEnd` and goes on;
- any other token where an argument goes: "expected identifier or
  string (in attribute arguments), found {found}", in place of today's
  "expected identifier (in in attribute arguments), found {found}", the
  doubled word going with it.

An interpolated string is a parse error, not E0107, since an argument
is a literal and the AST holds no expression (the spec's
recommendation).

**The AST dumps** (`crates/nova-ast/src/dump.rs:400-410`;
`selfhost/src/ast_dump.nova:155-165`): an `Attr`'s arguments print after
its name, an identifier as a name (as today), a string as `Str:`, its
quoted text, `@` and its span, as a name prints its span:

```text
(Attr 0..1 "deprecated"@1..11 Str:"use g"@12..19)
```

A `FunctionSig` prints its `Attr`s after its docs, as a `Function`
does (`dump.rs:484-516`), in both dumps. `Str:` is already among the
dump's values (`dump.rs:176`).

#### 3.1.2 Attributes in impl and trait bodies (D2)

Both parsers call `parse_item_prefix` where a trait body
(`grammar.rs:1115`; `parse_item.nova:492`) and an impl body
(`grammar.rs:1212`; `parse_item.nova:584`) call `take_docs` today, so
docs and attributes interleave before a member as before an item:
- in an impl, before `fn`, `async fn` and `const`: the method's
  `Function::attrs`, the const's `ConstDecl::attrs`;
- in a trait, before a method: a provided one's `Function::attrs`, a
  required one's `FunctionSig::attrs`;
- before an associated type (a trait's `type Item`, an impl's `type
  Item = T`), which no AST node lets hold one: P0001 "an attribute
  cannot go on an associated type", at its first `@`, the member then
  parsed as usual. Never dropped silently, ADR 0008's rule (`:106-127`).

Record fields, variants and an `extern` block's functions take docs
only, as today: an `@` there stays the P0001 it is (§10). `pub` still
comes after the attributes, as at the top level.

#### 3.1.3 The formatter

`attrs` (`crates/nova-fmt/src/print/item.rs:72-86`) prints an
identifier by its name and a string as its source text, the slice its
span covers, as literals print (`print/mod.rs:503-506`): escapes and a
raw string stay as written, so `@deprecated("use \"g\" instead")` comes
back the same. A method's head (`item.rs:105`) and an impl const's
(`:430`) already print their `attrs`; `function_sig` (`:560-575`)
passes `&s.attrs` where it passes `&[]`; `member_start` (`:610-615`)
starts a member at the first of its first doc and its first attribute's
`@`, so the comments between them keep their place. One attribute a
line, before the member, as before an item. `nova fmt --check std
examples selfhost` stays clean: none holds an attribute in a body. N
has no formatter.

#### 3.1.4 The resolver: where `@deprecated` goes, and E0107 (D2, D3)

`KNOWN_ATTRIBUTES` becomes `["test", "deprecated"]`
(`crates/nova-resolver/src/lib.rs:3336`; `selfhost/src/resolver.nova:1258`),
so E0082 says "...; known attributes are: test, deprecated". E0082's fix
stays on a function only, now the nearer of the two names. The one test
that reads E0082's words checks a prefix (`run_tests.rs:5957`) and
holds; `crates/nova-resolver/src/dump_test_program.txt:68`, `:74`
change, with every case that gives E0082, on both sides.

**Members are validated,** in both resolvers: `collect_item` validates
each impl method's, impl const's and trait method's attributes, after
the item's own, in source order:
- `@test`: E0083, `kind` being "a method", "an associated const" or "a
  trait method";
- an unknown name: E0082, with no fix;
- `@test` with a string argument: E0085, the argument shown in quotes,
  with no fix.

**`@deprecated` goes on** a function (a component too), a record, a
`type` declaration (a sum; an alias is E0900 as today,
`lib.rs:3107-3112`), a trait and a const; an inherent impl's method or
associated function; and a trait's method, required or provided. Each
`@deprecated`, in order, gets at most one **E0107**, an error, from the
first of these that applies:
1. **It cannot go there:** on an impl block, an import, a module
   declaration, an extern block, an associated const, or a method of a
   trait impl. "`@deprecated` cannot be applied to {kind}", `kind` as
   E0083 words it ("an impl block", "an import", "a module
   declaration", "an extern block", "an associated const", "a method
   of a trait impl"); label "cannot be deprecated" at the attribute's
   name; note "`@deprecated` goes on a public function, record, sum
   type, trait or const, an inherent method, or a trait's method"; on a
   trait impl's method a second note, "deprecate the trait's method
   instead".
2. **A second one:** "`{name}` is marked `@deprecated` twice"; label "a
   second `@deprecated`" at its name.
3. **The item is not public:** a top-level item or an inherent method
   without `pub`, or a method of a trait without `pub`. "`@deprecated`
   needs a public item, and `{name}` is not `pub`" (for a trait's
   method, "and the trait `{trait}` is not `pub`"); label "not public"
   at the name. No use outside its module could exist, so the warning
   could never fire.
4. **No note:** `@deprecated` or `@deprecated()`. "`@deprecated` needs
   a note saying what to use instead"; label "no note" at the name;
   note: write `@deprecated("...")`.
5. **Not one string:** an identifier argument, or more than one
   argument. "`@deprecated` takes one argument, a string"; label "not a
   string" at the first identifier, else "a second argument" at the
   second argument. `@deprecated(soon)` is this.
6. **An empty note:** a string empty or of whitespace only.
   "`@deprecated`'s note is empty"; label "say what to use instead" at
   the string.

`{name}` is the item's name, a method's as E0106 gives it (§3.1.5).
The resolver's diagnostics keep the order `collect_item` meets them,
which N's must equal (the resolution dump compares words, labels, notes
and order). A program with an E0107 stops at the resolver, as with
E0082.

#### 3.1.5 The type checker: E0106 (D4)

**The tables.** The item passes record each deprecated definition, its
note read by `nova_ast::deprecation`: `ItemTables`
(`crates/nova-typeck/src/check/items.rs:18-44`) gains
`deprecated: FxHashMap<DefId, String>`, for a function, const, record,
sum, trait, and inherent method or associated function, by its `DefId`;
and `deprecated_trait_methods: FxHashMap<(DefId, u32), String>`, for a
trait's method, by its trait and its index in the checker's list of the
trait's methods, the index `MethodRes::Trait` carries
(`check.rs:57-67`). On the shared path std's part of each is rebased
past the program's ids, as `sigs` is (`Rebase`, `items.rs:564-580`;
`splice`, `:885-1000`), so the HIR
dump's shared and full checks agree. N keeps the same two tables, the
second as `Map<Int, Map<Int, String>>`, since N's `Map` takes no tuple
key (ADR 0061 `:379`).

**The rule.** At each use of a definition in either table the checker
gives E0106 when both hold:
- the use is not in one of std's modules (`Definitions::is_std_module`,
  `crates/nova-resolver/src/lib.rs:1745-1749`; N
  `selfhost/src/typeck.nova:379-381`): std never warns, else its
  warnings would print in every program, and std alone must give none
  for the shared dumps (`items.rs:84`);
- the use's module (`cur_module`) is not the definition's
  (`Definitions::module_of` of its `item_index`, `lib.rs:1544-1547`; a
  method's is its impl's or its trait's).

Nothing else silences it: a use inside another deprecated item warns,
and so do a test's and a doc test's (whose `MapDiagnostic` may hide a
warning as today, `crates/nova-driver/src/lib.rs:1077-1082`). A
registry dependency's warnings stay hidden by the driver; a path
dependency's show.

**A use** is a name written in the program that resolves to the
definition:
- a value path to a deprecated function or const, called or not;
- a path to a deprecated record, sum or trait, in any position: a
  signature, an annotation, a type argument, a record literal, a
  pattern, a bound, a `where` clause, an impl's header; a variant of a
  deprecated sum, bare or qualified, names its sum;
- `Type::f(…)` resolving to a deprecated associated function or method,
  inherent or a trait's;
- `x.m(…)` resolving to a deprecated inherent method
  (`MethodRes::Inherent`) or trait method (`MethodRes::Trait`), on a
  concrete type or through a bound.

Not a use: the declaration itself; an `import` (no warning until the
name is used); a call the compiler writes (a `for` loop's `next`, an
interpolation's `fmt`, `==`'s `eq`); a method of a deprecated trait that
is not itself deprecated.

**The sites.** One helper, `note_deprecated_use(target, span)`, called
where a written name has resolved: after `resolve_value`
(`check.rs:4114`, `:4193`, `:8034`, `:8065`; `check/patterns.rs:213`;
`check/view.rs:199`), `resolve_type` (`:2928`, `:4066`, `:4317`,
`:5839`, `:6602`, `:8082`, `:8429`), `resolve_trait` (`:697`, `:1231`,
`:2643`, `:2706`), the associated-function lookups (`:4334`, `:4363`)
and the method call (`:6688`, `:6705`); the plan names N's port of each.
**At most one E0106 a use,** by its span, whichever pass meets it
first: the checker keeps the spans it warned at, as it keeps
`quiet_splits` (`check.rs:274`). E0106 can come from the item passes (a
signature, a bound, an impl's header) and from the bodies, so it joins
both `ITEM_CODES` and `BODY_CODES` (§3.1.9).

**The words,** in both compilers:

```rust
Diagnostic::warning("E0106", format!("`{name}` is deprecated: {note}"))
    .with_primary_label(span, "deprecated")
```

and nothing more: one label, at the use, no secondary label, note or
fix. A label at the item would sit in another package's or std's file,
and the driver hides a dependency's warning only when every label is in
the dependency's files (`crates/nova-driver/src/program.rs:300-309`).
`{name}` is a function's, const's, record's, sum's or trait's name;
`Type::name` for an inherent method or associated function, `Type` the
impl's self type's last segment without its arguments (`Counter::incr`;
`[T]` for an array's impl); `Trait::name` for a trait's method. So:

```text
warning[E0106]: `old_add` is deprecated: use `add` instead
warning[E0106]: `Counter::incr` is deprecated: use `bump` instead
```

#### 3.1.6 Every backend and the playground

No driver change: the type checker's warnings print on `check`, `run`,
`build`, `build --release`, `build --target wasm` and `test` through
`FrontendContext::render` (`crates/nova-driver/src/lib.rs:1460-1481`),
and never fail a command. N's `build` and `check` print E0106 as they
print E0105 (`selfhost/src/driver.nova:195`, `:249`), header and loci.
The playground returns it among `Outcome::Compiled`'s warnings, with no
change (`crates/nova-playground/src/lib.rs:85-89`); a one-file program
cannot reach one while std deprecates nothing, since a use in the
item's own module never warns, so the playground's tests do not change.

#### 3.1.7 The language server (D5)

- **The tag:** both conversions (`crates/nova-lsp/src/convert.rs:88-96`,
  `code_action.rs:117-124`) set `tags: Some(vec![DiagnosticTag::DEPRECATED])`
  on an E0106, through one `convert::tags(d)`, so an editor strikes the
  use through.
- **Hover** (`crates/nova-lsp/src/hover.rs:15-36`): for a deprecated
  function, const, record, sum, trait, method or trait method, a
  paragraph `**Deprecated:** NOTE` after the declaration's code block,
  before the docs. The note comes from the merged AST the analysis
  keeps (`Analysis::file`, `crates/nova-driver/src/analyze.rs:87-90`),
  through `nova_ast::deprecation`: a `Target::Def`'s item by its
  `item_index`, a method by its `method_index` into the impl's functions
  or the trait's items, as the resolver numbers them
  (`crates/nova-resolver/src/lib.rs:3194-3250`); a
  `Target::TraitMethod(trait, i)` by the trait's `i`th method, the
  checker's numbering (`crates/nova-resolver/src/index.rs:28-30`).
- Nothing else: no completion tag, semantic-token modifier or
  `SymbolTag` (§10). `lsp-types` 0.97.0 has the tag: no dependency
  change.

#### 3.1.8 `nova doc` and the outline (D6)

- **The model:** `Item` and `Member` (`crates/nova-doc/src/model.rs:118-170`)
  gain `deprecated: Option<String>`, the note, read by
  `nova_ast::deprecation` in `function` (`:790`), `record` (`:813`),
  `sum` (`:847`), `trait_item` (`:892`, the trait and each method),
  `constant` (`:969`) and `place`, for an inherent impl's methods
  (`:1055-1078`).
- **The page:** `item_html` and `member_html`
  (`crates/nova-doc/src/render.rs:207-251`) print `<p
  class="note">Deprecated: NOTE</p>` after the signature, before the
  docs, the note escaped. The search index (`search.rs`) is unchanged.
- **The outline:** a deprecated item's or member's line starts
  `@deprecated `, the note left out, since a reworded note is docs,
  which the outline leaves out (`outline.rs:65-116`):

  ```text
  @deprecated pub fn old_add(a: Int, b: Int) -> Int
  pub record Counter
    impl Counter
      pub fn bump(self) -> Counter
      @deprecated pub fn incr(self) -> Counter
  ```

  Sorting is unchanged (by name, then the line). A std deprecation then
  shows in its snapshot as a changed line.

#### 3.1.9 std, the codes' documentation and the fuzzer

- **std deprecates nothing (D7):** no std file changes for §3.1, and
  std's pages and snapshots do not change by it. Programs and packages
  of their own test the mechanism, and a modified copy of std tests
  "never inside std" (§5).
- **The codes' documentation:** `nova-spec/12-TYPESYSTEM.md` §8's
  catalog (`:289-317`) gains two rows after E0105: "E0106 | A use,
  outside its module, of an item marked `@deprecated`, the note in the
  message; a warning (added 2026-12-01, Phase 6.3)" and "E0107 |
  `@deprecated` where it cannot go, twice, on an item that is not
  public, or without one non-empty string as its note (added
  2026-12-01, Phase 6.3)". 6.7a's error index takes both (plan
  `:331-338`); 6.6's `unsafe` inventory takes §3.5's two calls.
- **The fuzzer:** `NAME_ATTRIBUTES`
  (`crates/nova-cli/tests/selfhost/fuzz.rs:705-716`) keeps
  `"@deprecated(soon)"`, which gives E0107 wherever it lands (rule 1, 3
  or 5) where it gave E0082, and gains `"@deprecated(\"use another\")"`,
  well formed, E0107 only on an item it cannot mark: `[&str; 7]`, its
  comment saying both. `RESOLVER_CODES` gains E0107, 12
  (`crates/nova-cli/tests/selfhost.rs:3618-3624`), which the name
  fuzzer must give twice or more (`:3836-3844`); `ITEM_CODES` and
  `BODY_CODES` gain E0106, 17 and 23 (`:4009-4024`), given by the cases.

#### 3.1.10 `docs/stability.md`'s bullet (D14)

The bullet at `docs/stability.md:154-157` becomes, the rest of
"Deprecation" (`:150-163`) unchanged:

```markdown
- a std item is marked `@deprecated("...")` with a note saying what to
  use instead; each use outside its own module gives the warning E0106,
  which quotes the note, on every target, and std's documentation and
  the language server show it; a deprecated command, flag or key warns
  when used;
```

"(which arrives before `1.0.0`)" goes, since 6.3 brings it; the form
and the code are named. ADR 0065 records the edit, as ADR 0064 §14
records P1 to P3.

### 3.2 The outline's blind spots (D8, D9)

S0 alone (`nova-doc`), with the snapshots.

**A trait impl's body (D8).** `Impl` (`crates/nova-doc/src/model.rs:173-179`)
gains two fields that only the outline reads: `bindings: Vec<Member>`,
each of the impl's `type Item = T` (`MemberKind::AssocType`, its
signature from `type` to the bound type's end), and `trait_methods:
Vec<Member>`, each of its methods as `method` (`:948-967`) builds one,
whatever its `vis`, since a trait impl's methods carry no `pub`. `place`
fills them on the type-side copy of a trait impl (`:1052-1100`); the
trait-side copy (`:1102-1123`) leaves them empty, a header as today, so
a binding or method prints once (D8's "type-side line"). `impl_html`
(`crates/nova-doc/src/render.rs:253-263`), the anchors and the search
index read neither, so the HTML pages do not change. The outline's
`impls` (`crates/nova-doc/src/outline.rs:102-116`) prints under each
header, two spaces further in, its bindings, sorted, then its methods,
sorted (an inherent impl's `methods`, a trait impl's `trait_methods`),
as a trait's own associated types and methods print (`:65-91`).

**A default body (D9).** `Member` (`model.rs:164-170`) gains `provided:
bool`, true for `TraitItem::Provided` in `trait_item` (`:913-930`), which
only the outline reads: the line ends ` { ... }`, ASCII, read as Nova
with the body left out. The HTML page does not change.

**The sample, `outline.rs`'s `SHAPES`** (`:259`), as
`a_page_sorts_its_items_methods_and_impls` (`:261-283`) will expect it:

```text
pub trait Measure
  fn double(self) -> Int { ... }
  fn size(self) -> Int
  impl Measure for Rect
pub record Rect
  pub w: Int
  pub h: Int
  impl Measure for Rect
    fn size(self) -> Int
  impl Rect
    pub fn area(self) -> Int
    pub fn square(side: Int) -> Rect
  impl Rect
    pub fn width(self) -> Int
pub type Shape
  Square(Int)
  Circle(Float)
impl Int
  pub fn doubled(self) -> Int
```

**std's snapshots** (`crates/nova-cli/tests/snapshots/stability__*.snap`):
by the research's heuristic count, D8 adds 67 lines in 8 files (`std`
43, `std_collections` 6, `std_core` 4, `std_fs` 4, `std_http` 1, `std_io`
5, `std_net` 3, `std_strings` 1: 5 bindings and 62 methods) and D9
changes 8 lines (`std_core` 7, `std_io` 1); the prototype counts them
with `Site::outline` itself. They are updated by `INSTA_UPDATE=always
cargo test -p nova-cli --test stability` in the commit that changes the
outline. **What fails** (ADR 0064 §12, `:398-404`) then also holds a
trait impl's binding or method changed, added or removed, a default
body added or removed, and an item deprecated; the records' dated note
says so (§8).

### 3.3 std's bodies and a program's impls (D10)

**The filter.** Each type checker gets one way to list the impls a body's
lookup may see:

```rust
/// The impls a lookup made while checking the current body may see:
/// every impl, but std's own while a std module's body is checked,
/// since std can name only its own types and traits (6.3, ADR 0065).
fn visible_impls(&self) -> impl Iterator<Item = &hir::ImplInfo> + '_;
```

It yields `self.impls[k]` where `!self.defs.is_std_module(self.cur_module)
|| self.impl_in_std[k]` (`impl_in_std`, `crates/nova-typeck/src/check.rs:279`,
filled `:1109`, `:1497`, `:1511`). Every body lookup uses it in place of
`self.impls.iter()`: `resolve_method_on`'s trait branch (`:6466-6473`),
`find_inherent_method` (`:6511-6528`), `find_assoc_fns` (`:6553-6564`),
`find_trait_assoc_fns` (`:6625-6635`), the E0011 probe (`:4404-4410`),
`probe_members` (`:6145-6170`) and the fixes' method names
(`crates/nova-typeck/src/check/fixes.rs:430`). `iterator_next` (`:5240`)
and `try_display` (`:7105`) go through `resolve_method_on`. **N:** the
same helper over `impl_in_std` (`selfhost/src/typeck.nova:82`) and
`is_std_module` (`:379-381`), used by `resolve_method_on`
(`selfhost/src/typeck_method.nova:344-375`), `find_inherent_method`
(`:415`), `find_trait_assoc_fns` (`:450`), `find_assoc_fns`
(`selfhost/src/fixes.nova:398`), the fixes' names (`:140`) and the E0011
probe (`selfhost/src/typeck_call.nova:311`); N has no `probe_members`.

**What must not change.**
- The item passes' impl checks (coherence, E0074; conformance; the
  E0105 warning) still pair every impl with every other
  (`check.rs:1554-1963`): a program's inherent method that repeats one
  of std's stays E0074.
- **Monomorphisation's choice of impl:** a std generic function
  instantiated at a program's type (`Map<K, V>` with the program's `impl
  Hash for K`) still reaches the program's impl, by trait, after the
  type checker: a std body's call on a type parameter resolves through
  its bounds (`check.rs:6441-6452`), not through impls.
- **Bound discharge** stays monomorphisation's, over the whole program
  (`impl_satisfies`, E0013, `crates/nova-mir/src/mono.rs:270-290`).
- Projection normalisation keeps the whole table
  (`check.rs:3184-3186`, `hir::normalize_ty`), which monomorphisation
  shares: a std body projects only through impls std has, and a
  program's impl of the same trait for the same type is E0074 (the
  prototype checks the 14 cases on it).

**The fallback goes.** S0: `check_program_shared` returns `Checked`, no
longer an `Option` (`crates/nova-typeck/src/check/items.rs:200-220`);
`implements_on_a_type_it_does_not_own` (`:527-562`), its re-exports
(`crates/nova-typeck/src/lib.rs:22-23`, `check.rs:37-38`) and the
`takes_full` column of `shared_bodies_check_what_the_full_check_does`
(`items.rs:1216-1290`) go, every program there taking the shared path.
The driver's `HirDumps` keeps a full check only for a std that alone
gives a diagnostic (`shared`,
`crates/nova-driver/src/lib.rs:353-371`); its `fallbacks` list and both
`fallbacks()` (`:346`, `:382-387`, `:654-657`) go, and its guard
(`:2044-2189`) drops the fallback checks (`:2144-2166`): every root,
the `std_bodies_*` cases among them, is then checked on the shared
path, and the loop's comparison of each with the full check
(`:2105-2118`) is what holds the fix. **N:** the two `return None`
lines (`selfhost/src/main.nova:483`, `:683`), the trigger
(`selfhost/src/typeck.nova:287-315`) and its test
(`selfhost/src/typeck_tests.nova:400-412`) go; `mir_of` and `hir_of`
return their dump, not an `Option`, and their callers' second, full call
(`main.nova:447-452`, `:640-645`) goes.

**The behaviour changes** (the plan's "rulings where a fix changes a
program"; D10 rules them, and the CHANGELOG says them under "Fixed"):
1. A program that implements a trait of its own on a std type, with a
   method of a name std's bodies call on it, failed with an error inside
   std's code (E0015, E0014 or E0016 at std's call); it now compiles.
   §2.4's first program checks clean.
2. A program whose inherent method on a std type has the name of a
   method std's bodies call on that type took over std's call; std
   keeps its own. The one such call the research found is `ui::ssr`'s
   `stdout().flush()` (`std/ui/ssr/lib.nova:306`), so §2.4's second
   program's `flush` no longer runs there.
3. The 14 `std_bodies_*` cases dump no std diagnostic, on either side;
   the program's own stay (E0074 for `std_bodies_map_new`'s `Map::new`).

No golden program, example or N source calls on a std type a method
std's bodies call on it (the research's grep and reading); the
prototype runs every golden and example before and after (§6). The fix
makes Nova do what its documentation says (`docs/stability.md:114-115`),
before `1.0.0`, under the approved spec and ADR (ADR 0062 decision 5);
no exception is needed. **A golden,** `tests/runtime/std_bodies_keep_their_impls.nova`
and `.stdout`: §2.4's `trait Mine` with `impl Mine for Stdout { fn
flush(self) -> Int { 7 } }`, and `main` printing `call(stdout())` through
`fn call<T: Mine>(x: T) -> Int { x.flush() }`, which today is E0015 in
std and then prints `7`; it runs three ways and `--release`, and
`wasm_tests.rs`'s `LEFT_OUT` (`:2950-2961`) gains it, "std/io".

### 3.4 Float `%` (D11)

**The semantics,** on every backend: `a % b` is C's `fmod(a, b)`, `a -
n × b` with `n` the quotient truncated toward zero, computed exactly:
the sign of `a`, `|a % b| < |b|`, as `Int`'s `%` truncates. NaN when
either is NaN, `a` is infinite or `b` is zero, with no panic, as `1.0 /
0.0` is an infinity; `a` when `b` is infinite and `a` finite; a zero `a`
keeps its sign. LLVM's `frem`, C's `fmod` and JS's `%` are each defined
so **[general knowledge; the golden checks each backend]**. `%=`
follows.

**LLVM, both `.ll` emitters:** the float arm emits `frem double`
(`crates/nova-codegen-llvm/src/lib.rs:691-696`;
`selfhost/src/emit_ll.nova:610-617`), the same text on both sides, and
the bail goes. No `declare`, no `RtFunc`: LLVM lowers `frem` to a call
of `fmod` **[general knowledge; the prototype reads `clang-18`'s
object]**, which the link's `-lm` on Unix
(`crates/nova-driver/src/link.rs:195-203`; N
`selfhost/src/driver.nova:525-538`) and `msvcrt.lib` on Windows
(`link.rs:154-164`) provide.

**Cranelift:** 0.105.4 has no float remainder and no `fmod` in
`ir::LibCall` (the research read its source). So `declare_runtime`
declares `fmod` as an ordinary import, `Linkage::Import`, `(f64, f64) ->
f64` in the ISA's default convention, **only when the module holds a
`Bin` `Rem` on `Float`** (a scan of MIR's statements, as the WASM
backend scans for host functions, `crates/nova-codegen-wasm/src/lib.rs:240-263`),
and the float `Rem` arm (`crates/nova-codegen-cranelift/src/lib.rs:862-866`)
calls it. A program without one declares, imports and links nothing
new. `nova build` links the object's `fmod` as the `.ll`'s; `nova run`'s
JIT finds it on Linux through §3.5's lookup, on macOS and Windows through
its own. A program's own `extern "C" { fn fmod(a: Float, b: Float) ->
Float }` names the same import, which `declare_function` accepts again
with the same signature **[general knowledge; the prototype checks]**.
Not an `RtFunc`: every `.ll` declares every `RtFunc`
(`crates/nova-codegen-llvm/src/lib.rs:100-103`), so one would change
every compared `.ll` and N's table (ADR 0058 §16).

**WASM:** WebAssembly has no `f64` remainder **[general knowledge]**.
The backend imports `env.float_rem`, `(f64, f64) -> f64`, when a
function holds a float `Rem`, after the runtime's host functions and
before std's `extern "js"` ones (`lib.rs:265-290`); `Layout`
(`:120-140`) gains `float_rem: Option<u32>`, its function index, since
`hosts` is keyed by `RtFunc`; a float `Rem`, where `bin` is called
(`:855`), is `call float_rem`. The shim's `host`
(`crates/nova-codegen-wasm/src/shim.rs:62-84`) gains one arm:

```rust
        "float_rem" => "  float_rem: (a, b) => a % b,\n",
```

**The JS side, exactly.** `app.js` holds only the host functions its
module imports (`shim.rs:186-230`): a program without a float `%` gets
the same `app.wasm` and `app.js`, byte for byte; one with it gets the
import and one `env` line. `init`, its options `wasm` and `print`, and
`dist/`'s files are unchanged, so 6.2's promise
(`docs/stability.md:28-33`) is not touched; `app.wasm`'s imports and
the rest of `app.js` are outside it (`:69-71`). The playground
(`tools/playground/`) runs the `app.js` the backend makes
(`runner.js:64`) and instantiates its own compiler with no import
(`compiler.js:59`): none of its files changes, and a float `%` program
runs there.

**The tests that held the error** change with it: `LL_BINS` gains
`Rem` on `Float` (`crates/nova-cli/tests/selfhost.rs:6116-6134`);
`LL_ERRORS` loses "float %", 4 (`:6138-6148`); `FLOAT_REMAINDER_WORDS`
and `FLOAT_REMAINDER_CASE` (`:5206-5209`) and `check_ll`'s branch for
them (`:5351-5372`) go; the mismatch report's sample (`:1973`, `:2084`)
takes another emitter error; `the_ll_dump_is_what_build_release_writes`
(`:6805-6870`) expects the case's `.ll` as the others'; the probes
"check float %" and "build float %" (`:7429-7433`, `:7684`,
`:7727-7731`) stay, comparing what both sides now say; the driver's
(`crates/nova-driver/src/lib.rs:2343-2346`, `:2390`, `:2426`), N's
emitter's (`selfhost/src/emit_ll_tests.nova:185`) and the WASM
backend's (`crates/nova-codegen-wasm/src/lib.rs:2071-2094`) tests
assert the instruction or the import. `cases/mir/ll_a_float_remainder_errs.nova`
becomes `ll_a_float_remainder.nova`, since it no longer errs.

**The golden,** `tests/runtime/float_remainder.nova` and `.stdout`,
each line one `println`:

| Expression | Prints |
|---|---|
| `5.5 % 2.0` | `1.5` |
| `-5.5 % 2.0` | `-1.5` |
| `5.5 % -2.0` | `1.5` |
| `-5.5 % -2.0` | `-1.5` |
| `0.75 % 0.5` | `0.25` |
| `100000000000000000.0 % 3.0` | `1` (exact; `a - trunc(a / b) * b` gives `0`) |
| `1.0 % 0.0` | `NaN` |
| `-0.0 % 1.0` | `-0` |
| `3.0 % inf` | `3` |
| `inf % 2.0` | `NaN` |
| `x`, 10.5, after `x %= 4.0` | `2.5` |

`inf` is `"inf".parse_float().unwrap()`, as `tests/runtime/float_bits.nova:31`
makes one; a NaN is printed, never its bits, which arithmetic may give
differently per backend (`float_bits.nova:5-6`). It runs under `nova
run` and `nova build` (`golden_three_ways`,
`crates/nova-cli/tests/run_tests.rs:12777-12805`), `--release`
(`release_golden_suite`, `:1797`, which walks every top-level golden
with a `.stdout`, `crates/nova-cli/tests/golden/shared.rs:170-215`), S1's
build in the Selfhost job (`selfhost.rs:6960-6977`), and `--target
wasm` under Node, in the WASM gate's list
(`crates/nova-cli/tests/wasm_tests.rs:1974-2050`). The table's values
are C's `fmod`'s; the prototype writes the `.stdout` from `nova run` and
checks it against the table.

### 3.5 Issue #3: libm on Linux (D12)

**In `nova-runtime`,** a module `jit`, compiled on Linux only
(`#[cfg(target_os = "linux")]`):

```rust
/// How the JIT finds a name on Linux, beside cranelift-jit's own
/// lookup: the process's symbols, `dlsym(RTLD_DEFAULT, name)`, as
/// cranelift-jit's lookup searches them, then the C math library's,
/// which a process loads only when something needs it (issue #3).
/// `None` for a name neither holds.
pub fn lookup(name: &str) -> Option<*const u8>;
```

`libm.so.6` is opened once, `dlopen(…, RTLD_NOW | RTLD_LOCAL)`, its
handle kept in a `std::sync::OnceLock<usize>` (0 when the open failed)
for the life of the process, then `dlsym(handle, name)` per lookup.
**When the open fails** (musl keeps libm inside its libc, which the
first search has searched; a system without `libm.so.6`), every lookup
gives what the default gives, and a name nothing holds is E0902, its
words unchanged (`crates/nova-driver/src/lib.rs:806-826`). A name with a
NUL in it gives `None`. `libc` is already `nova-runtime`'s Unix
dependency (`crates/nova-runtime/Cargo.toml:53-54`): no new crate, no
`Cargo.lock` line. Not part of the runtime's C ABI: no `nova_rt_`
symbol, no `RtFunc`. The `unsafe` is the two calls, each commented, for
6.6's inventory.

**In `compile_jit`** (`crates/nova-codegen-cranelift/src/lib.rs:79-84`),
after the runtime's symbols:

```rust
    #[cfg(target_os = "linux")]
    builder.symbol_lookup_fn(Box::new(nova_runtime::jit::lookup));
```

cranelift-jit tries its table, then its lookup functions, the last added
first, its own default last (its `backend.rs:142-146`, `:217-231`, read
at 0.105.4). So the default search runs inside `lookup`, before libm's:
whatever resolves today resolves to the same address, and only a name
the process lacks reaches libm. macOS and Windows do not change.

**What resolves:** every libm function an `extern "C"` names, on glibc:
`sqrt`, `pow`, `cbrt`, `sin`, `floor`, `fmod` (§3.4's import) and the
rest; `llabs` stays libc's.

**The tests.** `extern_ffi_run` (`crates/nova-cli/tests/run_tests.rs:484-500`)
loses its `cfg_attr` ignore, and its doc (`:468-483`) says the JIT finds
libm on Linux since 6.3, which fixed issue #3, with no link to an
account; it then runs `sqrt`, `pow` and `llabs` under `nova run` in the
Test job's main step on all three systems (`.github/workflows/ci.yml:73-78`),
Linux's among them: the gate's test. **And its kin:** a golden,
`tests/runtime/extern_libm.nova` and `.stdout`, declares `fmod`, `sin`,
`floor`, `exp`, `log` and `cbrt` and prints each at an input whose
result is exact (`fmod(5.5, 2.0)`, `sin(0.0)`, `floor(-2.5)`,
`exp(0.0)`, `log(1.0)`, `cbrt(27.0)`), so three systems' libms print
alike; `extern_libm_run` and `extern_libm_build_standalone` run it as
`extern_ffi`'s two tests do (`:484-509`), `release_golden_suite` and S1
build it, and `LEFT_OUT` gains it, "E0090 (an extern block)". A unit
test in `nova-runtime`, on Linux, finds `sqrt` and `llabs` through
`lookup` and gives `None` for a name no library has.

**The advisory step** runs `-- --ignored` (`ci.yml:119-121`): no longer
ignored, `extern_ffi_run` leaves it for the main step. Its comment's
sentence naming the test is rewritten, a comment only (§4). **"Fixes
#3"** is in the pull request's body (§7), which closes the issue at the
merge.

### 3.6 What N changes, and the bootstrap

- **N changes** (ADR 0056 §16, ADR 0058 §16): its AST (`AttrArg`,
  `FunctionSig`'s `attrs`, `deprecation`), AST dump, parser (arguments;
  the body prefixes), resolver (`KNOWN_ATTRIBUTES`, members validated,
  E0107), type checker (the two tables, E0106; the impl filter; the
  trigger gone), `main.nova` (the fallback's `None`s) and `.ll` emitter
  (`frem`), in the same commit as S0's part each time (§7). **Not:**
  the JIT (N has none), `nova doc` and the outline, the language
  server, the formatter, and WASM, which are S0's alone (ADR 0048, ADR
  0058 §16).
- **The bootstrap** (`the_bootstrap_holds_s1_s2_s3`,
  `crates/nova-cli/tests/selfhost.rs:8560-8591`): N's source holds no
  attribute but `@test`, no float `%` and no impl on a type it does not
  own (grep of `selfhost/src`), and std deprecates nothing. So nothing
  6.3 fixes changes how N compiles; S1, S2 and S3 change by N's own new
  code and must stay equal, and a difference between the emitters is
  caught first by the `.ll` differential.

### 3.7 Departures, in one place

Each is recorded in ADR 0065 (§8):
1. **Float `%` on Cranelift and WASM (D11).** The plan's scope says "in
   both `.ll` emitters" (`docs/phase-6-plan.md:536-537`), ADR 0058
   (`:885-886`) and `nova-spec/14-CODEGEN.md:85-87` name `--release`
   only, but every backend refuses it and the plan's gate asks the cases
   to pass under `run` and `build` too (`:540`): all three are fixed.
2. **The outline in `nova-doc` (R1).** The plan's 6.3 entry does not
   name it; ADR 0064 §12 and the user's R1 of 6.2 put it here.
3. **The language server's hover (D5).** The plan says "tagged by the
   language server" (`:533`); hover shows the note too.
4. **ADR 0008 §1's identifier-only arguments (D1).** A string argument,
   and attributes on members (methods, trait methods, an impl's
   consts), where §1 says "item-level" (`:32`). Its "always an error"
   holds: E0082, E0083, E0107, and P0001 for an attribute on an
   associated type.
5. **ADR 0064 §12's wording.** "What the outline does not hold" names
   the two blind spots (`:404-412`), which 6.3 closes, and "What fails"
   (`:398-404`) gains cases (§3.2): a dated note, not an edit.
6. **The size.** About 1,500 to 2,900 lines, estimated, against the
   plan's 1,000 to 2,000 (`:544-545`); `@deprecated` in two compilers is
   most of it.
7. **`docs/stability.md:154` (D14),** promise text approved in 6.2,
   edited by the user's word (§3.1.10).

## 4. CI

**No new job, step, tool, crate, rustup target or `Cargo.lock` line.**
One edit to a workflow, a comment only: in the Test job's advisory step
(`.github/workflows/ci.yml:113-116`), the sentence

> `--no-fail-fast` is what lets them run on ubuntu: without it cargo
> stops after the first test binary with a failure, and `extern_ffi_run`
> (ignored on Linux only, issue #3) fails in `run_tests`, long before
> `nova-runtime`'s binary.

becomes

> `--no-fail-fast` is what lets them run whatever fails first: without
> it cargo stops after the first test binary with a failure, and an
> ignored test that fails in an earlier binary would stop the step long
> before `nova-runtime`'s.

**What each job runs newly:**
- **Test** (ubuntu-24.04, windows-latest, macos-latest; `ci.yml:24-121`):
  in `cargo test` (`:73-78`), the new unit tests of `nova-parser`,
  `nova-ast`, `nova-fmt`, `nova-resolver`, `nova-typeck`, `nova-doc`,
  `nova-lsp`, `nova-runtime`, the three backends and `nova-driver` (the
  guard without fallbacks, the registry tests); the goldens
  `float_remainder`, `std_bodies_keep_their_impls`, `extern_libm` and
  the `deprecated/` directory under `run` and `build`; `extern_ffi_run`,
  now on Linux too; the WASM gate's `float_remainder` and
  `deprecated/` (§5) under Node; the stability snapshots with §3.2's
  lines. On Linux, `release_golden_suite` builds the new top-level goldens with
  `clang-18` (`:53-78`). `nova fmt --check std examples selfhost`
  (`:82-83`) as before. The advisory step (`:119-121`) runs one test
  fewer on Linux.
- **Selfhost** (three systems; `:164-237`): the differential with the
  new cases and the name fuzzer's E0107 (`:189-190`); on Linux, S1
  builds the golden suite with the new goldens (`:210-215`), the
  bootstrap (`:225-233`) and N's own tests (`:234-237`).
- **Browser and Playground** (`:281`, `:375`): none of their files
  changes; they run as before.
- **Rustfmt, Clippy and MSRV** (`:413`, `:434`, `:454`): the new Rust.
  `nova_runtime::jit` compiles on Linux only, which Clippy's Linux leg
  lints and the MSRV job (ubuntu-latest, `:456`) checks with 1.78.
- **Installed nova, Packaged nova, VS Code:** unchanged. **Release:** no
  run, 6.3 changing none of its pull-request paths
  (`.github/workflows/release.yml:15-26`); Benchmarks run on `main`
  after the merge.

**Time (estimated):** the differential gains about 40 to 60 case files
and one fuzzer attribute; the shared path stops resolving and checking
78 roots again in full (ADR 0056 `:442-452`), in S0's dumps and N's,
which saves time in the guard and in the Selfhost job's dumps. The
Selfhost job's Linux line is the risk (§9 risk 2).

## 5. Testing

Test first: each test seen to fail before its code. No test touches the
internet; fixed temporary names, `nova-deprecated-test-<name>`,
`nova-float-rem-test-<name>` and `nova-libm-test-<name>`; 1.78's forms;
no `unwrap()` outside tests; rustdoc on every new public item.

1. **Unit tests, S0.** `nova-parser`: a string, a raw string, an
   identifier and a string together; the two new P0001s, words
   included; attributes before a method, an `async` method, an impl's
   const, a required and a provided trait method, among docs; P0001
   before a trait's and an impl's associated type; an `@` before a
   field still P0001. `nova-ast`: `deprecation`; the dump of a string
   argument and of a `FunctionSig`'s attributes. `nova-fmt`: a string
   with escapes and a raw string come back as written; a comment
   between a method's attribute and its `fn` keeps its place; a second
   run changes nothing. `nova-resolver`: E0107's six rules, words,
   labels and notes, rule 1 in each kind; E0083, E0082 (no fix) and
   E0085 on members; E0082's list. `nova-typeck`: in two modules, E0106
   at each kind of use (§3.1.5), one label, none in the item's module,
   at an `import` or for a compiler-written call, one a span, one
   inside a deprecated item; **never inside std,** with a std whose
   `core` text deprecates a `pub fn` another std module calls, given to
   `nova_resolver::resolve_program_with_std` as std's modules, the
   shared check equal to the full one; **the impls fix,** §2.4's two
   programs giving no std diagnostic, shared equal to full, and every
   program of `shared_bodies_check_what_the_full_check_does` on the
   shared path. `nova-doc`: `SHAPES`'s outline (§3.2); a binding; a
   deprecated item, inherent method and provided trait method; a
   reworded note leaving the outline equal; the page's paragraph, escaped; a trait impl's methods
   absent from the HTML. `nova-lsp`: the tag in both conversions; the
   hover's note on a deprecated function, method and trait method, and
   none on another. The backends: `frem double` in `compile_ir`;
   Cranelift declaring `fmod` only for a float `Rem`; WASM importing
   `env.float_rem` only then, `shim(&["float_rem"])` holding its line
   and `shim(&["println"])` not (`crates/nova-codegen-wasm/src/shim.rs:228-260`).
   `nova-runtime`, on Linux: `jit::lookup` finds `sqrt` and `llabs`, and
   gives `None` for a name no library has and for one with a NUL.
2. **N's own tests** (`selfhost/src/*_tests.nova`): the parser's string
   argument and body attributes; `emit_ll_tests.nova:185` expecting
   `frem`; the trigger's test gone; the resolver's and checker's where N
   tests their S0 counterparts.
3. **The differential's cases** (S0 == N; a file, a directory with
   `main.nova` or a package, dropped into its mode's directory,
   `selfhost.rs:2546-2600`):
   - AST, `cases/`: a string argument; attributes on a method, an
     impl's const, a required and a provided trait method; the two new
     P0001s and the associated type's.
   - Resolution, `cases/resolve/`: one case per E0107 rule and kind
     (about 11); the well-formed forms; `@test` on a method, an unknown
     attribute on one, `@test("x")`.
   - HIR, `cases/check/`: `deprecated_uses/` (`main.nova`, `old.nova`)
     with every kind of use in `main.nova` and the same uses in
     `old.nova`; an import alone; a use in a deprecated item; a
     signature's and a bound's E0106; one case in `cases/check-wasm/`,
     one in `cases/check-test/`. The 14 `std_bodies_*` cases stay, their
     dumps changed on both sides.
   - A modified std, beside
     `a_trait_a_shared_std_module_exports_keeps_its_id_in_each_program`
     (`selfhost.rs:1215-1240`), on `std_copy` (`:1201-1212`): N's HIR
     dump of a program calling a std copy's deprecated `pub fn` warns at
     the program's use and nowhere in std (S0's std is built in; its
     unit test covers its side).
   - MIR and `.ll`, `cases/mir/`: `ll_a_float_remainder.nova` and a
     `%=` on a float field. Probes (`:7520-7552`, `:8120`): N's `check`
     of a package with an E0106 prints S0's header and loci.
4. **Goldens and run tests:** `float_remainder`,
   `std_bodies_keep_their_impls` and `extern_libm` under `nova run`,
   `nova build`, `--release` through the walk, and S1's build; WASM's
   gate for the first, `LEFT_OUT` for the others. `tests/runtime/deprecated/`
   (`main.nova`, `old.nova`, `main.stdout`), laid out as
   `tests/runtime/modules/` (`run_tests.rs:700-722`): `old.nova`
   deprecates a function, a const, a record, a sum, a trait's method and
   an inherent method, and uses each; `main.nova` imports and uses each
   once; four tests, under `nova run`, `nova build`, `nova build
   --release` (under `NOVA_REQUIRE_CLANG=1`) and `--target wasm` with
   Node, check the output against `main.stdout` and standard error's
   E0106 headers, in order, one per use in `main.nova`, none for
   `old.nova`. `extern_ffi_run`, unignored. **Registries**
   (`crates/nova-driver/tests/registry.rs:91`, `:145`): a registry
   dependency's own use of its other module's deprecated item shows and
   counts no E0106; a path dependency's shows; a program's use of a
   registry dependency's deprecated item shows. **The language server**
   (`crates/nova-cli/tests/lsp.rs`, beside `:1058`): a two-file program's
   E0106 carries the tag, and hover on the use shows the note.
5. **The stability snapshots** change by §3.2's lines alone; the help
   snapshots do not.

**Mutants,** once in the prototype, recorded in ADR 0065, each caught:
the filter dropped from each of S0's seven lookups and N's six, one at a
time; the filter's test reversed; a warning inside std, or in the
item's own module; a secondary label at the item (the registry test);
the note dropped from N's words; E0107's rule 3 removed; an attribute
before an associated type dropped silently; a string argument printed
from its value; ` { ... }`, a trait impl's methods or the `@deprecated `
prefix left out of the outline; the tag left out; `frem` replaced by
`fdiv` in N alone (the `.ll` differential) and in both (the golden);
`fmod` declared in every module; `float_rem` as
`a - Math.trunc(a / b) * b` (the golden's `1e17` line); `jit::lookup`
without libm's search (`extern_ffi_run` on Linux). One must pass: a
reworded note. One may, recorded if it does: libm searched before the
process's symbols, which finds the same addresses.

## 6. The prototype

A local branch from the spec's commit, never pushed, before the plan,
as 6.2's. It finds out, first:
1. **`frem`:** `clang-18 -O2` lowers the golden's `frem double` to a
   call of `fmod`, which the link resolves; both emitters' `.ll` equal.
2. **Cranelift's `fmod`,** declared only on need, under `nova run` (the
   JIT, through §3.5's lookup) and `nova build`; beside a program's own
   `extern "C" fn fmod`.
3. **The WASM import:** JS's `%` gives C's `fmod`'s values on the
   golden under Node, signed zero and NaN included.
4. **The dlopen:** locally, on glibc 2.39, the version Ubuntu 24.04
   ships **[general knowledge]**, `extern_ffi_run` and
   `extern_libm` pass under `nova run`; `readelf -d` of a `nova` built
   at `f9fba95e` names no libm; a failed open (a wrong name, in a
   throwaway build) leaves E0902 as today. macOS and Windows are first
   seen in the pull request's CI.
5. **The snapshot diff:** §3.2's counts from `Site::outline` itself.
6. **The impls fix:** every golden run and every example built before
   and after, outputs equal; the 14 cases; the guard with no fallback;
   S1 == S2 == S3; the time the guard saves.
7. **The differential:** N's E0106 and E0107 equal S0's on every case;
   `selfhost.rs`'s time before and after.
8. **The formatter's round trip;** `nova fmt --check std examples
   selfhost` clean. **1.78** on the new Rust, if the local toolchain
   has it, else first in the pull request's MSRV job. **§5's mutants.**

**No draft pull request** (recommended): issue #3's hard case, Linux on
glibc 2.39, can be run locally; the pull request's own CI is the first
run on macOS and Windows, and a difference there is fixed in the
review's fixes, as 6.2 did. If the prototype finds a decision cannot
hold, the user is asked before the plan.

## 7. The cut

One pull request (D13), "Phase 6.3: before the freeze (`@deprecated`,
the two kept bugs and issue #3)", its body saying "Fixes #3", in tasks,
test first, each a commit, merged by rebase on the user's word:
1. `docs: the Phase 6.3 spec is approved`;
2. `Plan Phase 6.3: before the freeze, and the spec's dated amendment`;
3. `nova-runtime, nova-codegen-cranelift: the JIT finds libm on Linux
   (fixes #3)` (§3.5; `extern_ffi_run`, `extern_libm`, the comment of
   §4);
4. `codegen: float % on every backend, in S0 and N` (§3.4), after 3,
   since Linux's JIT finds `fmod` through its lookup;
5. `typeck: std's bodies see std's impls alone, in S0 and N, and the
   fallback goes` (§3.3);
6. `nova-doc: the outline shows a trait impl's body and a default
   body` (§3.2, the snapshots);
7. `@deprecated: the attribute in both parsers and resolvers, E0107,
   and the formatter` (§3.1.1 to §3.1.4, §3.1.9's fuzzer);
8. `@deprecated: the warning E0106 in both type checkers` (§3.1.5,
   §3.1.6; `deprecated/`, the registry tests);
9. `@deprecated: the language server and nova doc` (§3.1.7, §3.1.8);
10. `docs: the stability promise names @deprecated and E0106` (§3.1.10);
11. `6.3: the review's fixes`;
12. `docs: ADR 0065, before the freeze, and the notes for 6.3` (§8).

Each commit leaves the workspace's tests, the differential and `nova
fmt --check` passing, S0 and N changed together where both have the
part. About 1,500 to 2,900 lines of code and tests (the research's
estimate; the plan says 1,000 to 2,000), plus about 75 snapshot lines,
ADR 0065's 200 to 350 and the notes.

## 8. Records

- **ADR 0065, `docs/adr/0065-before-the-freeze.md`:** D1 to D14 quoted;
  the attribute (its grammar and AST, members, targets, E0107's rules);
  E0106 (the rule, a use, the words, one label, the tables); the
  language server, `nova doc` and the outline; std deprecating nothing;
  the blind spots closed; the impls fix (the filter, what does not
  change, the fallback gone, the behaviour changes); float `%` (the
  semantics, three backends, the JS side, the promise untouched); issue
  #3 (the lookup, its failure, the tests); §3.7's departures; the
  prototype's figures (the snapshot counts, the time, the mutants).
  Consequences: 6.5 may deprecate rather than break the handler type;
  6.6's `unsafe` inventory gains `dlopen` and `dlsym`; 6.7a's error
  index gains E0106 and E0107; the freeze has its remedy.
- **`docs/stability.md`:** §3.1.10's bullet.
- **`CHANGELOG.md`'s `[Unreleased]`,** after 6.2's lines, each entry
  ending "(6.3, ADR 0065)": **Added:** `@deprecated("note")`, its
  targets, E0106 at each use outside the item's module with the note,
  never from std's own code, a registry dependency's hidden; E0107;
  attributes on methods and trait methods; the language server's tag
  and hover, `nova doc`'s "Deprecated: note"; std deprecating nothing
  yet; the snapshots holding a trait impl's body, a default body and a
  deprecation. **Changed:** `docs/stability.md`'s bullet (§3.1.10);
  E0082's list naming `deprecated`. **Fixed:** std's code no longer
  seeing a program's impls (E0015 inside std gone; `ui::ssr`'s
  `stdout().flush()` std's again); float `%` under `nova run`, `nova
  build`, `--release` and `--target wasm`, as C's `fmod`, where it was
  an internal compiler error on every backend; `nova run` finding
  libm's functions on Linux, "Fixes issue #3".
- **The plan's 6.3 entry:** a dated note after `:548`, as 6.2's
  (`:505-527`): what was built, the figures, the departures; "This
  plan's `path:line`s stay `4fe11d55`'s."
- **The master spec:** a dated note under Phase 6, after 6.2's
  (`nova-spec/00-MASTER-SPEC.md:979-993`): item 2's freeze has its
  remedy, `@deprecated`, and the two kept bugs and issue #3 are fixed
  before it.
- **The catalog's two rows** (§3.1.9), added as earlier phases added
  theirs. **Dated notes, not edits:** `nova-spec/11-PARSER.md`, after
  the grammar's notes (`:187-201`): a string argument, and attributes on
  methods, trait methods and an impl's consts;
  `nova-spec/12-TYPESYSTEM.md` §8: E0106's rule, and std's bodies seeing
  std's impls alone; `nova-spec/14-CODEGEN.md`, after its `:85-87`
  paragraph: float `%` on every backend; ADR 0008 §1
  (`:32-140`): string arguments, members, E0107; ADR 0056 (`:410-426`,
  `:1220-1221`): the bug fixed in both, the fallback gone; ADR 0058
  (`:320-331`, `:885-886`): float `%` emitted; ADR 0061 (`:391-393`):
  both kept bugs fixed; ADR 0064 §5 (`:203-218`, `@deprecated` built)
  and §12 (`:398-412`, both blind spots closed, "What fails" grown).
  ADR 0025's and ADR 0037's lines on issue #3 (`0025:107`, `:312`;
  `0037:456`) stay as history; ADR 0065 names them.

Each note and the ADR take the day of the commit that writes them; the
user's decisions stay 2026-12-01.

## 9. Risks

1. **Two compilers** (the plan's risk 6, `:788-790`): the parser,
   resolver and checker change in both, and a difference fails the
   differential, which is the guard; the cost is size and time.
2. **The Selfhost job's time:** new cases and a fuzzer attribute;
   Linux's line (80 s) was passed once on #154 (ADR 0063); if this pull
   request's run is over a line, the user is asked with the merge
   question, as 6.1's R5.
3. **libm on other Linuxes:** a system without `libm.so.6` (musl, whose
   libc holds libm) degrades to today's lookup; only Ubuntu's glibc is
   tested.
4. **Floating point across backends and systems:** the golden's values
   are exact, and NaN is printed, never its bits; `extern_libm`'s inputs
   are exact too.
5. **The impls fix's reach:** a program outside the repository that
   relied on std's bodies seeing its impls changes; only the
   repository's programs were checked; it is a fix, under "Fixed".
6. **A use E0106 misses:** a site left out of both compilers is not
   caught by the differential; the cases and unit tests hold each kind
   of use (§5).
7. **Snapshot churn:** about 75 lines in 8 files, read once in review.
8. **The size,** above the plan's (§3.7).
9. **Windows' JIT** still misses C functions that its CRT defines
   inline, such as `time` (`nova-spec/20-STDLIB.md:1063-1067`); not
   6.3's.

## 10. Not in 6.3

- `@deprecated` on record fields, variants, associated types, an
  impl's consts, `extern` functions and modules; a bare `@deprecated`,
  or `since = "..."` (each additive later); deprecating a command, flag
  or `nova.toml` key, the policy's other half, built when one is to go.
- A std deprecation (D7); 6.5 decides its handler change.
- Completion tags, semantic-token modifiers, `SymbolTag`, a quick fix
  for E0106; a way to silence it; hiding deprecated items by edition
  (`docs/stability.md:142-143`).
- `nova doc`'s HTML for a trait impl's methods or a default body.
- JIT symbols beyond libm, on any system; N's JIT.
- The rest of ADR 0061's backlog (P10); the error index (6.7a); the
  `unsafe` inventory (6.6).
- Any new crate, `Cargo.lock` change, CI job or tool.

## 11. Decisions

The user's, of 2026-12-01, after "เริ่ม 6.3 ได้เลย" ("start 6.3"), quoted as
given: each option's name in Thai ends "(แนะนำ)", "recommended"; the text
after it says what was chosen.

- **D1** "@deprecated("note") บังคับ 1 string (แนะนำ)":
  `@deprecated("note")`, exactly one string, required, no interpolation;
  in S0's and N's ASTs and parsers; ADR 0008 §1's identifier-only
  arguments departed from, recorded (§3.1.1, §3.7).
- **D2** "top-level + method (แนะนำ)": top-level functions, records, sum
  types, traits and consts; inherent methods and trait methods;
  attributes parsed inside impl and trait bodies in both parsers
  (§3.1.2, §3.1.4).
- **D3** "error ใหม่ E0107 (แนะนำ)": a new resolver error, E0107, for a
  misplaced or malformed `@deprecated`; the fuzzer's `@deprecated(soon)`
  gives it (§3.1.4, §3.1.9).
- **D4** "E0106, ทุกจุดใช้นอก module (แนะนำ)": E0106 from the type
  checker at each use outside the item's module, never inside std, not
  at an import, on every backend and in the playground (§3.1.5, §3.1.6).
- **D5** "tag DEPRECATED + note ใน hover (แนะนำ)": E0106 tagged
  `DEPRECATED`; hover shows the note; `lsp-types` 0.97.0 as it is
  (§3.1.7).
- **D6**
  "หน้า doc มี "Deprecated: note", outline นำหน้าด้วย @deprecated (แนะนำ)":
  the page shows "Deprecated: note"; the outline's line starts
  `@deprecated `, without the note (§3.1.8).
- **D7** "ไม่ deprecate อะไร (แนะนำ)": std deprecates nothing; the cases
  and goldens use packages of their own (§3.1.9, §5).
- **D8** "binding + method (+67 บรรทัด) (แนะนำ)": a trait impl's
  bindings and methods under its type-side line, about 67 lines more in
  8 snapshots (§3.2).
- **D9** "ต่อท้าย " { ... }" (แนะนำ)": a provided method's line ends ` {
  ... }`, 8 lines (§3.2).
- **D10** "กรอง lookup ใน body ของ std + ลบ fallback (แนะนำ)": while a
  std body is checked, impl lookups skip the program's impls, in S0 and
  N; the fallback and its trigger removed; the CHANGELOG's "Fixed"
  (§3.3).
- **D11** "แก้ทั้งสาม backend (แนะนำ)": `frem` in both `.ll` emitters,
  `fmod` from Cranelift, a WASM host import; a new golden run every way;
  the plan's scope departed from, recorded (§3.4, §3.7).
- **D12** "dlopen libm.so.6 บน Linux (แนะนำ)": on Linux the JIT's lookup
  opens `libm.so.6`, in `nova-runtime`; `extern_ffi_run`'s ignore
  dropped; the pull request says "Fixes #3" (§3.5).
- **D13** "PR เดียวตามแผน (แนะนำ)": one spec, prototype, plan and pull
  request; the tasks consecutive commits (§7).
- **D14** "แก้ให้ตรงของจริง (แนะนำ)": "(which arrives before `1.0.0`)"
  goes and the bullet names `@deprecated("...")` and E0106; recorded in
  ADR 0065 as P1 to P3 were in ADR 0064 (§3.1.10).

**Made in this spec, each (recommended, not asked), approved with it:**

1. The title and file names: `...-phase-6-3-before-the-freeze-design.md`
   and ADR 0065 `before-the-freeze`, the plan's "before the freeze".
2. `AttrArg` (`Ident`, `Str`) in both ASTs; `FunctionSig::attrs`; one
   `deprecation` helper read by the checker, `nova doc` and the language
   server (§3.1.1).
3. A plain or raw string; an interpolated one P0001 with its words, not
   E0107; the new words for any other argument (§3.1.1).
4. Attributes before a member's `fn` and `const`; before an associated
   type P0001 "an attribute cannot go on an associated type"; fields,
   variants and `extern` functions as today (§3.1.2).
5. The formatter prints a string argument from its source text;
   `member_start` takes the first attribute (§3.1.3).
6. `KNOWN_ATTRIBUTES` `["test", "deprecated"]`; E0082's fix on a
   function only; E0083, E0082 and E0085 on members (§3.1.4).
7. E0107's six rules in their order, their words, labels and notes;
   `@deprecated` not on an impl block, import, module, extern block,
   impl const or trait impl's method (§3.1.4).
8. E0106's words, "`{name}` is deprecated: {note}", one label at the
   use and nothing else, so a registry dependency's warnings stay
   hidden; the names of methods (§3.1.5).
9. What a use is, and is not; a use inside a deprecated item still
   warns; one E0106 a span; E0106 from the item passes too, in
   `ITEM_CODES` and `BODY_CODES` (§3.1.5).
10. The two tables in `ItemTables`, rebased; N's nested `Map` (§3.1.5).
11. Hover's `**Deprecated:** NOTE` before the docs, read from the merged
    AST; no completion tag (§3.1.7).
12. `nova doc`'s `<p class="note">Deprecated: NOTE</p>` before the
    docs; the search index unchanged (§3.1.8).
13. The catalog's two rows; the fuzzer's seventh attribute (§3.1.9).
14. The blind spots' fields read by the outline alone, the HTML pages
    unchanged; bindings then methods, each sorted (§3.2).
15. One `visible_impls` per checker over every body lookup;
    normalisation unfiltered; `check_program_shared` returning
    `Checked`; the guard asserting the shared path (§3.3).
16. The golden `std_bodies_keep_their_impls` (§3.3).
17. Float `%` as C's `fmod`; `fmod` imported by Cranelift only on need;
    `env.float_rem` as JS's `%`, its own `Layout` slot; no `RtFunc`; the
    case renamed; the golden's table (§3.4).
18. `nova_runtime::jit::lookup`, the default search first, then libm's;
    `OnceLock`; a failed open degrading to today's; E0902's words kept
    (§3.5).
19. The golden `extern_libm` at exact inputs (§3.5).
20. The advisory step's comment rewritten, the only workflow edit (§4).
21. The `deprecated/` golden directory under every backend; the registry
    and language server tests; the playground and its tests unchanged
    (§3.1.6, §5).
22. No draft pull request; the twelve commits, in their order (§6, §7).
23. The records of §8: dated notes, ADR 0025's and 0037's lines left as
    history.

## 12. Gate

6.3 is done when its pull request is merged by rebase on the user's word,
CI green on it and on `main`'s merged commit, and:
- **the plan's gate** (`docs/phase-6-plan.md:540-542`): the cases pass
  under `run`, `build` and `--release`: `float_remainder`,
  `std_bodies_keep_their_impls`, `extern_libm` and the `deprecated/`
  directory, `--release` on Linux with `clang-18`, the first and the
  last under `--target wasm` too; the differential holds on three
  systems, with the new cases and the name fuzzer's E0107, and the
  bootstrap holds, S1 == S2 == S3; a test runs `sqrt` under `nova run`
  on Linux: `extern_ffi_run`, in the Test job's main step on
  ubuntu-24.04;
- **what D1 to D14 add:** `@deprecated("note")` on the targets of D2,
  each misuse E0107 (D1 to D3); E0106 at each use outside the item's
  module, never in std or at an import (D4); the tag and the hover's
  note (D5); "Deprecated: note" and the outline's prefix (D6); no std
  deprecation (D7); the snapshots with D8's and D9's lines; the
  fallback and its trigger gone from both compilers, the "Fixed" line
  (D10); float `%` on the three backends (D11); libm on Linux and issue
  #3 closed by the merge (D12); one pull request (D13); the bullet as
  §3.1.10 has it (D14);
- no new crate, CI job, tool, rustup target or `Cargo.lock` change; fmt,
  Clippy, MSRV 1.78 and the package gate pass; the Selfhost job within
  its lines, or as the user rules;
- **ADR 0065 and §8's notes are merged.** Then 6.4 waits for the user's
  word.

## Amendment (2026-12-03)

Dated, with the plan
`docs/superpowers/plans/2026-12-02-phase-6-3-before-the-freeze.md`, after
the prototype's three parts, of 2026-12-02; the user's rulings P1 to P3
on its second part and P4 and P5 on its third, all of 2026-12-02; the
main session's rulings (a) to (d) on the records and the cut, of
2026-12-02, which the plan carries out; the plan's split, begun on
2026-12-02 (its first cut, its patches and most of its first replay)
and made again on 2026-12-03 after the plan's first fact-check, its
scripts finished that day (item 12); the plan's rehearsals, its first
and second fact-checks and the fixes they asked for, all on 2026-12-03,
with the main session's ruling (e) of that day on a golden's input
(item 16). Where this section and the text above differ,
this section holds; ADR 0065 records each point. It names `main`'s
commits only.

1. **The fmod corner kept as built: the user's ruling P1,**
   "เก็บตามที่ทำ + บันทึกใน ADR (แนะนำ)"
   ("keep what was built, and record it in the ADR", recommended) (§3.4,
   "A program's own `extern "C" { fn fmod(a: Float, b: Float) -> Float }`
   names the same import"). §3.4 covered a program's own `fmod` of C's
   signature only. One of another signature, called, beside a float `%`
   was an internal error on Cranelift, cranelift_module's "incompatible
   signature" dump, under `run`, `build` and `test`; `--release` built it
   and the program's own call took its wrong ABI, as without the `%`;
   WASM refuses any `extern "C"` (E0090). As built, `declare_externs`
   refuses it with words naming the clash, "float remainder (%) calls
   C's `fmod(Float, Float) -> Float`, which the Cranelift backend cannot
   import beside this program's `extern "C"` `fmod` of another
   signature", under the driver's "internal codegen error (this is a
   compiler bug)" prefix, as a float `%` was before 6.3, with a unit test
   seen failing first. Not built: a typed error the driver prints without
   "compiler bug" (about 30 lines, three driver sites), or `fmod`
   reserved (E0900, in both type checkers). ADR 0065 records it as a
   known limit. An `extern fmod` of another signature that is never
   called is not in MIR and changes nothing. It belongs to commit 4
   (item 9).
2. **One pull request: the user's ruling P2,**
   "PR เดียวต่อไป (แนะนำ)"
   ("one pull request still", recommended) (§7, D13). Code and tests are
   3,813 lines added (about 3,700 after part 2, when the user was asked),
   against §7's 1,500 to 2,900 and the plan's 1,000 to 2,000 (item 12);
   D13 stands, one pull request, its commits as item 9 orders them.
3. **The attribute's parse errors say "in" once: the user's ruling P3,**
   "แก้ใน PR นี้ด้วย (แนะนำ)"
   ("fix it in this pull request too", recommended) (§3.1.1, which
   changed only the argument's message). `parse_ident` and `expect` add
   "in" to their context themselves, so an `@` with no name was "expected
   identifier (in in attribute name)" and arguments with no `)` "expected
   `)` (in in attribute arguments)". Both parsers now pass "attribute
   name" and "attribute arguments", as every other caller writes its
   context, the identifier argument's own, unreachable, with them; a
   parser unit test on each side reads the words, and two AST cases, an
   attribute with no name and one with no `)`, hold S0 and N together.
   It belongs to commit 7 (item 9).
4. **N's full check compared with S0's: the user's ruling P4,**
   "เพิ่ม probe เทียบ check (แนะนำ)"
   ("add a probe that compares check", recommended) (§5's mutants,
   §3.3). Part 3 found two of the filter's mutants that no test caught
   though a command shows them, the differential's dumps of the
   `std_bodies_*` cases taking the shared path: without the filter in
   N's `find_assoc_fns`, N's `check` of `std_bodies_map_new` gives
   E0015 on `Map::new` inside `<std/http>`, 20 times; without it in
   `find_trait_assoc_fns`, N's `check` of `std_bodies_trait_assoc` fails
   with E0015 on `Limits::default` there. `selfhost.rs` gains
   `n_checks_stds_bodies_beside_a_programs_impls_as_s0_does`, a test of
   its own beside `n_build_and_check_answer_as_s0_does` rather than a
   probe, since the probes' inputs are texts in the file and this one
   lists `cases/check/`: each of the 14 `std_bodies_*` cases is copied
   alone into a fresh directory, S0's `nova check` and N's `check` with
   std run on it, and the two compared as the probes are (exit code,
   stdout, N's stderr against S0's headers and loci, files left). It was
   seen failing under each of the two mutants first, and passes without
   them. A new fixed temporary name, `nova-selfhost-std-bodies-check`;
   `selfhost.rs` 72 to 73 tests. It belongs to commit 5 (item 9). It
   compares N with S0, and both share the bug before the fix, so it
   cannot fail before its code: the mutants show its red (item 14).
5. **The filter kept at every site: the user's ruling P5,**
   "เก็บตัวกรอง + บันทึก ADR (แนะนำ)"
   ("keep the filters, and record it in the ADR", recommended) (§3.3,
   §5's mutants). Five of the filter's mutants are equivalent: no
   command observes them with std as shipped. S0's and N's E0011 probe
   and fixes' names matter only when a std body has an error, which std
   does not have, and fixes never edit std; S0's `probe_members` matters
   only for the language server's probe in a std file beside a
   program's impl, and the language server answers in a std file with
   std alone. The filter stays at all seven of S0's sites and six of
   N's, as §3.3 has it, and ADR 0065 §12 records the five as equivalent,
   with this reason.
6. **No pending CI section: the main session's ruling (a)** (§8). As
   6.2's records did, ADR 0065 names no CI run of its own pull request
   and holds no "(pending)" section or "filled at execution" note: its
   §13 keeps what this pull request's CI runs first (macOS and Windows;
   `extern_ffi_run` in the Test job's main step on ubuntu-24.04; the
   Selfhost job's lines with the new cases and P4's check) and says that
   the figures are the pull request's, not the record's. The plan's
   record check fails on a pending mark or a CI run's placeholder in a
   record.
7. **The records' own dates: the main session's ruling (b)** (§8). ADR
   0065's Status, each dated note, and the catalog's rows for E0106 and
   E0107 carry the day of the commit that writes them; this amendment
   carries the day of the plan's commit, which writes it, and ADR 0065's
   two mentions of it follow. The history dates stay: D1 to D14 and the
   spec's approval, 2026-12-01; the rulings P1 to P5, 2026-12-02; issue
   #3's opening, 2026-08-12. The plan's `redate.sh` finds each date by
   the words around it, never by the date alone, so that on a day when
   P1 to P5's date and the records' own are the same string the words
   still tell them apart; its `--check` fails on a wrong day and passes
   on the right one. Rehearsed on 2026-12-03, with this amendment and the
   records dated that day: a check against 2026-12-02 failed on the
   fourteen own places and not on the amendment's two; writing and
   checking 2026-12-03 passed; with the amendment's day changed, the
   check failed on its two places alone. Rehearsed again on 2026-12-03
   with every day set to 2026-12-02, and, in the first fact-check, with
   the plan's commit and the tasks on four later days; and, in the second
   fact-check, on 2026-12-03, on the split made again (item 12), with
   every day 2026-12-03, every day 2026-12-02, and the commits spread
   over 2026-12-03 to 2026-12-07: each block applied, and each check
   passed on its commit's day. This section's
   heading carries the day of the plan's commit, which the plan's own
   step writes when it appends this section, so nothing here is false on
   a later day.
8. **"With the plan" names the plan's path: the main session's ruling
   (c).** This section's first sentence names it, and so do ADR 0065's
   Status and References.
9. **The cut, as the plan's tasks: the main session's ruling (d), and the
   plan's order** (§7, §8). The `fmod` corner (item 1) is in commit 4,
   float `%`; P3's words (item 3) in commit 7, the attribute; P4's check
   (item 4) in commit 5, the impls fix. Each of §7's commits 3 to 10 is
   one of the plan's tasks, its tests and its code committed together, so
   that each of `main`'s commits passes the suite. The records (§7's 12)
   come before the review's fixes (§7's 11), as 6.2's plan had them: the
   review reads them with the code, and a fix that changes what a record
   says brings it up to date in the same commit. The catalog's rows for
   E0107 and E0106 come with their code, in commits 7 and 8, not with
   the records as §8 lists them, each dated with its commit's day.
10. **Decided in part 1, left open by this spec,** each cheap to change:
    - S0's `visible_impls` takes the module as an argument, since the
      completion probe needs its own; N's `visible_impl(k)` checks an
      impl by its index.
    - `float_remainder` labels each line, `5.5 % 2.0 = 1.5`, and its two
      infinity lines are computed at run time even under `-O2`.
    - The guard expects 15 `std_bodies_` roots, the 14 cases and the
      golden `std_bodies_keep_their_impls`.
    - Counts §5 did not list: `index_complete`'s programs 185 to 188 and
      files 219 to 222; the emitter's errors in the compared `.ll`, 1 to 0.
    - N's filter has a test of its own, `std_bodies_see_stds_impls_alone`.
    - The corner of item 1, found untested, which the user ruled on.
11. **Decided in part 2, left open by this spec,** each cheap to change:
    - Attributes with nothing after them before a body's `}` take the
      words a stray token gets there: "expected fn or const inside impl,
      found `}`", the `}` not consumed, or, in a trait, "expected `fn` (in
      function signature)".
    - An interpolated string argument is left out of the AST, the
      attribute kept.
    - E0107's rules 3 and 4 label at the attribute's name.
    - Members are validated right after the item's own attributes, an
      impl's methods and consts merged in source order.
    - Rule 6's whitespace is std's `String.trim` set; with Rust's `trim`
      a form feed would make S0 and N disagree.
    - `impl_type_name` says `Self` for a self type that is neither a path
      nor an array, which only programs already giving E0010 or E0900
      reach.
    - E0085 for a string argument applies to functions only; on a member
      `@test` is E0083 first.
    - The tables hold a definition's name with its note, so std's methods
      keep their names on the shared path.
    - S0 calls `note_deprecated_use` from `note_use`, for definitions and
      trait methods, and from five sites of a bare variant; a qualified
      variant warns at its type segment; N ports each site by hand.
    - `nova_resolver::parse_std_from` is added, for S0's std test.
    - The doubled "in", left as it was, which the user then ruled on
      (item 3).
12. **The figures, against the estimates:**
    - **The size** (§7, §3.7 item 6), counted by script: code and tests
      3,813 lines added (S0 2,954, N 856, the workflow's comment 3),
      against 1,500 to 2,900; cases 510 lines in 37 files; goldens 169;
      snapshots 76 (§3.2's 75 and the parser's one); with
      `docs/stability.md`'s 5 and the catalog's 2 rows, 4,575 lines added
      and 621 removed in all, before the records; with them, 124 files,
      5,299 lines added and 621 removed. ADR 0065 has 536 lines, against
      §7's 200 to 350.
    - **`selfhost.rs`'s time** (§4, "saves time"): 208.63 s at
      `f9fba95e`, 174.69 s after part 1, 182.24 s after part 2, 190.66 s
      after part 3 and 195.99 s at the prototype's tip, with P4's check;
      in the plan's replay, 205.27 and 215.46 s after commits 3 and 4,
      while the fallback stood, 180.54 to 192.97 s after commits 5 to 9,
      and 188.72 s at the last (187.62 s before the first fact-check's
      fixes), one run each on one machine; the guard, about 11 s faster
      in part 1 (item 13, the 88 roots that took the fallback).
    - **The cases** (§4, "about 40 to 60 case files"; §5, "about 11" for
      the resolver): AST 279 to 287, resolution 131 to 145, test mode 92 to
      93, HIR 825 to 829, test mode 5 to 6, WASM 2 to 3, MIR 102 to 103:
      30 roots, 37 files.
    - **The suite:** 2,860 passed to 2,903, `extern_ffi_run` no longer
      ignored; `selfhost.rs` 71 to 73 tests; N's own 120 to 124.
    - **The plan's split and replay:** sixteen patches, a tests patch and
      a code patch for each of commits 3 to 9 and one each for commits 10
      and 12, whose last tree is the prototype's. Each tests patch failed
      as the plan records; each code patch passed the suite (`2,865`
      passed after commit 3 up to `2,903` after commit 9, the IPv6 test
      the one failure here), `selfhost.rs`, fmt, both clippy commands and
      `nova fmt --check`; at the last commit also Rust 1.100's clippy,
      Rust 1.78's check of the workspace, `--release` with `clang-18`, the
      bootstrap (S1 == S2 == S3), S1's golden suite and the playground's
      Node and Chromium tests. After the first fact-check's fixes (item
      16), the split was made again on 2026-12-03 from the fixed
      prototype, its scripts finished that day, and commit 3 and the last
      commit ran again in full, with the same counts; commits 4 to 10
      differ from their replayed trees by `extern_libm`'s two files alone.
    - **Against the base's own binary:** 155 of the 159 goldens with a
      `.stdout` print the same, and 4 differ as meant (`extern_ffi`,
      `extern_libm`, `float_remainder`, `std_bodies_keep_their_impls`);
      the 9 examples build the same, with the same MIR; of 224 programs
      built for WebAssembly, 166 give the same `app.wasm` and `app.js`
      byte for byte, 56 fail on both, and 2 differ as meant
      (`float_remainder` and `deprecated/`).
    - **The playground** (§4, "the Playground job's files do not
      change"): its files do not; what it builds does.
      `nova_playground.wasm` grows from 2,108,332 to 2,136,874 bytes
      (1.35%), and under `gzip -9` from 664,563 to 672,974 (1.27%), far
      under ADR 0062's 5,000,000-byte limit.
13. **Facts this spec had wrong:**
    - **`cbrt(27.0)`** (§3.5) is 3.0000000000000004 on glibc 2.39, so
      `extern_libm` does not print it; it prints `cbrt(0.0)` (item 16).
    - **`nova build` does not take libm's functions from libm** (§3.4,
      §3.5): `libnova_runtime.a` carries weak definitions of `fmod`,
      `sqrt`, `floor`, `cbrt` and their kin from Rust's
      `compiler_builtins`, which the link takes first, so `nova run` and
      `nova build` can differ in the last bit for a function that is not
      correctly rounded (`cbrt(27.0)` is 3 under `nova build`); float `%`
      is unaffected, `fmod` being exact. It predates 6.3; ADR 0065 records
      it as a known difference.
    - **A new golden reshuffles the body fuzzer** (§5 assumed none):
      `extern_libm` left E0015 once, so one of `BODY_SEEDS` moved from 503
      to 539, chosen by a survey of seeds 501 to 540.
    - **`check/patterns.rs:213`** (§3.1.5's sites) is in
      `warn_upper_case_binding`, E0104's check of a binding named like a
      constant, not a use, and is not hooked.
    - **core's only top-level `pub fn`,** `char_from_int` (§5's "a std
      whose `core` text deprecates a `pub fn` another std module calls"),
      is called by no other std module, so S0's test deprecates
      `bytes::bytes_from_ints`, which `io` and `crypto` call, and
      `Display::fmt`.
    - **`==` on a program's record is not defined** (§3.1.5's
      compiler-written calls), so an interpolation's `fmt` is the one
      tested.
    - **Record patterns are E0900,** so no record pattern is tested as a
      use.
    - **88 roots took the fallback** before the fix (86 native, one for
      the WASM target, one under test mode), not ADR 0056's 78 (§4).
    - **The registry tests cannot catch a secondary label** (§5's mutants,
      "a secondary label at the item (the registry test)"): a registry
      dependency's own use has every label in its files with or without
      it, and a program's use shows either way; it would matter only for
      a dependency's use of a deprecated std item, and std deprecates
      nothing. The checker's unit tests, `deprecated/` and the HIR
      differential catch it.
    - **Not every test can fail before its code** (§5, test first): the
      differential's new cases pass before their code, both compilers
      refusing alike; the guard passes, the fallback still sending std's
      probes to the full check; P4's check passes, both compilers sharing
      the bug; the registry's hiding test passes, nothing warning yet; and
      `deprecated_build_release` passes without `clang`, saying so. The
      plan shows each red another way: S0's half of the code alone, a
      mutant, or `clang-18` required.
    - **Rust 1.78 cannot check the tests** (§4's MSRV): `cargo +1.78.0
      check --workspace --all-targets` stops at a dev-dependency that
      needs edition 2024, as before 6.3, so the MSRV job checks the
      workspace's code, as it did; the lines 6.3 adds to tests use
      nothing past 1.78.
14. **The mutants as built** (§5): 38, each rebuilt after applying and
    after restoring, run by the plan's own commands at its last commit:
    §5's list, 35 (33 to be caught, the one that must pass and the one
    that may), as part 3 ran it, with the two part 3 added (the corner's
    refusal removed, P3's words reverted on one side), 37, and one the
    plan adds, 38: a registry dependency's warnings shown, not 6.3's code
    but the red of the registry's hiding test, which passes before E0106
    exists. All 38 ran at the first split's last commit on 2026-12-02 and
    2026-12-03; then all 38 again at the last commit of the split made
    again (item 12), on 2026-12-03, so that every result and time comes
    from one tree: 32 after the first fact-check and the other six after
    the second, the five equivalent ones, whose runs read the goldens
    or the differential's corpus too (87 to 205 s each), and the reworded
    note (27 s). 31 are caught, each by exactly its expected tests: 28 of
    §5's 33, the two part 3 added and the plan's one. Among §5's are N's
    `find_assoc_fns` and `find_trait_assoc_fns`, which part 3 found no
    test catching and P4's check catches (item 4); that check also
    catches three more of N's filter mutants (`resolve_method_on`,
    `find_inherent_method` and the filter's test reversed), since it
    reaches every method lookup of std's bodies. The other 5 of §5's 33
    are equivalent (item 5): S0's and N's E0011 probe and fixes' names,
    and S0's `probe_members`, which no command observes with std as
    shipped (a std body has no error, fixes never edit std, and the
    language server answers in a std file with std alone); the filter
    stays at their sites. The one that must pass, a reworded note,
    passes; the one that may, libm searched first, passes.
15. **The research's errors,** which this spec corrected when it was
    drafted: bound discharge is `impl_satisfies` in
    `crates/nova-mir/src/mono.rs:270-290`, not `check.rs:5060`; the
    Selfhost job's steps are at `ci.yml:189-190`, `:210-215`, `:225-233`
    and `:234-237`, not the research's job-relative lines; the WASM
    float-`%` test is `crates/nova-codegen-wasm/src/lib.rs:2071-2094`;
    N's `parse_item_prefix` is `selfhost/src/parser.nova:520-529` and
    the E0011 probe `check.rs:4404-4410`; and the research missed
    E0106's one label, which the registry hiding needs, the doubled
    "in", a `FunctionSig` shared with an `extern` block's functions, an
    impl's consts and aliases carrying attributes, N's `Map` taking no
    tuple key, the formatter's `member_start` ignoring attributes, the
    fallback's cost in the Selfhost job and Windows' JIT missing `time`.
16. **After the plan's first fact-check: the main session's ruling (e), of
    2026-12-03, and the figures** (§3.5, §5, §12). `extern_libm` prints
    `cbrt(0.0)`, not §3.5's `cbrt(27.0)` or the prototype's `cbrt(8.0)`:
    C's Annex F fixes `cbrt(+0)` as +0, as it fixes `sin(+0)`, `exp(0)`
    and `log(1)`, so every system's libm prints alike, as §3.5 asks, where
    `cbrt(27.0)` is 3.0000000000000004 on glibc 2.39 and no standard makes
    `cbrt(8.0)` exact (Windows' C runtime is unseen here); the six
    functions stay, `fmod` and `floor` exact. The first fact-check found
    ADR 0065's mutant and WebAssembly figures to be the prototype's; they
    are now the plan's last commit's: the 38 mutants (31 caught, 5
    equivalent, the one that must pass and the one that may passing) and
    224 WebAssembly programs (166 the same, 56 failing on both, 2
    differing as meant), and each figure from a part of the prototype says
    so. Code and tests are 3,813 lines added, not 3,810, and goldens 169
    (item 12). No decision of the spec changes.
