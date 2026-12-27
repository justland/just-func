# `just-func` compared with Extism and the WebAssembly component model

Checked 2026-12-26. Read-only: docs, source and issues. Nothing was installed or run. "(inference)" marks my reasoning; "(unverified)" marks a claim I did not confirm at a source.

## Verdict

- **Do not replace `just-func` with them.** They ship compiled code written in another language. `just-func`'s goal is logic as readable data that a service or an AI writes and sends ([language goals](https://github.com/justland/just-func/blob/main/books/just-func-specification/src/1.1.0-language-goals.md)).
- **Do build on Wasm, as a delivery route for one `just-func` core** (recommendation R1). That answers the drift problem more cheaply than four hand-written interpreters.
- **Ignore the component model for the first version.** Keep the core's API shaped so a WIT interface can be added later.

## What each one is

- **Core Wasm**: a sandboxed binary format. A module reaches the outside only through functions the host imports into it ([Extism plug-in concept](https://extism.org/docs/concepts/plug-in)).
- **Extism**: a framework over Wasm runtimes. Host SDKs load a `.wasm` plug-in; guest kits (PDKs) compile Rust, JS, Go, C#, F#, C, Haskell, Zig, AssemblyScript and others into one ([README](https://github.com/extism/extism)).
- **Component model**: a W3C Community Group layer adding typed interfaces (WIT), composition and capability-safe linking over core Wasm ([repo](https://github.com/WebAssembly/component-model), [goals](https://github.com/WebAssembly/component-model/blob/main/design/high-level/Goals.md)). WASI is the system API built on it ([FAQ](https://github.com/WebAssembly/component-model/blob/main/design/high-level/FAQ.md)).

## Authoring and shipping

Extism guest, in Rust ([quickstart](https://extism.org/docs/quickstart/plugin-quickstart)):

```rust
use extism_pdk::*;

#[plugin_fn]
pub fn greet(name: String) -> FnResult<String> {
    Ok(format!("Hello, {}!", name))
}
```

The author runs `cargo build --target wasm32-unknown-unknown` and ships the binary. The host loads it from a manifest that names the file, bytes or URL, with an optional SHA-256 ([manifest](https://extism.org/docs/concepts/manifest)), then calls `greet`.

The component model adds a declared interface ([WIT](https://github.com/WebAssembly/component-model/blob/main/design/mvp/WIT.md)):

```wit
package example:greet@0.1.0;
world greeter {
  export greet: func(name: string) -> string;
}
```

The same logic in `just-func`, using the README's form ([README](https://github.com/justland/just-func)), needs no build step:

```json
["str", "Hello, ", ["name"]]
```

## Sandboxing and budgets for untrusted code

**Strong isolation is the main thing they offer.**

- Extism manifest limits: maximum memory pages, HTTP response bytes, variable bytes, `allowed_hosts` (empty means none), `allowed_paths` for WASI, and `timeout_ms` ([manifest source](https://github.com/extism/extism/blob/main/manifest/src/lib.rs)).
- The Rust runtime implements the timeout with epoch interruption and offers an optional fuel limit ([plugin.rs](https://github.com/extism/extism/blob/main/runtime/src/plugin.rs)).
- Limits are **not uniform across hosts**. The JS SDK rejects `timeoutMs` unless the plug-in runs in a worker, `allowedHosts` needs one too, and `runInWorker` is marked experimental ([mod.ts](https://github.com/extism/js-sdk/blob/main/src/mod.ts), [interfaces.ts](https://github.com/extism/js-sdk/blob/main/src/interfaces.ts)). I found no fuel option in the JS options or the Go SDK ([go-sdk](https://github.com/extism/go-sdk/blob/main/extism.go)). The Go SDK uses a context deadline instead.
- Wasmtime fuel is deterministic; epochs are not ([interrupting Wasm](https://github.com/bytecodealliance/wasmtime/blob/main/docs/examples-interrupting-wasm.md)). So Extism's `timeout_ms` cannot fail identically across machines (inference).
- Fuel counts are engine-specific, so a budget set in one runtime does not transfer to a browser engine or another runtime (inference).
- WASI and host functions widen the sandbox to whatever the host grants. Extism's HTTP allow-list matches the host name with a glob pattern ([pdk.rs](https://github.com/extism/extism/blob/main/runtime/src/pdk.rs)).

**Isolation is not the same as a safe host.** Wasmtime published many advisories in late 2026 (next section).

## Known vulnerabilities

### Wasmtime, the engine under the Extism Rust runtime

Severities are from [Wasmtime's advisories](https://github.com/bytecodealliance/wasmtime/security/advisories).

| ID | Severity | Summary |
|---|---|---|
| [CVE-2026-147386](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-wpp4-fx5c-2pjv) | critical | Cranelift jump offsets overflow |
| [CVE-2026-147383](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-grwg-pjfq-cww7) | critical | Cranelift spill-slot offsets wrap |
| [GHSA-pv4f-cfmc-gph7](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-pv4f-cfmc-gph7) | high | run time superlinear in fuel used |
| [GHSA-2w65-gj86-pqc2](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-2w65-gj86-pqc2) | high | bulk memory operations lack Spectre guards |
| [GHSA-f2pq-268w-886c](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-f2pq-268w-886c) | high | WASI filesystem escape on Windows |
| [GHSA-pjcp-54pf-p75p](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-pjcp-54pf-p75p) | high | Winch compiler can let a guest corrupt host memory |

The two CVE ids also resolve as published records at [cveawg.mitre.org](https://cveawg.mitre.org/api/cve/CVE-2026-147386) ([second](https://cveawg.mitre.org/api/cve/CVE-2026-147383)).

Extism 1.42.0 requires wasmtime `50.0.4` ([Cargo.toml](https://github.com/extism/extism/blob/main/runtime/Cargo.toml)), which has the fixes for the first four. The Winch fix is in 50.0.5. Extism does not appear to select Winch (inference from plugin.rs).

The fuel amplification advisory matters here: **a fuel number alone did not bound CPU time.**

### Extism itself

- [No published GitHub advisories](https://github.com/extism/extism/security/advisories), and OSV returned nothing for the `extism` crate or `@extism/extism`.
- Open, unconfirmed reports: an HTTP allow-list bypass ([#923](https://github.com/extism/extism/issues/923)) and a plug-in output that crashes a Rust host ([#922](https://github.com/extism/extism/issues/922)). Both reporters say private vulnerability reporting is off and there is no `SECURITY.md`. A maintainer answered that a PR is welcome.
- Open memory leak on repeated plug-in creation ([#890](https://github.com/extism/extism/issues/890)).

## Functions, modules and types

| | Extism | Component model | `just-func` today |
|---|---|---|---|
| User functions | whatever the guest language has | same | planned; `fn` and `lambda` are in the draft [grammar](https://github.com/justland/just-func/blob/main/books/just-func-specification/src/grammar.md) |
| Modules | guest language; a manifest can list several Wasm modules | components compose through typed imports and exports ([use cases](https://github.com/WebAssembly/component-model/blob/main/design/high-level/UseCases.md)) | planned ([design choices](https://github.com/justland/just-func/blob/main/books/just-func-specification/src/1.3.0-design-choices.md), stage 0) |
| Types | bytes in, bytes out ([README](https://github.com/extism/extism)); optional schema via XTP Bindgen | records, variants, enums, flags, resources ([WIT](https://github.com/WebAssembly/component-model/blob/main/design/mvp/WIT.md)) | dynamic; structural types undefined ([design goals](https://github.com/justland/just-func/blob/main/books/just-func-specification/src/1.2.0-design-goals.md)) |

WIT value types **cannot be recursive** today ([Explainer](https://github.com/WebAssembly/component-model/blob/main/design/mvp/Explainer.md)). A JSON tree, and so a `just-func` program, cannot be typed directly in WIT; pass it as a string or bytes.

The component model lists package management and version control as non-goals ([goals](https://github.com/WebAssembly/component-model/blob/main/design/high-level/Goals.md)).

## Host languages

| Host | Extism ([README](https://github.com/extism/extism)) | Component model |
|---|---|---|
| Rust | SDK, the runtime itself | [Wasmtime](https://github.com/bytecodealliance/wasmtime), tier 1 |
| JS server and browser | [JS SDK](https://github.com/extism/js-sdk), uses the built-in Wasm engine | no native browser support; transpile with [jco](https://github.com/bytecodealliance/jco) ([goals](https://github.com/WebAssembly/component-model/blob/main/design/high-level/Goals.md)) |
| Python | SDK | [wasmtime-py](https://github.com/bytecodealliance/wasmtime-py) supports components |
| Go | SDK on wazero ([go-sdk](https://github.com/extism/go-sdk)) | incomplete in [wasmtime-go](https://github.com/bytecodealliance/wasmtime-go/issues/280) (unverified beyond open issues) |
| Java, Android | native-library SDK, or pure-Java [chicory-sdk](https://github.com/extism/chicory-sdk) | unverified |
| .NET | SDK plus native library | unverified |
| PHP | SDK needs the FFI extension and a `libextism` shared library; host functions "experimental" ([php-sdk](https://github.com/extism/php-sdk)) | none found (unverified) |
| Ruby | SDK | unverified |
| Swift, iOS | none; iOS is not a priority ([#813](https://github.com/extism/extism/issues/813)) | Wasmtime iOS is tier 3 ([tiers](https://github.com/bytecodealliance/wasmtime/blob/main/docs/stability-tiers.md)) |

Extism does **not** support the component model, and its maintainers said in 2024 they did not plan to soon ([#666](https://github.com/extism/extism/issues/666)).

## How consistency is achieved

One compiled binary runs everywhere, so the logic cannot drift between host languages. This is the big advantage over hand-written interpreters.

The limits:

- Wasm has "limited, local" nondeterminism: NaN bits, relaxed SIMD, shared memory and resource exhaustion ([Nondeterminism](https://github.com/WebAssembly/design/blob/main/Nondeterminism.md)). Wasmtime documents how to remove it ([deterministic execution](https://github.com/bytecodealliance/wasmtime/blob/main/docs/examples-deterministic-wasm-execution.md)).
- Extism runs on different engines per host: Wasmtime, wazero, Chicory and the JS engine. The SDKs differ in features and limits, as above.

## Maintenance, adoption, license

| Project | Stars | Last activity | License |
|---|---|---|---|
| [extism](https://github.com/extism/extism) | 5,895 | release 1.42.0, 2026-12-05; about 6 commits since June 2026 | BSD-3-Clause |
| [component-model](https://github.com/WebAssembly/component-model) | 1,411 | 2026-12-22 | GitHub reports no standard SPDX id |
| [wasmtime](https://github.com/bytecodealliance/wasmtime) | 19,053 | 52.0.1, 2026-12-22 | Apache-2.0 (with LLVM exception, unverified) |

Extism is maintained at a low rate: recent commits are mostly engine upgrades. Several SDKs saw no push since 2024 (PHP, Ruby, OCaml, Haskell; [org](https://github.com/orgs/extism/repositories)). [Dylibso](https://dylibso.com) is the single vendor behind it.

The component model is still incremental. Developer previews are 0.2 and 0.3.x, and the formal spec and reference interpreter are "future" ([README](https://github.com/WebAssembly/component-model)). The latest WASI release is 0.3.3, and no WASI proposal is at phase 4 or 5 ([proposals](https://github.com/WebAssembly/WASI/blob/main/docs/Proposals.md)).

## Strengths and weaknesses

### Their strengths over `just-func`

- A shipped, well-studied sandbox with memory and CPU limits. `just-func` has none.
- One artifact, identical logic in every host.
- Full languages with their modules, libraries, types and tools.
- Working SDKs for most target languages today.
- Much larger teams and security process (Wasmtime).

### Their weaknesses for this use

- Logic is an opaque binary. A receiver cannot read, diff, query, rewrite or partially validate it.
- Authoring needs a compiler toolchain. A config user or an AI cannot just emit a value.
- Guest kits for dynamic languages embed an interpreter: the JS PDK embeds [QuickJS-ng](https://github.com/extism/js-pdk), and ComponentizeJS embeds SpiderMonkey at about [8 MB](https://github.com/bytecodealliance/ComponentizeJS).
- Native dependency in several hosts; PHP needs FFI.
- Untrusted native-compiled guests put a large JIT compiler inside the trust boundary.
- Limits differ by SDK.

### `just-func` strengths against them

Most are **design intent, not working software**.

- Code is JSON: it travels in existing messages, and tools can inspect it before running it.
- No compile step.
- A small language can be given no I/O at all and only allow-listed functions (planned).
- Budgets counted in the language's own units could fail identically everywhere (recommended, not yet specified).
- An interpreter for a small language can be far smaller than a Wasm runtime plus guest engine (inference).

### `just-func` weaknesses against them

- **Mostly unbuilt.** The repo has draft specs, a JSON schema, spec test files and a TypeScript validator. There is no conforming interpreter, no budget, no module system and no package manager.
- The existing Python and PHP interpreters disagree with each other and the schema ([evidence.md](../evidence.md), E1 to E5).
- A new language: no libraries, no users, one maintainer.
- Its own interpreter becomes the security boundary, with no outside review.
- A tree-walking interpreter is likely much slower than compiled Wasm (inference).

## What to borrow

- **R1. Ship one Rust core as Wasm and native.** Keep it pure: `eval(program, input, limits) -> result or error`, all JSON bytes, no imports.
  - Rust hosts use the crate directly.
  - JS and browsers load the core module with a thin wrapper.
  - Go can use [wazero](https://github.com/wazero/wazero) (pure Go), Java and Android [Chicory](https://github.com/dylibso/chicory) (pure Java), Python [wasmtime-py](https://github.com/bytecodealliance/wasmtime-py), Swift [WasmKit](https://github.com/swiftwasm/WasmKit) (fit unverified).
  - PHP is the weak spot: no good pure route. Options are FFI to a native build, a sidecar, or a native PHP interpreter held to the conformance suite.
  - Test an Extism build as a shortcut: export `eval` through the Rust PDK and reuse its SDKs. It costs a dependency and its per-SDK differences.
- **R2. Count budgets inside the core**, not with runtime fuel or wall time. Then every host fails at the same step with the same error. Add host memory and time limits as a second wall.
- **R3. Declare the host interface in WIT when useful**, with program, input and output as strings:

```wit
package example:eval@0.1.0;
world evaluator {
  record limits { steps: u64, depth: u32, output-bytes: u32 }
  export eval: func(program: string, input: string, limits: limits) -> result<string, string>;
}
```

- **R4. Borrow from Extism's manifest**: a content hash on every loaded module, and deny by default for every capability.
- **R5. Borrow from WIT**: versioned package names (`ns:name@1.0.0`) and explicit imports and exports per module.
- **R6. Offer an escape hatch later**: a host registry function may itself be implemented by a Wasm plug-in, so heavy or specialised logic stays out of the language.

## Adopt, build on, or ignore

| Option | Advice |
|---|---|
| Adopt instead of `just-func` | Only if the authors are developers willing to compile, and readable-data logic is not needed. Then use core Wasm with Extism and skip a new language. |
| Build on | **Yes**: core Wasm as a packaging target for the `just-func` core. |
| Component model | Wait. Revisit when browsers or Go and PHP hosts support it. |

Open questions for the owner:

- Q1. Is PHP a first-wave host? It decides whether "one core" is enough.
- Q2. Is a native library dependency acceptable in hosts, or must each host package be pure in that language?
