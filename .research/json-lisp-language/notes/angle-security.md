# Security angle: a JSON/YAML Lisp interpreted by a receiving service

Researched 2026-12-26. CVE ids were checked against the NVD API (`services.nvd.nist.gov/rest/json/cves/2.0?cveId=…`); the NVD detail pages linked below are the human view of the same records. Some were also checked against the GitHub Advisory API. "Deferred" or "Awaiting Analysis" on NVD means NVD has not scored the record itself; the description is the CNA's.

Scope: design-level. The repository at hand holds schemas, a validator CLI and specs; I did not audit interpreter code, so nothing here is a finding against an existing implementation.

## Verdict on "secure by default"

Feasible, and easier for a new language than a retrofit, but only if the spec (not each of four implementations) fixes these:

1. No ambient authority: a fresh interpreter can do pure computation only.
2. One name resolution rule that can never reach a host-language object or function.
3. Data is never code unless the program says so explicitly.
4. Every run is bounded (steps, memory, depth, sizes) by default.
5. One strict input format, identical in all implementations.
6. No network access during parse, validate or evaluate.

Comparable designs that hold up are deliberately weaker than what is planned. CEL: no loops, side-effect free, cost limits. Starlark: no recursion, no unbounded loops, hermetic by default. Cedar: no I/O, terminates for bounded-size policies. The planned `fn` + recursion + `eval` + macros + URL `use` gives up each of those properties, so each needs a stated replacement control.

No threat model exists. Write one first. At least four principals need separate trust levels: the embedding app developer (trusted), config author (semi-trusted), wire client (untrusted), LLM generator (untrusted, and steerable by third-party text). Module publishers are a fifth.

## Threats, most severe first

### T1. Host escape through name lookup or attribute traversal (critical: RCE)

Sketch: an identifier, variable name or member path such as `constructor`, `__proto__`, `__class__`, or a PHP function name, resolves against a host object instead of a language table. Computed identifiers make this reachable from data.

Precedent:
- JSONata: CVE-2024-27307, CVE-2026-77413, -77414, -77415 (repeated escapes; `hasOwnProperty` guards were bypassed; fixed 1.8.8 / 2.2.x). https://nvd.nist.gov/vuln/detail/CVE-2026-77413 , https://nvd.nist.gov/vuln/detail/CVE-2026-77414 , https://github.com/advisories/GHSA-8gq3-vp5j-2grp
- expr-eval: CVE-2025-12735 (functions passed via context, 9.8), CVE-2025-13204 (prototype pollution). https://github.com/advisories/GHSA-jc85-fpwf-qm7x , https://nvd.nist.gov/vuln/detail/CVE-2025-13204
- jsonpath-plus: CVE-2024-21534, then CVE-2025-1302 (incomplete fix). https://nvd.nist.gov/vuln/detail/CVE-2025-1302
- n8n: CVE-2025-68613, CVE-2026-25049. https://nvd.nist.gov/vuln/detail/CVE-2026-25049
- vm2: CVE-2023-29017, CVE-2023-37466, CVE-2026-22709. safe-eval: CVE-2022-25904. https://nvd.nist.gov/vuln/detail/CVE-2026-22709
- json-logic-js: GHSA-m9hw-7xfv-wqg7 (method operation reaches Object prototype; no CVE id in GHSA). https://github.com/advisories/GHSA-m9hw-7xfv-wqg7
- PHP callables: Twig CVE-2022-23614 (sandbox let a non-closure callable name run). https://nvd.nist.gov/vuln/detail/CVE-2022-23614
- Python: Jinja CVE-2019-10906, CVE-2025-27516; smolagents CVE-2025-9959 (dunder checks). https://nvd.nist.gov/vuln/detail/CVE-2025-27516 , https://nvd.nist.gov/vuln/detail/CVE-2025-9959

