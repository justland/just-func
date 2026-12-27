# JSON-based Lisp for portable logic: conclusion

## Last updated

December 2026

## Question

What prior art, papers and real languages resemble `just-func`, and what feasibility, security and other concerns must such a language address?

## Verdict

Feasible as a small, restricted expression language whose spec and conformance suite lead the code. The full plan (four native interpreters, ratio type, structural types, standard library, package manager, per-package spec packages) is not realistic at one maintainer's scale. "Secure by default" is achievable only if the spec fixes it; it is not true of the design today. No project found covers the whole goal set, but the core is well served by existing tools.

**After the owner's answers and the deep comparisons:** build our own core rather than adopt, since user functions and modules are essential and senders are untrusted. See [comparisons](comparisons/README.md).

## Reference

### Closest existing work

| Project | What it shares | What it lacks |
|---|---|---|
| [datalogic-rs](https://github.com/GoPlasmatic/datalogic-rs) | JSONLogic, one Rust core, PHP/Python/Node/Wasm bindings, budgets (vendor claim) | user functions, modules |
| [JSON-e](https://github.com/json-e/json-e) | JSON/YAML, several implementations, one `specification.yml` | PHP, user modules |
| [CEL](https://github.com/cel-expr/cel-spec) | bounded, optional types, conformance repo, wire AST | JSON source, user functions |
| [MapLibre/Mapbox expressions](https://docs.mapbox.com/style-spec/reference/expressions/) | same array syntax, `let`/`var` | general purpose |
| [miniMAL](https://github.com/kanaka/miniMAL) | real JSON Lisp | sandbox (full host access) |
| [Dhall](https://github.com/dhall-lang/dhall-lang) | standard, test suite, terminating, typed, hashed imports | JSON source, PHP |
| [Extism](https://github.com/extism/extism) | portable sandboxed plugins via Wasm | logic as readable data |

### What the spec must state before a second interpreter

1. Data versus code: how a string literal, a variable and a call differ; a `quote` form; runtime values are never re-evaluated.
2. Name lookup: lexical bindings and an explicit registry only; host and core names reserved; unknown names are hard errors.
3. Capabilities: pure default registry, per-execution allow-list.
4. Budgets: step, depth, memory, output size and time, with cost units, failing identically in every host.
5. Input: JSON only on the wire, I-JSON (RFC 7493), duplicate keys rejected; YAML a restricted authoring subset.
6. Semantics: numbers, division, modulo sign, string units, equality, truthiness, map order, evaluation order, error codes.
7. Language version declared by every program.
8. No `eval`, macros, computed call heads, recursion or remote `use` in the first version.

## Confidence

High on the security and consistency requirements. Medium on the adopt-or-build question. Low on "easy for AI to write".

## Strongest supporting evidence

- [JSONata CVE-2026-77413](https://github.com/advisories/GHSA-8gq3-vp5j-2grp), critical: code execution from a crafted expression.
- [JSONLogic compat tables](https://json-logic.github.io/compat-tables/): implementations of one small JSON language diverge widely.
- Local check: the two existing interpreters already disagree (E1-E4 in evidence.md).

## Strongest contradictory evidence

- JSON-e and CEL show that several implementations held to one spec are maintainable, though by larger efforts.
- datalogic-rs avoids drift with one core, which argues against hand-written interpreters altogether.

## Not supported

- That LLMs write this form well. No controlled study of a language as JSON AST versus textual syntax was found.
- That agreement between implementations proves correctness (Knight and Leveson: independent versions fail in correlated ways).

## Thin evidence

- The niche claim rests on not finding a counterexample.
- No sourced person-time cost for keeping implementations consistent.
- Many papers were checked by abstract or search result only; see notes.

## Check later

- datalogic-rs maturity and its budget claims, on a real use case.
- CEL support on PHP.
- An LLM authoring eval.
