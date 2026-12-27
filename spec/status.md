# `just-func` 0.1 status

As of 2026-12-27. Not normative.

The grammar of 0.1 is complete enough to implement, and the Rust parser in [rs/just-func](../rs/just-func/README.md) reads all of it.
No rule of [grammar.md](./grammar.md) is unimplemented.
Both normative pages are still marked "draft for review".
Three points are not settled. They are listed [below](#open-points).

## Rules and where they are shown

"Parser" names the file in `rs/just-func/src`.
Case names are from [conformance/suite](../conformance/suite), after the two-digit file number.

### Parsing profile (grammar.md §1)

| Rule | Read | Parser | Accepted | Refused |
|---|---|---|---|---|
| P1 one JSON value, RFC 8259 | yes | `json.rs` | 01 whitespace around the document | 02 trailing comma in an array |
| P2 UTF-8, no byte order mark | yes | `json.rs` | 02 names that differ only by normalization are distinct | 02 byte order mark; 02 invalid UTF-8 byte |
| P3 unique names | yes | `json.rs` | 02 names that differ only by case are distinct | 02 duplicate name |
| P4 Unicode scalar values | yes (see Q1) | `json.rs` | 02 names are ordered by code point, not by UTF-16 unit | 02 lone high surrogate |
| P5 control characters escaped | yes | `json.rs` | 02 all short escapes | 02 raw tab in a string |
| P6 nearest binary64, finite | yes | `number.rs` | 02 names that differ only by normalization are distinct | 02 a number too large for binary64 |
| P7 integer tokens within 2^53 - 1 | yes | `number.rs` | 02 the largest integer | 02 an integer past 2^53 - 1 |
| P8 no negative zero | yes | `number.rs` | 02 negative zero is zero | cannot refuse |
| P9 depth budget | yes | `json.rs` | 02 nesting exactly at the depth budget | 02 nesting one past the depth budget |
| P10 source-bytes budget | yes | `load.rs` | 02 source exactly at the source budget | 02 source one byte past the source budget |

The order of errors under that table is read as written.

### Documents (§3)

| Rule | Read | Parser | Accepted | Refused |
|---|---|---|---|---|
| `document` | yes | `load.rs` | 12 imports are evaluated before the importer, in the order of the use items | 01 a definition after the body |
| `version` | yes | `load.rs` | 01 a body alone | 01 unknown later version; 01 the version is a string |
| `use` | yes | `load.rs` | 12 calling an export | 12 an import needs a specifier |
| `specifier` | yes | `load.rs` | 12 calling an export | 12 an empty specifier |
| `definition`: `def` | yes | `load.rs` | 01 definitions then body | 01 a definition needs an expression |
| `definition`: `export` | yes | `load.rs` | 01 an export is also a definition | 18 names: __proto__ as an export name |

### Expressions (§4)

| Rule | Read | Parser | Accepted | Refused |
|---|---|---|---|---|
| `expression` | yes | `load.rs` | 01 a body alone | 03 an empty array is not a list; 03 an array of numbers is not a list |
| `literal` | yes | `json.rs`, `load.rs` | 03 quote of null | 02 undefined |
| `object` | yes | `load.rs` | 03 an object evaluates its values | 02 unquoted object name |
| `quote` | yes | `load.rs` | 03 quote of a call-shaped array is a list | 03 quote needs a value |
| `variable` | yes | `load.rs` | 01 definitions then body | 03 the name of a variable is a string |
| `if` | yes | `load.rs` | 05 if true; 05 if false without an else is null | 05 if needs a result |
| `cond` | yes | `load.rs` | 05 cond takes the first true clause; 05 cond with one clause | 05 cond needs a clause |
| `clause` | yes | `load.rs` | 05 cond takes the first true clause | 05 cond: a clause has one result |
| `and` | yes | `load.rs` | 05 and of trues | 05 and needs an operand |
| `or` | yes | `load.rs` | 05 or of falses | 05 or needs an operand |
| `let` | yes | `load.rs` | 05 let with no bindings | 05 let bindings are an array |
| `binding` | yes | `load.rs` | 03 a string that names a binding is still text | 05 a let binding needs an expression |
| `do` | yes | `load.rs` | 04 assoc of __proto__ pollutes nothing | 05 do needs an expression |
| `fn` | yes | `load.rs` | 03 a call with no arguments | 06 parameters are an array |
| `parameter` | yes | `load.rs` | 03 calling a function; 06 type string | 06 a parameter is a name |
| `type` (9 words) | yes | `ast.rs` | 06 type null, boolean, number, integer, string, list, object, function; 06 type any accepts a function | 06 an unknown parameter type |
| `call` | yes | `load.rs` | 03 a list with no items is a call of list | 03 the name of a call is not computed |

### Names (§5)

| Rule | Read | Parser | Accepted | Refused |
|---|---|---|---|---|
| `name` | yes | `names.rs` | 03 calling a function | 04 === is not a name |
| `identifier`, `lower`, `digit` | yes | `names.rs` | 04 letters and digits | 04 leading digit; 04 upper case |
| `qualified` | yes (see Q2) | `names.rs` | 13 a granted host function; three segments: `tests/api.rs` a_qualified_name_may_have_three_segments | 04 a qualified name with an empty segment |
| `operator` (10) | yes | `names.rs` | each is a core function that some case uses | 04 === is not a name |
| Keywords (13) | yes | `names.rs` | each selects its form, above | 01 a definition cannot take a keyword |
| Reserved words (36) | yes | `names.rs` | cannot accept | 01 a definition cannot take a reserved word; 04 let cannot bind, one case per word |
| Core names cannot be bound | yes | `load.rs` | cannot accept | 01 a definition cannot take a core function name; 04 let cannot bind, one case per identifier |

## Open points

Each needs the owner. Nothing here changes a decision.

**Q1. Are noncharacters allowed in strings?** (contradiction)
grammar.md §1 says the profile is I-JSON with every recommendation turned into a requirement.
I-JSON says strings MUST NOT include noncharacters ([RFC 7493 §2.1](https://www.rfc-editor.org/rfc/rfc7493#section-2.1)).
P4 allows every Unicode scalar value, and the parser accepts them.
Example: `["just-func", "0.1", "\uffff"]` gives a string today.
The same sentence also reaches I-JSON's advice against more precision than binary64 holds, while P6 rounds: `0.1000000000000000000001` is accepted.
Recommendation: keep what the parser does, and reword the sentence to "I-JSON, made stricter by the rules below, except that noncharacters are accepted and extra precision is rounded".
Hosts differ less on noncharacters than on surrogates, and text from outside may hold them.

**Q2. May a segment of a qualified name be a reserved word or a keyword?** (undecided)
grammar.md §5 says a program cannot refer to a reserved identifier. The segments of `qualified` are identifiers.
The parser checks only the whole name.
Example: a host may register `test/eval` or `if/then`, and a program may call it.
Recommendation: allow it, and say so. A segment is not a binding, and hosts have names of their own.

**Q3. Which repository holds the crate `just-func`?** (not a language question)
[justland/just-func-rust](https://github.com/justland/just-func-rust) holds a placeholder: one crate at `0.0.0-alpha` whose only test is `2 + 2`.
It is the repository behind the crates.io name `just-func`, last published in 2021.
The interpreter here has the same name, version `0.1.0`, `publish = false`, and shares no code with it.
Recommendation: keep the code here beside the spec and the suite, publish `just-func` from here when 0.1 is final, and then archive the other repository.

## Not in 0.1, on purpose

These are [recorded as deferred](./decisions.md#not-in-01), so they are not gaps in the grammar:
`eval`, macros, recursion, computed call heads, remote imports, the ratio type, structural types, the package manager, YAML,
PHP as a host, a grant per module, content-hashed imports, the host bindings, the WebAssembly build and a schema that matches 0.1.
The grammar also has no comment or documentation form.

The `books/`, `schema/`, `schema-specs/` and `examples/` folders [describe an older language](./decisions.md#departures-from-the-existing-books-schema-and-examples).

## Filters: a pure yes or no with limits

What exists today:

- A program with no granted host function can only compute.
- A host can call an export with the datum as an argument. The datum stays data.
- A host can [load a program once and run it many times](../rs/just-func/README.md#load-once-run-many-times). Each run has its own counters.
- Five budgets bound a run: steps, depth, memory, output and source bytes.

What does not:

- Nothing makes an export return a boolean. The host checks the result.
- Loading is not charged to steps.
- A loaded program stays on the thread that loaded it.
- Each run evaluates the definitions again and copies the datum in.
- The memory budget counts all that was allocated, not what is live.
- There is only the Rust crate. No binding or WebAssembly build exists.
- There are no regular expressions and no case mapping.
