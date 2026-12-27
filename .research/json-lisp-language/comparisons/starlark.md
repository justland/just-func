# Starlark compared with `just-func`

Researched 2026-12-26 by reading specs, docs, source and issues. No code was installed or run.
Marks: **[V]** read at the cited source; **[U]** unverified (from a README claim, a registry listing, or background knowledge); **[I]** my inference.

## Verdict

**Do not adopt as the language if JSON-as-source and PHP are firm. Do build on its semantics.** If the owner would accept a Python-like text syntax, Starlark already does most of what `just-func` plans (functions, modules, hermetic, finite, three mature interpreters) and adopting it beats building. The gaps that remain are real: programs are text, there is no PHP host, no shared resource budget, and no interpreter claims to hold up against hostile code on its own.

## What exists today

| | Starlark | `just-func` |
|---|---|---|
| Spec | [One long spec](https://github.com/bazelbuild/starlark/blob/master/spec.md) [V] | [Partial book](../../../books/just-func-specification/src/grammar.md): several sections empty or "to discuss" [V] |
| Interpreters | Go, Rust, Java, mature [V] | Python and PHP marked "in progress", TypeScript and Rust "not started" ([intro](../../../books/just-func-specification/src/0.0.0-introduction.md)); the two that exist disagree ([evidence E1-E5](../evidence.md)) [V] |
| Conformance | Small shared suite | JSON Schema plus schema specs; no cross-host evaluation suite [I] |
| Module system | `load` | Planned (`mod`/`use`), undesigned |
| Types | None in the standard | Planned, syntax undefined |
| Security model | Specified hermeticity | "secure by default" is a stated goal only |

## Syntax: the same program

Order total in cents, 500 off from 10000.

Starlark:

```python
def line_total(item):
    return item["price"] * item["qty"]

def order_total(items):
    total = 0
    for item in items:
        total += line_total(item)
    if total >= 10000:
        total -= 500
    return total
```

`just-func`, **illustrative only and not runnable**: `reduce`, field access and the `let` form are not specified yet ([grammar](../../../books/just-func-specification/src/grammar.md)).

```json
["mod",
  ["fn", "line-total", [["item", "object"]],
    ["*", ["item/price"], ["item/qty"]]],
  ["fn", "order-total", [["items", "list"]],
    ["let", [["total", ["reduce", ["items"],
                 ["fn", [["sum", "number"], ["item", "object"]],
                   ["+", ["sum"], ["line-total", ["item"]]]], 0]]],
      ["if", [">=", ["total"], 10000], ["-", ["total"], 500], ["total"]]]]]
```

## Data and code

- Starlark: source is text whose syntax is a strict subset of Python's ([spec, lexical elements](https://github.com/bazelbuild/starlark/blob/master/spec.md#lexical-elements)) [V]. The spec has no serialized program form. Data enters as host values, never as code, so data cannot become code by accident. [I]
- `just-func`: programs are JSON, and every array is code ([grammar](../../../books/just-func-specification/src/grammar.md)). Programs are easy to store, send, generate and schema-check; the cost is that the data/code boundary must be specified, and today it is not (E2, E5 in [evidence](../evidence.md)).

## Semantics

- Untyped, dynamic, first-class functions, lexical scope; "no user-defined types, no inheritance, no reflection, no exceptions" ([overview](https://github.com/bazelbuild/starlark/blob/master/spec.md#overview)) [V].
- Integers are arbitrary precision; `//` and `%` are floored; `/` returns an IEEE double; division by zero is an error ([integers](https://github.com/bazelbuild/starlark/blob/master/spec.md#integers), [floats](https://github.com/bazelbuild/starlark/blob/master/spec.md#floating-point-numbers)) [V].
- **String units differ by host, by design:** 8-bit elements in Go and Rust, 16-bit in Java, so `len` can differ ([strings](https://github.com/bazelbuild/starlark/blob/master/spec.md#strings)) [V].
- Dicts iterate in insertion order ([dictionaries](https://github.com/bazelbuild/starlark/blob/master/spec.md#dictionaries)) [V].
- No recursion and no unbounded loops, so programs are not Turing-complete; an implementation may let the host switch recursion on ([functions](https://github.com/bazelbuild/starlark/blob/master/spec.md#functions)) [V].
- Values are mutable until frozen at the end of module execution ([freezing](https://github.com/bazelbuild/starlark/blob/master/spec.md#freezing-a-value)) [V].
- No error handling inside the language ([module execution](https://github.com/bazelbuild/starlark/blob/master/spec.md#module-execution)) [V].

## Functions and modules

- `def` and `lambda`, closures, defaults, keyword arguments, `*args`, `**kwargs` ([functions](https://github.com/bazelbuild/starlark/blob/master/spec.md#functions)) [V].
- `load("mod", "name")`: the module string is interpreted **by the host application**, names starting with `_` are not exported, `load` inside a function is an error ([load](https://github.com/bazelbuild/starlark/blob/master/spec.md#load-statements)) [V].
- No package manager in the language or spec [I]. Bazel has its own module system, outside Starlark [U].

## Types

None in the standard. starlark-rust adds optional runtime-checked annotations and calls the extension "highly experimental" ([types](https://github.com/meta/starlark-rust/blob/main/docs/types.md)) [V]. Code using it is not portable to the other implementations. [I]

## Sandboxing and budgets

The language is hermetic: the README says execution cannot reach the file system, network or clock and "It is safe to execute untrusted code" ([README](https://github.com/bazelbuild/starlark#design-principles)) [V]. That claim is disputed in an open issue ([starlark#249](https://github.com/bazelbuild/starlark/issues/249)) [V], and the implementations say otherwise:

- **starlark-go:** "It is trivial for a Starlark program to consume all available time and memory"; "There is no way to bound the memory used"; for denial of service use a separate process with OS limits ([README](https://github.com/google/starlark-go#bounding-time-memory-and-other-resources)) [V]. It offers `SetMaxExecutionSteps` (a step may be arbitrarily expensive) and `Cancel` [V].
- **starlark-rust:** `set_max_tick_count`, `set_max_heap_size`, `set_max_callstack_size`, cancellation. The doc comments say the library "should in general not be considered secure against truly malicious code" and both limits are best-effort ([evaluator.rs](https://github.com/meta/starlark-rust/blob/main/starlark/src/eval/runtime/evaluator.rs)) [V].
- **Java:** `setMaxExecutionSteps` ([StarlarkThread.java](https://github.com/bazelbuild/bazel/blob/master/src/main/java/net/starlark/java/eval/StarlarkThread.java)) [V].
- A tick in Rust is "one function call or one loop backedge"; Go counts abstract steps of its own. So **the same budget does not fail at the same point in two hosts** [I].

Whatever the host registers (functions, objects, a loader) is the real capability surface ([starlark-go#498](https://github.com/google/starlark-go/issues/498)) [V].

## Hosts and consistency

| Host | Support |
|---|---|
| Go | [starlark-go](https://github.com/google/starlark-go) [V] |
| Rust | [starlark-rust](https://github.com/meta/starlark-rust) [V] |
| Java | [inside Bazel](https://github.com/bazelbuild/bazel/tree/master/src/main/java/net/starlark/java); "may not be suitable for use in other applications" ([awesome-starlark](https://github.com/laurentlb/awesome-starlark)) [V] |
| Python | bindings [starlark-pyo3](https://pypi.org/project/starlark-pyo3/) (release 2026-10) [V]; a small AI-ported [starlark-python](https://github.com/dbohdan/starlark-python) [U] |
| JavaScript/browser | no first-party package; old Wasm builds ([starlark-wasm](https://www.npmjs.com/package/starlark-wasm), 2024) and a stale [starlark-ts](https://github.com/Hanaasagi/starlark-ts) (2023) [V]; Rust Wasm question in [starlark-rust#109](https://github.com/meta/starlark-rust/issues/109) |
| C#, C++ | young one-person projects: [SharpStarlark](https://github.com/bamanow/SharpStarlark), [starlark-cpp](https://github.com/lgalfaso/starlark-cpp) [V stars 1-2] |
| PHP, Swift, Dart | none found (awesome-starlark and GitHub search; not proof of absence) |

Consistency:

- A [shared test suite](https://github.com/bazelbuild/starlark/tree/master/test_suite) with per-implementation expected error messages (`### go:` / `### java:`, [runner](https://github.com/bazelbuild/starlark/blob/master/test_suite/starlark_test.py)). It is small (about 11 to 21 files per directory) [V].
- **Go and Rust conformance runs were disabled in CI in March 2025** ([starlark#306](https://github.com/bazelbuild/starlark/pull/306)); the follow-up [#305](https://github.com/bazelbuild/starlark/issues/305) is still open [V].
- Known divergence: the Go spec keeps a [list of dialect differences](https://github.com/google/starlark-go/blob/master/doc/spec.md#dialect-differences) ([starlark#20](https://github.com/bazelbuild/starlark/issues/20), open since 2018); `strip` differs between Go and Java ([starlark#331](https://github.com/bazelbuild/starlark/issues/331)); starlark-rust has "plenty of extensions" including recursion and top-level `for`, and lacked some spec features ([README](https://github.com/meta/starlark-rust#compatibility)) [V].
- Lesson: even with well-funded teams, one spec plus a thin suite did not give identical behavior. [I]

## Maintenance, adoption, license

| Repo | Stars | Last push | License |
|---|---|---|---|
| [bazelbuild/starlark](https://github.com/bazelbuild/starlark) | 3,166 | 2026-12-18 | Apache-2.0 |
| [google/starlark-go](https://github.com/google/starlark-go) | 2,814 | 2026-12-21 | BSD-3-Clause |
| [meta/starlark-rust](https://github.com/meta/starlark-rust) | 1,074 | 2026-12-25 | Apache-2.0 |

[V, GitHub API 2026-12-26]. The `starlark` crate has about 9.0M downloads, 3.1M recent, version 0.14.3 ([crates.io](https://crates.io/crates/starlark)) [V]. Users include Bazel, Buck2, Tilt, Drone, Copybara ([list](https://github.com/laurentlb/awesome-starlark#users)) [U, self-reported]. starlark-rust does not aim for API stability; starlark-go reserves the right to break ([Rust](https://github.com/meta/starlark-rust#features), [Go](https://github.com/google/starlark-go#stability)) [V].

## Known vulnerabilities

**No CVE or GHSA id found** for Starlark: NVD keyword search for `starlark` and `skylark` returned 0 ([NVD](https://nvd.nist.gov/vuln/search)), and [OSV](https://osv.dev/list?q=starlark) / [GitHub advisories](https://github.com/advisories?query=starlark) queries for `go.starlark.net` and the `starlark` crate returned nothing [V, 2026-12-26]. Absence of ids is not absence of bugs. Open crash reports reachable from a script:

- [starlark-rust#289](https://github.com/meta/starlark-rust/issues/289): `str()`/`repr()` of a deeply nested value overflows the stack and aborts the host process [V].
- [starlark-rust#66](https://github.com/meta/starlark-rust/issues/66): parser stack overflow on chained unary operators (open) [V].
- [starlark-go#168](https://github.com/google/starlark-go/issues/168): panic from nested slicing of `range` (open since 2019; not rechecked against current code) [U].

## Strengths over `just-func`

- S1. Exists, specified, and used at large scale.
- S2. Familiar Python syntax for people and, very likely, for LLMs [I].
- S3. Termination by construction: no recursion, no `while`, no `eval`, no macros. `just-func` plans `eval` and `lambda` without a termination argument.
- S4. Hermetic by specification; loading is wholly the host's decision.
- S5. Freezing gives immutable shared modules and safe parallel loading.
- S6. Settled answers for numbers, ordering, errors and names.
- S7. Tooling: formatter and linter ([buildtools](https://github.com/bazelbuild/buildtools)), LSP and debugger ([starlark-rust](https://github.com/meta/starlark-rust#features), [starpls](https://github.com/withered-magic/starpls)) [V].

## Weaknesses against `just-func`'s goals

- W1. Text source: needs a parser in every host; other systems cannot generate, rewrite or validate programs with ordinary JSON tools.
- W2. No PHP, and weak JavaScript/browser story.
- W3. Implementations differ (string units, extensions, step counting).
- W4. No portable resource budget and no portable memory limit.
- W5. No types in the standard.
- W6. No package format, versioning or content pinning; `load` is host-defined, so module portability is not given.
- W7. No in-program language version declaration [I].

## `just-func` strengths and weaknesses against it

Strengths (mostly **design intent**, not built):

- J1. JSON/YAML source: homoiconic, transportable, schema-checkable. This is the one advantage that exists today, as a [schema](../../../schema/draft-07/schema.jsonc) (with bugs, E4).
- J2. Can still define one budget, one error model and one string unit for all hosts before the second interpreter is written.
- J3. A small core is feasible to port to PHP and others.
- J4. Optional structural types and packages with spec tests (planned).

Weaknesses:

- K1. Unbuilt: no complete spec, no conforming interpreter.
- K2. Existing interpreters disagree on basic results (E1-E3) and one may execute data (E5).
- K3. Verbose and error-prone to hand-write; `["name"]` is both variable read and zero-argument call.
- K4. One maintainer against implementations from Bazel and Meta developers.
- K5. LLM authoring ability is unmeasured.

## What to borrow

- B1. Write "deterministic" and "hermetic" into the spec as normative rules.
- B2. No recursion and no unbounded loops in version 1; iterate only over finite values.
- B3. Host-resolved imports with no default loader; `_` private names.
- B4. Freeze module values after loading (or simply have no mutation).
- B5. Separate "finite" from "cheap": specify step, memory, size and depth costs, which Starlark did not; guard recursion in parse, print, compare and serialize (rust#289, #66).
- B6. One conformance suite that every interpreter must pass in its own CI, checking error **codes**, not messages.
- B7. Its built-in names and semantics (`len`, `range`, `sorted`, `//`, `%`) as the starting standard library.

## Recommendation

- R1. **Adopt** Starlark if the owner would trade JSON source for maturity and can drop or bridge PHP. Untrusted programs still need a sandboxed process with OS limits.
- R2. Otherwise **build on its semantics, not its code**: treat `just-func` as a JSON spelling of a Starlark-like core plus defined budgets.
- R3. Do not ignore it. A prototype worth considering: a `just-func` JSON to Starlark translator would give Go, Rust and Java evaluation early. [I] It would not give identical budgets or string behavior.
