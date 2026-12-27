# JSONata and its ports, compared with `just-func`

Date: 2026-12-26. Read-only research. No third-party code was installed or run.

Marks: **[V]** read on the cited page or source. **[C]** the project's own claim, not checked. **[U]** unverified or inferred.

## Verdict

**Do not adopt or build on JSONata. Borrow from it.** It is the most mature project in this space for querying and reshaping JSON, but it misses three of the owner's answers: no module system, poor safety by default for untrusted authors (ten advisories on its own repo, four of them critical or high code execution), and programs that are text, not data. If the first real consumer only needs JSON-to-JSON mapping written by trusted authors, adopting JSONata would be cheaper than building `just-func`.

## 1. Project at a glance

| Item | Fact |
|---|---|
| What | "JSON query and transformation language", inspired by XPath 3.1 location paths [V] ([overview](https://docs.jsonata.org/overview.html)) |
| Reference | [jsonata-js/jsonata](https://github.com/jsonata-js/jsonata), JavaScript, MIT, 2,716 stars, 304 forks, 175 open issues and PRs, pushed 2026-12-24 [V] (GitHub API) |
| Releases | 2.3.3 and 1.8.14 on 2026-12-10 ([releases](https://github.com/jsonata-js/jsonata/releases)) [V] |
| Use | 3,107,053 npm downloads in the week to 2026-12-25 [V] ([npm API](https://api.npmjs.org/downloads/point/last-week/jsonata)) |
| Maintenance | 72 commits since 2025-12-26 from 25 authors, 41 of them by one [V] ([commits](https://github.com/jsonata-js/jsonata/commits/master)). Security support is "reasonable endeavours", latest version only [V] ([SECURITY.md](https://github.com/jsonata-js/jsonata/blob/master/SECURITY.md)) |

## 2. The same small program

FizzBuzz for 1..n with a user function, input `{"n": 15}`.

JSONata (written from the docs, not run [U]; [programming](https://docs.jsonata.org/programming)):

```
(
  $fb := function($i) {
    $i % 15 = 0 ? "FizzBuzz" : $i % 3 = 0 ? "Fizz" : $i % 5 = 0 ? "Buzz" : $i
  };
  [ $map([1..n], $fb) ]
)
```

`just-func`, **planned** form, adapted from `examples/fizz_buzz/mod.yml`. No interpreter in any repo can run it: none has `cond`, `map` or `range`.

```json
["mod",
  ["declare", "fizz_buzz_word",
    ["fn", [["n", "number"]],
      ["cond",
        [["===", 0, ["%", "n", 15]], "'FizzBuzz'"],
        [["===", 0, ["%", "n", 3]], "'Fizz'"],
        [["===", 0, ["%", "n", 5]], "'Buzz'"],
        [true, "n"]]]],
  ["export", "fizz_buzz",
    ["fn", [["n", "number"]], ["map", "fizz_buzz_word", ["range", 1, "n"]]]]]
```

JSONata is shorter and easier to read. The `just-func` form can be built, inspected and rewritten by any JSON library; it also shows the unsettled string and variable rule (evidence E2).

## 3. Data and code

- A JSONata program is a **string**. It is a superset of JSON: object and array literals are written inline ([processing](https://docs.jsonata.org/processing), [construction](https://docs.jsonata.org/construction)) [V].
- Variables are marked with `$`; bare names are field paths; strings are quoted. The data/code question that `just-func` has not settled does not arise ([programming](https://docs.jsonata.org/programming)) [V].
- There is no standard wire AST. `ast()` returns the parser's internal tree, and `jsonata()` accepts only a string ([embedding](https://docs.jsonata.org/embedding-extending), [`jsonata.js`](https://github.com/jsonata-js/jsonata/blob/master/src/jsonata.js)) [V].
- `$eval` parses a runtime string and evaluates it in the current environment, so input data can become code if an author passes it there ([`jsonata.js`, `functionEval`](https://github.com/jsonata-js/jsonata/blob/master/src/jsonata.js)) [V]. `just-func` findings say runtime values must never be re-evaluated; the draft grammar still lists `eval` ([grammar](https://github.com/justland/just-func/blob/main/books/just-func-specification/src/grammar.md)).

## 4. Semantics

- **Sequences:** empty means "nothing" (`undefined`, and the object key vanishes); a one-item sequence equals the item; nested sequences flatten ([processing](https://docs.jsonata.org/processing)) [V]. This is convenient for queries and a recurring source of surprise: [#296](https://github.com/jsonata-js/jsonata/issues/296), [#196](https://github.com/jsonata-js/jsonata/issues/196), [#708](https://github.com/jsonata-js/jsonata/issues/708) are open [V].
- **Numbers:** JavaScript numbers; `%` is the JavaScript remainder ([`jsonata.js`](https://github.com/jsonata-js/jsonata/blob/master/src/jsonata.js)) [V]. Error `D1001` covers numbers out of range [V]. No integer, decimal or ratio type.
- **Equality** is deep; object key order is ignored ([comparison](https://docs.jsonata.org/comparison-operators)) [V].
- **Truthiness:** empty string, 0, null, empty array, empty object and functions are false ([boolean functions](https://docs.jsonata.org/boolean-functions)) [V]. The `just-func` draft makes functions, objects and lists truthy.
- **Scope:** lexical closures; blocks `(a; b; c)` evaluate in order; tail calls run as loops ([programming](https://docs.jsonata.org/programming), [composition](https://docs.jsonata.org/composition)) [V].
- **Turing complete**, with recursion ([programming](https://docs.jsonata.org/programming), [guardrails](https://docs.jsonata.org/guardrails)) [V].

## 5. Functions, modules, types

- **Functions:** first-class lambdas, closures, partial application (`?`), composition (`~>`), recursion ([programming](https://docs.jsonata.org/programming)) [V].
- **Modules:** the language docs describe no import, export, namespace or package form. Reuse is by the host (`bindings`, `assign`, `registerFunction`) or `$eval` of source text ([embedding](https://docs.jsonata.org/embedding-extending)) [V for those APIs; absence of modules checked in the docs listing, U as a universal].
- **Types:** dynamic. JSON types plus function. Optional runtime signatures such as `<a<n>:n>`; the return type is not checked ([embedding](https://docs.jsonata.org/embedding-extending)) [V]. No static, structural or user-defined types.
- **Async:** `evaluate()` returns a promise in JavaScript, and host functions may be async ([embedding](https://docs.jsonata.org/embedding-extending)) [V].

## 6. Sandboxing and budgets

- Guardrails `stack`, `timeout` (ms), `sequence` and a pluggable `RegexEngine` are **opt-in**; the docs give no recommended values or defaults ([guardrails](https://docs.jsonata.org/guardrails)) [V].
- No step or fuel count, no total memory or output-size limit. Wall-clock timeout makes failure depend on the machine [V for options; U that nothing else exists].
- The timeout cannot interrupt a regex match or a synchronous built-in ([guardrails](https://docs.jsonata.org/guardrails), [GHSA-rh36-2cjc-63v9](https://github.com/jsonata-js/jsonata/security/advisories/GHSA-rh36-2cjc-63v9)) [V]. The default regex engine is the backtracking JavaScript `RegExp` [V].
- The range operator has a fixed cap of 1e7 items [V] (source).
- Since the recent fixes, lookup reads only own properties unless `inherited: true`, which lets an expression call inherited methods and getters of host objects ([guardrails](https://docs.jsonata.org/guardrails)) [V].
- No capability allow-list: every built-in is available. Host functions are whatever the host binds [U that no switch removes built-ins; a binding can shadow a name].
- The maintainers' long-open question about server-side user expressions: [#540](https://github.com/jsonata-js/jsonata/issues/540) [V].

## 7. Known vulnerabilities

All ids read through the GitHub advisory API on 2026-12-26. Severity differs in places between the repo advisory and the global database.

| Id | CVE | Severity | Problem | Fixed in |
|---|---|---|---|---|
| [GHSA-fqg8-vfv7-8fj8](https://github.com/advisories/GHSA-fqg8-vfv7-8fj8) | CVE-2024-27307 | critical (global), high (repo) | prototype pollution | 1.8.7, 2.0.4 |
| [GHSA-86vw-mfpg-wwv9](https://github.com/advisories/GHSA-86vw-mfpg-wwv9) | CVE-2026-52746 | high | `$toMillis` resource exhaustion | 1.8.9, 2.2.0 |
| [GHSA-663r-x48j-fg8p](https://github.com/advisories/GHSA-663r-x48j-fg8p) | CVE-2026-12208 | medium | prototype pollution via function binding | 1.8.8, 2.2.1 |
| [GHSA-8gq3-vp5j-2grp](https://github.com/advisories/GHSA-8gq3-vp5j-2grp) | CVE-2026-77413 | critical | code execution | 1.8.8, 2.2.0 |
| [GHSA-2943-5xfg-gq5f](https://github.com/jsonata-js/jsonata/security/advisories/GHSA-2943-5xfg-gq5f) | CVE-2026-77414 | critical | code execution | 1.8.8, 2.2.1 |
| [GHSA-66mm-25pp-rfff](https://github.com/jsonata-js/jsonata/security/advisories/GHSA-66mm-25pp-rfff) | CVE-2026-77415 | critical | code execution | 1.8.8, 2.2.1 |
| [GHSA-3x2j-862j-x779](https://github.com/jsonata-js/jsonata/security/advisories/GHSA-3x2j-862j-x779) | none | high | code execution via transform operator | 1.8.12, 2.3.0 |
| [GHSA-rrrx-x3jf-64f6](https://github.com/jsonata-js/jsonata/security/advisories/GHSA-rrrx-x3jf-64f6) | none | high | date picture ReDoS and allocation | 1.8.11, 2.3.0 |
| [GHSA-5x6m-5jx3-q68p](https://github.com/jsonata-js/jsonata/security/advisories/GHSA-5x6m-5jx3-q68p) | none | medium | `$pad`, `$length` memory exhaustion | 1.8.13, 2.3.2 |
| [GHSA-rh36-2cjc-63v9](https://github.com/jsonata-js/jsonata/security/advisories/GHSA-rh36-2cjc-63v9) | none | medium | signature check backtracking | 1.8.14, 2.3.3 |
| [GHSA-hq59-fr42-mc8m](https://github.com/jsonata-js/jsonata/security/advisories/GHSA-hq59-fr42-mc8m) | none | low | `$spread` bypasses signatures | 1.8.12, 2.3.1 |

That is eleven ids: ten on the [repo advisory list](https://github.com/jsonata-js/jsonata/security/advisories) plus GHSA-663r, which is only in the global database. The steady flow since mid-2026 shows both active scrutiny and fixing, and that sandboxing was added after the design. The ports queried (dashjoin, IBM, jsonata-python, gnata, jsonata-rs, jsonata-go) list no advisories of their own [V]; that is **not** evidence they are free of the same bugs.

## 8. Hosts and consistency

The [overview](https://docs.jsonata.org/overview.html) lists third-party ports with the version each tracks. All are separately maintained. Stars and dates from the GitHub API [V]; compatibility is self-reported [C].

| Host | Implementation | Stars | Tracks / claim | License |
|---|---|---|---|---|
| JS/TS (server, browser) | [jsonata-js](https://github.com/jsonata-js/jsonata) | 2,716 | reference | MIT |
| Java | [dashjoin/jsonata-java](https://github.com/dashjoin/jsonata-java) | 106 | 1:1 port, 2.1.0; "100%" with listed exceptions | Apache-2.0 |
| Java | [IBM/JSONata4Java](https://github.com/IBM/JSONata4Java) | 135 | ports 1.8.4; documented differences | Apache-2.0 |
| Python | [rayokota/jsonata-python](https://github.com/rayokota/jsonata-python) | 111 | port, 2.1.0, "100% of features" | Apache-2.0 |
| Go | [RecoLabs/gnata](https://github.com/RecoLabs/gnata) | 261 | 2.x; suite at 2.2.2; long divergence table; also Wasm/npm | MIT |
| Go | [blues/jsonata-go](https://github.com/blues/jsonata-go) | 88 | parity with 1.5.4; last push 2025-05 | MIT |
| .NET | [jsonata.net.native](https://github.com/mikhail-barg/jsonata.net.native) | 70 | 2.1.0, listed differences | MIT |
| .NET | [Corvus.JsonSchema](https://github.com/corvus-dotnet/Corvus.JsonSchema) | 211 (whole repo) | 2.1.0 | Apache-2.0 |
| Rust | [Stedi/jsonata-rs](https://github.com/Stedi/jsonata-rs) | 28 | pre-1.0; runs upstream suite; time and recursion limits | Apache-2.0 |
| Rust + Python, C | [txjmb/jsonata-core](https://github.com/txjmb/jsonata-core) | 20 | 2.3.5, "2020/2020" | MIT |
| C++ | [rayokota/jsonata-cpp](https://github.com/rayokota/jsonata-cpp) | 9 | 2.1.0 | Apache-2.0 |
| PHP | [JhumanJ/jsonata-php](https://github.com/JhumanJ/jsonata-php) (not on the official list) | 1 | 1,666 fixtures pass; created 2026-04; ~106k Packagist downloads | MIT |
| Dart | [secondlayerco/jsonata](https://github.com/secondlayerco/jsonata) | 5 | clean-room, incomplete | MIT |

**How consistency is kept:** the reference publishes a language-neutral [test suite](https://github.com/jsonata-js/jsonata/tree/master/test/test-suite) of JSON cases, including `timelimit` and `depth` fields, and ports vendor it [V]. There is **no normative specification and no published grammar**; users asked for one ([#116](https://github.com/jsonata-js/jsonata/issues/116), [#741](https://github.com/jsonata-js/jsonata/issues/741), both closed) [V]. The reference code is the definition.

**Observed drift:**
- Versions tracked run from 1.5.4 to 2.3.x, so the security and feature level differs per host [V/C].
- Claimed suite sizes differ (1,666, 1,704 or 1,778, 2,020), so "100%" does not mean the same corpus [C]; gnata's README states two numbers.
- String length with surrogate pairs and date/number format strings differ in .NET ([README](https://github.com/mikhail-barg/jsonata.net.native)) [C]. Regex dialects follow the host ([dashjoin](https://github.com/dashjoin/jsonata-java)) [C].
- Default limits differ: gnata caps call depth at 100 by default; the reference has no default ([gnata](https://github.com/RecoLabs/gnata)) [C].

## 9. What exists in `just-func` today

| Area | Today | Planned only |
|---|---|---|
| Spec | Drafts; grammar with `eval`, `partial`, `lambda` sections empty; type syntax undefined ([book](https://github.com/justland/just-func/tree/main/books/just-func-specification)) | complete spec |
| Schema | JSON Schema plus a TypeScript validation CLI; known faults (E4) | |
| Python | Small evaluator: `mod`, `let`, `fn` with closures, `if`, five primitives ([repo](https://github.com/justland/just-func-python)) | `use`, `cond`, library |
| PHP | Arithmetic, equality, `if`, `not`, `mod`, ratio, list, string; no `fn` or `let` file seen ([repo](https://github.com/justland/just-func-php)) | |
| Rust | Placeholder test only ([repo](https://github.com/justland/just-func-rust)) | |
| JS/TS, Go, Java, C# interpreters | none | |
| Modules, packages, types, budgets, capabilities, conformance suite | none | all |

The two existing interpreters disagree (E1-E4 in [evidence.md](../evidence.md)). Python also passes any dict through unevaluated, although the draft says arrays inside objects are code [V].

## 10. Comparison

**JSONata's strengths over `just-func`**
- S1. It exists, is used widely, and has years of fixes.
- S2. Concise path, filter, group, join and transform syntax; far better for reshaping JSON.
- S3. Large standard library (strings, numbers, dates, regex, higher-order).
- S4. Working implementations in JS, Java, Python, Go, .NET, Rust, C++, PHP.
- S5. A shared, language-neutral test suite.
- S6. Unambiguous literals and variables.
- S7. Tooling: online exerciser, editor support ([try.jsonata.org](https://try.jsonata.org)).

**JSONata's weaknesses**
- W1. No modules or packages (an owner requirement).
- W2. Untrusted authors: repeated code execution and DoS advisories; limits opt-in, partial, host-specific.
- W3. Programs are strings; generating or analyzing them needs a JSONata parser.
- W4. No specification or grammar; the JavaScript code is normative.
- W5. Ports are independent, lag, and differ.
- W6. Sequence flattening and `undefined` are subtle.
- W7. No static or structural types.

**`just-func`'s strengths against it** (design intent, not delivered)
- A1. JSON/YAML is the program: no parser per host, easy to store, validate, generate.
- A2. Can be specification-first with identical budgets and errors in every host; nothing prevents this yet because little code exists.
- A3. Modules, exports and a package story as first-class goals.
- A4. No host-object or prototype access by construction, if the spec fixes name lookup.
- A5. Room for optional structural types and exact ratios.

**`just-func`'s weaknesses against it**
- B1. Mostly unbuilt: no released interpreter, no library, no users.
- B2. Semantics unsettled and the two interpreters already diverge.
- B3. Not secure today: no limits or allow-list (see E5 for PHP).
- B4. Verbose; weak for querying and reshaping data.
- B5. Maintenance scale: four native interpreters against a project that relies on many outside port authors. JSONata shows even a popular language gets uneven ports.
- B6. "Easy for AI to write" is unproven; JSONata has existing public material for models to learn from [U].

## 11. What to borrow

- R1. The case-file test suite shape: `expr`, `data`/`dataset`, expected result or error code, `bindings`, `depth`, `timelimit` ([TESTSUITE.md](https://github.com/jsonata-js/jsonata/blob/master/test/test-suite/TESTSUITE.md)). Replace time limits with step counts.
- R2. Stable error codes with a position.
- R3. Its advisory list as a red-team corpus: lookup of inherited properties, `__proto__` keys, interpreter values leaking as data (make closures opaque: the Python `["closure", ...]` list is exactly this shape and should not be a plain list), builtin amplification (`pad`, `range`), regex, date pictures, signature matching.
- R4. Make limits **mandatory with defaults**, charge built-ins by size, and use linear-time regex or none (gnata uses RE2, [README](https://github.com/RecoLabs/gnata)).
- R5. Host function registration with a signature, checked arguments and return value.
- R6. Standard library naming and coverage as a checklist.
- R7. A divergence table per port, as gnata keeps, with the target of emptying it.
- R8. An online exerciser early.

## 12. Recommendation: adopt, build on, or ignore?

| Option | Assessment |
|---|---|
| O1. Adopt JSONata | Only if the need narrows to trusted or well-isolated JSON transformation. Untrusted authors would need process or Wasm isolation on top of the guardrails, and modules would be host-side string assembly. |
| O2. Build on it (JSON surface compiling to JSONata) | Not recommended. It inherits its semantics, port drift and evaluator attack surface, and there is no standard AST to target. |
| O3. Ignore | Not recommended. Its test suite and advisories are directly useful. |
| **O4. Do not adopt; borrow R1-R8** | **Recommended.** It fits the owner's answers, provided `just-func` shrinks scope as [conclusion.md](../conclusion.md) advises. |

Before investing, write two or three real first-consumer programs in JSONata. If they need no modules and authors can be sandboxed outside the language, choose O1.
