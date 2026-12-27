# Angle: prior art for a JSON-syntax, homoiconic, multi-host functional language

Researched 2026-12-26. Markers: [V] read on a primary source (page fetch or GitHub API); [S] from a web-search summary only (not opened); [U] unverified or from background knowledge; [I] my inference.
Repo stars / last push are from `gh api repos/<owner>/<repo>` on 2026-12-26 [V].

## 0. Headlines

- [I] Nothing found covers the whole goal set. The nearest neighbours are each strong on 3-4 goals.
- [I] The biggest threat to "why build this" is datalogic-rs (JSONLogic, one Rust core, bindings including PHP/Python/Node/Rust).
- [V] The strongest warning on "N native interpreters behave identically" is the JSONLogic compat table: 43% to 100%, with the reference JS library at 68.72%. https://json-logic.github.io/compat-tables/
- [V] The strongest warning on "secure by default" is JSONata's 2026 critical RCEs via prototype-chain access. https://github.com/advisories/GHSA-8gq3-vp5j-2grp

## 1. JSON-syntax Lisps (same shape, hobby scale)

### miniMAL — https://github.com/kanaka/miniMAL
- JSON-source Lisp in <1 KB JS; def, fn, let, if, try, macros (`~`), quote; bare strings are symbols, string literals need quoting ["`","x"]. Python and ClojureScript versions; tests/ directory. [V]
- 635 stars, last push 2024-08-15, not archived. [V]
- JS interop (`.`, `.-`) gives host access; no sandbox documented. [V]
- Closeness: syntax very high; goals low (no types, schema, packages, safety).
- Lesson: JSON Lisp is easy to write an interpreter for; host interop destroys the safety property.

### gliese1337/json-lisp — https://github.com/gliese1337/json-lisp
- JSON concrete syntax, no reserved words, async evaluation. 24 stars, last push 2019-11: dead. [V]
- Author: JSON is cumbersome to hand-write, so mainly for generated code, API calls, config. [V]
- Argument evaluation order undefined (async), which is exactly what a cross-impl spec must not leave open. [V]/[I]

### Others (all tiny or dead) 
- zaach/jsonic https://github.com/zaach/jsonic — homoiconic Scheme-ish in JSON; 10 stars, last push 2010. [V]
- iammerrick/json-lisp https://github.com/iammerrick/json-lisp — article companion, 21 stars, 2023. [V]
- thesecondaithinks/lisp-in-json https://github.com/thesecondaithinks/lisp-in-json — 3 stars, 2026-06. [V]
- jellymann/json-lisp-js https://github.com/jellymann/json-lisp-js (+ Ruby sibling) [S]
- scravy/jinsi https://github.com/scravy/jinsi — JSON/YAML homoiconic templating with functions, `::` keys; Python only; 17 stars, last push 2023-05. [V]
- mitranim/jisp https://github.com/mitranim/jisp — Lisp that compiles to JS (not JSON syntax); 132 stars, 2024-05. [S/V stars]
- mal https://github.com/kanaka/mal — Make-a-Lisp, 80+ host implementations, 10.8k stars, 2025-10. Not JSON. [V/S] Lesson: a step-wise shared test suite is what makes many ports of a small Lisp feasible.

## 2. JSON rule / expression languages (the direct competitors)

