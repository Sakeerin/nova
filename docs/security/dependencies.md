# The dependency inventory

Every package `Cargo.lock` takes from crates.io, with its licence and where
it goes, and the npm packages the VS Code extension's `.vsix` ships; the
licences `deny.toml` allows, and why; the duplicates, the pins, the yanked
versions met, the sources; and the advisories met, with what was decided.
It describes the repository as of 2026-12-18, Phase 6.6 (ADR 0069), from
`main` at `1b267032`; the tests below hold its tables to the lock whatever
the date. Written for an auditor, with `docs/security/threat-model.md` and
`docs/security/unsafe.md`.

**Held by:**
`crates/nova-cli/tests/security.rs::the_dependency_inventory_matches_the_lock`,
which checks that the crates table lists each crates.io package of
`Cargo.lock` once and nothing else, that the lock has no other source,
that `deny.toml` allows each licence and that each of its exceptions names
a crate of the table with that licence, that the npm table is what
`tools/vscode-nova/package-lock.json` ships, and that the summaries count
the tables; and
`crates/nova-cli/tests/security.rs::every_crate_in_nova_is_in_the_notices`,
which holds `THIRD-PARTY-NOTICES` to the crates in `nova`. Where each
package goes needs `cargo tree`, so every package downloaded, which a test
may not assume: CI's Dependencies job holds it
(`.github/workflows/ci.yml`), by `.github/scripts/inventory.sh --check`,
which also holds each text of the notices to the crate's own file. The
licences, bans and sources are also checked by `cargo-deny`, in the same
job; the advisories by `.github/workflows/advisories.yml` (below).

## How to update

`.github/scripts/inventory.sh`, run from the repository's root with every
package downloaded (`cargo fetch --locked`), writes the tables below
between their markers, and `THIRD-PARTY-NOTICES`. Run it after any change
to `Cargo.lock` and commit what it writes. A licence or a source that
`deny.toml` does not allow is the maintainer's to allow, with a reason in
`deny.toml` and here. The script is bash, cargo, awk and the usual tools
alone; it runs in about six seconds with the packages downloaded.

## Where each package goes

`where` is the first of these that reaches a package, each by `cargo tree
--locked`:
- `nova`: `-p nova-cli -e normal,no-proc-macro` on one of the release's
  four targets, the build matrix of `.github/workflows/release.yml`: linked
  into the release `nova`;
- `build`: `-p nova-cli -e normal,build` on those targets: proc macros,
  their dependencies and the dependencies of build scripts;
- `other`: `--workspace -e normal,build --target all`: the other members'
  dependencies, and other targets';
- `dev`: `--workspace -e normal,build,dev --target all`: tests, benches and
  examples;
- `none`: in the lock, and reached by none of these.

`runtime` is `yes` where `-p nova-runtime -e normal,no-proc-macro` reaches
the package on one of the four targets: the runtime archive, which `nova`
links into every native program it builds. `playground` is `yes` where `-p
nova-playground -e normal,no-proc-macro --target wasm32-unknown-unknown`
reaches it: the playground's wasm.

<!-- inventory: where -->
| where | crates | what it is |
|---|---|---|
| `nova` | 125 | linked into the release `nova` on one of its four targets |
| `runtime` | 27 | of those, also in the runtime archive, so in every native program `nova` builds |
| `playground` | 21 | in the wasm of the playground |
| `build` | 18 | at the build time of `nova` alone: proc macros, their dependencies, and the dependencies of build scripts |
| `other` | 11 | normal or build dependencies of the other members, or of other targets |
| `dev` | 74 | tests, benches and examples alone |
| `none` | 3 | in the lock, reached by no build here |
| all | 231 | every crates.io package of `Cargo.lock` |
<!-- end -->

## Licences

Each manifest's expression as written, and how many packages, and of them
how many in `nova`, take it. `deny.toml` allows six licences to any crate
and two to one crate each; an expression with `OR`, or the old `/`, passes
when one of its licences is allowed.

