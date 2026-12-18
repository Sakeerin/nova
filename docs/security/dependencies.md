# The dependency inventory

Every package `Cargo.lock` takes from crates.io, with its licence and where
it goes, and the npm packages the VS Code extension's `.vsix` ships, as of
2026-12-14. `crates/nova-cli/tests/security.rs` holds the tables below:
`the_dependency_inventory_matches_the_lock` checks that the crates table
lists each crates.io package of `Cargo.lock` once and nothing else, that
the lock has no other source, that `deny.toml` allows each licence, that
the npm table is what `tools/vscode-nova/package-lock.json` ships, and that
the summaries count the tables; `every_crate_in_nova_is_in_the_notices`
holds `THIRD-PARTY-NOTICES` to the crates in `nova`. Where each package
goes needs `cargo tree`, so every package downloaded, which a test may not
assume: CI's Dependencies job holds it, by `.github/scripts/inventory.sh
--check`.

## How to update

`.github/scripts/inventory.sh`, run from the repository's root with every
package downloaded (`cargo fetch --locked`), writes the tables below
between their markers, and `THIRD-PARTY-NOTICES`. Run it after any change
to `Cargo.lock` and commit what it writes. A licence or a source that
`deny.toml` does not allow is the user's to allow.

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
| semver | 7.8.5 | ISC |
| vscode-jsonrpc | 9.0.3 | MIT |
| vscode-languageclient | 10.1.2 | MIT |
| vscode-languageserver-protocol | 3.18.4 | MIT |
| vscode-languageserver-textdocument | 1.0.15 | MIT |
| vscode-languageserver-types | 3.18.4 | MIT |
<!-- end -->
