# `just-func` reference interpreter

The parser and interpreter for `just-func` 0.1, as defined in [spec/](../../spec/README.md).
One Rust crate, no dependencies, no `unsafe`.

```rust
use just_func::{run, Data, Entry, Options};

let source = br#"["just-func", "0.1",
    ["export", "greet", ["fn", [["name", "string"]], ["str", "hello, ", ["$", "name"]]]]]"#;
let arguments = [Data::from("Homa")];
let outcome = run(source, Entry::Call("greet", &arguments), &Options::default()).unwrap();
assert_eq!(outcome.result.unwrap(), Data::from("hello, Homa"));
```

`Options::default()` is the safest setting: no host functions, no modules, default budgets.
A host adds what a run may use through `Options`: a `Registry` of host functions and the names granted to this run, a `Resolver` for imports, and `Limits`.

## Tests

```sh
cargo test
```

This runs the unit tests, the host API tests in `tests/api.rs`, and every case of the [conformance suite](../../conformance/README.md) through `tests/conformance.rs`.
For the count of cases: `cargo test --test conformance -- --nocapture`.

## Layout

| File | Part of the specification |
|---|---|
| `src/json.rs`, `src/number.rs` | the parsing profile; number to text and back |
| `src/names.rs` | identifiers, keywords, reserved words |
| `src/load.rs` | load: document and expression checks, name resolution, modules |
| `src/eval.rs` | evaluation, application, host calls, the run |
| `src/core.rs` | the core library and its costs |
| `src/value.rs`, `src/data.rs` | values inside a run; data at the host boundary |
| `src/host.rs` | budgets, the registry, the resolver |

## Other hosts

The crate is meant to be the one core behind every host: linked natively, or compiled to WebAssembly.
The bindings do not exist yet, and the WebAssembly build has not been tried.
The interpreter recurses on the native stack; see the note on `MAX_DEPTH` in `src/host.rs` for what that needs.
