# MapLibre and Mapbox style expressions compared with `just-func` (2026-12-26)

Read-only research. No code was installed or run. "Inferred" marks a conclusion drawn from source that was not executed or confirmed by the project. Star, fork and download counts were read from the GitHub and npm APIs on 2026-12-26.

## Verdict

| | Recommendation |
|---|---|
| MapLibre | **Do not adopt as the language. Borrow heavily from its spec and test method.** It has no user functions or modules, and its operators are tied to map rendering. |
| Mapbox | **Ignore beyond reading its docs.** Same design and same gaps, and GL JS since v2 is proprietary. |

Building `just-func` on top of either means forking the parser to add functions, modules and budgets, at which point little is reused.

## What exists on the `just-func` side

Today: draft spec, JSON schemas, spec test files, partial and disagreeing Python and PHP interpreters (`../evidence.md` E1-E5). Planned only: modules, packages, types, standard library, budgets, capabilities, TypeScript and Rust interpreters.

## Same program

"Total is price times quantity; 10% off above 100; return a label."

MapLibre (Mapbox is identical for these operators):

```json
["let",
  "total", ["*", ["number", ["get", "price"]], ["number", ["get", "qty"]]],
  ["concat", "total: ",
    ["case", [">", ["var", "total"], 100],
      ["*", ["var", "total"], 0.9],
      ["var", "total"]]]]
```

`price` and `qty` come from the host-supplied feature. The discount cannot be named as a function; it is repeated inline wherever needed.

