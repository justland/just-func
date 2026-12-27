# `just-func` 0.1 specification

Draft for review. `just-func` is a functional Lisp whose source is JSON, meant to run programs that come from someone else.

| Page | Holds |
|---|---|
| [grammar.md](./grammar.md) | which JSON texts are accepted (the parsing profile) and which of them are programs (the grammar) |
| [semantics.md](./semantics.md) | what a program means: values, scoping, evaluation, functions, modules, the core library, capabilities, budgets, errors |
| [decisions.md](./decisions.md) | the choices behind both, each with its alternative, and where 0.1 departs from the earlier books and schema |
| [status.md](./status.md) | how much of the grammar the parser reads, and the open points |
| [../conformance/](../conformance/README.md) | the cases every implementation must pass |
| [../rs/just-func/](../rs/just-func/README.md) | the reference interpreter |

A first program:

```json
["just-func", "0.1",
  ["export", "greet", ["fn", [["name", "string"]], ["str", "Hello, ", ["$", "name"], "!"]]],
  ["greet", "World"]]
```

The body gives `"Hello, World!"`. A host can also call the export `greet` with an argument of its own.

The pages under `books/` and the files under `schema/` describe earlier drafts and are unchanged; [decisions.md](./decisions.md#departures-from-the-existing-books-schema-and-examples) lists the differences.