<!-- inventory: licences -->
| licence | crates | in `nova` |
|---|---|---|
| MIT OR Apache-2.0 | 125 | 67 |
| MIT | 31 | 19 |
| Apache-2.0 WITH LLVM-exception | 16 | 14 |
| Apache-2.0 OR MIT | 13 | 6 |
| MIT/Apache-2.0 | 12 | 3 |
| Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 7 | 1 |
| Apache-2.0 | 6 | 1 |
| Unlicense OR MIT | 4 | 3 |
| BSD-2-Clause OR Apache-2.0 OR MIT | 2 | 1 |
| ISC | 2 | 2 |
| Unlicense/MIT | 2 | 0 |
| (MIT OR Apache-2.0) AND Unicode-3.0 | 1 | 0 |
| 0BSD OR MIT OR Apache-2.0 | 1 | 1 |
| Apache-2.0 / MIT | 1 | 0 |
| Apache-2.0 AND ISC | 1 | 1 |
| Apache-2.0 OR ISC OR MIT | 1 | 1 |
| Apache-2.0/MIT | 1 | 1 |
| BSD-2-Clause | 1 | 1 |
| BSD-3-Clause | 1 | 1 |
| CDLA-Permissive-2.0 | 1 | 1 |
| MIT OR Apache-2.0 OR LGPL-2.1-or-later | 1 | 0 |
| MIT OR Zlib OR Apache-2.0 | 1 | 1 |
| all | 231 | 125 |
<!-- end -->

### What `deny.toml` allows

Six code licences, to any crate: MIT, Apache-2.0, Apache-2.0 WITH
LLVM-exception, ISC, BSD-2-Clause and BSD-3-Clause. They are allowed
generally, not crate by crate, since the text of every crate linked into
`nova` reaches `THIRD-PARTY-NOTICES` whatever its licence. Two more, each
to one crate alone, so that a new crate under either fails the check:
- **CDLA-Permissive-2.0, to `webpki-roots`:** a data agreement, not a code
  licence, for the root certificates it carries, whose text ships beside
  the data in every release archive as `LICENSE-CDLA-PERMISSIVE-2.0` (ADR
  0068);
- **Unicode-3.0, to `unicode-ident`:** the licence of the Unicode tables it
  carries; it is a dependency of the proc macros (`build` above), used at
  build time and never shipped.

An expression with `OR`, or the old `/` form, passes when one of its
licences is allowed, so `LGPL-2.1-or-later` (`r-efi`, `dev` alone), `0BSD`,
`Zlib` and `Unlicense` need nothing; an `AND` needs both. Every workspace
member is `MIT OR Apache-2.0`. `cargo-deny` 0.22.3 reads every expression
in the table so, and accepts the file (checked offline on 2026-12-14).

### `THIRD-PARTY-NOTICES`

At the repository's root, and in every release archive beside
`LICENSE-MIT`, `LICENSE-APACHE` and `LICENSE-CDLA-PERMISSIVE-2.0`
(`.github/workflows/release.yml:117`; held by
`crates/nova-cli/tests/install_scripts.rs::pack_copies_what_release_yml_packs`):
the 125 crates linked into `nova`, the 27 of the runtime marked, each with
its version, licence expression and repository, then each distinct text
once, headed by the crates it covers, 64 texts in 129,728 bytes. Build-time,
`dev`, `other` and `none` packages are not distributed and are left out,
and so are the playground's wasm, which ships with the site, and the
`.vsix`'s npm packages. The text for each crate is the crate's own file:
under `OR`, the first of MIT, Apache-2.0 and the others the crate offers
and ships a file for; under `AND`, each; any `NOTICE` file always.
- **Three crates ship no licence file:** `codespan-reporting` 0.11.1
  (Apache-2.0), `wasm-encoder` 0.243.0 and `wasmtime-jit-icache-coherence`
  18.0.4. Each takes the text the other crates of the set most often ship
  for its licence, and says whose: `codespan-reporting` the Apache-2.0
  text as `ahash` 0.8.12 ships it, `wasm-encoder` the MIT text as `adler2`
  2.0.1 ships it, and `wasmtime-jit-icache-coherence` the Apache-2.0 WITH
  LLVM-exception text as `cranelift` 0.105.4 ships it. A crate with no file
  and no such text elsewhere stops the script, for an entry by hand.
- **`crossbeam-channel`'s `LICENSE-THIRD-PARTY`** is left out: its four
  texts (CC-BY-3.0 for a Go example, Go's licence, and Rust's MIT and
  Apache-2.0) cover `crossbeam-channel-0.5.17/examples/matching.rs`,
  `crossbeam-channel-0.5.17/tests/golang.rs` and
  `crossbeam-channel-0.5.17/tests/mpsc.rs` in the crate's package, none of
  which is compiled into Nova, since its `src/` uses none of them; the
  crate's own MIT text is in the notices.

The notices are made by the script, not judged by a lawyer.

## Duplicates