Requirements:
- "Identifiers resolve only against (a) lexical bindings and (b) the explicit function registry. No implementation may fall back to host reflection, globals, class members, autoloading or callable strings."
- "Lookup tables MUST have no inherited members (JS `Map` or null-prototype object; Python `dict` with no `getattr`; PHP array with no `call_user_func` on program strings)."
- "Member access, if added, reads own keys of plain data only. Values are a closed set: null, boolean, number, string, list, map, language function, registered host function."
- Conformance specs that every implementation must reject: `__proto__`, `constructor`, `prototype`, `__class__`, `system`, `eval`, `exec` as identifiers and keys.
- Never compile programs to host source (see T7).

### T2. Unsafe deserialization while loading a program (critical: RCE before any evaluation)

Sketch: a YAML tag or native serialized object constructs host types at load time.

Precedent: PyYAML CVE-2017-18342, CVE-2020-14343 (`full_load`/`FullLoader`); SnakeYAML CVE-2022-1471; js-yaml CVE-2013-4660; Symfony YAML CVE-2013-1348/1397; PHP manual warns never to `unserialize` untrusted input, regardless of `allowed_classes`.
https://nvd.nist.gov/vuln/detail/CVE-2020-14343 , https://nvd.nist.gov/vuln/detail/CVE-2022-1471 , https://www.php.net/manual/en/function.unserialize.php , https://pyyaml.org/wiki/PyYAMLDocumentation

Requirement: "Programs are parsed into the JSON data model only. YAML input MUST use the core/JSON schema with custom tags, merge keys, anchors and aliases rejected, one document per input, string keys only. Host-native serialization formats are not program formats."

### T3. Data evaluated as code (critical: inherent to the design)

Sketch: a service builds a program by inserting request data into a JSON template; the client sends an array where a string was expected, and it runs as a call. "Objects are literals but arrays inside them are evaluated" means any user-supplied object with a nested array is executable. A computed head position lets data pick the function. Stored config or a host function result that is re-evaluated (eval, macros) is the second-order form.

Precedent: Log4Shell CVE-2021-44228 (logged data interpreted, with remote code loading); SpEL/OGNL injection: CVE-2022-22963, CVE-2022-22980 (values bound into expressions), CVE-2022-26134, CVE-2017-5638 (expression in a header evaluated during error message construction); Mongoose CVE-2024-53900 / CVE-2025-23061 (operator object in user data reaches `$where`).
https://nvd.nist.gov/vuln/detail/CVE-2021-44228 , https://nvd.nist.gov/vuln/detail/CVE-2022-22980 , https://nvd.nist.gov/vuln/detail/CVE-2024-53900 , https://nvd.nist.gov/vuln/detail/CVE-2017-5638

Requirements:
- "Evaluation applies to program text only. A value obtained from a variable, parameter or host function is never re-evaluated, including arrays nested in it."
- "There is a `quote` (literal) form; every array inside it is data."
- "Programs receive external input through parameters/bindings, never by text or tree substitution. Implementations provide a parameter API and document that templating programs from input is unsafe."
- Decide the object rule deliberately. Recommendation: keep arrays-in-objects evaluated only for authored source, and make it impossible for runtime values to enter that path.

### T4. Confused deputy through host functions (critical: SSRF, secret read, data destruction)

Sketch: the interpreter is sandboxed but the functions registered into it are not. A wire program calls a function registered for trusted config, composes harmless-looking functions (read secret, then send), or passes a path/URL/SQL string to a host function that uses the service's own authority. The README-style `param/get` indexing all request params already exposes whatever else is in that bag.

Precedent: OPA CVE-2022-36085 (deny-list of unsafe built-ins bypassed via `with`); OPA capabilities and `allow_net` restrict `http.send`; Cure53 OPA report on SSRF via built-ins; Twig CVE-2024-45411 (sandbox checks skipped).
https://nvd.nist.gov/vuln/detail/CVE-2022-36085 , https://www.openpolicyagent.org/docs/operations , https://cure53.de/pentest-report_opa.pdf , https://nvd.nist.gov/vuln/detail/CVE-2024-45411

