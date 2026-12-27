# `just-func` 0.1 decision record

Each entry is a choice the owner could reasonably make differently: what was chosen, the alternative, and why.
The labels are stable; refer to an entry by its label.
The requirements these choices serve: user-defined functions and modules; programs from untrusted parties; hosts in the most popular server-side and client-side languages, plus Rust.
The research behind them is in `.research/json-lisp-language/`.

Nothing in `books/`, `schema/`, `schema-specs/` or `examples/` was changed. Where 0.1 departs from them, the entry says so, and [the last section](#departures-from-the-existing-books-schema-and-examples) lists the departures together.

## Syntax

**D1. A string is always text; `["$", name]` reads a binding; `[name, args…]` calls; `["quote", json]` is data.**
Alternatives: `["x"]` reads a variable (the schema and the book); text written as `"'text'"` and bare strings as names (the Python interpreter); a `"$x"` prefix inside strings.
Why: `["x"]` cannot be told from a call with no arguments, which variadic functions need (`["list"]`, `["+"]`). Quoting inside strings makes every string from outside a possible name, which is the injection the research warns about. A prefix inside strings needs an escape rule for text that starts with it. With this choice the shape of the JSON alone decides, and text from outside can never become a name.

**D2. An object in source evaluates its values; an array is never a list literal.**
Alternative: objects and arrays are literal data unless marked (JSON-e, MapLibre's `literal`).
Why: the book already evaluates object values, and building records from expressions is the common case. Arrays are forms, so a bare `[1, 2]` is rejected instead of guessed at; `["list", 1, 2]` builds and `["quote", …]` writes data.

**D11. The head of a call is a name written in the source, never computed.**
Alternative: `[["fn", …], 1]` or any expression as head.
Why: R3. The set of functions a program can call is then known at load, before anything runs. A function value is still applied through the name it is bound to.

**D12. A document is `["just-func", "0.1", use*, definition*, body?]`.**
Alternative: a bare array of `export` and `declare` items (the examples), with the version outside.
Why: an untrusted document must say which rules it is to be judged by, and a mandatory header lets 0.2 change anything. `def` replaces `declare`, which is reserved for the type work deferred by R4.

**D21. Identifiers are lower-case kebab: `fizz-buzz`, not `fizz_buzz` or `fizzBuzz`.**
Alternative: any JSON string, or also snake and camel case.
Why: one spelling per name across hosts, no Unicode look-alikes, and no identifier can equal a host member such as `__proto__`, `constructor` or `toString`. The examples use both `hello_world` and `hello-world`; this picks one.

**D20. `if` without an else, and `cond` without a match, give null; `and` and `or` need an operand.**
Alternative: require the else and a final `true` clause.
Why: the book's `if` has an optional else. It is the one place where an absent result is silent, so it is listed here.

**D26. A segment of a qualified name may be a keyword or a reserved word: `test/eval`, `if/then`.**
Alternative: reject a qualified name that has such a segment.
Why: the owner, 2026-12-27: "allows. Those are essentially syntax keywords." They are words of the language's own syntax, so they are refused as a whole name. A segment binds nothing, and a host has names of its own.

## Values

**D3. One number type: finite binary64, no NaN, no infinities, no negative zero.**
Alternative: separate integer and float types (CEL, Starlark), or arbitrary precision.
Why: JSON and every target host have binary64; 64-bit integers are not exact in JavaScript, and big numbers need a library in most hosts. Results that are not finite are errors (`number-out-of-range`), so no host-specific NaN behaviour can leak. "Integer" means a whole number within ±(2^53 − 1). The ratio type stays deferred (R4).

**D4. `/` is real division; `div` and `mod` floor; `rem` truncates; a zero divisor is an error.**
Alternative: `/` on whole numbers divides whole (the schema says `["/", 25, 3, 2]` is 4; Python 2, C).
Why: with one number type, the meaning of `/` cannot depend on whether its arguments happen to be whole. Floored `mod` and truncated `rem` are both offered because hosts split on the sign of `%`. Departs from the schema: `["/", 25, 3, 2]` is 4.166666666666667, and `%` is not a name.

**D23. Numbers are written as ECMAScript writes them, ties to the even digit.**
Alternative: always the shortest exponent form, or each host's own formatter.
Why: it is the only number-to-text rule with a complete public definition that hosts already carry or can port. The tie rule matters: `1125899906842624.25` is `…24.2` in JavaScript and Python and `…24.3` from Rust's formatter, so the Rust core corrects it. Checked against Node on 3 million values.

**D5. One equality, `==`: structural, no coercion. Functions cannot be compared.**
Alternative: the schema's loose `==` and strict `===`.
Why: coercion tables are where hosts disagree and where attackers look. `===` and `!==` are not valid names in 0.1.

**D6. No truthiness: a condition must be a boolean.**
Alternative: null, 0, `""` and empty collections count as false.
Why: every host draws that line differently. An error is the same everywhere.

**D7. Strings are sequences of code points; no normalization, no case mapping, no regular expressions.**
Alternative: UTF-16 units (JavaScript, Java, C#) or bytes (Go, Rust, PHP).
Why: code points are the only unit all hosts can compute the same. Case mapping and regular expressions vary by host and library version, and regular expressions bring their own exhaustion attacks. They can come later as host functions.

**D8. Object keys are ordered by code point; that order is the only one.**
Alternative: insertion order (JavaScript, Python, PHP).
Why: Go, Rust and JSON itself promise no order. A fixed order makes `keys`, evaluation order and results identical everywhere.

**D19. The core library is 43 pure functions.**
Alternative: a larger standard library (sort, regular expressions, dates, case, transcendental math).
Why: each addition must behave the same in every host and carry a cost rule. Sorting needs a comparison contract; `sin` and `pow` differ in the last bit between math libraries. Left out until they are specified.

## Functions and modules

**D9. Functions are anonymous `["fn", [params], body]` values, named by `def`, `export` or `let`. Parameters may carry a type tag, checked when the function is applied.**
Alternative: the book's named four-element `fn`, `partial` and `lambda`; static types.
Why: one way to make a function and one way to name it. The tags are the part of the type design that is cheap to make identical across hosts; structural types stay deferred (R4). A closure covers `partial`.

**D10. No recursion, by two rules: a definition is not in scope in its own expression, and a closure cannot be applied while another closure of the same `fn` expression is running.**
Alternative: allow recursion and rely on budgets alone; or forbid only direct self-reference.
Why: R3. Without the second rule, self-application (`["w", ["$", "w"]]`) recurses anyway. With both, every program terminates, and budgets only bound how long. This is Starlark's rule. Iteration is `map`, `filter`, `reduce` and `range`.

**D13. Modules are documents found by a resolver the host supplies; `use` binds an alias; `export` marks what is visible. All modules share the run's grant and budgets.**
Alternative: paths or URLs with meaning to the language; a grant per module.
Why: R3. A specifier means nothing to the language, so there is no path traversal or fetch to attack; with no resolver nothing resolves. A grant per module (Unison's abilities) is the right next step and is left for the second phase, with content hashes and the package manager.

## Safety

**D14. A program can only compute. Host functions have qualified names, are registered with a cost, and are granted per run; one that is not granted does not exist.**
Alternative: a default environment with clock, random, I/O; or a distinct "permission denied" error.
Why: the default has no ambient authority. An ungranted name gives `unknown-identifier`, so a program cannot probe what the host has. Host functions take and return data only.

**D15. Errors are a closed list of 23 codes; all load errors come before any evaluation; there is no `try`.**
Alternative: catchable errors; lazy checking of unreachable code.
Why: a program that could catch `step-limit-exceeded` could ignore its budget. Checking everything first means a document is either a valid program or not, whatever the input. Only the code is normative; the error object uses `message` as in the book, where the error schema says `msg`.

**D16. Five budgets with cost units defined by the language: steps, depth, memory (total allocated, never released), output and source bytes.**
Alternative: wall-clock time and real memory, measured by each host.
Why: only counted costs fail at the same point in every host. Memory counts allocation, not live data, because garbage collectors differ. One depth number bounds source nesting, evaluation, value nesting and import chains. Defaults: 1000000 steps, depth 128, 1000000 memory, 100000 output, 262144 source bytes. Time is left to the host as an outer limit.

**D18. The parsing profile is stricter than I-JSON: duplicate names, lone surrogates, numbers out of range and whole numbers past 2^53 − 1 are errors.** (D27 names where it is looser.)
Alternative: accept what each host's JSON parser accepts.
Why: parsers disagree exactly there, and a document two hosts read differently is two programs. YAML and JSONC are not source formats (R4); a tool may convert them.

**D27. The profile is I-JSON with named exceptions: noncharacters are accepted, and extra precision is rounded.**
Alternative: I-JSON whole, which forbids noncharacters.
Why: the owner was asked, 2026-12-27: "Do you agree with "I-JSON with named exceptions" as the wording for just-func's spec, with characters such as \uffff allowed?" and answered "yes". Every parser tried keeps noncharacters, no reason for the ban is recorded, and Unicode does not make them illegal in interchange ([study](../.research/ijson-interoperability/conclusion.md)).

## Implementation

**D17. One core in Rust, with no dependencies and no `unsafe`, to be bound into each host natively or as WebAssembly. Native ports stay possible because the suite is data.**
Alternative: a native port per host language, each tested against the suite.
Why: with budgets and number formatting in the language, a port must match on every count and every digit; one core matches itself. The comparisons reach the same shape, and datalogic-rs ships it for eight hosts. Rust is a target host, compiles to Wasm for browsers and Node, and binds to Python, Java, Go and C#. The cost is that some hosts carry a native library or a Wasm runtime. The bindings are not built, and the Wasm build is not verified: the target is not installed here.
PHP is a second-phase host by the owner's decision, so its limits on native extensions did not shape this choice; whether its package may depend on one is decided then.

**D24. The depth budget is capped at 256 by this implementation.**
Alternative: an explicit stack, so depth costs no native stack.
Why: the interpreter recurses once per level, so the cap is what keeps a hostile program from overflowing the native stack. Measured worst case at 256: about 350 KiB optimized, 1.3 MiB unoptimized (x86-64 Linux). A run asking for more is refused before it starts, which the specification allows. An explicit stack is the fix if hosts need deeper programs.

**D22. The specification is new files in `spec/` and the suite in `conformance/`; the books and the schema are untouched.**
Alternative: revise the books and schema in place.
Why: the task asked for no rewrite. The schema now describes a different surface than 0.1; updating or retiring it is a follow-up for the owner.

**D25. One suite file was written by a second author from the specification alone.**
Why: a check that the text determines the results. Its 150 cases agreed with the interpreter; the five places where it had to guess became clarifications, and one of them exposed the tie in D23.

## Departures from the existing books, schema and examples

| Existing | 0.1 | Entry |
|---|---|---|
| `["x"]` reads the variable `x` | `["$", "x"]`; `["x"]` is a call | D1 |
| `"'text'"` for text, bare strings as names (Python interpreter, examples) | every string is text | D1 |
| bare module array with `declare` and `export` | `["just-func", "0.1", …]` with `def` and `export` | D12 |
| `["fn", name, params, body]`, `partial`, `lambda` | `["fn", params, body]` bound by `def`, `export` or `let` | D9 |
| `["/", 25, 3, 2]` is 4; `%` | 4.166666666666667; `div`, `mod`, `rem` | D4 |
| `==` loose and `===` strict | `==` strict only | D5 |
| snake_case and kebab-case names | kebab-case only | D21 |
| error object `{ "type", "msg" }` (error schema) | `{ "type", "message" }` (the book) | D15 |
| `type`, `tuple`, `impl`, generics, `ratio` in examples | reserved words; deferred | D3, D9 |
| YAML and JSONC sources | JSON only | D18 |
| `schema-specs/` pass and fail lists against the schema | `conformance/` cases with results and errors | D22 |

## Not in 0.1

`eval`, macros, recursion, computed call heads and remote imports (R3). The ratio type, structural types, the package manager and YAML (R4).
Second phase: PHP as a host (D17), a grant per module and content-hashed imports (D13), the bindings and the Wasm build (D17), and a schema that matches 0.1 (D22).
