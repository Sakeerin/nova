// The playground's compiler under Node (spec
// docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md
// §5, test 6), run by CI's Playground job on the page `build.mjs` built:
//
//     node tests/playground/node.mjs <page>
//
// It loads the shipped module, `<page>/nova_playground.wasm`, through the
// page's own `compiler.js`, and checks: a fresh instance's memory is over
// 4 MiB (the shadow stack `build.rs` sets); each console example of
// `<page>/examples.json` compiles and, run by `init({ wasm, print })` from
// a `data:` import, prints its expected text, with nothing on standard
// error; `page` is set for the counter alone; type_error's diagnostics and
// error count; the ABI keeps `compile`'s three buffers until the next
// compile; the depth cases of `depth.mjs` at 128 (no throw, each typed
// kind's output, nested `fn` items E0900) and 129 (P0002); 10,000 `if`s in
// a row are `too-long`, and hello world compiles on the next instance;
// 10,000 `while` loops meet the locals limit; `tooLong` calls a panic's
// throw internal, and Firefox's "too much recursion" (a made error)
// too-long; and `build.mjs` fails at its limit and at its two guards, the
// runner's on each of its two patterns. It prints the figures. It reads
// `<page>`, this directory and `tools/playground/` (`build.mjs` reads the
// fixed list's files), and writes only in two directories under the
// system's temporary directory, `nova-playground-test-limit` and
// `nova-playground-test-guards`, each removed after.

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { randomBytes } from "node:crypto";
import { copyFileSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { parseKinds, typedKinds } from "./depth.mjs";

const started = performance.now();
if (process.argv.length !== 3) throw new Error("usage: node tests/playground/node.mjs <page>");
const page = resolve(process.argv[2]);
const { Compiler, tooLong } = await import(pathToFileURL(join(page, "compiler.js")).href);
const examples = JSON.parse(readFileSync(join(page, "examples.json"), "utf8"));
const example = (name) => examples.find((e) => e.name === name);

const loadStart = performance.now();
const compiler = await Compiler.load(readFileSync(join(page, "nova_playground.wasm")));
const loadMs = performance.now() - loadStart;
const fresh = compiler.memoryBytes();
assert.ok(fresh > 4 << 20, `a fresh instance's memory is ${fresh} bytes, not over 4 MiB`);

// Run a compiled program as the page's runner does: `app.js` imported from
// its text, a fresh module each time, every write taken by `print`.
let runs = 0;
async function run({ js, wasm }) {
  runs += 1;
  const text = `${js}\n// run ${runs}\n`;
  const { default: init } = await import(`data:text/javascript;base64,${Buffer.from(text).toString("base64")}`);
  const out = ["", "", ""];
  await init({ wasm, print: (fd, s) => (out[fd] += s) });
  return { stdout: out[1], stderr: out[2] };
}

const codes = (text) => [...new Set(Array.from(text.matchAll(/error\[([A-Z]\d{4})\]/g), (m) => m[1]))];
const ms = (x) => `${x.toFixed(1)} ms`;

// The fixed list.
const figures = [];
for (const { name, source, expected } of examples) {
  const r = await compiler.compile(source);
  figures.push(`${name} ${ms(r.ms)}`);
  if (name === "type_error") {
    assert.equal(r.kind, "failed", `type_error: ${r.kind}`);
    assert.equal(r.errors, 1, "type_error's error count");
    assert.equal(`${r.text}Error: could not compile due to 1 previous error\n`, expected, "type_error's diagnostics, nova run's less its last line");
    continue;
  }
  assert.equal(r.kind, "compiled", `${name}: ${r.kind} ${r.text ?? ""}`);
  assert.equal(r.page, name === "counter", `${name}: page is ${r.page}`);
  if (r.page) continue;
  const { stdout, stderr } = await run(r);
  assert.equal(stdout, expected, `${name}'s output`);
  assert.equal(stderr, "", `${name}'s standard error`);
}

// The ABI's promise (`abi.rs`): what `compile` returns lives until the next
// compile, so memory the caller allocates and fills meanwhile leaves
// `app.wasm`, `app.js` and the text as they were: hello world's module and
// shim, then type_error's diagnostics. `compiler.js` copies each buffer at
// once, so only the ABI's own calls show it.
const ex = compiler.exports;
for (const [name, status, buffers] of [
  ["hello", 0, [["app.wasm", 1], ["app.js", 3]]],
  ["type_error", 1, [["the text", 5]]],
]) {
  const sourceBytes = new TextEncoder().encode(example(name).source);
  const sourceAt = ex.alloc(sourceBytes.length);
  new Uint8Array(ex.memory.buffer, sourceAt, sourceBytes.length).set(sourceBytes);
  const wordsAt = ex.compile(sourceAt, sourceBytes.length);
  ex.dealloc(sourceAt, sourceBytes.length);
  // A word, read afresh each time: an allocation may grow the memory.
  const word = (i) => new Uint32Array(ex.memory.buffer, wordsAt, 9)[i];
  assert.equal(word(0), status, `${name}'s status through the ABI`);
  const kept = buffers.map(([, i]) => new Uint8Array(ex.memory.buffer, word(i), word(i + 1)).slice());
  assert.ok(kept.every((b) => b.length > 0), `${name}: an empty buffer through the ABI`);
  for (let k = 0; k < 64; k += 1) {
    const at = ex.alloc(64 << 10);
    new Uint8Array(ex.memory.buffer, at, 64 << 10).fill(0xaa);
  }
  buffers.forEach(([what, i], n) => {
    assert.deepEqual(new Uint8Array(ex.memory.buffer, word(i), word(i + 1)), kept[n], `${what} changed before the next compile`);
  });
}

// The depth cases: no throw at 128, P0002 at 129.
let ran = 0;
for (const [kind, make] of typedKinds) {
  const at128 = make(128);
  const r = await compiler.compile(at128.source);
  if (at128.code !== undefined) {
    assert.equal(r.kind, "failed", `typed ${kind} at 128: ${r.kind}`);
    assert.deepEqual(codes(r.text), [at128.code], `typed ${kind} at 128: ${r.text}`);
  } else {
    assert.equal(r.kind, "compiled", `typed ${kind} at 128: ${r.kind} ${r.text ?? ""}`);
    assert.deepEqual(await run(r), { stdout: at128.prints, stderr: "" }, `typed ${kind} at 128`);
    ran += 1;
  }
}
for (const [kind, make] of parseKinds) {
  const r = await compiler.compile(make(128));
  assert.ok(r.kind === "failed" || r.kind === "compiled", `5.1b's ${kind} at 128: ${r.kind} ${r.text ?? ""}`);
  if (r.kind === "failed") assert.ok(!codes(r.text).includes("P0002"), `5.1b's ${kind} at 128: ${r.text}`);
}
const kinds = [...typedKinds.map(([k, make]) => [`typed ${k}`, (d) => make(d).source]), ...parseKinds];
for (const [kind, make] of kinds) {
  const r = await compiler.compile(make(129));
  assert.equal(r.kind, "failed", `${kind} at 129: ${r.kind}`);
  assert.ok(codes(r.text).includes("P0002"), `${kind} at 129: ${r.text}`);
}

// Long function bodies: the compiler's stack, then the locals limit.
const ifs = (n) =>
  `fn main() {\n    let x = 3\n    let mut y = 0\n${Array.from({ length: n }, (_, k) => `    if x > ${k % 7} { y = y + 1 }\n`).join("")}    println("\${y}")\n}\n`;
const whiles = (n) =>
  `fn main() {\n    let mut y = 0\n${Array.from({ length: n }, () => "    let mut i = 0\n    while i < 1 {\n        i = i + 1\n        y = y + 1\n    }\n").join("")}    println("\${y}")\n}\n`;
const long = await compiler.compile(ifs(10_000));
assert.equal(long.kind, "too-long", `10,000 ifs: ${long.kind} ${long.text ?? ""}`);
assert.equal(compiler.memoryBytes(), fresh, "after the overflow, the instance is not a fresh one");
const after = await compiler.compile(example("hello").source);
assert.equal(after.kind, "compiled", `hello after the overflow: ${after.kind}`);
assert.deepEqual(await run(after), { stdout: "Hello, World!\n", stderr: "" }, "hello after the overflow");
const locals = await compiler.compile(whiles(10_000));
assert.equal(locals.kind, "failed", `10,000 whiles: ${locals.kind}`);
assert.equal(locals.errors, 1, "10,000 whiles' error count");
assert.match(locals.text, /^Error: function `main` needs \d+ locals, but WebAssembly allows 50000\n$/m);

// The classification itself: a throw with a panic's message is internal,
// whatever the throw.
assert.equal(tooLong(new RangeError("Maximum call stack size exceeded"), ""), true, "V8's overflow is too-long");
assert.equal(tooLong(new WebAssembly.RuntimeError("memory access out of bounds"), ""), true, "the shadow stack's");
assert.equal(tooLong(new RangeError("Maximum call stack size exceeded"), "panicked at x"), false, "a panic is internal");
assert.equal(tooLong(new WebAssembly.RuntimeError("unreachable"), ""), false, "another trap is internal");
// Firefox's overflow, made here: an `InternalError`, "too much recursion".
const recursion = Object.assign(new Error("too much recursion"), { name: "InternalError" });
assert.equal(tooLong(recursion, ""), true, "Firefox's overflow is too-long");
assert.equal(tooLong(recursion, "panicked at x"), false, "a panic is internal, in Firefox too");

// The build's limit (B12): `build.mjs` fails on a module of 5,000,000
// bytes or more gzipped; random bytes do not compress.
const tmp = join(tmpdir(), "nova-playground-test-limit");
rmSync(tmp, { recursive: true, force: true });
mkdirSync(tmp, { recursive: true });
writeFileSync(join(tmp, "big.wasm"), randomBytes(5_000_000));
const build = fileURLToPath(new URL("../../tools/playground/build.mjs", import.meta.url));
const limit = spawnSync(process.execPath, [build, join(tmp, "big.wasm"), join(tmp, "page")], { encoding: "utf8" });
rmSync(tmp, { recursive: true, force: true });
assert.equal(limit.status, 1, `build.mjs on 5,000,000 random bytes exits ${limit.status}: ${limit.stderr}`);
assert.match(limit.stderr, /at or over the limit of 5,000,000/, "build.mjs's message");

// The build's guards: a runner closing its script element or opening an
// HTML comment, and an `index.html` without its one placeholder, each stop
// it, on a copy of the page's files with no examples: only the guard fails.
const guards = join(tmpdir(), "nova-playground-test-guards");
const tools = fileURLToPath(new URL("../../tools/playground/", import.meta.url));
for (const [file, what, edit, message] of [
  ["runner.js", "a runner closing its script element", (text) => `${text}// </script>\n`, /runner\.js may not hold a closing script tag/],
  ["runner.js", "a runner opening an HTML comment", (text) => `${text}// <!--\n`, /runner\.js may not hold a closing script tag or `<!--`/],
  ["index.html", "an index.html without its placeholder", (text) => text.replace("sha256-RUNNER_HASH", "sha256-"), /index\.html: no single sha256-RUNNER_HASH/],
]) {
  rmSync(guards, { recursive: true, force: true });
  const copy = join(guards, "tools", "playground");
  mkdirSync(copy, { recursive: true });
  for (const name of ["build.mjs", "index.html", "style.css", "page.js", "compiler.js", "worker.js", "runner.js"]) {
    copyFileSync(join(tools, name), join(copy, name));
  }
  writeFileSync(join(copy, "examples.txt"), "");
  writeFileSync(join(copy, file), edit(readFileSync(join(copy, file), "utf8")));
  writeFileSync(join(guards, "empty.wasm"), "");
  const guarded = spawnSync(process.execPath, [join(copy, "build.mjs"), join(guards, "empty.wasm"), join(guards, "page")], {
    encoding: "utf8",
  });
  assert.equal(guarded.status, 1, `build.mjs with ${what} exits ${guarded.status}: ${guarded.stderr}`);
  assert.match(guarded.stderr, message, `build.mjs's guard against ${what}`);
}
rmSync(guards, { recursive: true, force: true });

console.log(
  `playground (Node ${process.version}): loaded in ${ms(loadMs)}, fresh memory ${fresh} bytes; ` +
    `compiles: ${figures.join(", ")}; depth: ${typedKinds.length + parseKinds.length} kinds, ${ran} ran right at 128, ` +
    `all P0002 at 129; 10,000 ifs too long in ${ms(long.ms)}, then hello; 10,000 whiles at the locals limit; ` +
    `${ms(performance.now() - started)} in all`,
);