### JSONLogic — https://jsonlogic.com , https://github.com/jwadhams/json-logic-js
- {"op":[args]} rules; var, if, and/or, map/filter/reduce; no user-defined functions, modules or types [U for "none"; see https://jsonlogic.com/operations.html].
- json-logic-js 1490 stars, last push 2024-07. [V] Community org trying to write a formal spec, resolve truthiness, etc., and seeking adopters for abandoned implementations: https://github.com/json-logic [V]
- Compat table https://json-logic.github.io/compat-tables/ [V]: DataLogic 100% (1138), json-logic-engine 99.03%, shiny_json_logic 98.59%, json-logic-rb 85.76%, JsonLogic 70.12%, jwadhams 69.60%, DiegoHOliveira 69.16%, json-logic-js 68.72%, JsonLogicRs 68.63%, jsonlogicnet 66.26%, json_logic 64.24%, jamsesso 62.04%, HuanTeng 43.94%, json_logic_ruby 42.88%. Totals differ per engine and the table's language mapping was not on the page; treat percentages as suite pass rates, not defect counts. [I] The reference lib scoring ~69% mostly reflects that the suite grew beyond it (community extensions). 
- Security history: prototype pollution in <2.0.0 via the `method` op https://github.com/advisories/GHSA-m9hw-7xfv-wqg7 ; command injection in 2.0.0 https://github.com/advisories/GHSA-67j4-2mh6-8627 [V]
- Lesson: specify truthiness, coercion, equality, numbers, errors from day one; "the reference implementation is the spec" fails.

### datalogic-rs — https://github.com/GoPlasmatic/datalogic-rs  [V, README]
- JSONLogic-compatible, one Rust core; bindings Node, WASM, Python, Go, Java, .NET, PHP, C. 84 built-in operators, custom operators per host, static `check` with JSON Pointer diagnostics, operation budget (`ops_budget`), operator allowlists, templating mode, no eval/I/O, `forbid(unsafe_code)`, 2,128-case conformance battery, React rule editor. 97 stars, pushed 2026-12-23 (vendor's own claims; not audited).
- Lesson: one core + bindings eliminates semantic drift across hosts. Custom host operators reintroduce it. [I]

### json-e — https://json-e.js.org , https://github.com/json-e/json-e  [V]
- JSON/YAML templates with $eval, $let, $if, $map, $reduce, $find, $switch, $merge, each(x)/by(x) lambdas in operators: https://json-e.js.org/operators.html
- "Safe for untrusted data", never uses eval, no unbounded iteration.
- specification.yml embodies the definition; undocumented discrepancies between implementations are bugs. JS, Python, Go, Rust in-repo (inferred from directory listing) + external .NET (json-everything). 214 stars, pushed 2026-12-24. Origin: Mozilla Taskcluster [U; .taskcluster.yml present in repo].
- Gaps vs goals: templating not a language; no user-defined function operator listed, no modules, no types. No PHP in-repo.
- Lesson: the closest working proof of "spec file + several native ports + safe by construction".

### JSONata — https://docs.jsonata.org , https://github.com/jsonata-js/jsonata
- String-syntax query/transform language with lambdas, closures, recursion. 2716 stars, pushed 2026-12-24. [V]
- No formal spec found; JS implementation + its test suite are de facto reference https://discourse.nodered.org/t/jsonata-language-definition/96806 [S]. Ports (Rust, Java, Go, .NET, Python) vary; self-reported pass counts, e.g. https://github.com/stedi/jsonata-rs ~600/1000+, https://github.com/RecoLabs/gnata full [S].
- Security [V]: critical RCE advisories GHSA-8gq3-vp5j-2grp (missing hasOwnProperty check in lookup; PoC reaches child_process), GHSA-2943-5xfg-gq5f, GHSA-66mm-25pp-rfff (all 2026-08); DoS GHSA-86vw-mfpg-wwv9; pollution GHSA-663r-x48j-fg8p and GHSA-fqg8-vfv7-8fj8 (2024). https://github.com/advisories/GHSA-2943-5xfg-gq5f
- Lesson: in a JS host, variable lookup by string name IS the attack surface. Use null-prototype/Map environments and own-property checks; test it in the shared suite.

### AWS Step Functions (ASL) with JSONata — https://docs.aws.amazon.com/step-functions/latest/dg/transforming-data.html [V]
- JSON state machine with embedded "{% jsonata %}" strings; JSONata 2.0.6, $eval removed; 1 s expression timeout, memory and recursion limits.
- Lesson: the major vendor chose JSON for structure, string expression language for logic, not a JSON AST; and imposes time/memory/depth limits.

### CNCF Serverless Workflow (now open-workflow-specification) — https://github.com/serverlessworkflow/specification/blob/main/dsl.md [V]
- YAML/JSON workflow DSL; jq required as expression language; run tasks for JS/containers; catalogs for reusable versioned functions with input/output schemas; CTK conformance scenarios; expressions found in input data must never be evaluated. 976 stars, pushed 2026-12-03.
- Lesson: borrow the catalog + schema-declared function idea and the "never evaluate data" rule. For a homoiconic language the data/code boundary is the central security rule. [I]

### Google Cloud Workflows — https://docs.cloud.google.com/workflows/docs/reference/syntax/expressions [V]
- YAML/JSON steps with ${...} string expressions; single vendor implementation. Note YAML quoting hazard (colon in expression). Lesson: YAML front end needs care.

### CEL — https://cel.dev , https://github.com/cel-expr/cel-spec [V]
- Non-Turing-complete, linear-time, mutation-free expression language for policy and cross-platform protocols; canonical checked AST as protobuf for persistence and wire. 4.1k stars, pushed 2026-12-18.
- Spec https://github.com/google/cel-spec/blob/master/doc/langdef.md [V]: int64/uint64/double with no implicit conversion, overflow errors, optional (gradual) type check, types as values, cost model; nested macros can be exponential and implementations may limit them.
- Conformance suite in separate repo https://github.com/cel-expr/cel-conformance; implementations still skip cases (https://github.com/cel-expr/cel-go/pull/1686) and differ on error wording (https://github.com/cel-expr/cel-conformance/pull/48) [S].
- Kubernetes adds static cost estimate + runtime budget: https://github.com/kubernetes/enhancements/blob/master/keps/sig-api-machinery/2876-crd-validation-expression-language/README.md [S]
- PHP implementation maturity: not verified.
- Closeness: high on wire logic, safety, typing, AI familiarity; no user functions/modules [U beyond langdef macros], not JSON source.
- Lesson: best model for the spec: conformance repo, error categories not messages, cost budgets, type check that never changes runtime results.

### Cedar — https://github.com/cedar-policy/cedar ; https://arxiv.org/pdf/2407.01688 ; https://aws.amazon.com/blogs/opensource/lean-into-verified-software-development
- Authorization policy language; Lean executable model, nightly differential random testing against Rust with millions of inputs; bugs found by proofs and DRT. 2k stars, active. [S + V metadata] Has a JSON policy format [U].
- Lesson: a shared example suite is not enough; add differential fuzzing across all interpreters.

### MapLibre / Mapbox expressions — https://maplibre.org/maplibre-style-spec/expressions/ , https://docs.mapbox.com/style-spec/reference/expressions/ [V Mapbox]
- ["op", args...] JSON arrays with let/var, static result types, type assertions, `literal` to quote arrays. Widely deployed; separate C++ and JS evaluators (https://maplibre.org/maplibre-native/docs/book/design/expressions.html) [S]; third-party ports test against the spec's fixtures (https://docs.rs/maplibre-expr) [S].
- Closeness: syntax nearly identical; domain-bound, no user functions.
- Lesson: proves array-syntax is workable at large scale; also proves you need an explicit literal/quote form. `["name"]` as variable read is like ["get","x"]/["var","x"] without the head word (see §7).

### MongoDB aggregation — https://www.mongodb.com/docs/manual/reference/operator/aggregation/function/ [V]
- JSON operator trees; escape to server-side JS via $function, which the docs advise disabling if unused. Lesson: an escape hatch to host code becomes a security and portability hole.

### Vega expressions — https://vega.github.io/vega/docs/expressions/ [V]
- Restricted JS subset in strings, no assignment/loops/nested method calls. Lesson: restriction by allow-list.

### Elasticsearch Painless — https://www.elastic.co/docs/explore-analyze/scripting/modules-scripting-painless [V]
- JVM scripting with allowlisted APIs; replaced Groovy partly for security. Not portable. Low relevance.

### Newer small efforts [S, unopened]
- devlooped/Jsontron https://github.com/devlooped/Jsontron/pull/26 (language-neutral spec + shared conformance, .NET/JS/Python; 0 stars [V])
- bitcode-framework/ui-json https://github.com/bitcode-framework/ui-json (JSON UI AST + conformance suite)

## 3. Safe config / policy languages (own syntax)

- Starlark https://github.com/bazelbuild/starlark [V]: Python-like, deterministic, hermetic. Implementations starlark-go https://github.com/google/starlark-go (2.8k, active), starlark-rust https://github.com/facebook/starlark-rust (1.1k, active), Java in Bazel [U]. No PHP implementation found (not exhaustively checked). Lesson: write determinism + hermeticity down as normative principles; familiar syntax is why humans and AI can write it.
- Dhall https://github.com/dhall-lang/dhall-lang [V]: formal standard, multiple bindings, standard test suite, total (always terminates), types. Safety doc https://docs.dhall-lang.org/discussions/Safety-guarantees.html [V]: semantic-hash pinned imports, same-origin header forwarding, CORS-like opt-in against SSRF; "finite can still be very long". 4.5k stars, active; maintenance concerns voiced on https://discourse.haskell.org/t/config-languages-and-dhall/13948 [S]. Lesson: closest precedent for import/package security: content hashes on semantic form, restricted transitive imports. Also: multi-implementation standards are expensive and ports lag.
- Jsonnet https://jsonnet.org https://github.com/google/jsonnet : C++ and Go tested against the same suite https://jsonnet.org/learning/getting_started.html [S]; C++ README warns it is not hardened for untrusted input https://github.com/google/jsonnet/blob/master/README.md [S]. Lesson: "no I/O" is not "safe for untrusted code" (resource exhaustion, memory safety).
- CUE https://github.com/cue-lang/cue (6.4k, active [V]): types-as-values unification; single implementation [U]. Relevant to "types as first-class values".
- Nickel https://github.com/nickel-lang/nickel (3k, active [V]): functional config with gradual typing and contracts [U]. Relevant to optional typing design.
- Pkl https://pkl-lang.org/main/current/introduction/comparison.html [V]: typed, sandboxed, one evaluator embedded in JVM/Kotlin/Swift/Go via bindings; 11.6k stars. Lesson: one evaluator, many bindings.
- OPA Rego https://www.openpolicyagent.org/docs/wasm [V]: Rego compiles to Wasm so hosts share semantics, but some built-ins are host-implemented and 1/3 prints differently in Wasm vs Go interpreter. 12.6k stars. Lesson: even one project with two backends diverges on numbers.

## 4. Code mobility

- Unison https://unison-lang.org/docs/the-big-idea , https://unison-lang.org/unison-1-0 [S]; 6.9k stars [V]: definitions identified by syntax-tree hash; a receiver requests missing hashes; 1.0 released 2025-11-25. Single implementation, own language. Lesson: the right design for "send logic over the wire" with packages: hash-addressed definitions. JSON AST + canonicalisation (RFC 8785, https://www.rfc-editor.org/rfc/rfc8785 [U]) could give the same cheaply. [I]
- edn / Clojure https://github.com/edn-format/edn [U]: homoiconic data format used to ship code between Clojure programs; SCI https://github.com/babashka/sci is a sandboxable Clojure interpreter [U]. Lesson: homoiconicity on the wire is old; what's new here is JSON + polyglot hosts.

## 5. Portable logic via Wasm

- Component model https://github.com/WebAssembly/component-model ; WASI 0.3 ratified June 2026 https://bytecodealliance.org/articles/WASI-0.3 , https://wasi.dev/releases/wasi-p3 [S].
- Extism https://extism.org https://github.com/extism/extism (5.9k, pushed 2026-12-05 [V]): host SDKs incl. PHP (last push 2024-12, 32 stars), Python, JS, Go etc. [V]. Own ABI, not WIT components [S, secondary: https://hivebook.wiki/wiki/extism-cross-language-webassembly-plugin-system].
- Trade-off [I]: Wasm gives one-binary-one-semantics and real memory isolation, lets teams keep their language; loses readable/diffable/generatable source-as-data, needs a build step, PHP hosting is weak (needs FFI extension [U]).

## 6. LLM-writability

- Monty https://github.com/pydantic/monty [S+V metadata, 10.4k stars, pushed 2026-12-26]: Rust Python-subset sandbox for AI-written code; no fs/network/env except host-provided functions; Python/JS/Rust packages; labelled experimental. Signal: the 2026 "AI writes code" market went to subsets of familiar languages. https://pydantic.dev/articles/why-code-mode-is-the-future
- Aider https://aider.chat/2024/08/14/code-in-json.html [V]: models write worse code when it is wrapped in a JSON string (2024, older models). Caveat: that is code-as-escaped-string, NOT a JSON AST; it does not directly measure this language.
- No study of LLM accuracy writing JSONLogic or a JSON AST language was found. "Easy for AI" is unproven here; needs the project's own eval. JSON Schema + constrained decoding can guarantee shape but not semantics (https://arxiv.org/html/2606.09395v1 [S]).

## 7. Design hazards seen in prior art, applied to this language [I unless cited]

1. ["name"] for variable read is also the shape of a zero-arg call. Decide and specify: shadowing between variables and operators; a zero-arg function held in a variable; what a new built-in does to existing programs that use the same variable name. (miniMAL uses bare strings; MapLibre uses ["var", n] / ["get", n].)
2. Data vs code boundary: every array is code, so incoming data must never be evaluated implicitly; need quote/literal (MapLibre `literal`, Serverless Workflow rule).
3. Numbers: JSON integers only interoperable within ±(2^53-1), object member order not interoperable, duplicate keys unpredictable (https://www.rfc-editor.org/rfc/rfc8259) [V]. PHP ints/floats, PHP arrays vs objects ({} vs []), Python big ints, JS doubles. `ratio` needs a specified wire form.
4. Strings: length/indexing units differ per host (UTF-16 / code points / bytes) [U, general knowledge].
5. YAML: pin YAML 1.2 core schema and forbid anchors/tags or bound them (alias bombs, 1.1 `no` => false) [U].
6. Termination and resources: user lambdas + recursion = Turing complete unless restricted. Need step, depth, memory budgets defined in the spec so all hosts fail identically (datalogic ops_budget; Step Functions limits; Kubernetes CEL cost).
7. Lookup safety: no host reflection; own-property/null-prototype environments (JSONata, json-logic-js CVEs).
8. Errors: spec error codes, not messages (CEL conformance PR 48).
9. Evaluation order: specify it (gliese1337 leaves it undefined).
10. Versioning: programs sent over the wire meet older interpreters; need a language version + capability negotiation.
11. Package manager: supply chain risk; semantic hashes and restricted transitive imports (Dhall).

## 8. Niche

No found project combines all of: (a) JSON/YAML AST as source, (b) general functional language with user functions + modules, (c) several independent native implementations incl. PHP under one conformance suite, (d) sandboxed/bounded by default, (e) optional structural types as values with a JSON Schema for programs, (f) package manager.
- a+c+d: json-e, JSONLogic — lack b, e, f.
- c+d+types: CEL, Dhall — lack a.
- b+f+wire code: Unison — lacks a, c.
- a+b: miniMAL — lacks c (effectively), d, e, f.
Caveat: absence of evidence from ~40 searches/fetches, not proof.
[I] The defensible niche is narrow: "safe, bounded, JSON-native functions/modules that travel between services, including PHP". Types-as-values and a package manager do not by themselves differentiate from CUE/Dhall/Unison and add large cost.

## 9. Adopt-instead options [I]
- Config hooks / rules in PHP+Py+TS+Rust: datalogic-rs (JSONLogic). Cheapest.
- Typed policy/predicates crossing protobuf/OpenAPI services: CEL (verify PHP first).
- JSON templating: json-e (no PHP).
- Arbitrary plugin logic: Extism / Wasm components.
- AI-written orchestration code: Monty (no PHP binding found).
- Workflows: CNCF Serverless Workflow / ASL.
None gives user-defined functions + modules as JSON across all four hosts; if that is essential, building is justified, preferably as ONE Rust core with bindings (or a compile-to-JSONLogic/CEL subset), not four hand-written interpreters.
