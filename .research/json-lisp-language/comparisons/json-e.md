# JSON-e compared with `just-func`

Researched 2026-12-26. Read-only: web pages, GitHub and registry APIs, and source reading. No JSON-e code was installed or run, so every behaviour marked **[read]** is an inference from source and is unverified by execution.

A redesign of the `just-func` core is being written in parallel. "Today" below means the repository and specification book as they are now, not the redesign.

## 1. Verdict

**Do not adopt JSON-e as the language, and do not build on it. Borrow its conformance method and several semantic decisions.**

- It is a template system: the program is a data document with `$` operators plus expression strings. It has no user-defined functions or modules, which the owner has marked essential.
- It has no resource budgets, and programs from untrusted parties are a stated requirement here ([issue 305](https://github.com/json-e/json-e/issues/305), open since 2019).
- It is far ahead of `just-func` in everything that is built: four implementations in one repository, one test file, releases, users.

One exception: if the first real consumer needs only "turn this input JSON into that output JSON", with trusted or process-isolated templates, adopting JSON-e is cheaper than finishing `just-func`.

## 2. Profile

| Item | Fact | Source |
|---|---|---|
| Purpose | "data-structure parameterization system for embedding context in JSON objects" | [README](https://github.com/json-e/json-e/blob/main/README.md) |
| Spec | [`specification.yml`](https://github.com/json-e/json-e/blob/main/specification.yml): test cases of template, context, result or error. 1,184 titled cases in 36 sections, about 476 lines declaring an error or panic (counted by grep) | same file; [CONTRIBUTING](https://github.com/json-e/json-e/blob/main/CONTRIBUTING.md) calls it the single source of truth |
| Prose reference | mdBook in `docs/`; no formal grammar or semantics found | [docs](https://json-e.js.org/) |
| License | MPL-2.0 | [repository](https://github.com/json-e/json-e) |
| Latest release | 4.8.4, 2026-08-20 | [CHANGELOG](https://github.com/json-e/json-e/blob/main/CHANGELOG.md) |
| GitHub | 214 stars, 95 forks, 22 open issues and 1 open PR, last push 2026-12-24 | [API](https://api.github.com/repos/json-e/json-e) |
| Downloads | npm 824,547 and PyPI 869,683 in the last month; crates.io 2,603 recent; NuGet (third-party port) 153,967 total | [npm](https://api.npmjs.org/downloads/point/last-month/json-e), [PyPI stats](https://pypistats.org/api/packages/json-e/recent), [crates.io](https://crates.io/crates/json-e), [NuGet](https://www.nuget.org/packages/JsonE.Net) |
| Users listed | Taskcluster (task definitions from GitHub events), AlterSchema | [README](https://github.com/json-e/json-e/blob/main/README.md), [`.taskcluster.yml` docs](https://docs.taskcluster.net/docs/reference/integrations/github/taskcluster-yml-v1) |
| Maintenance | Alive, modest. Recent commits are releases, dependency bumps and small fixes from a few maintainers and outside contributors | [commits](https://github.com/json-e/json-e/commits/main) |
| Releases | Trusted publishing (OIDC), protected tags, required reviewers | [RELEASING](https://github.com/json-e/json-e/blob/main/RELEASING.md) |

## 3. The same small program

Task: from `items`, keep lines whose `price * qty` exceeds 10, return each name and total, and the sum.

### JSON-e

```yaml
# template; context: {"items": [{"name": "pen", "price": 2, "qty": 3}, {"name": "pad", "price": 6, "qty": 4}]}
$let:
  big:
    $map: {$eval: items}
    each(i):
      $if: 'i.price * i.qty > 10'
      then:
        name: '${i.name}'
        total: {$eval: 'i.price * i.qty'}
in:
  lines: {$eval: big}
  sum:
    $reduce: {$eval: big}
    initial: 0
    each(acc, l): {$eval: 'acc + l.total'}
# expected: {lines: [{name: pad, total: 24}], sum: 24}
```

Written from the [operator docs](https://json-e.js.org/operators.html), not executed. Filtering works because `$if` without `else` removes the element. `i.price * i.qty` appears twice: there is no user function to hold it.

### `just-func` (illustrative, **not runnable today**)

```jsonc
["mod",
  ["fn", "total", [["i", "object"]],
    ["*", ["get", ["i"], "price"], ["get", ["i"], "qty"]]],
  ["fn", "line", [["i", "object"]],
    {"name": ["get", ["i"], "name"], "total": ["total", ["i"]]}],
  ["let", [["big", ["map", "line",
                     ["filter", ["lambda", [["i", "object"]], [">", ["total", ["i"]], 10]], ["items"]]]]],
    {"lines": ["big"],
     "sum": ["reduce", "+", 0, ["map", ["lambda", [["l", "object"]], ["get", ["l"], "total"]], ["big"]]]}]]
```

`map`, `filter` and `reduce` are only named as words to avoid in the [grammar](../../../books/just-func-specification/src/grammar.md), the [standard library page](../../../books/just-func-specification/src/std-library.md) is one sentence, and the grammar defines no member access (`get` is invented here). The `lambda` section of the grammar is empty. This shows intent, not syntax.

## 4. Comparison by topic

### 4.1 Syntax and data versus code

| | JSON-e | `just-func` |
|---|---|---|
| Code form | Object with a `$` key, plus infix expressions inside strings ([expressions](https://json-e.js.org/expressions.html)) | Array `[identifier, args...]` ([grammar](../../../books/just-func-specification/src/grammar.md)) |
| Literal data | Everything is literal unless a key starts with `$` or a string contains `${` | Objects and primitives are literal; arrays are code, data arrays need `["list", ...]` |
| Escaping | `$$key` and `$${` ([operators](https://json-e.js.org/operators.html), [simple usage](https://json-e.js.org/simple.html)) | No `quote` form specified |
| AST as JSON | Only the template level. Expressions are opaque strings that need a parser in every host | Planned: the whole program |

JSON-e's distinction is clearer than `just-func`'s today. The `just-func` interpreters disagree on whether a bare string is a literal or a variable (E2 in [evidence.md](../evidence.md)).

JSON-e does not re-evaluate data. `$eval` accepts only a literal string, so a computed expression cannot be run ([operators, `$eval`](https://json-e.js.org/operators.html#eval)), and values read from the context are returned, not rendered again **[read]** ([`js/src/index.js`](https://github.com/json-e/json-e/blob/main/js/src/index.js)). This is a property worth copying.

The cost: two languages in one file, expression errors point inside a string, and tools cannot walk the logic as JSON.

### 4.2 Semantics

| Topic | JSON-e | `just-func` today |
|---|---|---|
| Falsy | `null`, `[]`, `{}`, `""`, `0`, `false` ([operators](https://json-e.js.org/operators.html#truthiness)) | Truthy list in the grammar treats any list and object as truthy |
| Numbers | JSON numbers; no decimal type ([issue 539](https://github.com/json-e/json-e/issues/539)) | Ratio type planned; schema, Python and PHP disagree on `/` (E1) |
| Division by zero | Error ([CHANGELOG 4.7.0](https://github.com/json-e/json-e/blob/main/CHANGELOG.md)) | Not specified |
| String units | Codepoints (same entry; [expressions](https://json-e.js.org/expressions.html#indexing-and-slicing)) | Not specified |
| Missing property | `a.b` errors, `a['b']` gives `null` | No member access specified |
| Evaluation | `&&` and `\|\|` short-circuit; `$let` values cannot see each other ([issue 263](https://github.com/json-e/json-e/issues/263)) | Applicative order; special forms evaluate their own arguments |
| Key order | `$match` and `$switch` evaluate keys in sorted order | Not specified |
| Errors | Messages are matched exactly by the tests; no stable error codes. Rust alignment still open ([issue 392](https://github.com/json-e/json-e/issues/392)) | Error object with `type` specified, little else |
| Versioning | Spec and implementations share one semantic version; a template does not declare one | None |

### 4.3 Functions and modules

| | JSON-e | `just-func` |
|---|---|---|
| User functions in the language | **None**: "Functions are not JSON data, so they cannot be created in JSON-e" ([expressions](https://json-e.js.org/expressions.html#function-invocation)) | `fn`, `lambda`, `partial` in the grammar; closures undecided |
| Modules, imports | **None** found in the docs or operator list | `mod`, `use` sketched; package manager at stage 1 or lower |
| Host functions | Passed in the context (JS, Python, Go via `WrapFunction`, .NET). Not in Rust ([issue 508](https://github.com/json-e/json-e/issues/508)) | Host registry (E5 and README example) |
| Built-ins | `min max sqrt ceil floor abs lowercase uppercase str number len strip lstrip rstrip split join fromNow typeof defined range now` ([built-ins](https://json-e.js.org/built-ins.html)); no regex or replace ([issue 331](https://github.com/json-e/json-e/issues/331)) | Standard library empty in the spec |

Lack of host functions in Rust means the four implementations are not equal for embedders.

### 4.4 Types

JSON-e has the JSON types plus function values, checked at run time, with `typeof` and `defined`. No annotations, schemas or inference. `just-func` states structural typing and inference as goals, with no syntax yet ([design goals](../../../books/just-func-specification/src/1.2.0-design-goals.md)). Neither has a working type system.

### 4.5 Sandboxing and budgets

What JSON-e gives:

- No `eval` of host code and no unbounded iteration, so "any JSON-e rendering operation will finish in finite time" ([README](https://github.com/json-e/json-e/blob/main/README.md)).
- Only context values and built-ins are reachable. The JS interpreter looks names up with own-property checks on null-prototype contexts **[read]** ([`interpreter.js`](https://github.com/json-e/json-e/blob/main/js/src/interpreter.js), [`type-utils.js`](https://github.com/json-e/json-e/blob/main/js/src/type-utils.js)); 4.8.3 hardened this further ([CHANGELOG](https://github.com/json-e/json-e/blob/main/CHANGELOG.md)).
- The docs warn that host functions receive arbitrary data from untrusted templates and must guard themselves ([using](https://json-e.js.org/using.html)).

What it lacks:

- **No step, depth, memory, output or time limit.** Searching the fetched sources for depth and limit settings found none **[read]**. Nested `$map` can hang a browser tab ([issue 305](https://github.com/json-e/json-e/issues/305)). A sandboxed mode request was closed in favour of it ([issue 230](https://github.com/json-e/json-e/issues/230); the GitHub API still listed it as open on 2026-12-26).
- **[read]** `range(0, N)`, added in 4.8.0, allocates N elements from one short expression ([`builtins.js`](https://github.com/json-e/json-e/blob/main/js/src/builtins.js), [`builtins.rs`](https://github.com/json-e/json-e/blob/main/rs/src/builtins.rs)).
- **[read]** Python integers are unbounded, so `10 ** 10 ** 8` can consume CPU and memory there while other hosts overflow to infinity ([`interpreter.py`](https://github.com/json-e/json-e/blob/main/py/jsone/interpreter.py)).
- **[read]** The parsers recurse without a depth limit, so deeply nested input may exhaust the stack.
- `now` is ambient, so results are not reproducible unless the context overrides it.

Finite is not bounded. For untrusted programs a host must isolate JSON-e itself (worker or process with limits). `just-func` has nothing here either: no budgets are specified, and E5 shows a PHP path where data can run as code.

### 4.6 Host languages and consistency

| Host | JSON-e | `just-func` today |
|---|---|---|
| JavaScript/TypeScript | In repo, [npm](https://www.npmjs.com/package/json-e) (types included) | Planned (⌛️) |
| Python | In repo, [PyPI](https://pypi.org/project/json-e/) | In progress (🚧) |
| Go | In repo ([pkg.go.dev](https://pkg.go.dev/github.com/json-e/json-e/v4)) | None |
| Rust | In repo, [crates.io](https://crates.io/crates/json-e); no custom functions | Planned (⌛️) |
| .NET | Third party, [JsonE.Net](https://docs.json-everything.net/json-e/basics/); error behaviour matched "best effort" | None |
| Java | None released found; a single-file port is offered in [issue 559](https://github.com/json-e/json-e/issues/559). Maven has only a WebJar of the npm package | None |
| PHP | None found (Packagist search) | In progress (🚧) |
| Swift, Kotlin | None found (web search only; weak evidence) | None |

Status marks are from the [`just-func` introduction](../../../books/just-func-specification/src/0.0.0-introduction.md).

How JSON-e keeps consistency: four hand-written implementations, each with a tokenizer, Pratt parser, interpreter and renderer, all running `specification.yml`; "any discrepancy is a bug" and a change usually touches all four ([CONTRIBUTING](https://github.com/json-e/json-e/blob/main/CONTRIBUTING.md)). Test time is frozen so `now` is testable.

**It still leaks.** Each item below is **[read]** and should be confirmed by running before being quoted elsewhere:

- J1. Python ordering comparisons require both sides to have the same type, so `1 < 1.5` errors there and is true in JS, Go and Rust ([`interpreter.py`](https://github.com/json-e/json-e/blob/main/py/jsone/interpreter.py), `test_comparison_operands`).
- J2. Python `==` uses native equality, so `1 == true` is true there and false in JS and Rust.
- J3. Python `/` always yields a float, so `"${4/2}"` likely renders `2.0` where JS renders `2`.
- J4. `$map` over an object whose `each` produces colliding keys: Go iterates a map in random order ([`jsone.go`](https://github.com/json-e/json-e/blob/main/internal/jsone.go); [Go spec](https://go.dev/ref/spec#For_range)), Rust likely in sorted order, JS in insertion order.

Documented or tracked differences: `$json` encoding may differ between implementations ([operators](https://json-e.js.org/operators.html#json)); Rust reports a different error for `a ** b` with an empty context ([issue 605](https://github.com/json-e/json-e/issues/605)); a Rust panic on non-finite floats was fixed in 4.8.1 ([CHANGELOG](https://github.com/json-e/json-e/blob/main/CHANGELOG.md)).

Lesson: a shared example suite guarantees only the cases in it. J1 to J3 come from host number and equality types leaking through.

### 4.7 Known vulnerabilities

**None found.** Checked 2026-12-26:

- [OSV query API](https://api.osv.dev/v1/query): empty for npm, PyPI, crates.io, both Go module paths and NuGet `JsonE.Net`.
- [GitHub advisory database](https://github.com/advisories?query=json-e): no advisory affecting the package `json-e`; the repository's security advisory list is empty.
- [NVD keyword search](https://nvd.nist.gov/vuln/search/results?query=json-e&search_type=all): 14 API matches, listed descriptions unrelated.

Absence of advisories is not an audit. No third-party security review was found. The resource exhaustion above is a known, unnumbered weakness.

## 5. Strengths and weaknesses

### JSON-e over `just-func`

- S1. Exists, is used, and is stable after years of releases; `just-func` is mostly unbuilt.
- S2. Four consistent-enough implementations in popular languages, released together.
- S3. A large executable spec that includes error cases.
- S4. Literal-by-default data: a document with no `$` renders unchanged. Very easy to learn and to read as the output shape.
- S5. A small, safe-by-omission core: no user functions, no recursion, no computed `$eval`, guaranteed termination.
- S6. Passes YAML or JSON through unchanged, with a playground and docs.

### JSON-e's weaknesses

- W1. No user functions or modules; logic is duplicated.
- W2. No resource budgets.
- W3. Logic lives in strings, so it is not inspectable or generatable as JSON, and needs a parser per host.
- W4. No PHP, no released Java, no Swift or Kotlin found; Rust lacks custom functions.
- W5. No formal grammar or semantics; behaviour is what the examples and code say.
- W6. No types, decimals, or replace/regex.
- W7. Template operators are clumsy for computation: filtering via omitted `$if`, `$let` bindings that cannot reference each other, binders written inside key names (`each(acc, l)`).

### `just-func` strengths against it (mostly design intent)

- G1. One uniform array syntax: the whole program is a JSON AST, so tools and hosts can parse, validate and transform it with a JSON library. A JSON Schema exists, though it rejects some valid forms and accepts some invalid ones (E4).
- G2. User functions, lambdas and modules are part of the goal.
- G3. A PHP interpreter is in progress.
- G4. No installed base: the semantics, budgets and error codes can still be made right.

### `just-func` weaknesses against it

- K1. No implementation is complete; the two that exist disagree with each other (E1 to E3).
- K2. The grammar is a draft with open questions, empty sections and no member access.
- K3. The standard library, type system and package design are unwritten.
- K4. No executable conformance suite comparable to `specification.yml`.
- K5. No sandbox or budget specification despite untrusted programs being in scope.
- K6. Arrays-as-code makes literal arrays noisy, and the current literal/variable rule is ambiguous.
- K7. A larger goal set (types, ratio, packages, more hosts) for fewer maintainers.

## 6. What to borrow

- B1. A single data-only test file (template, context, result or error) as the normative spec, run by every implementation, with a frozen clock.
- B2. Never evaluate computed code: no `eval` in the first version, or a form that cannot be fed runtime values.
- B3. Objects with no operator are literal; give a short, explicit escape.
- B4. Require the input context to be a JSON object; reject functions left in results ([CHANGELOG 4.4.3, 4.6.0](https://github.com/json-e/json-e/blob/main/CHANGELOG.md)).
- B5. Fix string units as codepoints and make division by zero an error.
- B6. A browser playground with the docs' examples executed as tests.
- B7. Release all implementations from one repository with one version.
- B8. Do the opposite where JSON-e leaked: specify one number type, equality and ordering independent of host types, and object iteration order; add the matching conformance cases (start with J1 to J4).
- B9. Put budgets in the spec and suite from the first version.
- B10. Assert stable error codes, not message text.

## 7. Adopt, build on, or ignore

| Option | Judgment |
|---|---|
| O1. Adopt as is | No, unless the need shrinks to templating. Fails the functions, modules and budget requirements, and has no PHP. |
| O2. Build on it (fork or extend with functions and budgets) | No. Every change must be made in four codebases, the expression-string design conflicts with code-as-JSON, and MPL-2.0 keeps modified files under MPL ([license](https://www.mozilla.org/MPL/2.0/)) while `just-func` is MIT. |
| O3. Ignore | No. It is the closest proof that several hand-written interpreters can be held to one YAML spec, and of where that fails. |
| **O4. Learn from it** (recommended) | Apply B1 to B10. Revisit O1 for any consumer that only needs JSON transformation. |

## 8. Not verified

- Nothing was executed; all **[read]** items and both examples.
- The claim of no depth limit rests on a keyword search and partial reading of the sources.
- Absence of Java, Swift, Kotlin and PHP ports rests on limited registry and web searches.
- AlterSchema and Taskcluster usage is as the project states it.
