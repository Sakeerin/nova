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
| [E0090](E0090.md) | An extern block on target wasm |
| [E0091](E0091.md) | A runtime function target wasm lacks |
| [E0092](E0092.md) | A std module the target does not have |
| [E0093](E0093.md) | A module named after a std module |
| [E0094](E0094.md) | A view without exactly one root |
| [E0095](E0095.md) | Children given to an element that takes none |
| [E0096](E0096.md) | An element that is not an element builder |
| [E0097](E0097.md) | A view attribute or handler of the wrong type |
| [E0098](E0098.md) | A question mark on a value that is not an Option or a Result |
| [E0099](E0099.md) | A question mark where it cannot return |
| [E0100](E0100.md) | Alternatives of an or-pattern that bind differently |
| [E0101](E0101.md) | A range pattern that matches nothing |
| [E0102](E0102.md) | A variant that hides one of std's |
| [E0103](E0103.md) | A value that is not used, or a statement a line break ended |
| [E0104](E0104.md) | A pattern binding that looks like a variant |
| [E0105](E0105.md) | A trait method hidden by one of std's inherent methods |
| [E0106](E0106.md) | Use of a deprecated item |
| [E0107](E0107.md) | A misplaced or malformed `@deprecated` |
| [E0403](E0403.md) | A name declared twice among generic parameters or trait members |
| [E0601](E0601.md) | A missing or invalid `main` function |
| [E0900](E0900.md) | A feature not supported yet |
| [E0902](E0902.md) | An external symbol that cannot be found at run time |
| [L0001](L0001.md) | A lexical error |
| [M0001](M0001.md) | A nova.toml that cannot be read |
| [M0002](M0002.md) | A manifest without its package table or a required key |
| [M0003](M0003.md) | An invalid value in nova.toml |
| [M0004](M0004.md) | A dependency with neither a version nor a path |
| [M0005](M0005.md) | A registry dependency that is not downloaded |
| [M0006](M0006.md) | An unknown key in nova.toml |
| [M0007](M0007.md) | A path dependency with no package at its path |
| [M0008](M0008.md) | A dependency entry whose key is not the package's name |
| [M0009](M0009.md) | A path dependency that is not a library |
| [M0010](M0010.md) | A dependency cycle |
| [M0011](M0011.md) | Two packages of one name in one build |
| [M0012](M0012.md) | A package name that cannot be imported |
| [M0013](M0013.md) | A package with neither a library nor a program |
| [M0014](M0014.md) | A package the index does not have |
| [M0015](M0015.md) | No version meets the requirements |
| [M0016](M0016.md) | A nova.lock that cannot be read |
| [M0017](M0017.md) | A path dependency in a published package |
| [P0001](P0001.md) | A syntax error |
| [P0002](P0002.md) | Nested too deeply |
