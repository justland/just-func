# Angle: feasibility and non-security concerns for a JSON/YAML-source functional Lisp with 4 hosts

Researched 2026-12-26. Tags: [F] = page fetched and read (via a summarizing fetcher unless noted);
[S] = search-result summary only, unverified; [P] = local probe; [J] = my judgement.

## 0. Verdict [J]
Feasible as a small, deliberately restricted expression language with a normative spec and a conformance
suite that leads the code. Not realistic at maintainer scale as described (4 native interpreters +
ratio type + structural types + stdlib + package manager + per-package spec packages).

## 1. Cross-language semantic divergence

### 1.1 Best analogue: JsonLogic (same shape: JSON AST, many hosts, shared suite)
- [F] Defines own truthiness so results match across languages: 0, null, [], "" falsy; "0" truthy.
  https://jsonlogic.com/truthy.html
- [F, computed from raw results/*.json] Compatibility data https://github.com/json-logic/compat-tables
  (report generated 2026-12-21, https://json-logic.github.io/compat-tables/). Totals out of 1138 extended cases,
  with the original 278 "compatible.json" cases:
  | impl | all | original 278 |
  |---|---|---|
  | rust DataLogic | 1138 | 278 |
  | js json-logic-engine | 1127 | 278 |
  | ruby shiny_json_logic | 1122 | 278 |
  | ruby json-logic-rb | 976 | 278 |
  | rust JsonLogic | 798 | 270 |
  | php jwadhams | 792 | 278 |
  | py Panzi | 790 | 277 |
  | go DiegoHOliveira | 787 | 278 |
  | js json-logic-js (reference) | 782 | 278 |
  | rust JsonLogicRs | 781 | 276 |
  | py Qubit | 759 | 277 |
  | cs jsonlogicnet | 754 | 260 |
  | ruby json_logic | 731 | 273 |
  | java jamsesso | 706 | 262 |
  | ruby json_logic_ruby | 488 | 195 |
  | go HuanTeng | 500 | 167 |
  Caveat [J]: extended suites encode behaviour the original never specified (error types, extensions), and the
  top scorers look like the suite authors' own style. That is the lesson: whatever the suite does not pin, diverges.
  e.g. divide.json: most impls pass 4-19 of 31; modulo suite expects {"%":[-1,2]} = -1 and string/bool operands coerced
  https://raw.githubusercontent.com/json-logic/compat-tables/main/suites/arithmetic/modulo.json
- [S] Python port changed `===` so 2 === 2.0 is true, reviewer disputed it matches JS: https://github.com/nadirizr/json-logic-py/pull/7

### 1.2 JSONPath
- [F] RFC 9535 §1.2: as implemented in more environments, expressions "became decreasingly portable" (regex delegated to host
  engine was one cause); RFC picked a consensus, not always backward compatible; object child order deliberately unspecified.
  https://www.rfc-editor.org/rfc/rfc9535
- [F] cburgmer comparison project supplements the RFC by showing implementation state: https://github.com/cburgmer/json-path-comparison
  [S] expected answer = majority consensus: https://github.com/cburgmer/json-path-comparison/blob/master/FAQ.md
- [F] RFC 9485 I-Regexp exists because the WG found no interoperable regex spec across popular libraries; drops captures,
  lookahead, backrefs, \s \w, Unicode blocks. https://www.rfc-editor.org/rfc/rfc9485

### 1.3 CEL
- [F] Spec: int/uint/double no implicit arithmetic conversion; overflow is an error; string size = code points; RE2 regex;
  && || are commutative w.r.t. errors (error || true = true); heterogeneous equality on a shared number line.
  https://github.com/google/cel-spec/blob/master/doc/langdef.md
- [S] cel-java: Go math.Round differs from Java rounding, 1:1 port not trivial: https://github.com/projectnessie/cel-java
- [S] cel-swift port: 2380/2508 (94.9%) vs cel-go: https://github.com/lustefaniak/cel-swift
- [S] conformance suite needs alternative error wordings across cel-cpp/go/java: https://github.com/cel-expr/cel-conformance/pull/48
- [S] cel-rust: budget-exceeded comprehension behaves differently from cel-go: https://github.com/cel-rust/cel-rust

### 1.4 Starlark
- [F] Spec: arbitrary-precision exact ints; floored // and % (sign of divisor); string element width is implementation-dependent
  (8-bit Go/Rust, 16-bit Java); dict iteration = insertion order; recursion is a dynamic error; deterministic.
  https://raw.githubusercontent.com/bazelbuild/starlark/master/spec.md
  i.e. even a Google-backed, spec'd language gave up on identical string indexing.

### 1.5 JSONata ports
- [S] Go port gnata documents departures from jsonata-js (exact json.Number vs float64, large ints print differently):
  https://github.com/RecoLabs/gnata
- [S] JSONata docs list native Java/Python ports; no precision notes found (gap): https://docs.jsonata.org/overview.html

### 1.6 Host-level facts
Numbers
- [F] RFC 8259 §6 allows implementation limits; only double range/precision is interoperable. §4 names SHOULD be unique;
  behaviour on duplicates unpredictable; order visibility differs between parsers. https://www.rfc-editor.org/rfc/rfc8259
- [F] RFC 7493 (I-JSON): no more than double precision; integers beyond 9007199254740991 as strings; no duplicate names;
  no unpaired surrogates; order not significant; timestamps as ISO 8601 strings. https://www.rfc-editor.org/rfc/rfc7493
- [F] PHP json_decode turns too-big ints into float unless JSON_BIGINT_AS_STRING (gives a string); depth limit 512.
  https://www.php.net/manual/en/function.json-decode.php
- [F] Python json: arbitrary ints; accepts/emits NaN and Infinity by default; last duplicate wins; accepts lone surrogates.
  https://docs.python.org/3/library/json.html
- [F] serde_json: i64/u64/f64; larger needs arbitrary_precision. https://docs.rs/serde_json/latest/serde_json/struct.Number.html
- [P] node: JSON.parse("9007199254740993") -> 9007199254740992; python keeps it. node stringify(NaN, Infinity, -0, 1.0) -> null,null,0,1;
  python dumps(-0.0, 1.0) -> -0.0, 1.0. So int/float distinction (1 vs 1.0) is lost in JS, kept in Python/PHP/Rust.
Division/modulo
- [F] PHP % sign of dividend, operands converted to int; / returns int or float. https://www.php.net/manual/en/language.operators.arithmetic.php
- [F] Python % sign of divisor. https://docs.python.org/3/reference/expressions.html
- [P] -7%3: node -1, python 2. Booleans: python True==1 is True; [] falsy in python, truthy in JS.
Strings
- [F] JS length = UTF-16 units https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/String/length
- [F] PHP strlen = bytes https://www.php.net/manual/en/function.strlen.php
- [P] "👍" length: node 2, python 1. (Rust str::len is bytes; not fetched.)
Maps
- [P] {"b":1,"10":1,"2":1,"a":1}: node key order 2,10,b,a; python b,10,2,a.
- [F] serde_json Map is sorted unless preserve_order. https://docs.rs/serde_json/latest/serde_json/map/struct.Map.html
- [F] PHP arrays serve as both list and map: {"0":"No","1":"Yes"} decoded assoc re-encodes as ["No","Yes"].
  https://www.php.net/manual/en/function.json-decode.php  (empty {} vs [] likewise ambiguous in assoc mode [J])
Dates
- [F] JS Date.parse: non-standard formats implementation-defined; date-only = UTC, date-time without zone = local.
  https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Date/parse

### 1.7 What the spec must decide before interpreter #2 [J]
D1 numeric tower: int range (i64 vs safe-integer vs bignum), float = binary64, is 1 == 1.0, NaN/Inf/-0, overflow = error.
D2 ratio: no JSON literal form; needs tagged encoding, normalization, bignum components, mixed ratio/float rules, output form.
D3 division and modulo sign, divide by zero.
D4 strings: unit = code point; reject lone surrogates; no normalization; comparison by code point (JS default sort is UTF-16 order).
D5 equality/truthiness: no coercion; booleans only in conditions.
D6 maps: ordering rule (insertion vs sorted) with a parser that preserves it in all 4 hosts; duplicate keys rejected.
D7 errors: stable codes (not messages), evaluation order, short-circuit, step/recursion/size limits identical across hosts.
D8 regex: omit, or I-Regexp. Dates/locale/float formatting: omit from core.
D9 float-to-string: specify (shortest round-trip, ECMAScript style) or forbid.

## 2. Cost of multiple implementations vs one core

- [F] JSON-e (closest: JSON/YAML template language; JS, Python, Go, Rust; shared specification.yml; "Any discrepancy in behavior
  between the implementations that is not documented as undefined behavior is considered a bug"; versioned together; also no eval,
  no unbounded iteration). https://github.com/json-e/json-e
- [S] Jsonnet: go-jsonnet rejects string in std.flatMap where C++ accepts https://github.com/google/go-jsonnet/issues/438 ;
  go-jsonnet generates stdlib from the C++ std.jsonnet so it stays consistent https://github.com/google/go-jsonnet
  (that claim from package docs https://pkg.go.dev/github.com/jgraeger/go-jsonnet). Lesson: write stdlib in the language itself.
- [S] Dhall (spec + tests, several impls): Rust impl lagged the standard (20.0.0 vs 23.1.0) https://github.com/Nadrieril/dhall-rust ;
  stale features removed partly to cut binding maintainers' cost https://www.haskellforall.com/2020/01/dhall-year-in-review-2019-2020.html
- [F] Bowtie: JSON Schema meta-validator running implementations in containers, public report https://docs.bowtie.report/en/stable/
- [S] 270 documented format-keyword findings across 29 validators https://json-schema.org/blog/posts/gsoc26-format-test-suite
- Single core:
  - [S] Automerge 2.0 ground-up Rust core, Wasm for JS + C bindings https://automerge.org/blog/automerge-2/
  - [S] GoRules ZEN: Rust core, bindings Node/Python/Go (+UniFFI Java/.NET), JSON decision files https://github.com/gorules/zen ; no PHP listed
  - [S] counterexample: Prisma removed Rust engine (boundary overhead, 14MB->1.6MB, per-OS binaries, contributor barrier, dropped
    multi-language goal) https://www.prisma.io/blog/from-rust-to-typescript-a-new-chapter-for-prisma-orm
  - [S] Mozilla Glean: whole-core-to-Wasm needed too much refactoring https://blog.mozilla.org/data/2020/09/25/this-week-in-glean-glean-core-to-wasm-experiment/
  - PHP is the weak host: [S] Extism needs FFI, often disabled https://github.com/extism/extism ,
    https://www.exakat.io/php-%E2%9D%A4%EF%B8%8F-rust-every-bridge-between-two-worlds/ ; ext-wasm experimental https://github.com/veewee/ext-wasm/pull/35
- [J] Options: O1 native x4 (best host fit, x4 cost on every change); O2 Rust core + Wasm/FFI (one semantics; PHP deployment pain;
  value marshaling per call; host functions harder); O3 one reference interpreter (TS) + spec suite, add hosts only on real demand;
  O4 compile/transpile JSON AST to host code (semantic helpers still per host). Recommend O3, with Rust/Wasm reconsidered at host #3.
  Note a core does not remove host value-conversion problems (PHP arrays, JS numbers) at the boundary.
- Suite technique [J]: differential/property fuzzing across interpreters, not only hand-written cases.

## 3. YAML as source medium
- [F] 1.2 vs 1.1: only true/false are booleans (yes/no/on/off strings); 010 = 10 not 8; sexagesimal dropped; merge key << removed.
  https://yaml.org/spec/1.2.2/ext/changes/
- [S] go-yaml: original repo unmaintained April 2025; fork keeps some 1.1 behaviour (bools into typed bool, 0777 octal)
  https://pkg.go.dev/go.yaml.in/yaml/v4 , https://github.com/yaml/Go-YAML
- [S] PyYAML follows 1.1 by common report (README fetched does not state version: unverified here) https://ruuda.nl/2023/the-yaml-document-from-hell
- [J] So the same .yaml can load as different programs per host. Rule: define JSON as canonical; YAML accepted only via a restricted
  profile (1.2 core/JSON schema, string keys, no anchors/aliases/merge/tags, duplicate keys rejected), and include YAML loading in the
  conformance suite. JSON has no comments: needs a comment convention or YAML/JSONC authoring. Anchors also a resource-exhaustion vector (security angle).

## 4. Ergonomics and history
- [F mirror not fetched; S] Hadlow "Configuration Complexity Clock" (2012): config -> rules engine -> DSL -> back to code
  https://gwern.net/doc/www/mikehadlow.blogspot.com/9f8cf24f7d2f4a1723bb65c140e0e360adc35ae9.html
- [S] Inner-platform effect https://en.wikipedia.org/wiki/Inner-platform_effect
- [S] CloudFormation grew its own conditionals/refs/functions; people generate it from real languages (HN comment, anecdote)
  https://news.ycombinator.com/item?id=21101695
- [S] GitHub Actions: slow push-and-see debugging, unhelpful errors https://www.feldera.com/blog/the-pain-that-is-github-actions ,
  https://mgxio.substack.com/p/the-day-yaml-truncated-my-bash-script
- [S] Step Functions moved to JSONata + variables; TestState API and DEBUG inspection added for debuggability
  https://hidekazu-konishi.com/entry/aws_step_functions_jsonata_and_variables_guide.html
- [F] Source maps: CEL keeps parse-node id -> code point offset + line offsets in the AST https://raw.githubusercontent.com/google/cel-spec/master/proto/cel/expr/syntax.proto
  [J] Standard JSON.parse/json_decode/json.loads discard positions; each host needs a position-preserving parser, or errors report a JSON Pointer path (cheaper, recommended first).
- Versioning stored programs: [S] Kubernetes CEL uses separate NewExpressions/StoredExpressions environments; new features reach stored
  evaluation one version before new writes may use them, for rollback safety.
  https://github.com/kubernetes/enhancements/blob/master/keps/sig-architecture/4330-compatibility-versions/README.md ,
  https://pkg.go.dev/k8s.io/apiserver/pkg/cel/environment
  [J] Needs: language version marker in every program; per-host capability version (services upgrade at different times, so a shared
  rule may reach an older interpreter); unknown operator = hard error.
- "Replace declarative config" conflicts with "easy to learn": [J] pure data config is analysable; code-as-data loses that.

## 5. Effort, adoption, minimal scope
- [S] LLMs do materially worse on low-resource/DSL languages; data scarcity (review of 111 papers) https://arxiv.org/abs/2410.03981 ;
  benchmark: output can parse yet fail the task https://arxiv.org/pdf/2611.05168 .
  [J] "AI-friendly" is a hypothesis: JSON Schema of the AST helps syntactic validity, not semantics. Measure: N tasks, model writes rule,
  run against expected results, compare with JsonLogic/CEL/TypeScript.
- [J] Competing for the same job: CEL, JsonLogic, JSONata, JSON-e, Starlark, ZEN. State why none fits (likely: full functional programs
  as data + PHP host).
- [J] MVP: M1 written semantics for D1-D9; M2 JSON only; int (safe range) + float, or int+ratio deferred; strings/bool/null/list/map;
  if, let, fn, call, map/filter/reduce; step and depth limits; ~30 builtins; errors with codes + path. M3 one TS interpreter + spec suite
  as data. M4 one more host driven by a real consumer (likely PHP or Python) + differential fuzzing in CI. Defer: ratio, types,
  package manager, spec packages, YAML, regex, dates.
- [J] Rough effort (no sourced basis; unverified): the core interpreter is small; the spec, edge-case suite, tooling (errors, schema,
  playground, debugger) and stdlib dominate, and each stdlib function costs spec + N implementations.

## Gaps
No sourced data on person-time spent by CEL/Starlark/JSON Schema on multi-implementation consistency; no adoption data for
JSON-AST Lisps (prior-art angle); sjsonnet differences not found; ECMAScript key-order spec text not fetched (probe used instead).
