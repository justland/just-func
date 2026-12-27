# miniMAL compared with `just-func` (2026-12-26)

Read-only research. No code was installed or run; behaviour claims come from reading source. "Inferred" marks a conclusion drawn from source that was not executed or confirmed by the project.

Sources, abbreviated below (all under https://github.com/kanaka/miniMAL/blob/gh-pages/):
[README](https://github.com/kanaka/miniMAL/blob/gh-pages/README.md),
[JS](https://github.com/kanaka/miniMAL/blob/gh-pages/js/stepA_miniMAL.js),
[core.json](https://github.com/kanaka/miniMAL/blob/gh-pages/js/core.json),
[Python](https://github.com/kanaka/miniMAL/blob/gh-pages/python/stepA_miniMAL.py),
[CLJS](https://github.com/kanaka/miniMAL/blob/gh-pages/cljs/src/miniMAL/stepA_miniMAL.cljc).

## Verdict

**Ignore as a dependency and as a base. Use as a lesson.** miniMAL is a tiny, pleasant JSON Lisp built for size and host access. It is unsafe by design for untrusted programs, which is one of `just-func`'s stated requirements.

## What exists on each side

- miniMAL: three working interpreters (JavaScript, Python, ClojureScript), a shared step test suite run in CI ([workflow](https://github.com/kanaka/miniMAL/blob/gh-pages/.github/workflows/push.yml)), an npm package and an online REPL ([README](https://github.com/kanaka/miniMAL/blob/gh-pages/README.md)).
- `just-func` today: draft spec with many items marked "proposing" or "in discussion", JSON schemas, spec test files, and partial Python and PHP interpreters that disagree with each other (`../evidence.md` E1-E5). TypeScript and Rust are placeholders ([intro](https://github.com/justland/just-func/blob/main/books/just-func-specification/src/0.0.0-introduction.md)).
- `just-func` planned only: modules, package manager, types, standard library, capability and budget rules, a core redesign.

## Same program

"Total is price times quantity; 10% off above 100; return a label."

miniMAL (checked against source, not run):

```json
["do",
  ["def", "discounted", ["fn", ["t"],
    ["if", ["<", 100, "t"], ["*", "t", 0.9], "t"]]],
  ["def", "label", ["fn", ["price", "qty"],
    ["+", ["`", "total: "], ["discounted", ["*", "price", "qty"]]]]],
  ["label", 30, 4]]
```

`just-func`, from the draft [grammar](https://github.com/justland/just-func/blob/main/books/just-func-specification/src/grammar.md) (illustrative; the draft and the interpreters disagree on string and variable syntax, evidence E2):

```json
["mod",
  ["fn", "discounted", [["t", "number"]],
    ["if", [">", ["t"], 100], ["*", ["t"], 0.9], ["t"]]],
  ["str", "total: ", ["discounted", ["*", ["price"], ["qty"]]]]]
```

## miniMAL in detail

| Aspect | Finding |
|---|---|
| Syntax | An array is a call or special form; a bare string is a **symbol lookup**; a string literal is `["`", "text"]`; object values are evaluated ([JS](https://github.com/kanaka/miniMAL/blob/gh-pages/js/stepA_miniMAL.js)). |
| Data vs code | One quote form. Every other array is code. Macros return code that is evaluated again ([README](https://github.com/kanaka/miniMAL/blob/gh-pages/README.md)). |
| Semantics | Host semantics leak through: truthiness, `===`, `+` as concatenation, `/` ([JS](https://github.com/kanaka/miniMAL/blob/gh-pages/js/stepA_miniMAL.js)). Tail calls are optimised; `def` mutates the current environment. |
| Functions | First-class closures, variadics with `&`, recursion, macros, try/throw ([README](https://github.com/kanaka/miniMAL/blob/gh-pages/README.md)). |
| Modules | None. `slurp`, `read` and `eval` can build a loader; `load` is commented out ([JS](https://github.com/kanaka/miniMAL/blob/gh-pages/js/stepA_miniMAL.js)). |
| Types | Host dynamic types only. |
| Budgets | None found: no step, depth, memory or time limit in any of the three interpreters. |
| Hosts | Node, browser, Python, ClojureScript ([README](https://github.com/kanaka/miniMAL/blob/gh-pages/README.md)). No PHP, Java, C#, Go, Swift or Rust in this repo. |
| Spec | None separate from the implementations. An open issue asks whether a language specification exists under a license ([#37](https://github.com/kanaka/miniMAL/issues/37)). |

### Sandboxing

- **M1.** The default environment exposes `js` (host `eval`), `slurp` (file read), `.` and `.-` (any method and property) ([JS](https://github.com/kanaka/miniMAL/blob/gh-pages/js/stepA_miniMAL.js)). The Python one adds `py` and every Python builtin ([Python](https://github.com/kanaka/miniMAL/blob/gh-pages/python/stepA_miniMAL.py)). The documented library use passes `global` ([README](https://github.com/kanaka/miniMAL/blob/gh-pages/README.md)).
- **M2.** A user asked for side-effect control; the answer was to delete `js` and `eval` from the environment ([#35](https://github.com/kanaka/miniMAL/issues/35)).
- **M3. Inferred, not executed:** that advice is not enough. `.-` reads any property, so the `constructor` of a miniMAL function is the host `Function` constructor. Name lookup also uses `ast in env`, which walks the prototype chain. Treat miniMAL as equivalent to running arbitrary host code.

### Consistency across hosts

A shared test suite in JSON is run against all three. It does not pin semantics. Differences visible in source (inferred):

| Case | JS | Python | CLJS |
|---|---|---|---|
| `/` | float division | `int(a/b)`, truncates | host division |
| `[]` in `if` | true | false | true |
| `+` | two arguments, concatenates strings | two arguments, host `+` | whatever `cljs.core` provides |

### Maintenance, adoption, license, vulnerabilities

- 635 stars, 32 forks, 2 open issues; last push 2024-08-15; mostly one contributor ([repo](https://github.com/kanaka/miniMAL), [contributors](https://github.com/kanaka/miniMAL/graphs/contributors); counts read from the GitHub API on 2026-12-26).
- npm `minimal-lisp` 1.2.2, 1,134 downloads in the month to 2026-12-25 ([npm](https://www.npmjs.com/package/minimal-lisp), [downloads](https://api.npmjs.org/downloads/point/last-month/minimal-lisp)).
- MPL-2.0 ([LICENSE](https://github.com/kanaka/miniMAL/blob/gh-pages/LICENSE)). `just-func` is MIT.
- No advisory in the GitHub advisory database for `minimal-lisp` and no repository advisory ([search](https://github.com/advisories?query=minimal-lisp)). This reflects no report, not safety.

## miniMAL's strengths over `just-func`

- **S1.** It works today, in three hosts, with tests; `just-func` does not yet have one complete interpreter.
- **S2.** The whole language fits on one page: a handful of forms (`def`, `~`, `` ` ``, `.`, `.-`, `try`, `fn`, `let`, `do`, `if`).
- **S3.** The data and code rule is unambiguous and the same in every interpreter.
- **S4.** Closures, recursion, macros and tail calls are implemented, not proposed.
- **S5.** A small interpreter is cheap to port and audit.

## miniMAL's weaknesses

- **W1.** No sandbox and no budgets (M1-M3).
- **W2.** No spec; semantics are whatever each host does.
- **W3.** No types, modules or error codes.
- **W4.** Quoting every string literal is noisy for configuration and rules.
- **W5.** Low activity and adoption.

## `just-func` against it

Strengths (all but P1 are intent):

- **P1.** A written spec effort and JSON schemas separate from any interpreter, with spec test files and a common error shape ([interop spec](https://github.com/justland/just-func/blob/main/books/just-func-specification/src/interop-specification.md)).
- **P2.** Goals of secure by default, host independence, standard packages and optional structural types ([design goals](https://github.com/justland/just-func/blob/main/books/just-func-specification/src/1.2.0-design-goals.md)).
- **P3.** User functions and modules as first-class requirements (`../topic.md`).

Weaknesses:

- **N1.** Mostly unbuilt; existing interpreters diverge (E1-E4).
- **N2.** Security is a goal, not a property: the PHP interpreter runs a plain data object as code (E5, read only), and the schema accepts `["system","rm"]` as a variable assignment (E4).
- **N3.** Much larger scope, so a much larger conformance and audit cost.

## What to borrow

- **B1.** The single quote form and the rule that lookup and literal never look alike.
- **B2.** The step-by-step interpreter structure ([README](https://github.com/kanaka/miniMAL/blob/gh-pages/README.md)) as a porting guide: each host builds the same stages and runs the same tests.
- **B3.** Do **not** borrow: host interop operators, host-object environments, macros that re-evaluate runtime values, or host-defined `/`, `+` and truthiness.
- **B4.** Negative tests for every host: `constructor`, `__proto__`, `__class__`, and unknown names must fail identically.