`just-func`, from the draft [grammar](https://github.com/justland/just-func/blob/main/books/just-func-specification/src/grammar.md) (illustrative, not runnable as a claim; see E2):

```json
["mod",
  ["fn", "discounted", [["t", "number"]],
    ["if", [">", ["t"], 100], ["*", ["t"], 0.9], ["t"]]],
  ["str", "total: ", ["discounted", ["*", ["price"], ["qty"]]]]]
```

---

## Part 1: MapLibre style expressions

### Syntax, data and code

- An array is an expression whose first item must be a string naming a registered operator. Bare strings, numbers, booleans and null are literals. Bare objects are rejected, and literal arrays and objects need `["literal", ...]`. Unknown operators are parse errors ([parsing_context.ts](https://github.com/maplibre/maplibre-style-spec/blob/main/src/expression/parsing_context.ts), [docs](https://maplibre.org/maplibre-style-spec/expressions/)).
- Operator lookup uses an own-property check, so `toString` or `constructor` is not an operator ([parsing_context.ts](https://github.com/maplibre/maplibre-style-spec/blob/main/src/expression/parsing_context.ts), [get_own.ts](https://github.com/maplibre/maplibre-style-spec/blob/main/src/util/get_own.ts)). The changelog records earlier crashes from prototype keys that were fixed ([CHANGELOG](https://github.com/maplibre/maplibre-style-spec/blob/main/CHANGELOG.md)).
- `literal` marks everything inside as data; feature values are values and are never re-parsed ([literal.ts](https://github.com/maplibre/maplibre-style-spec/blob/main/src/expression/definitions/literal.ts)).
- The cost of `literal`: authors must remember it, and arrays computed from expressions needed a second form. `semiliteral` evaluates the elements of an array ([reference v8.json](https://github.com/maplibre/maplibre-style-spec/blob/main/src/reference/v8.json), proposal [#950](https://github.com/maplibre/maplibre-style-spec/issues/950)).

### Semantics and types

- Static type checking with inference at load time; runtime assertions and coercions are inserted where feature data is untyped ([parsing_context.ts](https://github.com/maplibre/maplibre-style-spec/blob/main/src/expression/parsing_context.ts), [types.ts](https://github.com/maplibre/maplibre-style-spec/blob/main/src/expression/types.ts)). Types include map values such as color and formatted text.
- `==` across types is false; ordering across types is a runtime error ([comparison.ts](https://github.com/maplibre/maplibre-style-spec/blob/main/src/expression/definitions/comparison.ts)).
- A runtime error, `null` or `NaN` result falls back to the property's default, with a warning logged once per distinct message ([index.ts](https://github.com/maplibre/maplibre-style-spec/blob/main/src/expression/index.ts)). Good for a map; wrong for business logic, where a silent default hides a failure.
- Constant subexpressions are folded at parse time ([parsing_context.ts](https://github.com/maplibre/maplibre-style-spec/blob/main/src/expression/parsing_context.ts)).
- `var` re-evaluates the bound expression on each use; there is no stored value ([var.ts](https://github.com/maplibre/maplibre-style-spec/blob/main/src/expression/definitions/var.ts), [let.ts](https://github.com/maplibre/maplibre-style-spec/blob/main/src/expression/definitions/let.ts)).
- String positions count code points ([#779](https://github.com/maplibre/maplibre-style-spec/issues/779)); an `index-of` start-index fix was still open ([#2055](https://github.com/maplibre/maplibre-style-spec/issues/2055)).

### Functions and modules

None. `let`/`var` bind values only; there is no lambda, recursion or iteration over user code. A proposal to register external functions has been open since January 2024 ([#516](https://github.com/maplibre/maplibre-style-spec/issues/516)). Reuse across a style is by copy, host-side generation, or `["global-state", key]`, which reads host-set values ([global_state.ts](https://github.com/maplibre/maplibre-style-spec/blob/main/src/expression/definitions/global_state.ts)).

### Sandboxing and budgets

- **F1.** Strong capability story: a closed operator set, no I/O, no host object access, no loops.
- **F2.** No budget: no step, depth, size or time limit was found in the JS parser or evaluator, or in the native `parsing_context.cpp` (search of the source, not proof).
- **F3. Inferred, not executed:** nested `let` bindings that each `concat` the previous one with itself double the string per level, so a short input can demand very large memory and time at load (constant folding) or evaluation. Deeply nested input can also exhaust the recursive parser's stack. "Terminating" is not "bounded".
- Styles are commonly loaded from URLs, but I found no upstream statement that expressions are safe against hostile styles (**unverified** either way).

### Hosts and consistency

| Host | How |
|---|---|
| JavaScript / TypeScript | Reference implementation ([style spec](https://github.com/maplibre/maplibre-style-spec)) |
| C++, and through it Android (Kotlin/Java), iOS/macOS (Swift/ObjC), Node, Qt and others | Separate C++ implementation in [MapLibre Native](https://github.com/maplibre/maplibre-native/tree/main/platform) |
| Rust | No official independent evaluator found; [native bindings](https://github.com/maplibre/maplibre-native-rs); third-party [maplibre-expr-rs](https://github.com/reearth/maplibre-expr-rs) (created 2026-07; claims 563/563 fixtures and matching error text, **unverified**) |
| Dart | Third-party evaluator inside [dart-vector-tile-renderer](https://github.com/greensopinion/dart-vector-tile-renderer/tree/main/lib/src/themes/expression) (conformance **unverified**) |
| PHP, Python, Java server, C#, Go | None found (**absence, not proof**) |

Consistency method: JSON fixtures (expression, inputs, expected type, expected outputs or errors) in the [spec repo](https://github.com/maplibre/maplibre-style-spec/tree/main/test/integration/expression), a **copy** in [native](https://github.com/maplibre/maplibre-native/tree/main/metrics/integration/expression-tests), and an [ignore list with reasons](https://github.com/maplibre/maplibre-native/blob/main/metrics/ignores/platform-all.json). The machine-readable reference records SDK support per operator ([v8.json](https://github.com/maplibre/maplibre-style-spec/blob/main/src/reference/v8.json)).

Drift is real and visible:

- The spec repo held 646 `test.json` files; the native copy held 372.
- 16 of the entries in native's all-platform ignore list are expression tests, several tied to one old issue about legacy functions.
- `interpolate-oklab`, `pitch`, `bearing` and `distance-from-camera` are in the reference but not in the native parser; the reference links tracking issues for native ([#4077](https://github.com/maplibre/maplibre-native/issues/4077), [#5000](https://github.com/maplibre/maplibre-native/issues/5000)).
- Operators reach platforms at different versions (for example `split` and `join`: JS 5.20.0, Android 13.5.0, iOS 6.29.0, [v8.json](https://github.com/maplibre/maplibre-style-spec/blob/main/src/reference/v8.json)).

This is with two implementations and a funded community.

### Maintenance, adoption, license, vulnerabilities

- Very active: style spec v27.7.0 released 2026-12-22 ([releases](https://github.com/maplibre/maplibre-style-spec/releases)); GL JS 12.4k stars, Native 2.4k.
- npm downloads in the month to 2026-12-25: style spec [~71M](https://api.npmjs.org/downloads/point/last-month/@maplibre/maplibre-gl-style-spec), `maplibre-gl` [~53M](https://api.npmjs.org/downloads/point/last-month/maplibre-gl). Download counts include CI traffic.
- License: style spec ISC on [npm](https://www.npmjs.com/package/@maplibre/maplibre-gl-style-spec) with a BSD-3-style [LICENSE.txt](https://github.com/maplibre/maplibre-style-spec/blob/main/LICENSE.txt); native [BSD-2-Clause](https://github.com/maplibre/maplibre-native/blob/main/LICENSE.md).
- Vulnerabilities: no advisory found for the style-spec package or for expression evaluation. `maplibre-gl` has one critical advisory, [CVE-2026-85061 / GHSA-jrc7-96c5-q579](https://github.com/advisories/GHSA-jrc7-96c5-q579), an XSS bypass in `DOM.sanitize()`, outside the expression engine.

---

## Part 2: Mapbox style expressions

MapLibre forked from Mapbox GL JS v1.13; the core array syntax, `literal`, `let`/`var` and type assertions are shared ([LICENSE.txt](https://github.com/maplibre/maplibre-style-spec/blob/main/LICENSE.txt), [Mapbox docs](https://docs.mapbox.com/style-spec/reference/expressions/)). Only differences follow.

- **Data and code:** same rule; the docs say a literal array "must be wrapped in a `literal` expression" ([docs](https://docs.mapbox.com/style-spec/reference/expressions/)).
- **Extra operators:** `config` reads style configuration options and returns null if missing; `random` is seeded; both from GL JS 3.0 and mobile SDK 11 ([docs](https://docs.mapbox.com/style-spec/reference/expressions/)). `at-interpolated` exists in [source](https://github.com/mapbox/mapbox-gl-js/tree/main/src/style-spec/expression/definitions).
- **Functions and modules:** no user functions in the expression reference ([docs](https://docs.mapbox.com/style-spec/reference/expressions/)).
- **Hosts:** JavaScript, Android, iOS ([docs support tables](https://docs.mapbox.com/style-spec/reference/expressions/)). The old open native repo is [archived](https://github.com/mapbox/mapbox-gl-native), so the current native evaluator cannot be audited from it. How Mapbox keeps web and native consistent today is **unverified**.
- **Sandboxing and budgets:** closed operator set; no budget documented (**unverified**, engine source not audited).
- **Maintenance and adoption:** active; `mapbox-gl` 3.37.1 on [npm](https://www.npmjs.com/package/mapbox-gl), ~26M downloads in the month to 2026-12-25 ([downloads](https://api.npmjs.org/downloads/point/last-month/mapbox-gl)).
- **License:** GL JS from v2 is under the Mapbox Terms of Service and needs an active account ([LICENSE.txt](https://github.com/mapbox/mapbox-gl-js/blob/main/LICENSE.txt)). v1.13 and earlier are BSD-3-Clause. This rules out reusing current code.
- **Vulnerabilities:** none found in the GitHub advisory database for `mapbox-gl` or `@mapbox/mapbox-gl-style-spec` ([search](https://github.com/advisories?query=mapbox-gl)).

---

## Strengths and weaknesses

### Their strengths over `just-func` (both unless noted)

- **S1.** Shipping at very large scale on web and mobile; `just-func` has no complete interpreter.
- **S2.** A safe core by construction: closed operators, no host access, no loops.
- **S3.** Unambiguous data and code rule, with errors that point to a path in the input.
- **S4.** Static type checking before evaluation.
- **S5.** Parse once, evaluate many times, with constant folding.
- **S6.** MapLibre: fixtures, per-operator version support and a machine-readable reference.

### Their weaknesses

- **W1.** No user functions, modules or packages: fails an essential requirement.
- **W2.** Domain-specific operators, types and evaluation context (zoom, feature).
- **W3.** Silent fallback to defaults on runtime errors.
- **W4.** No budgets (F2, F3).
- **W5.** `literal` noise, and repeated subexpressions that grow programs.
- **W6.** Drift between web and native despite shared fixtures.
- **W7.** Few server hosts: no official PHP, Python, Java, C#, Go or Rust evaluator found.
- **W8.** Mapbox: proprietary license and closed engine.

### `just-func` strengths against them (all intent, none shipped)

- **P1.** General purpose, with user functions and modules.
- **P2.** Many server hosts plus Rust as a stated target.
- **P3.** Common error structure across implementations ([interop spec](https://github.com/justland/just-func/blob/main/books/just-func-specification/src/interop-specification.md)).
- **P4.** Spec-first and renderer-independent, with an MIT license.

### `just-func` weaknesses against them

- **N1.** Unbuilt: the two partial interpreters already disagree (E1-E4).
- **N2.** Data and code is unsettled: a bare string is a literal in the schema and PHP, a variable in Python (E2); arrays inside objects are code ([design choices](https://github.com/justland/just-func/blob/main/books/just-func-specification/src/1.3.0-design-choices.md)).
- **N3.** Draft features (computed call heads, `eval`, variables that may shadow functions, [grammar](https://github.com/justland/just-func/blob/main/books/just-func-specification/src/grammar.md)) give up the static safety these languages have.
- **N4.** No adoption, and far fewer people to hold several hosts together. User functions make bounding execution harder than it is for them.

## What to borrow

- **B1.** Closed, own-key operator registry; unknown names are load-time errors with a path.
- **B2.** Bare scalars are literals; one explicit quote form for arrays and objects, whose content is never re-parsed. Decide up front how computed lists are built, so that no `semiliteral` is needed later (a `list` call that evaluates its arguments).
- **B3.** Separate phases: parse and type-check, then evaluate.
- **B4.** Fixture format: expression, inputs, expected type, expected output **or error code and path**. Hosts consume the fixtures directly, not a copy, and every skip carries a reason.
- **B5.** A machine-readable operator reference with "since version per host".
- **B6.** Store `let` values once, and add step, depth and output-size budgets; test the doubling case (F3).
- **B7.** Constant folding must run under the same budgets.
- **B8.** Do not borrow silent default fallback; return the error and let the host choose a default.
