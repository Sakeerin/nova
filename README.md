# Nova Language — Specification Bundle

> Execution-ready specification for building Nova, a modern full-stack programming language.
> All architectural decisions are locked. This bundle is designed to be handed to Claude Code (or any AI coding agent) to execute end-to-end.

---

## Install

With Rust installed:

```bash
cargo install nova-cli --locked
nova new hello
cd hello
nova run
```

`--locked` builds with the dependency versions the release was tested
with. The install also builds Nova's runtime library and embeds it in
`nova`, so the installed `nova` needs nothing beside it. It unpacks the
library into `~/.nova/runtime/` the first time it links a program, and
`NOVA_HOME` moves that directory.

Without Rust, a ready-built `nova` from the latest GitHub release,
checked against the release's `SHA256SUMS`: on Linux (x86_64) and macOS, into
`~/.nova/bin`,

```bash
curl -sSfL https://github.com/Sakeerin/nova/releases/latest/download/install.sh | sh
```

and on Windows, into `%USERPROFILE%\.nova\bin`, which the script adds
to your PATH:

```powershell
irm https://github.com/Sakeerin/nova/releases/latest/download/install.ps1 | iex
```

Each release also attaches the archives the scripts install from, each
with GitHub's attestation from the first release after Phase 6.6 on:
[`SECURITY.md`](SECURITY.md#verifying-a-release) says how to verify one.
`nova build` and `nova test` need a C linker: `cc` on Linux and macOS,
the Visual Studio Build Tools on Windows. `nova run` needs nothing else.

### Editor support

`nova lsp` is a language server: it gives an editor diagnostics,
completion, formatting, hover, go to definition, find references,
rename, quick fixes, organize imports and semantic highlighting. For
VS Code, install **Nova Language Tools** by `sakeerin`, the extension in
`tools/vscode-nova/`, from the Marketplace or Open VSX
(`code --install-extension sakeerin.vscode-nova`). Each GitHub release
also attaches it as `nova-vscode-<version>.vsix`, which installs with
**Extensions: Install from VSIX…**. It runs the `nova` on your PATH, or
the one the `nova.server.path` setting names.

### Packages

A package is a directory with `nova.toml` and a `src/lib.nova` library, a
`src/main.nova` program, or both. `nova new --lib geom` makes a library.
In another package, `nova add geom --path ../geom` adds it as a
dependency, and `import geom` then reaches its `lib.nova`. `nova test` runs
the tests in `src/` and in `tests/*.nova`, which import the package by its
name. `nova add json` adds a package from the index instead, and
`nova.lock` records the version. `nova update` moves it, and `nova fetch`
downloads what the lock names. To publish a library, run
`gh auth token | nova login` once, then `nova publish`.

### Documentation

`nova doc` writes a project's documentation to `target/doc/`, with its
dependencies' and std's, from the `///` comments above each item;
`nova doc --open` opens it. Each GitHub release also attaches std's
site.

The Nova code examples in a library's docs are tests: `nova test` runs
them after the library's other tests, and `nova test --doc` runs them
alone. A line of an example that starts with `# ` runs but is not
shown.

### Web

`nova build --target wasm` compiles a program to WebAssembly, with no
other toolchain: `dist/` holds the page (the project's own `index.html`,
or a generated one), `app.js`, `app.wasm`, `manifest.json`, a
`package.json` that makes `app.js` a module to Node, and `public/` copied
into `assets/`. Any static server can serve it, with `app.wasm` as
`application/wasm`, and `node dist/app.js` runs a program that does not
touch the page. `nova dev` builds the same page and serves it on
`http://127.0.0.1:3000/`; when a source changes it builds again and
reloads the page, or shows the build's errors over it. `--port` chooses
another port, and `--open` opens a browser.

With `--release`, a build for WASM also runs binaryen's `wasm-opt` on
`app.wasm`, as `wasm-opt -Oz --enable-bulk-memory`, when `wasm-opt` is on
your PATH (CI tests binaryen 132, from npm's `binaryen`); without it, it
says so in one line and leaves `app.wasm` as a build without `--release`
makes it.

In a project with `src/server.nova` beside `src/main.nova`, `nova build
--ssr` builds the client from `src/main.nova` into `dist/`, and the server
natively into `target/debug/<name>-server`, which needs the C linker `nova
build` needs. A server that renders its pages with `ui::ssr` sends HTML
that the client adopts with `hydrate`. `nova build --ssg` also runs the
server once, and `ui::ssr::serve` then writes `dist/<path>/index.html` for
each route other than `*` with no parameters.

A program reaches the page through std modules it imports: `import ui`
(signals, effects, memos, `mount` and `hydrate`), `import ui::html` (the
element builders a `view { … }` calls), `import ui::router` (`Router`,
`HistoryRouter`, `link` and `navigate`) and, natively, `import ui::ssr`
(`serve`, `page` and `Dist`, for the server). std's documentation site
documents all four. `import dom`, the WASM-only layer beneath them
(elements, listeners, `location` and `history`, timers, `fetch`), is not
on the site: its documentation is its source, `std/dom/lib.nova`.

Two examples put it together: `examples/06-counter-spa`, a counter written
as a component, runs with `nova dev` in its directory; and
`examples/07-fullstack-blog`, a blog whose server renders every page, with
sessions, forms and an admin, builds with `nova build --ssr`, then sets its
admin's password and starts its server, as its README shows.

### Self-hosting

`selfhost/` holds N, Nova's compiler written in Nova. It is not shipped:
a release ships the Rust `nova`, and N stays in the repository. On every
pull request, on Linux, CI builds N with `nova build --release` into S1,
then N with S1 into S2 and with S2 into S3, and holds S1 == S2 == S3,
byte for byte. [`selfhost/README.md`](selfhost/README.md) says how to
build and run it; [ADR 0060](docs/adr/0060-the-bootstrap-gate-and-its-tolerances.md)
records the gate.

### Stability and contributing

From `1.0.0`, Nova keeps a stability promise: the language, std, the
`nova` command, `nova.toml`, `nova.lock` and the package index's format
change only as [`docs/stability.md`](docs/stability.md) allows, and a
change to the promise starts as an [RFC](docs/rfcs/README.md).
[`CONTRIBUTING.md`](CONTRIBUTING.md) says how a change lands,
[`SECURITY.md`](SECURITY.md) how to report a vulnerability privately,
and [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md) what everyone taking part
agrees to. [`CHANGELOG.md`](CHANGELOG.md) lists each release's changes.

---

## How to use this bundle

### If you're using Claude Code:

1. Place this entire `nova-spec/` folder at the root of your repo (or alongside it)
2. Open Claude Code in the project root
3. Tell Claude Code:
   > Read `nova-spec/00-MASTER-SPEC.md` and execute Phase 0. Follow the build order strictly. Do not ask me for approvals between steps. Commit frequently. Read additional spec files as referenced.

4. Claude Code will read the master spec, set up the workspace, and start implementing the lexer.

### If you're using another agent or working manually:

Read `00-MASTER-SPEC.md` first. It tells you what order to read the rest of the files and what to build when.

---

## File index

| File | What it specs |
|---|---|
| `00-MASTER-SPEC.md` | **Start here.** Project identity, locked decisions, folder structure, build order, conventions |
| `10-LEXER.md` | Tokens, lexer rules, error handling — Phase 0 |
| `11-PARSER.md` | EBNF grammar, AST nodes, parser approach — Phase 0 |
| `12-TYPESYSTEM.md` | Type rules, inference algorithm, traits, exhaustiveness — Phase 1 |
| `13-RUNTIME.md` | GC, async runtime, FFI, panic handling — Phase 1–2 |
| `14-CODEGEN.md` | LLVM/Cranelift/WASM backends, lowering rules — Phase 1, 4 |
| `20-STDLIB.md` | All stdlib module APIs (core, http, json, fs, etc.) — Phase 2 |
| `30-FRONTEND.md` | Signals, components, DOM bindings, bundler, SSR — Phase 4 |
| `40-TOOLING.md` | CLI, formatter, LSP, package manager, registry — Phase 3 |
| `50-TESTING.md` | Test strategy, fixtures, CI pipeline — All phases |
| `60-EXAMPLES.md` | Reference example programs (gate criteria) — All phases |

---

## What's locked vs. what's flexible

**LOCKED (do not change without an ADR):**
- Language name, syntax family, file extension
- Bootstrap language (Rust)
- Compilation strategy (native AOT + WASM, no JIT)
- Memory model (GC, no ownership in v1.0)
- Type system (HM + traits, monomorphization)
- Concurrency model (async/await + Tokio)
- Frontend reactivity (signals)
- License, registry, tooling architecture

**FLEXIBLE (judgment calls during implementation):**
- Specific error message wording
- Internal API shapes between crates
- Optimization choices in codegen
- Stdlib internal implementation
- CLI flag names (within reason)

**Amended 2026-11-30 (6.2, ADR 0064):** from `1.0.0`, the commands and
flags `--help` shows are part of Nova's stability promise
(`docs/stability.md`), so their names are no longer flexible; an error
message's wording still is.

---

## Quick-start commands for Claude Code

After Claude Code finishes Phase 0, these should work:

```bash
# In the repo root
cargo build --workspace
cargo test --workspace
./target/debug/nova parse examples/01-hello-world/src/main.nova
```

After Phase 1:
```bash
./target/debug/nova run examples/01-hello-world/src/main.nova
# Output: Hello, World!
```

---

## Estimated timeline

| Phase | Duration | Cumulative |
|---|---|---|
| Phase 0 (Foundation) | 4 weeks | 1 month |
| Phase 1 (MVP Compiler) | 20 weeks | 6 months |
| Phase 2 (Stdlib Core) | 16 weeks | 10 months |
| Phase 3 (Tooling) | 16 weeks | 14 months |
| Phase 4 (Frontend/WASM) | 24 weeks | 20 months |
| Phase 5 (Self-hosting) | 24 weeks | 26 months |
| Phase 6 (1.0 Release) | 16 weeks | 30 months |

These are best-case estimates assuming consistent work. Real projects of this size historically take 1.5–2x longer (Rust took 10 years, Bun took 4 years to reach buzz).

---

## Realistic expectations

This bundle assumes you (the human) have:
- A clear motivation for building this
- Time horizon measured in years, not months
- Some kind of sustainable workflow (full-time, weekend project, sponsored)
- Access to Claude Code or equivalent agentic coding tool
- Willingness to debug compiler internals when things break

If any of these aren't true, consider:
- A smaller scope (e.g. just a DSL for one domain)
- Contributing to an existing language project
- Building on top of an existing platform (Rust crate, Deno extension)

---

## Working with the spec

- The spec is **versioned**. If you change it, bump a version comment in `00-MASTER-SPEC.md` and note the change in `CHANGELOG-SPEC.md` (you'll create this if needed).
- ADRs (`docs/adr/`) capture decisions that deviate from the spec.
- RFCs (`docs/rfcs/`) propose new features that the spec doesn't yet cover.

---

## License

This specification is released under CC-BY-4.0. The reference implementation (when built) will be MIT OR Apache-2.0.
