# CEL (Common Expression Language) compared with `just-func`

Checked 2026-12-26/27. Read-only: specs, READMEs, source listings and GitHub API data. Nothing was installed or run.
Marks: **[V]** read on the cited page or in the GitHub API, **[C]** the project's own claim, not checked, **[U]** unverified or inference.

## Verdict

- **Do not adopt CEL as `just-func`.** It has no user-defined functions or modules, which the owner calls essential, and its source form is text, not JSON.
- **Do not ignore it.** It is the strongest model for the semantics, conformance, limits and versioning parts of the spec.
- **Do not build `just-func` as a source-level layer that compiles to CEL** without a spike first. Inlining user functions runs into CEL's missing fold and its nesting limits **[U]**.
- **Offer CEL to any consumer who needs only predicates and field transforms.** For that use it is ready today and `just-func` is not.

## What `just-func` is today

| Area | Exists today | Planned or goal only |
|---|---|---|
| Spec | Partial book; standard library page is one sentence; `eval`, `partial`, `lambda`, `mod` sections empty; type syntax undefined ([book](https://github.com/justland/just-func/tree/main/books/just-func-specification/src)) **[V, local copy]** | A redesign of the core, being written in parallel |
| Implementations | Python and PHP, marked in progress; TypeScript and Rust marked not started ([book intro](https://github.com/justland/just-func/blob/main/books/just-func-specification/src/0.0.0-introduction.md)) **[V]** | Popular server and client languages plus Rust |
| Consistency | The two interpreters disagree (evidence.md E1 to E3) | One conformance suite |
| Security | No budgets; schema and lookup gaps (E4, E5) | "Secure by default" ([language goals](https://github.com/justland/just-func/blob/main/books/just-func-specification/src/1.1.0-language-goals.md)) |
| Packages, types | None | Package manager, structural types, types as values ([design goals](https://github.com/justland/just-func/blob/main/books/just-func-specification/src/1.2.0-design-goals.md)) |

## Syntax, side by side

Task: from a list of prices keep those over 100 and add 10% tax to each.

CEL, with `prices` declared by the host as `list(double)` ([langdef](https://github.com/cel-expr/cel-spec/blob/master/doc/langdef.md)):

```
prices.filter(p, p > 100.0).map(p, p + p * 0.1)
```

`just-func`, following the [grammar page](https://github.com/justland/just-func/blob/main/books/just-func-specification/src/grammar.md). **Illustrative only:** `map` and `filter` are not specified, and the Python and PHP interpreters have not been shown to run it **[U]**.

```json
["mod",
  ["fn", "with-tax", [["p", "number"]], ["+", ["p"], ["*", ["p"], 0.1]]],
  ["map", ["&", "with-tax"],
    ["filter", ["lambda", [["p", "number"]], [">", ["p"], 100]], ["prices"]]]]
```

- CEL is shorter and reads like C or JavaScript.
- CEL cannot name `with-tax`; the body is written at each use.
- CEL cannot sum the result with standard functions. The standard macros are `has`, `all`, `exists`, `exists_one`, `map`, `filter` ([langdef, Macros](https://github.com/cel-expr/cel-spec/blob/master/doc/langdef.md#macros)); a request for reduce is open ([cel-spec#143](https://github.com/cel-expr/cel-spec/issues/143)). **[V]**
- CEL needs `100.0`, not `100`: there are no automatic numeric conversions. **[V]**

## Data and code

- CEL source is text. Strings are quoted, names are bare, and runtime data enters only as bindings, so data is not re-read as code by the language ([langdef, Evaluation](https://github.com/cel-expr/cel-spec/blob/master/doc/langdef.md#evaluation)). No `eval` in the standard functions. **[V]**
- The wire form is a protobuf AST (`Expr` with ident, select, call, list, struct, comprehension, constant), separate from the values it operates on ([syntax.proto](https://github.com/cel-expr/cel-spec/blob/master/proto/cel/expr/syntax.proto)); the maintainers promise wire compatibility for the canonical protos ([README](https://github.com/cel-expr/cel-spec#readme)). Protobuf's JSON mapping would give a JSON encoding of that AST, verbose and not meant for hand authoring **[U]**.
- `just-func` uses one notation for data and code. That is its purpose and also its main hazard: arrays are calls, and the spec needs `list` or a quote rule. The PHP interpreter can run a decoded object as code (E5).

## Semantics

| Topic | CEL ([langdef](https://github.com/cel-expr/cel-spec/blob/master/doc/langdef.md)) **[V]** | `just-func` |
|---|---|---|
| Numbers | `int` 64-bit, `uint` 64-bit, `double`; no implicit mixing; overflow is an error | One JSON `number`; `ratio` exists in PHP only in practice (E1) |
| JSON mapping | JSON numbers become `double`; integers outside ±(2^53-1) serialize as strings | Undefined |
| Strings | Code points, no normalisation, code point ordering | Undefined |
| Truthiness | None for `?:`; needs `bool` | Truthy values listed (non-zero, non-empty string, object, list, function) |
| Missing names | Unbound variable is an error | Python reads a null binding as unbound (E3) |
| Errors | Error values; no catch; `&&` and `\|\|` may ignore an error if the other side decides | Common `{type, id, message}` shape, no code list ([interop](https://github.com/justland/just-func/blob/main/books/just-func-specification/src/interop-specification.md)) |
| Evaluation order | Deliberately unspecified; which of several errors surfaces is unspecified | Applicative order for functions |
| Termination | No recursion, no loops: not Turing-complete | Not restricted |
| Purity | Side-effect-free; host functions must have no observable effects | Not stated |

The unspecified evaluation order and error choice are a weakness to avoid: untrusted programs under a shared budget can then fail differently on different hosts **[U]**.

## Functions and modules

- Functions come from the host. An application adds typed overloads; a program cannot define one ([langdef, Functions](https://github.com/cel-expr/cel-spec/blob/master/doc/langdef.md#functions)). **[V]**
- cel-go's own policy page says: "CEL supports simple expressions: no variables, functions, or modules" ([policy README](https://github.com/cel-expr/cel-go/blob/master/policy/README.md)). **[V]**
- Partial answers outside the core: the `cel.bind` extension for local names, and **CEL Policy**, a YAML file of ordered variables and match rules that composes expressions ([policy README](https://github.com/cel-expr/cel-go/blob/master/policy/README.md)). Policy gives no parameterised functions. cel-java and cel-cpp carry policy conformance directories; support elsewhere is **[U]**.
- `just-func` plans `fn`, `lambda`, `mod`, `use` and packages. This is its one real functional advantage, and it is mostly unbuilt.

## Types

- CEL: dynamic with runtime dispatch, plus an optional checker with `list(A)`, `map(K,V)`, `dyn` and type values; checking "does not affect the result of evaluation, it can only reject" ([langdef, Gradual Type Checking](https://github.com/cel-expr/cel-spec/blob/master/doc/langdef.md#gradual-type-checking)). Host types are nominal protobuf messages. Users cannot declare types in an expression. **[V]**
- `just-func`: optional structural types and types as values are goals; the syntax is "still not defined". CEL is far ahead.

## Sandboxing and budgets

What the spec gives **[V]** ([langdef, Performance](https://github.com/cel-expr/cel-spec/blob/master/doc/langdef.md#performance)):

- Untrusted expressions are a stated main use.
- It specifies only time and space **complexity**, not a cost unit or a mandatory budget.
- Nested or chained macros can be exponential; implementations may limit or disable them.
- Minimum supported sizes and nesting depths are fixed; maximums are not.
- A request to document the cost system is open ([cel-spec#388](https://github.com/cel-expr/cel-spec/issues/388)).

So budgets differ by implementation:

| Implementation | Limits found |
|---|---|
| cel-go | Default nesting/chaining limit of 5 for comprehensions and for bind; `MemoryLimit` ([README](https://github.com/cel-expr/cel-go#common-questions)); `CostLimit`, interrupt checks, parser recursion and size limits ([options.go](https://github.com/cel-expr/cel-go/blob/master/cel/options.go)) **[V]** |
| Kubernetes on cel-go | Static worst-case estimate at write time plus runtime cost budget ([docs](https://kubernetes.io/docs/reference/using-api/cel/)) **[V]** |
| cel-rust | Cancellation, deadline and iteration budget, checked in comprehensions; README notes this differs from cel-go, where `\|\|` and `&&` can absorb an interrupt ([README](https://github.com/cel-rust/cel-rust#bounding-evaluation)) **[V]** |
| marcbachmann/cel-js | Parse-time structural limits only in the options read ([README](https://github.com/marcbachmann/cel-js#readme)); no runtime budget found **[U]** |
| nickjenkin/cel-php | `maxSteps` 10000, `maxDepth` 100 ([README](https://github.com/nickjenkin/cel-php#resource-limits)) **[C]** |
| carthage-software/cel-php, cel-es | No runtime budget found in what was read **[U]** |

A program safe and accepted on one host can be rejected, or run unbounded, on another. `just-func` today has no limits at all, so this is a lesson, not an advantage.

## Host languages

| Language | Implementation | Owner | Stars, last push **[V]** | Notes |
|---|---|---|---|---|
| Go | [cel-go](https://github.com/cel-expr/cel-go) (v0.33.5) | CEL project | 3187, 2026-12-22 | Reference in practice |
| C++ | [cel-cpp](https://github.com/cel-expr/cel-cpp) (v0.18.0) | CEL project | 244, 12-23 | |
| Java | [cel-java](https://github.com/cel-expr/cel-java) (v0.16.0); also [projectnessie/cel-java](https://github.com/projectnessie/cel-java) | CEL project; third party | 304, 12-25; 105, 12-25 | |
| Kotlin | Use a Java library on the JVM **[U]**; [cel-kotlin](https://github.com/CLOVIS-AI/cel-kotlin) multiplatform prototype | third party | 3 stars | No mature native or multiplatform one found |
| Python | [cel-expr-python](https://github.com/cel-expr/cel-python) (wraps cel-cpp); [cloud-custodian/cel-python](https://github.com/cloud-custodian/cel-python) (pure Python) | CEL project; third party | 90, 12-20; 178, 12-26 | Official one is v0.1.4 |
| PHP | [carthage-software/cel-php](https://github.com/carthage-software/cel-php) (2.0.1); [nickjenkin/cel-php](https://github.com/nickjenkin/cel-php) (0.1.2) | third party | 76, 12-25; 1, 06-22 | First claims full compliance **[C]**, no conformance harness found by file name **[U]**; second is proto3 only |
| JS/TS | [bufbuild/cel-es](https://github.com/bufbuild/cel-es) (beta); [marcbachmann/cel-js](https://github.com/marcbachmann/cel-js) ("most of the spec") | third party | 44, 12-14; 227, 12-23 | [ChromeGG/cel-js](https://github.com/ChromeGG/cel-js) is archived. No official one |
| C# | [celly](https://github.com/bsidio/celly) (claims 100%); [cel-net](https://github.com/telus-labs/cel-net) | third party | 54, 12-24 (created 2026-07); 26, 06-08 | |
| Swift | [cel-swift](https://github.com/lustefaniak/cel-swift) (0.1.1, claims 100%) | third party | 0, 10-04 (created 2026-10) | Very new |
| Rust | [cel-rust](https://github.com/cel-rust/cel-rust) (crate `cel`, 0.16.1) | third party | 740, 11-27 | 688 lines in its [ignored conformance list](https://github.com/cel-rust/cel-rust/blob/master/conformance/src/bin/ignored.txt) |

This changes the earlier research note "CEL support on PHP: not verified": PHP libraries exist, neither is official.

## How consistency is kept

- One prose spec, canonical protos, and a shared conformance repo ([cel-conformance](https://github.com/cel-expr/cel-conformance)); a [coverage matrix](https://github.com/cel-expr/cel-spec/blob/master/doc/conformance.md) is built from each official runtime's configuration and skip lists, not from test results. **[V]**
- Official runtimes still skip cases: for example Go skips map key and repeated key cases and some type deductions (same matrix). **[V]**
- cel-swift's own table, at cel-spec v0.25.3, reports cel-go 2380/2508, cel-cpp 2386/2508, cel-rust 1283/2508 ([README](https://github.com/lustefaniak/cel-swift#conformance)). **[C, third party, older versions]**
- Changes to syntax or semantics go through a Language Council that meets every three weeks ([GOVERNANCE](https://github.com/cel-expr/cel-spec/blob/master/GOVERNANCE.md)); members are from Google and Facebook ([MAINTAINERS](https://github.com/cel-expr/cel-spec/blob/master/MAINTAINERS.md)). **[V]**

Even with company backing and a shared suite, agreement is partial. That supports keeping the `just-func` core small.

## Maintenance, adoption, license

- cel-spec: 4099 stars, pushed 2026-12-18, v0.27.0 on 2026-12-11 ([repo](https://github.com/cel-expr/cel-spec)). Official runtimes all released in November or December 2026. Very active. **[V]**
- Users: Kubernetes validation and policy ([docs](https://kubernetes.io/docs/reference/using-api/cel/)) **[V]**; [protovalidate](https://github.com/bufbuild/protovalidate) (1595 stars) **[V]**; Envoy RBAC and Google Cloud IAM conditions ([celly README](https://github.com/bsidio/celly#readme)) **[C]**.
- License: Apache-2.0 for the spec and official runtimes; MIT for cel-rust, marcbachmann/cel-js and carthage-software/cel-php ([GitHub API](https://api.github.com/repos/cel-expr/cel-spec)). **[V]**

## Known vulnerabilities

All are denial of service or information exposure. No sandbox escape or code execution advisory was found in the searches made; that is absence of evidence.

| Id | Package | Issue | Severity, fixed | Checked at |
|---|---|---|---|---|
| CVE-2026-83530 | cel-go | Memory allocated in proportion to input before the size limit is checked | Medium, 0.29.0 | [CVE record](https://cveawg.mitre.org/api/cve/CVE-2026-83530) |
| GHSA-gcjh-h69q-9w9g | cel-go | JSON-private struct fields exposed via `NativeTypes` | Medium, affects up to 0.28.1 | [GitHub advisory](https://github.com/advisories/GHSA-gcjh-h69q-9w9g) |
| GHSA-rf2f-x2p8-fq45 | cel-go | Embedded `json:"-"` fields leaked | Low, 0.33.0 | [repo advisory](https://github.com/cel-expr/cel-go/security/advisories/GHSA-rf2f-x2p8-fq45) |
| CVE-2025-62162 (GHSA-wxwx-9fh7-5mrw) | cel-rust | Parser panic | High, 0.11.4 | [GitHub advisory](https://github.com/advisories/GHSA-wxwx-9fh7-5mrw) |
| GHSA-rjfc-c5r6-rqj7 | cel-rust | Parser panic | High, 0.14.2 | [repo advisory](https://github.com/cel-rust/cel-rust/security/advisories/GHSA-rjfc-c5r6-rqj7) |
| GHSA-grff-fjh9-2rc7 | cel-rust | About 125 bytes of input use over 1 GiB | High, 0.14.3 | [repo advisory](https://github.com/cel-rust/cel-rust/security/advisories/GHSA-grff-fjh9-2rc7) |
| GHSA-w5mq-phvp-8pqm | cel-rust | Stack overflow abort on long operator chains, past the recursion limit | High, 0.16.1 | [repo advisory](https://github.com/cel-rust/cel-rust/security/advisories/GHSA-w5mq-phvp-8pqm) |

The lesson for `just-func`: the parser and depth limits are the attacked surface even in a language that cannot loop. JSON input removes a custom parser, but a JSON decoder and a recursive evaluator still need size and depth limits.

## Strengths and weaknesses

### CEL over `just-func`

- A complete written semantics; `just-func` has large blanks.
- Termination by construction, and documented complexity.
- A conformance suite that several independent runtimes run.
- Optional type checker that never changes results.
- Working implementations for every host asked about, with varying maturity.
- Familiar infix syntax; large installed base.
- Versioned, stable wire AST.

### CEL's weaknesses

- No user functions, modules or packages.
- No general fold; data reshaping is limited.
- Source is not JSON; generating or editing programs as data needs a parser or protobuf tooling.
- Protobuf shapes the type system, name resolution and tooling; heavy for a PHP or browser consumer **[U]**.
- No portable cost unit; limits differ by implementation.
- Uneven third-party implementations exactly where `just-func` cares (PHP, JS, Swift, Rust).
- Some behaviour deliberately unspecified.

### `just-func` over CEL

- Programs are JSON: any service can store, send, inspect and generate them without a parser. **Exists today.**
- YAML authoring, embeddable in OpenAPI-like documents. **Exists as intent and examples.**
- User functions, modules, packages with spec packages. **Planned.**
- Open to reshape: no compatibility burden or council.

### `just-func`'s weaknesses against CEL

- Mostly unbuilt: no standard library, no conformance suite worth the name, two interpreters that disagree.
- No sandbox or budgets, with untrusted authors as a requirement.
- Data/code ambiguity that CEL does not have.
- One maintainer against a company-backed project.
- Functions and modules make termination and cost much harder than in CEL.

## What to borrow

| Id | Borrow |
|---|---|
| B1 | A separate conformance repo of language-neutral cases, per-runtime skip lists, and a published coverage matrix, generated from test **results** |
| B2 | Error categories as the contract, not messages |
| B3 | An optional checker that can only reject, never change a result |
| B4 | Complexity stated for every built-in, then go further: fixed cost units and limits that fail the same on every host |
| B5 | Budget failures that no operator can swallow (cel-rust's rule) |
| B6 | Minimum limits every host must support, plus defined maximums |
| B7 | No recursion; bounded iteration only; static worst-case estimate before accepting a program (Kubernetes pattern) |
| B8 | 64-bit integer and JSON mapping rules, decided explicitly; code point string semantics |
| B9 | Host functions as typed, declared overloads in an environment that the host controls |
| B10 | Fix evaluation order and error precedence, where CEL leaves them open |

## Adopt, build on, or ignore

| Id | Option | Assessment |
|---|---|---|
| O1 | Adopt CEL instead of `just-func` | No. Fails the essential functions and modules requirement |
| O2 | Define `just-func` as CEL semantics with a JSON source form, plus functions and modules | **Recommended for the semantics, not the machinery.** Copy CEL's value, operator and error rules where they fit and state each difference. Do not require protobuf or claim CEL compatibility |
| O3 | Compile `just-func` to CEL and run on CEL runtimes | Spike only. Non-recursive functions can be inlined, but there is no fold, inlined code can blow up, nesting limits apply, and runtime quality and budgets vary by host **[U]** |
| O4 | Ignore CEL | No |

Recommendation: **O2**. Before building, also record why a consumer should not just use CEL: the answer has to be "programs are JSON, and users can define and share functions". If a first consumer needs neither, use CEL.

## Limits of this comparison

- Implementations were judged from READMEs, file listings and API metadata, not by running them.
- Third-party compliance percentages are claims.
- Advisory search covered the listed repos plus guessed package names; some ecosystem queries may have missed packages, and the Swift query was rate limited.
- CEL material inside protobuf-specific areas and the extension libraries was not reviewed in detail.
