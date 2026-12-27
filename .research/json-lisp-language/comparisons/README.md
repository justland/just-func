# Comparisons: strengths and weaknesses

December 2026. "Us" is `just-func`. Most of our strengths are design intent: nothing below was built at the time of writing, and the two existing interpreters disagree (../evidence.md). Detail, sources and verification marks are in each report.

| Work | Their strengths | Their weaknesses | Our edge | Call |
|---|---|---|---|---|
| [JSONLogic, datalogic-rs](jsonlogic-datalogic.md) | shipped; one Rust core in eight hosts; deterministic operation budget | no user functions, `let` or modules; budget off by default; coercion | functions and modules (planned) | borrow budget, static check, fuzzing |
| [JSON-e](json-e.md) | one 1,184-case spec file for four in-repo languages; data is literal by default; terminates | no user functions or modules; no limits; no PHP | whole program as JSON AST; functions, modules | borrow the test file as spec |
| [CEL](cel.md) | written semantics; termination; conformance suite; type checker; wide hosts | no user functions or modules; no standard cost unit; source not JSON | JSON programs; functions, modules | copy value, error and conformance rules |
| [JSONata](jsonata.md) | mature, heavily used; strong querying; shared test suite | programs are strings; no modules; many code-execution advisories | programs as data | borrow test format, advisories as red-team cases |
| [Starlark](starlark.md) | functions, modules, hermetic, terminating today | own syntax; no PHP; no portable budget | JSON source, portable limits (planned) | build on its semantics; adopt only if JSON and PHP can be dropped |
| [Dhall](dhall.md) | standard with tests; typed; total; hash-pinned imports | own syntax; no division or string equality; no maintained JS or PHP | JSON source, broader hosts | borrow standard layout and pinned imports |
| [miniMAL](minimal.md) | tiny working JSON Lisp with quote, closures, macros | full host access; no spec, modules, types or budgets | safety (planned) | keep as a lesson |
| [MapLibre, Mapbox](maplibre-expressions.md) | same array syntax; clear `literal`; static types; large deployment | no user functions or modules; silent error fallback; web/native drift | general purpose, functions, modules | borrow `literal` rule and fixtures |
| [Extism, component model](wasm-extism.md) | real isolation; one artifact everywhere; SDKs | logic is an opaque binary; PHP needs more work | readable logic, no build step | ship our core as Wasm |
| [Unison](unison.md) | code shipped by content hash; per-module abilities | no embedding, browser or mobile; no budgets found | embeddable (planned) | borrow hashed modules, declared capabilities |

## Across all of them

- None meets all three owner requirements: user functions and modules, untrusted senders, popular server and client hosts plus Rust.
- Build, borrowing from the above. A single Rust core compiled natively and to Wasm, counting budgets inside the core, is the leading shape.
- Q4 answered: PHP is second phase. Whether its package may depend on a native library is decided then.
