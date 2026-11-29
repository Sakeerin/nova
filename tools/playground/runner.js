// The playground's runner (spec
// docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md
// §3.6): the script of each Run's sandboxed iframe, whose `srcdoc` the page
// writes with this text inline, allowed by a per-Run nonce in the frame's
// own policy and by its hash in the page's. The frame's origin is opaque.
//
// It posts `{ kind: "ready" }` to the page, takes one `{ js, wasm, page }`
// from it, and loads `app.js` from a `blob:` URL, the one way Chromium
// runs a module the frame was given as text under its policy. A program
// that draws (`page`) runs here, on the frame's thread, into
// `<div id="app">`. A console program runs in a worker the runner starts,
// so that a program that never ends leaves the frame, and the page, free
// to answer: a classic worker, which imports `app.js` itself, since
// Chromium does not start a module worker from a `blob:` URL in an opaque
// origin. The writes go to the page in batches, `{ kind: "write", runs }`,
// each run `[fd, text]`, one stream's writes in a row joined: a batch is
// posted once 65,536 characters have gathered, or 16 ms after its first
// write, and at the end, so that a program printing without end cannot
// flood the page. Then `{ kind: "end" }` when `init` resolves or
// `{ kind: "error", text }` if it rejects. The page stops a program by
// removing the frame, and the worker with it.
//
// No closing script tag, nor the opening of an HTML comment, may appear in
// this file, which the page puts inside a script element; `build.mjs`
// checks.

(() => {
  "use strict";

  const post = (message) => parent.postMessage(message, "*");

  // Run `app.js`, given as text, with `wasm`, sending its writes to `send`
  // in batches; `send` gets the end or the error too, after the last
  // batch. The time is checked at each write, since a program that never
  // yields leaves no turn for a timer; the timer posts a batch a program
  // leaves while it waits.
  async function run(js, wasm, send) {
    const BATCH = 65536;
    const BATCH_MS = 16;
    let runs = [];
    let size = 0;
    let since = 0;
    let timer = null;
    const flush = () => {
      clearTimeout(timer);
      timer = null;
      if (runs.length === 0) return;
      send({ kind: "write", runs });
      runs = [];
      size = 0;
    };
    const print = (fd, text) => {
      const now = performance.now();
      if (runs.length === 0) since = now;
      const last = runs[runs.length - 1];
      if (last !== undefined && last[0] === fd) last[1] += text;
      else runs.push([fd, text]);
      size += text.length;
      if (size >= BATCH || now - since >= BATCH_MS) flush();
      else if (timer === null) timer = setTimeout(flush, BATCH_MS);
    };
    const url = URL.createObjectURL(new Blob([js], { type: "text/javascript" }));
    try {
      const { default: init } = await import(url);
      await init({ wasm, print });
      flush();
      send({ kind: "end" });
    } catch (error) {
      flush();
      send({ kind: "error", text: String(error) });
    } finally {
      URL.revokeObjectURL(url);
    }
  }

  // A console program's worker: its source is `run` and this function's,
  // as text.
  function programWorker() {
    onmessage = (event) => {
      onmessage = null;
      run(event.data.js, event.data.wasm, (message) => postMessage(message));
    };
  }

  let given = false;
  addEventListener("message", (event) => {
    if (event.source !== parent || given) return;
    given = true;
    const { js, wasm, page } = event.data;
    if (page) {
      run(js, wasm, post);
      return;
    }
    const source = `"use strict";\n${run}\n(${programWorker})();\n`;
    const url = URL.createObjectURL(new Blob([source], { type: "text/javascript" }));
    const worker = new Worker(url);
    URL.revokeObjectURL(url);
    worker.onmessage = (message) => post(message.data);
    worker.onerror = (error) => post({ kind: "error", text: error.message || "the program's worker failed to start" });
    worker.postMessage({ js, wasm }, [wasm.buffer]);
  });

  post({ kind: "ready" });
})();
