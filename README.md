# as-rs

Parser, linter, highlighter and formatter for AngelScript, as UjAPI embeds
it in Warcraft III. Built like the other language crates on
[parser-rs](../parser-rs) (its "Principles"). What a script means (types,
overloads, the host's names) is AngelScript's own compiler's to say:
[as-cpp](../as-cpp) builds it, and wc3-rs checks a map's `war3map.as` with
both (an as-cpp error on a line where as-rs has one is hidden; one alone
is a case as-rs misses).

## At a glance

- **Code:** `src/lexer.rs`, `parser.rs` (`parse`, `parse_with_types`,
  `declared_types`), `ast.rs`, `lint.rs`, `semantic.rs` (highlighting and
  `symbols` in one pass), `format.rs`, `query.rs`, `html.rs`,
  `printer.rs`, `main.rs`.
- **Build / test:** `cargo test`; `UPDATE_SNAPSHOTS=1 cargo test --test
  html_snapshot`; `AS_RS_CORPUS=../maps/SSD/root cargo test --test
  against_angelscript` (more scripts).
- **CLI:** `cargo run -- file.as` (lint); `--ast`, `--dot`, `--html`.
  What AngelScript says: `cargo run --example check -- file.as` in as-cpp.
- **Lint config:** [wc3-rs README](../wc3-rs/docs/lint.md).
- **Language:** the AngelScript manual (`../AngelScript-doc`, sources in
  `../angelscript-master`). Host types (`string`, `array<T>`,
  `dictionary`, `print` …) are the host's; the language only has
  primitives.

## Rules

- **Held against AngelScript itself** (`tests/against_angelscript.rs`, the
  original compiler via as-cpp as a dev-dependency):
  - parser: each script of `tests/angelscript` (and `AS_RS_CORPUS`), then
    each token taken out (a space in its place) and each doubled (~2000
    scripts); any script one accepts and the other doesn't fails. as-rs is
    told the engine's types; nothing exempted.
  - linter: small scripts of shared rules (missing return,
    `break`/`continue` outside, duplicates, a hidden variable), each said
    at the same line by both. Only as-rs: unused locals, empty branches,
    endless loops. Only AngelScript: "Unreachable code".
- **Types where AngelScript's parser asks for them** (`parse_with_types`:
  the host's, the module's other files', the script's own via
  `declared_types`; wc3-rs passes natives', add-ons', the map's files'):
  in a function body a declaration of a non-type is an error "identifier
  'b' is not a data type" and still a declaration (`IsVarDecl` doesn't
  ask, so a misspelt type stays one); a lambda parameter that isn't a type
  is its name (`function(v v)` an error). Not asked at the top level. With
  `parse` (no types) any name may be a type.
- **Declaration or expression** (`Foo f;` vs `a < b;`): try type + name,
  rewind on failure. `T name(args)` is a function only when `{`, `const`
  or a function word (`override` …) follows `)`, or `;` in an interface or
  after `external`; otherwise a variable with constructor arguments
  (`array<int> a(n + 1);`). `>>`/`>>>` close nested template lists.
- **Preprocessor directives** (`#include`, `#if` … of `CScriptBuilder`):
  `#` to line end read as a comment (parser-rs `hash_directives`); what
  they do is the builder's. Highlighted as directives (`macro`, the file a
  string); `includes(src)` gives the files a script includes, and where (not
  those in an `#if`), `include_places(src)` those in a function, a namespace or a
  class; `usings(src)` each `using namespace` and where it acts.
- **AngelScript's stricter places are errors:** a declaration alone as a
  body (`if (c) int x;`), a trailing `,` in arguments, `const` twice after
  a method's parameters, a statement after a case's `break;`.
- **Precedence is AngelScript's:** bitwise binds tighter than comparisons
  (`a == b & c` is `a == (b & c)`); `xor`/`^^` at equality level; `**`
  right-associative.
- **Formatting only moves lines** (`format::format(src, unit, lines)`,
  `parser_rs::format::braces`): `case`/`default` at their `switch`'s level
  (as the manual), a `{` right after one too, the label's code one deeper;
  heredoc lines stay.
- Highlighting runs on the tolerant token stream; symbols come from the
  same classifier.

## Quick fixes

`fix::actions(src, from, to)`: the editor's light bulb, `parser_rs::quickfix`'s with this crate's tree and lint: an empty `else`, an unused local (of a value type: another's runs its constructor) whose value is a literal or a name, removed with its line.

## Status

Beyond the language: `using namespace A::B;`; init lists anywhere an
expression is (`x = {1, 2};`, `f({1})`, `{1,,3}`, `array<int> = {1, 2}`);
a lambda parameter that's a type alone (`function(int) {}`); UjAPI
rawcodes are as-cpp's concern.

Not yet: metadata/attributes `[...]`, named arguments (`f(b: 2)`).


## Blocks

`blocks::blocks(src)`: AngelScript's blocks (`parser_rs::blocks::Block`) by its
tokens, its `{ }`: the editor's folds and declarations' ends come from
them. `blocks::close_after(src, line)`: what a line broken after `line`
closes (a `{` left open: its `}`).

## Reference: lint

- **Errors:** duplicate globals (functions may overload), class members,
  enum values; a local redeclared in the same scope; `break` outside loop
  or switch, `continue` outside a loop; functions of one name with the same
  parameter types (names and defaults aside; a method's `const` counts); a
  non-`void` function or `get` not returning on every path (a loop never
  counts as returning, endless or not: AngelScript's rule); a local at a
  function's top named as a parameter (parameters share the body's scope).
- **Warnings:** unused locals (not parameters or `_`-prefixed), at the
  name; an inner local hiding an outer one or a parameter; endless
  `while (true)`/`for (;;)` with no `break`/`return`; empty `if` bodies.
- Lambdas and accessors are checked as functions; `set` has its implicit
  `value`.

## Reference: highlighting and symbols

- Declarations and types: namespaces, classes, interfaces, enums and
  values, funcdefs and typedefs (`type`), functions, methods,
  constructors, fields, virtual properties, parameters, locals, globals,
  constants (`readonly`). Contextual keywords (`this`, `super`, `get`,
  `set`, `override`, `final`, `shared`, `from`, lambda `function`) as
  keywords where they act so. Assignments: `modification`. A type in
  declaration position marks its names as types and the next name as a
  declaration.

| names | scope |
|---|---|
| namespaces, classes, interfaces, enums and values, funcdefs, typedefs, global functions and variables | project, **in their namespace**: each records the namespace it's in or used from and the qualifier written (`A::B` in `A::B::C`, `::` global); the editor resolves a use outward (`Occurrence::resolve`). An enum's name in a qualifier is dropped (`Color::Red` = `Red` in the enum's namespace) |
| class members, any name after `.` | `Member`: by name (no type inference) |
| a bare name in a class naming one of its members | that member (implicit `this`), resolved after the file is read |
| parameters, locals (methods, lambdas, accessors, `set`'s `value`) | their function (`Local(n)`) |