Two or more versions of one crate warn on every run and fail none
(`deny.toml`'s `multiple-versions = "warn"`). Four are warned: `bitflags`
1.3.2 and 2.13.1; `hashbrown` 0.13.2, 0.14.5 and 0.16.1; `syn` 2.0.119 and
3.0.3, at build time; and `windows-sys` 0.52.0 and 0.61.2. `getrandom`
0.2.17 and 0.3.4 are two versions too, but 0.3.4 is a dev-dependency's
alone, and `cargo-deny` leaves dev-dependencies out of the count by
default.

## Pins

Exact versions in the manifests, each with its reason in a comment beside
it:
- **held by the minimum Rust, 1.78:** `wasm-encoder` and `wasmparser`
  `=0.243.0` (`Cargo.toml:72-73`), `lsp-server` `=0.7.8`
  (`Cargo.toml:124`), `pulldown-cmark` `=0.13.6` (`Cargo.toml:137`), and
  `ureq` `=3.2.1` (`crates/nova-index/Cargo.toml:37`); and
  `.cargo/config.toml` has Cargo pick, for every other dependency, the
  newest version whose minimum Rust is 1.78 or less;
- **held for a record:** `rustls` `=0.23.47`
  (`crates/nova-runtime/Cargo.toml:58`, and the same as `nova-cli`'s
  dev-dependency, `crates/nova-cli/Cargo.toml:93`), the newest whose
  `ring` provider carries no deprecation, and whose error texts the
  client's messages carry; `webpki-roots` `=1.0.12`
  (`crates/nova-runtime/Cargo.toml:59`), so the roots never move without
  a record; and `regex` `=1.13.1` (`crates/nova-cli/Cargo.toml:85`), the
  oracle `std/regex` is compared with.

## Yanked versions

None is locked now; `cargo-deny`'s advisory check fails on a yanked
version (`yanked = "deny"`). Met so far: `serde`, `serde_core` and
`serde_derive` 1.0.229, and `pin-project-lite` 0.2.17, yanked in cargo's
index cache of 2026-12-12 and in the index on 2026-12-13, when they were
moved, by `cargo update --precise`, to 1.0.230 and 0.2.19, versions not
yanked that day, whose minimum Rust is 1.71 and 1.37. `serde`,
`serde_core` and `pin-project-lite` are in `nova`, the runtime and the
playground; `serde_derive`, a proc macro, is used at build time.

## Sources

crates.io alone: `Cargo.lock` names no git source and no other registry,
and `deny.toml` refuses both (`unknown-registry` and `unknown-git`
`deny`). The workspace's 24 members are path packages; 13
dev-dependencies are paths alone, which `cargo package` strips, and
`deny.toml`'s `allow-wildcard-paths` lets them through the ban on
wildcard versions.

## Advisories

**The policy:** RustSec's database is read against the lock by `cargo
deny --locked check advisories`, in `.github/workflows/advisories.yml`:
every day at 05:41 UTC; on a pull request that changes `Cargo.lock`,
`deny.toml` or the workflow; and in the release workflow before the
publish, which it gates. `.github/workflows/ci.yml` runs no advisory
check, so a new
advisory fails no unrelated pull request. Every kind fails the check:
a vulnerability, unsoundness, an unmaintained crate, a notice, a yanked
version. A finding is read against Nova (whether the affected code is
reached, from the `where` column and the code), and the maintainer
decides: an update, which changes the lock, or an `ignore` in `deny.toml`
with its reason; either is entered in the table below, with its date.
GitHub disables the scheduled runs of a public repository after 60 days
without activity; the release's check still gates (unheld: nothing
here watches the schedule).

**Met so far,** in the first run, on 2026-12-13, against the database of
2026-12-11 (its commit `9af89d8d`), each decided by the maintainer on
2026-12-13 (ADR 0069):

| advisory | crate, as locked | what | reaches | decision |
|---|---|---|---|---|
| RUSTSEC-2026-0346 | `rustls` 0.23.45 | `Debug` of client session values shows TLS secrets | no: only in a session store of an application's own that formats the values with `Debug`; neither Nova nor `ureq` writes one, and `rustls`'s own store, which both keep, leaves the sessions out of its `Debug` | updated to 0.23.47 |
| RUSTSEC-2026-0347 | `rustls` 0.23.45 | data sent to the outer server after an ECH rejection | no: Nova configures no ECH | updated to 0.23.47 |
| RUSTSEC-2026-0348 | `rustls` 0.23.45 | brotli certificate decompression allocates up to 1 GiB first | no: no brotli in the lock | updated to 0.23.47 |
| RUSTSEC-2026-0349 | `rustls` 0.23.45 | an unauthenticated ServerHello downgrades later key exchanges | no: it takes away a post-quantum key exchange, and the `ring` provider has none, only X25519, P-256 and P-384 | updated to 0.23.47 |
| RUSTSEC-2026-0382 | `rustls-webpki` 0.103.15 | verification may accept distrusted intermediates | `nova` and the runtime | updated to 0.103.17, the lock alone |
| RUSTSEC-2026-0649 | `serde_json` 1.0.151 | `RawValue` from a `Map` skips validation | no: no crate enables `raw_value` | updated to 1.0.157, the lock alone |
| RUSTSEC-2026-0650 | `serde_json` 1.0.151 | parsing a `Value` from untrusted input can overflow the stack | no: the key it needs is read only under `raw_value`, as above | updated to 1.0.157, the lock alone |
| RUSTSEC-2026-0659 | `serde_json` 1.0.151 | a `bool` map key's error message may not be UTF-8 | no: Nova reads no JSON into a map keyed by `bool` | updated to 1.0.157, the lock alone |
| RUSTSEC-2026-0414 | `pulldown-cmark` 0.13.4 | events grow exponentially with wikilinks on | no: `nova doc` turns on tables and strikethrough alone (`crates/nova-doc/src/markdown.rs:14-16`) | updated to 0.13.6, its pin with it |
| RUSTSEC-2026-0433 | `pulldown-cmark` 0.13.4 | nested image wikilinks parse in quadratic time | no, as above | updated to 0.13.6, its pin with it |
| RUSTSEC-2020-0168 | `mach` 0.3.2 | unmaintained: a notice, with no vulnerability | `nova` on macOS, through `cranelift-jit`'s `region` | ignored, `deny.toml` giving the reason: no vulnerability, macOS alone, no safe upgrade |

`rustls` stops at 0.23.47 because 0.23.48 deprecates the `ring` provider,
which `-D warnings` refuses (ADR 0068's reason for the exact pin).

## Crates

<!-- inventory: crates -->
| crate | version | licence | where | runtime | playground |
|---|---|---|---|---|---|
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | nova | no | no |
| ahash | 0.8.12 | MIT OR Apache-2.0 | nova | no | no |
| aho-corasick | 1.1.5 | Unlicense OR MIT | dev | no | no |
| anes | 0.1.6 | MIT OR Apache-2.0 | dev | no | no |
| anstream | 1.0.0 | MIT OR Apache-2.0 | nova | no | no |
| anstyle | 1.0.14 | MIT OR Apache-2.0 | nova | no | no |
| anstyle-parse | 1.0.0 | MIT OR Apache-2.0 | nova | no | no |
| anstyle-query | 1.1.5 | MIT OR Apache-2.0 | nova | no | no |
| anstyle-wincon | 3.0.11 | MIT OR Apache-2.0 | nova | no | no |
| anyhow | 1.0.104 | MIT OR Apache-2.0 | nova | yes | yes |
| arbitrary | 1.4.2 | MIT OR Apache-2.0 | nova | no | no |
| ariadne | 0.4.1 | MIT | nova | yes | yes |
| assert_cmd | 2.2.1 | MIT OR Apache-2.0 | dev | no | no |
| autocfg | 1.5.1 | Apache-2.0 OR MIT | dev | no | no |
| base64 | 0.22.1 | MIT OR Apache-2.0 | nova | no | no |
| beef | 0.5.2 | MIT OR Apache-2.0 | build | no | no |
| bit-set | 0.8.0 | Apache-2.0 OR MIT | dev | no | no |
| bit-vec | 0.8.0 | Apache-2.0 OR MIT | dev | no | no |
| bitflags | 1.3.2 | MIT/Apache-2.0 | nova | no | no |
| bitflags | 2.13.1 | MIT OR Apache-2.0 | nova | no | no |
| bstr | 1.13.1 | MIT OR Apache-2.0 | dev | no | no |
| bumpalo | 3.20.3 | MIT OR Apache-2.0 | nova | no | no |
| bytes | 1.12.1 | MIT | nova | no | no |
| cast | 0.3.0 | MIT OR Apache-2.0 | dev | no | no |
| cc | 1.4.3 | MIT OR Apache-2.0 | nova | no | no |
| cfg-if | 1.0.4 | MIT OR Apache-2.0 | nova | yes | no |
| ciborium | 0.2.2 | Apache-2.0 | dev | no | no |
| ciborium-io | 0.2.2 | Apache-2.0 | dev | no | no |
| ciborium-ll | 0.2.2 | Apache-2.0 | dev | no | no |
| clap | 4.5.61 | MIT OR Apache-2.0 | nova | no | no |
| clap_builder | 4.5.61 | MIT OR Apache-2.0 | nova | no | no |
| clap_derive | 4.5.61 | MIT OR Apache-2.0 | build | no | no |
| clap_lex | 1.0.1 | MIT OR Apache-2.0 | nova | no | no |
| codespan-reporting | 0.11.1 | Apache-2.0 | nova | yes | yes |
| colorchoice | 1.0.5 | MIT OR Apache-2.0 | nova | no | no |
| console | 0.16.4 | MIT | dev | no | no |
| cranelift | 0.105.4 | Apache-2.0 WITH LLVM-exception | nova | no | no |
| cranelift-bforest | 0.105.4 | Apache-2.0 WITH LLVM-exception | nova | no | no |
| cranelift-codegen | 0.105.4 | Apache-2.0 WITH LLVM-exception | nova | no | no |
| cranelift-codegen-meta | 0.105.4 | Apache-2.0 WITH LLVM-exception | build | no | no |
| cranelift-codegen-shared | 0.105.4 | Apache-2.0 WITH LLVM-exception | nova | no | no |
| cranelift-control | 0.105.4 | Apache-2.0 WITH LLVM-exception | nova | no | no |
| cranelift-entity | 0.105.4 | Apache-2.0 WITH LLVM-exception | nova | no | no |
| cranelift-frontend | 0.105.4 | Apache-2.0 WITH LLVM-exception | nova | no | no |
| cranelift-isle | 0.105.4 | Apache-2.0 WITH LLVM-exception | build | no | no |
| cranelift-jit | 0.105.4 | Apache-2.0 WITH LLVM-exception | nova | no | no |
| cranelift-module | 0.105.4 | Apache-2.0 WITH LLVM-exception | nova | no | no |
| cranelift-native | 0.105.4 | Apache-2.0 WITH LLVM-exception | nova | no | no |
| cranelift-object | 0.105.4 | Apache-2.0 WITH LLVM-exception | nova | no | no |
| crc32fast | 1.5.0 | MIT OR Apache-2.0 | nova | no | no |
| criterion | 0.5.1 | Apache-2.0 OR MIT | dev | no | no |
| criterion-plot | 0.5.0 | MIT/Apache-2.0 | dev | no | no |
| crossbeam-channel | 0.5.17 | MIT OR Apache-2.0 | nova | no | no |
| crossbeam-deque | 0.8.7 | MIT OR Apache-2.0 | dev | no | no |
| crossbeam-epoch | 0.9.20 | MIT OR Apache-2.0 | dev | no | no |
| crossbeam-utils | 0.8.22 | MIT OR Apache-2.0 | nova | no | no |
| crunchy | 0.2.4 | MIT | dev | no | no |
| difflib | 0.4.0 | MIT | dev | no | no |
| either | 1.17.0 | MIT OR Apache-2.0 | dev | no | no |
| encode_unicode | 1.0.0 | Apache-2.0 OR MIT | dev | no | no |
| equivalent | 1.0.2 | Apache-2.0 OR MIT | nova | no | yes |
| errno | 0.3.14 | MIT OR Apache-2.0 | dev | no | no |
| fallible-iterator | 0.3.0 | MIT/Apache-2.0 | none | no | no |
| fastrand | 2.5.0 | Apache-2.0 OR MIT | dev | no | no |
| filetime | 0.2.29 | MIT/Apache-2.0 | nova | no | no |
| find-msvc-tools | 0.1.11 | MIT OR Apache-2.0 | nova | no | no |
| flate2 | 1.1.10 | MIT OR Apache-2.0 | nova | no | no |
| fluent-uri | 0.1.4 | MIT | nova | no | no |
| fnv | 1.0.7 | Apache-2.0 / MIT | build | no | no |
| futures-core | 0.3.34 | MIT OR Apache-2.0 | dev | no | no |
| futures-task | 0.3.34 | MIT OR Apache-2.0 | dev | no | no |
| futures-util | 0.3.34 | MIT OR Apache-2.0 | dev | no | no |
| getrandom | 0.2.17 | MIT OR Apache-2.0 | nova | yes | no |
| getrandom | 0.3.4 | MIT OR Apache-2.0 | dev | no | no |
| gimli | 0.28.1 | MIT OR Apache-2.0 | nova | no | no |
| half | 2.4.1 | MIT OR Apache-2.0 | dev | no | no |
| hashbrown | 0.13.2 | MIT OR Apache-2.0 | nova | no | no |
| hashbrown | 0.14.5 | MIT OR Apache-2.0 | nova | no | no |
| hashbrown | 0.16.1 | MIT OR Apache-2.0 | nova | no | yes |
| heck | 0.5.0 | MIT OR Apache-2.0 | build | no | no |
| hermit-abi | 0.5.2 | MIT OR Apache-2.0 | dev | no | no |
| http | 1.5.0 | MIT OR Apache-2.0 | nova | no | no |
| httparse | 1.10.1 | MIT OR Apache-2.0 | nova | yes | no |
| indexmap | 2.11.4 | Apache-2.0 OR MIT | nova | no | yes |
| insta | 1.48.0 | Apache-2.0 | dev | no | no |
| is-terminal | 0.4.17 | MIT | dev | no | no |
| is_terminal_polyfill | 1.70.2 | MIT OR Apache-2.0 | nova | no | no |
| itertools | 0.10.5 | MIT/Apache-2.0 | dev | no | no |
| itoa | 1.0.18 | MIT OR Apache-2.0 | nova | no | no |
| js-sys | 0.3.104 | MIT OR Apache-2.0 | dev | no | no |
| lazy_static | 1.5.0 | MIT OR Apache-2.0 | nova | no | no |
| leb128fmt | 0.1.0 | MIT OR Apache-2.0 | nova | no | yes |
| libc | 0.2.189 | MIT OR Apache-2.0 | nova | yes | no |
| linux-raw-sys | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | dev | no | no |
| log | 0.4.33 | MIT OR Apache-2.0 | nova | no | no |
| logos | 0.14.4 | MIT OR Apache-2.0 | nova | no | yes |
| logos-codegen | 0.14.4 | MIT OR Apache-2.0 | build | no | no |
| logos-derive | 0.14.4 | MIT OR Apache-2.0 | build | no | no |
| lsp-server | 0.7.8 | MIT OR Apache-2.0 | nova | no | no |
| lsp-types | 0.97.0 | MIT | nova | no | no |
| mach | 0.3.2 | BSD-2-Clause | nova | no | no |
| matchers | 0.2.0 | MIT | nova | no | no |
| memchr | 2.8.3 | Unlicense OR MIT | nova | no | no |
| miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 | nova | no | no |
| nu-ansi-term | 0.50.3 | MIT | nova | no | no |
| num-traits | 0.2.19 | MIT OR Apache-2.0 | dev | no | no |
| object | 0.32.2 | Apache-2.0 OR MIT | nova | no | no |
| once_cell | 1.21.4 | MIT OR Apache-2.0 | nova | yes | yes |
| once_cell_polyfill | 1.70.2 | MIT OR Apache-2.0 | nova | no | no |
| oorandom | 11.1.5 | MIT | dev | no | no |
| percent-encoding | 2.3.2 | MIT OR Apache-2.0 | nova | no | no |
| pin-project-lite | 0.2.19 | Apache-2.0 OR MIT | nova | yes | yes |
| plotters | 0.3.7 | MIT | dev | no | no |
| plotters-backend | 0.3.7 | MIT | dev | no | no |
| plotters-svg | 0.3.7 | MIT | dev | no | no |
| ppv-lite86 | 0.2.21 | MIT OR Apache-2.0 | dev | no | no |
| predicates | 3.1.4 | MIT OR Apache-2.0 | dev | no | no |
| predicates-core | 1.0.10 | MIT OR Apache-2.0 | dev | no | no |
| predicates-tree | 1.0.13 | MIT OR Apache-2.0 | dev | no | no |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | build | no | no |
| proptest | 1.8.0 | MIT OR Apache-2.0 | dev | no | no |
| pulldown-cmark | 0.13.6 | MIT | nova | no | no |
| pulldown-cmark-escape | 0.11.0 | MIT | nova | no | no |
| quick-error | 1.2.3 | MIT/Apache-2.0 | dev | no | no |
| quote | 1.0.47 | MIT OR Apache-2.0 | build | no | no |
| r-efi | 5.3.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | dev | no | no |
| rand | 0.9.5 | MIT OR Apache-2.0 | dev | no | no |
| rand_chacha | 0.9.0 | MIT OR Apache-2.0 | dev | no | no |
| rand_core | 0.9.5 | MIT OR Apache-2.0 | dev | no | no |
| rand_xorshift | 0.4.0 | MIT OR Apache-2.0 | dev | no | no |
| rayon | 1.10.0 | MIT OR Apache-2.0 | dev | no | no |
| rayon-core | 1.12.1 | MIT OR Apache-2.0 | dev | no | no |
| regalloc2 | 0.9.3 | Apache-2.0 WITH LLVM-exception | nova | no | no |
| regex | 1.13.1 | MIT OR Apache-2.0 | dev | no | no |
| regex-automata | 0.4.18 | MIT OR Apache-2.0 | nova | no | no |
| regex-syntax | 0.8.11 | MIT OR Apache-2.0 | nova | no | no |
| region | 2.2.0 | MIT | nova | no | no |
| ring | 0.17.14 | Apache-2.0 AND ISC | nova | yes | no |
| ron | 0.12.2 | MIT OR Apache-2.0 | dev | no | no |
| rustc-hash | 1.1.0 | Apache-2.0/MIT | nova | no | yes |
| rustix | 1.1.4 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | dev | no | no |
| rustls | 0.23.47 | Apache-2.0 OR ISC OR MIT | nova | yes | no |
| rustls-pki-types | 1.15.1 | MIT OR Apache-2.0 | nova | yes | no |
| rustls-webpki | 0.103.17 | ISC | nova | yes | no |
| rustversion | 1.0.23 | MIT OR Apache-2.0 | dev | no | no |
| rusty-fork | 0.3.1 | MIT/Apache-2.0 | dev | no | no |
| same-file | 1.0.6 | Unlicense/MIT | dev | no | no |
| semver | 1.0.28 | MIT OR Apache-2.0 | nova | no | no |
| serde | 1.0.230 | MIT OR Apache-2.0 | nova | yes | yes |
| serde_core | 1.0.230 | MIT OR Apache-2.0 | nova | yes | yes |
| serde_derive | 1.0.230 | MIT OR Apache-2.0 | build | no | no |
| serde_json | 1.0.157 | MIT OR Apache-2.0 | nova | no | no |
| serde_repr | 0.1.21 | MIT OR Apache-2.0 | build | no | no |
| sharded-slab | 0.1.7 | MIT | nova | no | no |
| shlex | 2.0.1 | MIT OR Apache-2.0 | nova | no | no |
| simd-adler32 | 0.3.10 | MIT | nova | no | no |
| similar | 2.7.0 | Apache-2.0 | dev | no | no |
| slab | 0.4.12 | MIT | dev | no | no |
| slice-group-by | 0.3.1 | MIT | nova | no | no |
| smallvec | 1.15.2 | MIT OR Apache-2.0 | nova | no | no |
| smol_str | 0.2.2 | MIT OR Apache-2.0 | nova | no | yes |
| stable_deref_trait | 1.2.1 | MIT OR Apache-2.0 | none | no | no |
| strsim | 0.11.1 | MIT | nova | no | no |
| subtle | 2.6.1 | BSD-3-Clause | nova | yes | no |
| syn | 2.0.119 | MIT OR Apache-2.0 | build | no | no |
| syn | 3.0.3 | MIT OR Apache-2.0 | build | no | no |
| tar | 0.4.46 | MIT OR Apache-2.0 | nova | no | no |
| target-lexicon | 0.12.16 | Apache-2.0 WITH LLVM-exception | nova | no | no |
| tempfile | 3.27.0 | MIT OR Apache-2.0 | dev | no | no |
| termcolor | 1.4.1 | Unlicense OR MIT | nova | yes | yes |
| termtree | 0.5.1 | MIT | dev | no | no |
| thiserror | 1.0.69 | MIT OR Apache-2.0 | nova | no | yes |
| thiserror-impl | 1.0.69 | MIT OR Apache-2.0 | build | no | no |
| thread_local | 1.1.10 | MIT OR Apache-2.0 | nova | no | no |
| tinytemplate | 1.2.1 | Apache-2.0 OR MIT | dev | no | no |
| toml_datetime | 0.6.11 | MIT OR Apache-2.0 | nova | no | no |
| toml_edit | 0.22.27 | MIT OR Apache-2.0 | nova | no | no |
| toml_write | 0.1.2 | MIT OR Apache-2.0 | nova | no | no |
| tracing | 0.1.44 | MIT | nova | yes | yes |
| tracing-attributes | 0.1.31 | MIT | build | no | no |
| tracing-core | 0.1.36 | MIT | nova | yes | yes |
| tracing-log | 0.2.0 | MIT | nova | no | no |
| tracing-subscriber | 0.3.23 | MIT | nova | no | no |
| typeid | 1.0.3 | MIT OR Apache-2.0 | dev | no | no |
| unarray | 0.1.4 | MIT OR Apache-2.0 | dev | no | no |
| unicase | 2.10.0 | MIT OR Apache-2.0 | nova | no | no |
| unicode-ident | 1.0.24 | (MIT OR Apache-2.0) AND Unicode-3.0 | build | no | no |
| unicode-width | 0.1.14 | MIT OR Apache-2.0 | nova | yes | yes |
| untrusted | 0.9.0 | ISC | nova | yes | no |
| ureq | 3.2.1 | MIT OR Apache-2.0 | nova | no | no |
| ureq-proto | 0.5.3 | MIT OR Apache-2.0 | nova | no | no |
| utf8-zero | 0.8.1 | MIT OR Apache-2.0 | nova | no | no |
| utf8parse | 0.2.2 | Apache-2.0 OR MIT | nova | no | no |
| valuable | 0.1.1 | MIT | none | no | no |
| version_check | 0.9.5 | MIT/Apache-2.0 | build | no | no |
| wait-timeout | 0.2.1 | MIT/Apache-2.0 | dev | no | no |
| walkdir | 2.5.0 | Unlicense/MIT | dev | no | no |
| wasi | 0.11.1+wasi-snapshot-preview1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | other | no | no |
| wasip2 | 1.0.4+wasi-0.2.12 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | dev | no | no |
| wasm-bindgen | 0.2.127 | MIT OR Apache-2.0 | dev | no | no |
| wasm-bindgen-macro | 0.2.127 | MIT OR Apache-2.0 | dev | no | no |
| wasm-bindgen-macro-support | 0.2.127 | MIT OR Apache-2.0 | dev | no | no |
| wasm-bindgen-shared | 0.2.127 | MIT OR Apache-2.0 | dev | no | no |
| wasm-encoder | 0.243.0 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | nova | no | yes |
| wasmparser | 0.243.0 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | dev | no | no |
| wasmtime-jit-icache-coherence | 18.0.4 | Apache-2.0 WITH LLVM-exception | nova | no | no |
| web-sys | 0.3.104 | MIT OR Apache-2.0 | dev | no | no |
| webpki-roots | 1.0.12 | CDLA-Permissive-2.0 | nova | yes | no |
| winapi | 0.3.9 | MIT/Apache-2.0 | nova | no | no |
| winapi-i686-pc-windows-gnu | 0.4.0 | MIT/Apache-2.0 | other | no | no |
| winapi-util | 0.1.11 | Unlicense OR MIT | nova | yes | no |
| winapi-x86_64-pc-windows-gnu | 0.4.0 | MIT/Apache-2.0 | other | no | no |
| windows-link | 0.2.1 | MIT OR Apache-2.0 | nova | yes | no |
| windows-sys | 0.52.0 | MIT OR Apache-2.0 | nova | no | no |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 | nova | yes | no |
| windows-targets | 0.52.6 | MIT OR Apache-2.0 | nova | no | no |
| windows_aarch64_gnullvm | 0.52.6 | MIT OR Apache-2.0 | other | no | no |
| windows_aarch64_msvc | 0.52.6 | MIT OR Apache-2.0 | other | no | no |
| windows_i686_gnu | 0.52.6 | MIT OR Apache-2.0 | other | no | no |
| windows_i686_gnullvm | 0.52.6 | MIT OR Apache-2.0 | other | no | no |
| windows_i686_msvc | 0.52.6 | MIT OR Apache-2.0 | other | no | no |
| windows_x86_64_gnu | 0.52.6 | MIT OR Apache-2.0 | other | no | no |
| windows_x86_64_gnullvm | 0.52.6 | MIT OR Apache-2.0 | other | no | no |
| windows_x86_64_msvc | 0.52.6 | MIT OR Apache-2.0 | nova | no | no |
| winnow | 0.7.15 | MIT | nova | no | no |
| wit-bindgen | 0.57.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | dev | no | no |
| yansi | 1.0.1 | MIT OR Apache-2.0 | nova | yes | yes |
| zerocopy | 0.8.56 | BSD-2-Clause OR Apache-2.0 OR MIT | nova | no | no |
| zerocopy-derive | 0.8.56 | BSD-2-Clause OR Apache-2.0 OR MIT | other | no | no |
| zeroize | 1.8.2 | Apache-2.0 OR MIT | nova | yes | no |
| zmij | 1.0.23 | MIT | nova | no | no |
<!-- end -->

## npm packages in the `.vsix`

`tools/vscode-nova/package-lock.json`'s packages but those marked `dev`:
what the extension's `.vsix` ships.

<!-- inventory: npm -->
| package | version | licence |
|---|---|---|
| balanced-match | 4.0.4 | MIT |
| brace-expansion | 5.0.12 | MIT |
| minimatch | 10.2.6 | BlueOak-1.0.0 |
| semver | 7.8.6 | ISC |
| vscode-jsonrpc | 9.0.3 | MIT |
| vscode-languageclient | 10.1.2 | MIT |
| vscode-languageserver-protocol | 3.18.4 | MIT |
| vscode-languageserver-textdocument | 1.0.15 | MIT |
| vscode-languageserver-types | 3.18.4 | MIT |
<!-- end -->

They are not in `THIRD-PARTY-NOTICES`, which covers `nova` and its
runtime: the `.vsix` carries them under their own licences, `minimatch`'s
BlueOak-1.0.0 and `semver`'s ISC among them (unheld: no check reads the
`.vsix`'s licences). CI also installs three npm tools by exact version, for
its own runs alone, never shipped: `playwright@1.56.1`, `lighthouse@13.5.0`
and `binaryen@132.0.0` (`.github/workflows/ci.yml:322`).
