# JSONLogic and datalogic-rs compared with `just-func`

Researched 2026-12-26 from web pages, GitHub (`gh api`) and registry APIs. No code from either project was installed or run.

Marks: **[V]** read on the cited page or file. **[C]** the project's own claim, not audited. **[U]** unverified or my inference.

## Verdict

**Do not adopt either as the language. Borrow heavily from datalogic-rs, and use it as the baseline a new interpreter must beat.**

- JSONLogic has no user-defined functions, no local bindings and no modules [V: [operations](https://jsonlogic.com/operations.html), [home](https://jsonlogic.com/)]. The owner answered that functions and modules are essential.
- datalogic-rs adds operators, budgets and eight hosts, but not those three. When asked for locals, its maintainer chose not to turn JSONLogic into a programming language and pointed to a workflow layer instead [V: [issue 45](https://github.com/GoPlasmatic/datalogic-rs/issues/45)].
- If a first consumer needs only rules (conditions, pricing formulas, flags), datalogic-rs is the right choice today and `just-func` offers nothing over it yet.

## Three things under one name

| Thing | What it is |
|---|---|
| JSONLogic | A format, `{"op": [args]}`, defined in practice by [jsonlogic.com](https://jsonlogic.com/) and the reference JavaScript library [json-logic-js](https://github.com/jwadhams/json-logic-js) [V] |
| JSON Logic community org | A later effort to write a rigorous spec and shared tests, with staged proposals and a technical committee [V: [profile](https://github.com/json-logic/.github/blob/main/profile/README.md), [voting](https://github.com/json-logic/.github/blob/main/VOTING_PROCEDURES.md)] |
| datalogic-rs | One Rust engine for a JSONLogic superset with bindings [V: [README](https://github.com/GoPlasmatic/datalogic-rs)] |

## `just-func`: what exists and what is planned

| Exists today | Planned or only described |
|---|---|
| JSON Schema files and a TypeScript CLI that loads and validates them (this repo) | A normative semantics: grammar sections for `eval`, `partial`, `lambda` are empty, much is marked in discussion (`books/just-func-specification/src/grammar.md`) |
| Python and PHP interpreters in other repos, which disagree with each other and with the schema (evidence.md E1 to E5) | Modules, package manager, spec packages, `jf` syntax (design-choice stages 0 or 1) |
| Draft specification text | Structural types, ratio, standard library, conformance suite, budgets, capability list |

A core redesign is being written in parallel. This report compares with the stated goals, and states what is unbuilt.

## Syntax: the same small program

Task: sum `price * qty` over `items`; take 10% off when the sum is over 100.

JSONLogic and datalogic-rs. The sum has to be written three times because nothing can name it:

```json
{"if": [
  {">": [{"reduce": [{"var": "items"},
          {"+": [{"var": "accumulator"}, {"*": [{"var": "current.price"}, {"var": "current.qty"}]}]},
          0]}, 100]},
  {"*": [{"reduce": [{"var": "items"},
          {"+": [{"var": "accumulator"}, {"*": [{"var": "current.price"}, {"var": "current.qty"}]}]},
          0]}, 0.9]},
  {"reduce": [{"var": "items"},
    {"+": [{"var": "accumulator"}, {"*": [{"var": "current.price"}, {"var": "current.qty"}]}]},
    0]}
]}
```

`just-func`, **illustrative only and not runnable**. The shape follows the draft grammar; `get` and `reduce`'s signature are not specified, and string literal syntax is inconsistent between the schema, PHP and Python (E2):

```json
["mod",
  ["fn", "add-line", [["sum", "number"], ["item", "object"]],
    ["+", ["sum"], ["*", ["get", ["item"], "price"], ["get", ["item"], "qty"]]]],
  ["fn", "discounted", [["total", "number"]],
    ["if", [">", ["total"], 100], ["*", ["total"], 0.9], ["total"]]],
  ["discounted", ["reduce", ["items"], ["&", "add-line"], 0]]
]
```

JSONLogic reads well for one comparison and badly once a value is reused.

## Data versus code

| | JSONLogic / datalogic-rs | `just-func` draft |
|---|---|---|
| Call | A one-key object; the key is the operator [V: [home](https://jsonlogic.com/)] | An array; the first element is the identifier |
| String | Always a literal | Schema and PHP: literal. Python: variable (E2) |
| Array | A literal list whose elements are still evaluated | An expression; a list needs `["list", ...]` |
| Variable | `{"var": "a.b"}` string path | `["x"]` |
| Object literal | A one-key object is always a call. datalogic-rs templating mode passes multi-key objects through and offers an opt-in `$` escape for keys that name operators [V: [structured objects](https://github.com/GoPlasmatic/datalogic-rs/blob/main/docs/src/advanced/structured-objects.md)] | Objects are data; arrays inside them are code |
| Computed head | Not possible: the operator is a key | Allowed by the draft ("identifier can be an expression"); conclusion.md says to forbid it |

Both treat values read from input data as data: `var` returns them without evaluating them [V: [logic.js](https://github.com/jwadhams/json-logic-js/blob/master/logic.js)]. JSONLogic's object-key form is a real advantage: call and list cannot be confused. Its cost is that in templating mode an unknown key silently becomes output, so a misspelled operator is data [V: [operators overview](https://github.com/GoPlasmatic/datalogic-rs/blob/main/docs/src/operators/overview.md)].

## Semantics

- **JSONLogic**: no formal spec. The community org now defines truthiness, error values, `try`/`throw`, `val`, and a guideline that core operators run in linear time [V: [accepted proposals](https://github.com/json-logic/.github/blob/main/ACCEPTED_PROPOSALS.md)]. Its own goals page still lists data-versus-logic and cross-implementation quirks as open challenges [V: [profile](https://github.com/json-logic/.github/blob/main/profile/README.md)]. The [compatibility tables](https://json-logic.github.io/compat-tables/) show implementations from about 43% to 100% of 1138 cases (report of 2026-12-21, as recorded in notes/angle-languages.md) [V].
- **datalogic-rs**: JavaScript-like by default. `==` coerces, arithmetic coerces numeric strings, `{}` and `[]` are falsy [V: [overview](https://github.com/GoPlasmatic/datalogic-rs/blob/main/docs/src/operators/overview.md)].
- Numbers: `i64` with `f64` fallback; integer overflow continues as a float without an error. Integer division by zero is an error, but some other zero divisors return `f64::MAX` by default [V: [arithmetic](https://github.com/GoPlasmatic/datalogic-rs/blob/main/docs/src/operators/arithmetic.md)]. No decimal type; requested in [issue 89](https://github.com/GoPlasmatic/datalogic-rs/issues/89), open [V].
- String length counts Unicode characters [V: [string](https://github.com/GoPlasmatic/datalogic-rs/blob/main/docs/src/operators/string.md)].
- Division by zero, NaN handling, truthiness, coercion and missing-variable behaviour are **engine settings** set by the host [V: [configuration](https://github.com/GoPlasmatic/datalogic-rs/blob/main/docs/src/advanced/configuration.md)]. A rule does not carry them, so two services with different settings give different answers [U: inference].
- A rule declares no language version [V: [operations](https://jsonlogic.com/operations.html) names none].
- **`just-func`**: semantics mostly unwritten. The draft's truthiness differs (every object is truthy, which includes `{}`), and applicative order is stated. Today's two interpreters already disagree (E1, E3). This is a clear weakness.

## Functions, modules, types

| | JSONLogic | datalogic-rs | `just-func` goal | Today |
|---|---|---|---|---|
| User functions in the language | No | No | `fn`, `lambda`, `partial` | Partly, in divergent interpreters [U: not re-read] |
| Local bindings | No | No; only iterator frames, with `val` levels to reach outer ones [V: [variable access](https://github.com/GoPlasmatic/datalogic-rs/blob/main/docs/src/operators/variable-access.md)] | `let` | Partly [U] |
| Modules and packages | No | No | `mod`, `use`, package manager | No |
| Host extensions | Custom operators in JS [V: [logic.js](https://github.com/jwadhams/json-logic-js/blob/master/logic.js)] | Custom operators written per host language [V: [custom operators](https://github.com/GoPlasmatic/datalogic-rs/blob/main/docs/src/advanced/custom-operators.md)] | Packages with a spec package | No |
| Types | None | A runtime `type` operator and static checks of operator names and argument counts; no type system [V: [security](https://github.com/GoPlasmatic/datalogic-rs/blob/main/docs/src/advanced/security.md)] | Optional structural types with inference | No |

Custom operators are how datalogic-rs users get reuse, and they break its own guarantee: the operator is host code, written once per language, running with host privileges [V: [security](https://github.com/GoPlasmatic/datalogic-rs/blob/main/docs/src/advanced/security.md)].

## Sandboxing and budgets (untrusted programs)

datalogic-rs states its target as untrusted rules over trusted data [V: [SECURITY.md](https://github.com/GoPlasmatic/datalogic-rs/blob/main/SECURITY.md)].

| Control | datalogic-rs [V: [security](https://github.com/GoPlasmatic/datalogic-rs/blob/main/docs/src/advanced/security.md), [budget](https://github.com/GoPlasmatic/datalogic-rs/blob/main/docs/src/advanced/operation-budget.md)] | `just-func` today |
|---|---|---|
| No eval, file, network or environment access | Yes; `now` reads the clock | Not specified; `eval` is in the draft; PHP can run a decoded object as code (E5, read only) |
| Operator allow-list | Per operator family | None |
| Step budget | `ops_budget`, charged before the work, cannot be caught by `try`. **Off by default** | None |
| Depth limits | 256 parse and compile, 1,024 `reduce` nesting | None specified |
| Memory or output limit | No general one; a tensor cap only | None |
| Wall-clock timeout | None | None |
| Same failure on every host | Deterministic for a pinned version; counts change across versions | No |
| Pre-run check | `check` with JSON Pointer diagnostics | Schema validation, which rejects valid programs and accepts bad ones (E4) |
| Fuzzing, differential oracle | Both [V: [threat model](https://github.com/GoPlasmatic/datalogic-rs/blob/main/.oss-scanner/threat_model.md)] | Neither |

Cost accounting is hard even here: `merge` was charged one operation however much it copied, so quadratic work passed the budget until it was fixed [V: [issue 77](https://github.com/GoPlasmatic/datalogic-rs/issues/77)]. Input size is the host's job and out of scope [V: [SECURITY.md](https://github.com/GoPlasmatic/datalogic-rs/blob/main/SECURITY.md)].

The reference library has none of these budgets, and includes a `log` operator that writes to the console [V: [logic.js](https://github.com/jwadhams/json-logic-js/blob/master/logic.js)].

## Hosts and consistency

| Host | datalogic-rs [V: [README](https://github.com/GoPlasmatic/datalogic-rs), binding READMEs] | Note |
|---|---|---|
| Rust | Crate | Operator families are opt-in features; the default build has fewer operators than the bindings |
| Node | Native addon | |
| Browser, edge, Deno, Bun | WASM | Claimed 88 times slower than native under Node [C] |
| Python | Wheel | |
| Go | cgo over a static library | Needs cgo |
| Java, Kotlin | FFM | **JDK 22 or newer**, so older LTS JVMs are out [V: [jvm](https://github.com/GoPlasmatic/datalogic-rs/blob/main/bindings/jvm/README.md)]; Android unsupported [U] |
| .NET | C ABI | |
| PHP | FFI | **PHP 8.4 or newer with `ext-ffi`**; web servers need preloading or `ffi.enable=true` [V: [php](https://github.com/GoPlasmatic/datalogic-rs/blob/main/docs/src/php.md)] |
| C | Header and release tarball | |
| Ruby, Swift/iOS, Dart | No official package | |

Consistency comes from **one core, not from a spec**. A 2,128-case battery runs on the core and again through Node, WASM, Python, Go and the C ABI; PHP, Java and .NET are covered through the C ABI plus a shared API scenario suite [C: [comparison](https://github.com/GoPlasmatic/datalogic-rs/blob/main/docs/src/comparison.md)]. It tops the community compatibility table at 100% [V: [tables](https://json-logic.github.io/compat-tables/), via notes]. Remaining sources of difference: engine settings, per-host custom operators, `now`, and version skew between services [U].

Plain JSONLogic has ports in many languages by separate maintainers, which is where the drift comes from [V: [tables](https://json-logic.github.io/compat-tables/)].

`just-func` plans independent native interpreters and has no suite yet. It is far behind here.

## Maintenance, adoption, license

| | datalogic-rs | json-logic-js | json-logic-engine |
|---|---|---|---|
| Stars [V: GitHub API] | 97 | 1,490 | 116 |
| Last activity | v5.10.0, 2026-12-23 | last commit 2024-07-09 | pushed 2026-12-26 |
| License | Apache-2.0 | MIT | MIT |
| Downloads [V: registry APIs] | crate 382,561 total, 204,552 recent; npm per week: WASM 680, Node 245; PyPI 1,310 per week; Packagist 14 total | npm 3.6 million per week | npm 603,000 per week |

- [datalogic-rs](https://github.com/GoPlasmatic/datalogic-rs) is active (15 releases between July and December 2026, per its [releases](https://github.com/GoPlasmatic/datalogic-rs/releases)) and young. Two accounts hold nearly all commits [V: [contributors](https://github.com/GoPlasmatic/datalogic-rs/graphs/contributors)]. A major version 5 broke the API, and 6.0 removals are tracked [V: [issue 110](https://github.com/GoPlasmatic/datalogic-rs/issues/110)]. Crate download counts include CI and dependents; they are not users. The README names only the vendor's own projects as users [V].
- [json-logic-js](https://github.com/jwadhams/json-logic-js) is widely installed and effectively dormant [U: inference from commit dates].
- Both licenses allow reuse in an MIT project; Apache-2.0 code keeps its notice and patent terms [U: not legal advice].

## Known vulnerabilities

| Id | Affects | Severity | Status | Check |
|---|---|---|---|---|
| [GHSA-m9hw-7xfv-wqg7](https://github.com/advisories/GHSA-m9hw-7xfv-wqg7) | json-logic-js < 2.0.0, prototype pollution to code execution | High | Fixed 2.0.0 | [V] GitHub advisory database |
| [CVE-2021-4329](https://github.com/advisories/GHSA-67j4-2mh6-8627) | json-logic-js < 2.0.1, command injection | Critical | Fixed 2.0.1 | [V] same |
| [GHSA-q29v-r53r-5jcm](https://github.com/json-logic/json-logic-engine/security/advisories/GHSA-q29v-r53r-5jcm) | json-logic-engine 5.0.0 to 5.0.9 except 5.0.4: a rule compiled by `AsyncLogicEngine.build` runs JavaScript | Critical (9.8) | Fixed 5.0.10; **published 2026-12-26**, no CVE, not yet seen in the global database | [V] repository advisory |
| [json-logic-js issue 145](https://github.com/jwadhams/json-logic-js/issues/145) | 2.0.5: `var` walks inherited properties, so a rule can obtain `Function` | Not rated | **Open, no maintainer answer**; reporter claims no code execution on its own | [V] issue exists; [U] claim. The code shown in [logic.js](https://github.com/jwadhams/json-logic-js/blob/master/logic.js) has no own-property check |
| none | datalogic-rs | | GitHub advisory database and repository advisories list nothing | [V] queried; absence is not proof. 5.10.0 updated dependencies with advisories [V: [changelog](https://github.com/GoPlasmatic/datalogic-rs/blob/main/CHANGELOG.md)] |

The lesson for `just-func`: both code-execution paths come from host object lookup or from generating host source. A tree-walking interpreter with own-key lookup and an explicit registry avoids both.

## datalogic-rs strengths over `just-func`

- **S1** It exists, released and tested; `just-func` has no working reference.
- **S2** Eight hosts from one core, so drift is mostly designed out.
- **S3** Deterministic operation budget with metering, depth limits, operator families.
- **S4** Static `check` and `facts` (which data paths a rule reads).
- **S5** Trace debugger, React rule editor, playground [C: [README](https://github.com/GoPlasmatic/datalogic-rs)].
- **S6** 84 built-ins, including dates with time zones and flagd operators.
- **S7** An established format with existing stored rules and a shared community suite.
- **S8** Performance: 10.3 ns geomean claimed [C].

## datalogic-rs weaknesses

- **W1** No user functions, `let` or modules, and no intent to add locals.
- **W2** Repetition grows rules quickly (see the example).
- **W3** Semantics is configurable per host and unversioned in the rule.
- **W4** JavaScript-style coercion, silent integer-to-float, `f64::MAX` on some divisions by zero, no decimal: risky for money and access rules.
- **W5** Budget off by default; no memory or time limit.
- **W6** Native binding requirements: JDK 22+, PHP 8.4+ with FFI, cgo.
- **W7** Small maintainer group and low adoption outside crates.
- **W8** The behaviour is defined by the engine and its suites, not by an independent spec [U].

## `just-func` strengths against it

- **J1** Functions, bindings and modules are goals from the start (design only).
- **J2** One array form for calls, functions and definitions; programs can be built as data more uniformly [U: design judgement].
- **J3** Optional structural types are a goal (no syntax defined yet).
- **J4** Spec-first and a spec package per library could cover shared libraries, which datalogic-rs leaves to per-host custom operators (idea stage).
- **J5** Nothing is frozen: strict types, one truthiness, decimal or ratio, versioned programs and on-by-default budgets can all still be chosen.

## `just-func` weaknesses against it

- **K1** Mostly unbuilt: no normative semantics, suite, budgets or capability list.
- **K2** Existing interpreters disagree and the schema is wrong in places (E1 to E5).
- **K3** `eval`, computed heads and native hosts widen the attack surface.
- **K4** Call and variable and list share the array form, a known source of confusion.
- **K5** Independent native interpreters in every popular language is far more work than bindings, with no team behind it.
- **K6** Users, tooling and ecosystem: none, against a format with millions of weekly installs.

## What to borrow

- **B1** Budget design: count rather than time, charge before work, size-proportional costs, uncatchable exhaustion, metered reports. Make it **on by default** and define the cost table in the spec so it does not change between engine versions.
- **B2** `check` with JSON Pointer diagnostics, and `facts`.
- **B3** A language-neutral JSON test format with `result` or `error` [V: [test format](https://github.com/json-logic/.github/blob/main/TEST_FORMAT.md)], plus a slow oracle interpreter and fuzzing.
- **B4** Depth limits at parse, compile and accumulator.
- **B5** An operator catalogue as data: arity, effect (pure, clock, throws), cost class.
- **B6** A written threat model with severity rules, including "different result on two hosts" as a security bug.
- **B7** The community's linear-time rule for built-ins, and its errors-as-values with `try`.
- **B8** Core in Rust with bindings, but weigh W6 for PHP and Java; a pure TypeScript or pure PHP port held to the suite is the fallback.
- **B9** A JSONLogic importer: translating rules into `just-func` is straightforward in that direction [U].

## Adopt, build on, or ignore

| Option | Assessment |
|---|---|
| P1 Adopt datalogic-rs as is | Only if the first consumer needs rules. Fails the functions and modules requirement |
| P2 Compile `just-func` down to JSONLogic | Not advised. Non-recursive functions could be inlined, but with no `let` the output repeats and re-evaluates, `lambda` and `partial` do not map, and errors and budgets would refer to generated code [U] |
| P3 Fork datalogic-rs and add `fn`, `let`, `mod` | Possible under Apache-2.0, but it gives up JSONLogic compatibility and inherits its coercion rules, and its optimiser and arena assume iterator-only scopes [U: not checked in source] |
| P4 Build `just-func`'s own core, borrowing B1 to B9 | **Recommended**, given the owner's answers. Keep it small |
| P5 Ignore | No. It is the closest competitor and the clearest statement of what users will expect |

Before investing in P4, state in one sentence why `just-func` is not "datalogic-rs plus host custom operators". The answer should be: users who send untrusted programs need to define their own functions and share them, without anyone writing host code.

## Not checked

- Nothing was run, so no behaviour, budget or speed claim is tested.
- datalogic-rs engine source was not read; behaviour comes from its docs, threat model, changelog and issues.
- The Python and PHP `just-func` interpreters were not re-read; evidence.md E1 to E5 is reused.
- The RustSec and OSV databases were not queried directly.
