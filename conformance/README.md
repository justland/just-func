# `just-func` 0.1 conformance suite

The suite is data: JSON files of cases, each a program with the result or the error it must give.
An implementation in any host language conforms to 0.1 when a runner for that language passes every case.
The language is defined in [spec/grammar.md](../spec/grammar.md) and [spec/semantics.md](../spec/semantics.md).

The suite replaces the pass/fail lists under `schema-specs/`, which check only whether a document matches the JSON Schema.
These cases check what a program evaluates to.

## Files

Each file in [suite/](./suite) is one JSON object:

```json
{
  "description": "what the file covers",
  "cases": [
    { "name": "+ adds", "expr": ["+", 1, 2], "result": 3 }
  ]
}
```

The files hold one case per line, so that a failure names a line and a change shows as a one-line diff.
The suite files follow the parsing profile of the language, and nest at most 64 deep, so a runner may read them with the parser under test.

## Cases

A case is an object with these members. A runner MUST reject a member it does not know.

| Member | Meaning |
|---|---|
| `name` | Required. Unique in its file. |
| `expr` | The program is the document `["just-func", "0.1", expr]`. |
| `program` | The program. A string is the source text itself; any other value is a document, which the runner serializes as JSON. |
| `program-hex` | The program as source bytes in hexadecimal, for sources that are not valid UTF-8 or that start with a byte order mark. |
| `modules` | An object from specifier to module, each written like `program`. |
| `call`, `args` | Call the export `call` of the entry document with the list `args` (default: no arguments). Without `call`, the body is evaluated. |
| `grant` | The names of the host functions granted to the run. Default: none. |
| `limits` | Budgets for the run: any of `steps`, `depth`, `memory`, `output`, `source-bytes`. The others keep their defaults. |
| `result` | The run MUST succeed with this value. |
| `error` | The run MUST fail with this error code. |
| `usage` | With `result` only: the exact `steps` and `memory` the run charged. |
| `emitted` | The values given to the fixture `test/emit` during the run, in order. Checked whether the run succeeds or fails. |

Exactly one of `expr`, `program` and `program-hex` is present, and exactly one of `result` and `error`.

## Running a case

1. Build the source of the entry document and of each module.
   A document written as a JSON value may be serialized in any way a JSON writer does it; no case depends on the whitespace, the key order or the number spelling of a serialized document.
   Cases that do depend on the exact text give it as a string or as `program-hex`.
2. Register the [fixtures](#fixtures) and grant the names in `grant`.
3. Supply a resolver that knows exactly the modules of the case: it returns the module whose specifier it is given, with the specifier as its id, and nothing for any other specifier. The entry document has the id `""`.
4. Run with the budgets of the case, each run from a fresh state.
5. Compare.
   - `result`: the values are compared as data. Numbers are equal when they are the same binary64 value; object key order is not significant.
   - `error`: only the code (`type`) is compared, never the message.
   - `usage` and `emitted`: compared exactly.

A case never expects "an error of some kind": the code is always named, and the order of checks in the specification decides which one it is when a program has several faults.

## Fixtures

Host functions that every runner registers. A program can call one only when the case grants it.
"Fails" means the host function reports failure, which the language turns into `host-failure`.

| Name | Cost | Behaviour |
|---|---|---|
| `test/echo` | 1 | Given exactly one argument, returns it. Otherwise fails. |
| `test/emit` | 1 | Given exactly one argument, appends it to the emitted values of the run and returns null. Otherwise fails. |
| `test/fail` | 1 | Always fails. |
| `test/code` | 1 | Returns the list `["+", 1, 2]`: data that looks like a call. |
| `test/not-data` | 1 | Returns NaN, which is not data. |
| `test/negative-zero` | 1 | Returns negative zero. |
| `test/deep` | 1 | Given an integer `n` from 1 to 10000, returns an empty list wrapped in `n − 1` lists (nesting `n`). Otherwise fails. |
| `test/work` | 50 | Returns null. |
| `test/eval` | 1 | As `test/echo`. Its second segment is a reserved word. |
| `if/then` | 1 | As `test/echo`. Its first segment is a keyword. |

A host language that cannot produce NaN or negative zero returns the nearest thing it has that is not data for `test/not-data`, and 0 for `test/negative-zero`.

## What the suite covers

| File | Subject |
|---|---|
| `01-documents` | the document form: version, imports, definitions, body |
| `02-parsing-profile` | the JSON profile: encoding, duplicate names, numbers, nesting, size |
| `03-text-names-calls` | text against variables against calls, `quote`, data that looks like code |
| `04-names` | identifiers, keywords, reserved words, host object names, scoping |
| `05-control` | `if`, `cond`, `and`, `or`, `not`, `let`, `do`; no truthiness |
| `06-functions` | closures, parameter types, arity, the recursion rule |
| `07-numbers` | arithmetic, division and remainders, rounding, number to text, text to number |
| `08-equality-ordering` | structural equality without coercion, ordering by code point |
| `09-strings`, `10-lists`, `11-objects` | the rest of the core library, with its costs |
| `12-modules` | imports, exports, cycles, evaluation order, shared budgets |
| `13-capabilities` | grants, ambient authority that is not there, host failures, host data |
| `14-budgets` | every budget at its limit and one past it |
| `15-evaluation-order` | order of evaluation, observed through `test/emit` |
| `16-entry-and-results` | calling an export with host arguments, results |
| `17-examples` | whole programs, including the repository's examples restated |
| `18-review` | cases written from the specification alone by a second author, as a check on the first |

The runner for the Rust implementation is [rs/just-func/tests/conformance.rs](../rs/just-func/tests/conformance.rs).
Besides running the cases, it fails when some error code is expected by no case, or some core function is used by none.

## Adding cases

Work out the expected result from the specification, not from an implementation.
When an implementation disagrees with a case, one of the three (specification, case, implementation) is wrong; find out which before changing anything.
Give `usage` wherever a cost rule is the point of the case: costs are part of the language, since they decide which programs fit a budget.
