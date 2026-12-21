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
| [E0001](E0001.md) | Cannot find a name |
| [E0002](E0002.md) | A name defined twice |
| [E0004](E0004.md) | A module and a dependency share a name |
| [E0010](E0010.md) | Type mismatch |
| [E0011](E0011.md) | Cannot infer a type |
| [E0012](E0012.md) | Wrong number of type arguments |
| [E0013](E0013.md) | A type without a trait or operator it needs |
| [E0014](E0014.md) | No such field or method |
| [E0015](E0015.md) | An ambiguous method or associated item |
| [E0016](E0016.md) | Wrong number of arguments |
| [E0020](E0020.md) | A match that does not cover every value |
| [E0021](E0021.md) | An unreachable pattern |
| [E0022](E0022.md) | A `let` or `for` pattern that might not match |
| [E0060](E0060.md) | An assignment to something immutable |
| [E0070](E0070.md) | A trait impl that leaves out a required item |
| [E0071](E0071.md) | An impl item that its trait does not declare |
| [E0072](E0072.md) | A trait impl that does not match its trait |
| [E0073](E0073.md) | An impl type parameter that its type does not use |
| [E0074](E0074.md) | Overlapping implementations |
| [E0075](E0075.md) | An extern function declared with two signatures |
| [E0076](E0076.md) | A generic parameter named `Self` |
| [E0077](E0077.md) | An associated type defined in terms of itself |
| [E0078](E0078.md) | Associated types too deep or too large to resolve |
| [E0079](E0079.md) | An associated type no impl binds |
| [E0080](E0080.md) | A break or continue outside a loop |
| [E0081](E0081.md) | A constant defined in terms of itself |
| [E0082](E0082.md) | An unknown attribute |
| [E0083](E0083.md) | A test attribute on something other than a function |
| [E0084](E0084.md) | A test function with the wrong signature |
| [E0085](E0085.md) | An unknown test argument |
| [E0086](E0086.md) | An await outside an async function |
| [E0087](E0087.md) | An await on a value that is not a future |
| [E0088](E0088.md) | An async function the compiler could not lower |
| [E0089](E0089.md) | A type named after a built-in type |
