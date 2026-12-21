# The error index

Every diagnostic `nova` prints carries a code, such as `E0010`, and ends
with a link to that code's page here: `see
https://sakeerin.github.io/nova/errors/E0010.html`. A page says what the
code means and when it arises, shows a small program that gives it, and
shows the change that fixes it. The language server sends the same link
with each diagnostic.

A code's letter says which part of `nova` gives it:

- **E**: the compiler, from name resolution to the program's lowering;
  most are errors, a few warnings.
- **L**: the lexer, which reads the source's characters.
- **P**: the parser, which reads its tokens.
- **M**: the package manager, which reads `nova.toml` and `nova.lock` and
  resolves the dependencies.

A code no release gives any more keeps its page, marked retired, so that
its number is never given to another diagnostic. `docs/stability.md` says
how codes may change between releases.

| Code | Title |
|---|---|
