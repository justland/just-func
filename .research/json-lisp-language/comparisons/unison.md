# `just-func` compared with Unison

Checked 2026-12-26. Read-only: docs, source and issues. Nothing was installed or run. "(inference)" marks my reasoning; "(unverified)" marks a claim I did not confirm at a source.

## Verdict

- **Do not adopt Unison.** It fails the host requirement: there is no way to embed it in the popular server or client languages.
- **Do not build on it.** Its runtime is a Haskell application.
- **Borrow content addressing for modules**, and effects declared as capabilities.

## What it is

A statically typed functional language with type inference and an effect system ("abilities"). Each definition is identified by a hash of its syntax tree, and code is stored as a syntax tree in a database, not as text files ([README](https://github.com/unisonweb/unison)).

## Authoring and shipping

Authors write ordinary text, which the codebase manager (UCM) type-checks and stores ([README](https://github.com/unisonweb/unison)):

```haskell
factorial : Nat -> Nat
factorial n = product (range 1 (n + 1))
```

- The hash is 512-bit SHA-3 over the syntax tree; names are separate metadata and dependencies are referred to by hash ([the big idea](https://www.unison-lang.org/docs/the-big-idea/)).
- Libraries are published on [Unison Share](https://share.unison-lang.org/).
- A program can be compiled to a portable `.uc` bytecode file and run with `ucm run.compiled` ([running programs](https://www.unison-lang.org/docs/usage-topics/running-programs/)).
- Code can move between running programs: built-ins serialize, validate and load `Code` and `Value` ([Builtin.hs](https://github.com/unisonweb/unison/blob/trunk/parser-typechecker/src/Unison/Builtin.hs)).
- [Unison Cloud](https://www.unison.cloud/) deploys services by function call. It is now MIT open source ([announcement](https://www.unison-lang.org/blog/unison-cloud-open-source/)).

The same logic in `just-func` would be a JSON value such as `["*", ["n"], ["factorial", ["-", ["n"], 1]]]` inside a function definition. Recursion is a separate question: the earlier research advises leaving it out of the first version ([conclusion.md](../conclusion.md)).

## Sandboxing and budgets for untrusted code

**Unison has effect tracking and a restricted runtime mode, but no budget for untrusted programs.**

- Abilities appear in function types, so a function cannot silently perform an effect ([using abilities](https://www.unison-lang.org/docs/fundamentals/abilities/using-abilities-pt1/)). The host chooses the handlers.
- The interpreter has a `sandboxed` mode that refuses operations such as `load`, `cache`, `fork`, `atomically` and FFI callbacks ([Machine.hs](https://github.com/unisonweb/unison/blob/trunk/unison-runtime/src/Unison/Runtime/Machine.hs)). Code can ask whether a value uses only allowed links (`validateSandboxed`, `sandboxLinks`; [Builtin.hs](https://github.com/unisonweb/unison/blob/trunk/parser-typechecker/src/Unison/Builtin.hs)).
- UCM creates a second, sandboxed runtime beside the normal one ([Main.hs](https://github.com/unisonweb/unison/blob/trunk/unison-cli/src/Unison/Main.hs)). I infer it evaluates documentation (unverified).
- I found **no** step, memory, depth or output limit for evaluating code. Searching docs and issue titles is not proof of absence.
- `Value.load` is **unsafe by design**: the runtime keeps no types, so a loaded value can be treated as any type ([#3077](https://github.com/unisonweb/unison/issues/3077), maintainer answer). Receiving code from an untrusted party is therefore not safe by type checking alone (inference).
- An old transcript records that the IO restriction did not apply to `test>` watch expressions when using `coerceAbilities` ([transcript](https://github.com/unisonweb/unison/blob/trunk/unison-src/transcripts/idempotent/name-test-sandbox-violators.md)). Treat it as a sign the sandbox is not designed as a hostile boundary (inference).

The design assumes code moving between nodes you control, not programs from strangers (inference).

## Functions, modules and types

| | Unison | `just-func` today |
|---|---|---|
| Functions | first-class, with recursion and pattern matching ([README](https://github.com/unisonweb/unison)) | planned; `fn` and `lambda` are in the draft [grammar](https://github.com/justland/just-func/blob/main/books/just-func-specification/src/grammar.md) |
| Modules | namespaces and projects; dependencies pinned by hash, so no version conflicts ([the big idea](https://www.unison-lang.org/docs/the-big-idea/)) | planned ([design choices](https://github.com/justland/just-func/blob/main/books/just-func-specification/src/1.3.0-design-choices.md), stage 0) |
| Types | static, inferred, algebraic data, abilities, records ([2.0.0 release](https://github.com/unisonweb/unison/releases)) | dynamic; structural types undefined ([design goals](https://github.com/justland/just-func/blob/main/books/just-func-specification/src/1.2.0-design-goals.md)) |

Unison has no type classes yet, and its FFI is young ([FAQ](https://www.unison-lang.org/docs/usage-topics/general-faqs/); the 2.0 release added FFI callbacks).

## Host languages

**Only Unison's own runtime.**

- Releases ship `ucm` binaries for Linux x64 and arm64, macOS x64 and arm64, and Windows x64 ([releases](https://github.com/unisonweb/unison/releases/latest)).
- I found no embedding library for Rust, JavaScript, Python, Java, .NET, Go, PHP or Ruby, no browser target and no mobile target. A front-end proposal was closed for inactivity ([#1783](https://github.com/unisonweb/unison/issues/1783)).
- Other languages talk to Unison over the network ([FAQ](https://www.unison-lang.org/docs/usage-topics/general-faqs/)).

## How consistency is achieved

One implementation, plus content addressing: the same hash means the same code and dependencies. There is one runtime with two engines, an interpreter and an opt-in LLVM JIT. The release notes say the JIT changes no language semantics ([2.0.0](https://github.com/unisonweb/unison/releases)).

A hash pins code, **not behaviour**: a different runtime version or a runtime bug can still change results (inference). The 2.0.0 notes list two fixed JIT memory bugs.

## Maintenance, adoption, license

- 6,852 stars; about 1,267 commits from June to December 2026; release 2.0.2 on 2026-11-22 ([repo](https://github.com/unisonweb/unison)). 1.0.0 was released 2025-11-25.
- Built by Unison Computing, a public benefit corporation ([about](https://www.unison-lang.org/unison-computing/)). It raised seed funding and has since opened a consulting group, aiming to be cash-flow positive ([announcement](https://www.unison-lang.org/blog/consulting/)). Long-term funding is a risk (inference).
- Adoption is niche (inference from the above).
- License: MIT ([LICENSE](https://github.com/unisonweb/unison/blob/trunk/LICENSE)). Unison Cloud hosting has paid tiers ([pricing](https://www.unison.cloud/pricing/)).

## Known vulnerabilities

- [No published GitHub security advisories](https://github.com/unisonweb/unison/security/advisories). I found no CVE for the language (unverified beyond that page). The many "Unison" CVE search results concern unrelated products.
- No advisories does not mean the sandbox was reviewed.

## Strengths and weaknesses

### Unison strengths over `just-func`

- A working, typed, actively developed language with tooling, a package host and tests.
- Content-addressed modules: exact dependency pinning, renaming without breakage, cached results for deterministic tests.
- Effects are visible in types.
- Code can be sent to another node with its dependencies resolved by hash.

### Unison weaknesses for this use

- No embedding in the target hosts, no browser, no mobile.
- No resource budgets; `Value.load` is not type safe.
- Code is not plain data a host application can read; the serialized form is a Unison byte format.
- A large language to learn: abilities, static types, a codebase manager instead of files. This conflicts with `just-func`'s "easy to learn" goal ([design goals](https://github.com/justland/just-func/blob/main/books/just-func-specification/src/1.2.0-design-goals.md)).

### `just-func` strengths against Unison

Mostly **design intent**.

- JSON programs that any language can build, store, inspect and send.
- Meant to be interpreted inside the host application.
- Small enough to restrict: no I/O by default, allow-listed functions, budgets (recommended, not yet specified).

### `just-func` weaknesses against Unison

- **Mostly unbuilt**: draft specs, a schema, spec test files and a TypeScript validator. No conforming interpreter, type system, module system or package manager.
- Existing Python and PHP interpreters disagree ([evidence.md](../evidence.md)).
- No effect or type system, so nothing is checked before a program runs.
- One maintainer against a funded team.

## What to borrow

- **R1. Hash modules by their canonical syntax tree.** JSON makes this cheap: canonicalise with [RFC 8785](https://www.rfc-editor.org/rfc/rfc8785), then SHA-256. Import by hash, keep names as metadata. This avoids remote `use` risk and version conflicts.
- **R2. Normalise before hashing** only if renaming a parameter should not change the hash (Unison replaces argument names by position). For a first version, hash the canonical JSON as is (recommendation).
- **R3. Declare effects per module.** A module lists the host functions it needs; the host grants them per execution. This gets the useful part of abilities without an effect type system.
- **R4. Never load runtime values as code.** `Value.load` shows the cost. This matches "runtime values are never re-evaluated" in [conclusion.md](../conclusion.md).
- **R5. Cache results of pure calls by (code hash, input hash)** once the language is deterministic.
- **R6. Sandbox at registration, not by flag.** Start the evaluator with only pure functions present, so there is nothing to refuse later (inference from Unison's many `sandboxed` checks).

## How a `just-func` core could ship as Wasm

Unison offers no route here: its runtime is Haskell and its JIT uses LLVM. See [wasm-extism.md](./wasm-extism.md), recommendation R1.

## Adopt, build on, or ignore

**Ignore as a dependency. Keep as a design reference** for modules (R1) and capabilities (R3).