Requirements:
- "The default registry contains only pure functions. Time, randomness, environment, filesystem, network and logging are not provided by default."
- "Capabilities are an allow-list per execution (not per interpreter), so wire programs and config programs get different sets."
- "Each host function declares effects and argument types; the interpreter validates arguments before calling. A host exception never exposes host objects or stack traces to the program."
- "A program's required functions can be listed statically before running it" (conflicts with computed identifiers, T5).

### T5. Computed identifiers and shadowing defeat review (high)

Sketch: a static allow-list check sees harmless names, but the head is computed at run time. A binding named like a security function (an authorization check, a sanitizer) replaces it; with `use`, an imported module shadows a host function for the caller.

Precedent: n8n CVE-2026-25049 followed a filter-based block on expression text (NVD text confirms the escape; the regex detail comes from a vendor blog, https://traditional-chinese.opswat.com/blog/cve-2026-25049-expression-sandbox-escape-leading-to-remote-code-execution-in-n8n ). OPA CVE-2022-36085 is rebinding a built-in to get past a check. JSONata CVE-2026-77415 includes overwriting internal functions.

Requirements: "Host and core names are reserved: binding or importing over them is an error. Imported names are qualified. A computed head may only evaluate to a function value already obtained by a static reference; a string is never converted to a function. Static analysis then over-approximates what a program can call."

### T6. Supply chain via URL/relative `use` and the package manager (critical where enabled)

Sketch: a URL's content changes after review; a domain changes owner; a wire program imports attacker code or probes internal hosts; `../` escapes the module root; a module silently gains new capabilities.

Precedent: polyfill.io 2024 (domain sold, malicious script served selectively) https://sansec.io/research/polyfill-supply-chain-attack ; tj-actions CVE-2025-30066 (mutable tags repointed) https://nvd.nist.gov/vuln/detail/CVE-2025-30066 ; LangChain CVE-2024-28088 (`../` in a hub load path escapes the trusted repository, key disclosure or RCE) https://nvd.nist.gov/vuln/detail/CVE-2024-28088 ; Twig CVE-2022-39261 (loader path traversal) https://nvd.nist.gov/vuln/detail/CVE-2022-39261 . Good designs: Go checksum database https://go.dev/blog/module-mirror-launch ; Deno lockfile and `--allow-import` https://docs.deno.com/runtime/packages/supply_chain/ .

Requirements: "Evaluation never fetches. `use` resolves through an application-supplied resolver (as Starlark leaves `load` to the host); the default resolver resolves nothing. Remote modules are fetched by tooling ahead of time, pinned by content hash in a lockfile, verified on load. HTTPS only, no redirects across origins, paths confined to the module root. A module runs with no more than the capabilities the importer grants it. Programs received over the wire cannot import."

### T7. `eval`, macros and compile-to-host (critical if unconstrained)

Sketch: `eval` turns any string/value injection into execution and voids static checks; macros run code at load/validate time, so "just validating" a program executes it; a transpiler to PHP/Python/JS (the README mentions code generation) turns a crafted string into host source.

Precedent: expr-eval CVE-2026-12866 (`toJSFunction` compiles with `new Function`) https://nvd.nist.gov/vuln/detail/CVE-2026-12866 ; Langflow CVE-2025-3248 (a code *validation* endpoint executed input) https://nvd.nist.gov/vuln/detail/CVE-2025-3248 ; LangChain CVE-2023-29374 and CVE-2023-36258 https://nvd.nist.gov/vuln/detail/CVE-2023-29374 ; Jinja CVE-2024-56201 (compiler bug escapes sandbox) https://nvd.nist.gov/vuln/detail/CVE-2024-56201 .

Requirements: "Leave `eval` out of the first version. If added, it is a capability, off by default, runs with a subset of the caller's capabilities and the same remaining budget. Macro expansion is pure, has its own budget, and gets no host functions; validation never calls host functions. Code generation emits program data as data (escaped literals, a fixed runtime library), never splices names or strings into host source."

### T8. LLM-generated programs executed by a service (high)

Sketch: third-party text steers the model into emitting a valid program that uses legitimate capabilities harmfully. Schema validation passes.

Precedent: Vanna CVE-2024-5565; smolagents CVE-2025-5120 and CVE-2025-9959 (restricted in-process Python executor escaped); OWASP LLM05 says treat model output like any user.
https://nvd.nist.gov/vuln/detail/CVE-2024-5565 , https://nvd.nist.gov/vuln/detail/CVE-2025-5120 , https://genai.owasp.org/llmrisk/llm052025-improper-output-handling/

Requirements: "Generated programs run at wire-client trust: smallest capability set, no import or eval, budgets on, effectful calls can require host approval; every host call is auditable." State that the language limits what a program *can* do, not whether it does what was asked.

### T9. Execution resource exhaustion (high: DoS)

Sketch: unbounded recursion; `range` with a huge bound; nested `map` (quadratic or exponential); string/list doubling; deep data walked by recursive built-ins; slow or looping host calls. In Rust a native stack overflow aborts the whole process; it cannot be caught.

Precedent: expr-lang CVE-2025-68156 (recursive built-ins, no depth limit), CVE-2025-29786 (unbounded input to AST). CEL: macros are the only route to exponential behaviour and implementations may limit them; Kubernetes pairs static cost estimates with runtime cost limits. Starlark forbids recursion. Wasmtime: fuel is deterministic but slower; epochs cheaper but non-deterministic.
https://nvd.nist.gov/vuln/detail/CVE-2025-68156 , https://github.com/google/cel-spec/blob/master/doc/langdef.md , https://github.com/kubernetes/enhancements/tree/master/keps/sig-api-machinery/2876-crd-validation-expression-language , https://github.com/bazelbuild/starlark/blob/master/spec.md , https://docs.wasmtime.dev/examples-interrupting-wasm.html

Requirements: "Every execution has finite defaults for steps (with per-element cost for built-ins), call depth, total allocation, collection and string length, output size, host-call count, and a deadline. Cost units are defined in the spec so all implementations reject the same program. `range` is charged by length before allocating. Evaluation and built-ins do not recurse on the native stack beyond the depth limit. Limit errors are not catchable by the program." Cancellation of host calls is the host's job; say so. Consider making recursion opt-in.

### T10. Parse-time resource exhaustion (high: DoS)

Sketch: alias expansion bombs, merge-key chains, self-referencing anchors (PyYAML supports `&A [*A]`), deep nesting, huge documents or numbers.

Precedent: Kubernetes CVE-2019-11253; Symfony YAML CVE-2026-45304 (alias expansion), CVE-2026-109413 (depth limit missed inline collections); js-yaml CVE-2026-53550, -59868, -59869, -73643, -84375 (a configured merge-key limit bypassed); `yaml` CVE-2026-33532 (stack overflow); Python CVE-2020-10735 (huge integer strings); serde_yaml recursion GHSA-39vw-qp34-rmwf; `serde_yml` and `libyml` are flagged unsound and unmaintained (GHSA-hhw4-xg65-fp2x, GHSA-gfxp-f68g-8x78).
https://nvd.nist.gov/vuln/detail/CVE-2019-11253 , https://nvd.nist.gov/vuln/detail/CVE-2026-45304 , https://nvd.nist.gov/vuln/detail/CVE-2026-84375 , https://github.com/advisories/GHSA-hhw4-xg65-fp2x

Requirements: "Normative limits on input bytes, nesting depth, node count, string length and number length, enforced during parsing. Aliases rejected. Wire programs are JSON only; YAML is an authoring format converted ahead of time." The last rule removes most of this class.

### T11. Parser and implementation differentials (high: check bypass)

Sketch: a gateway or validator reads one program and the executor reads another: duplicate keys, integers past 2^53, `NaN`/`Infinity`, lone surrogates, comments/lenient parsers, YAML 1.1 vs 1.2 scalar typing (general knowledge, not verified here), differing truthiness or string comparison across PHP/Python/TS/Rust.

Precedent: CouchDB CVE-2017-12635 (duplicate `roles` keys read differently, admin escalation). RFC 8259 only says names SHOULD be unique and lets implementations limit range and depth. Python keeps the last duplicate and accepts `NaN`/`Infinity` by default.
https://nvd.nist.gov/vuln/detail/CVE-2017-12635 , https://www.rfc-editor.org/rfc/rfc8259.html , https://docs.python.org/3/library/json.html , https://bishopfox.com/blog/json-interoperability-vulnerabilities

Requirements: "Input is I-JSON (RFC 7493): UTF-8, unique keys (reject duplicates), no lone surrogates. Number model is fixed; integers outside ±(2^53−1) are rejected or a defined type; no NaN/Infinity. Coercion, truthiness, equality, ordering, string length and errors are specified. Validate and execute from the same parsed tree. Shared negative conformance tests run against all four implementations." (RFC 7493: https://www.rfc-editor.org/rfc/rfc7493 )

### T12. Regex and other super-linear built-ins (medium)

Precedent: Cloudflare outage 2019 (backtracking regex exhausted CPU; moved to non-backtracking engines) https://blog.cloudflare.com/details-of-the-cloudflare-outage-on-july-2-2019/ ; Symfony YAML CVE-2026-45305 (ReDoS in the parser).
Requirement: "If regex is offered, it uses a linear-time RE2-class dialect common to all implementations (PHP, Python and JS defaults backtrack); every built-in documents its complexity and is charged accordingly."

### T13. Cross-run state and error leakage (medium)

Sketch: a long-lived interpreter keeps bindings, module values or a mutated registry from one request to the next; errors echo parameters or host paths.
Precedent: Twig CVE-2026-133764 shows how implicit conversions in host callbacks slip past sandbox checks https://nvd.nist.gov/vuln/detail/CVE-2026-133764 ; Starlark freezes module values after load (design precedent). CVE-2017-5638 again for evaluation in error paths.
Requirement: "Values are immutable; each execution has its own environment; the registry is read-only once built; errors are structured data with no host internals and are never evaluated."

## What the good systems do

| System | Termination / cost | Authority | Note |
|---|---|---|---|
| CEL | no infinite loops; runtime cost limit, static estimate | side-effect free; host declares functions | macros are the exponential risk |
| Starlark | no recursion or unbounded loops | hermetic by default; host defines loading | finite is not the same as cheap |
| Cedar | terminates for bounded-size policies | no I/O | docs tell users to cap policy length; deep nesting can overflow the stack https://docs.cedarpolicy.com/other/security.html |
| Wasmtime | fuel (deterministic) or epochs (cheap) | imports only | model for budgets |
| OPA | (not researched) | capabilities file, `allow_net` | deny-list `WithUnsafeBuiltins` was bypassed; prefer allow-list |

Also: none of these replaces OS-level isolation. For hostile input, recommend process or container limits and egress control as defence in depth; in-process JS/Python sandboxes have a long escape record (vm2, smolagents, JSONata).

## Feasibility and suggested phasing

- v0 (safe for wire input): JSON only, literals and `quote`, pure core, allow-listed host functions, `map`, bounded `range`, budgets. No `fn` recursion, computed string heads, `use`, `eval`, macros.
- v1: `fn` (recursion bounded by budget), local modules through a host resolver.
- v2, only with the T6/T7 controls: remote modules with lockfile and hashes, macros. `eval` last or never.
- Cost: four implementations means four chances for T1 and T11. A shared adversarial conformance suite is the cheapest control. Deterministic step accounting across four runtimes is the hardest requirement and worth prototyping early.

## Limits of this research

- Fix versions beyond what NVD text states were not checked.
- json-logic implementations: only json-logic-js had an advisory in the queries I ran; absence for PHP/Python/Rust ports is not evidence of safety.
- Starlark load semantics, OPA evaluation limits, YAML 1.1/1.2 differences not verified from primary text.
- RFC 7493, the Cure53 PDF, sansec page and Deno page are cited from search results or prior knowledge and not fetched in full.
