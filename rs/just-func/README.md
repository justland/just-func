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

## Load once, run many times

`load` reads and checks a program once. `Loaded::run` then runs it, each time from nothing:
the counters start at zero, the definitions are evaluated again, and the outcome is the one `run` gives.

```rust
use just_func::{load, Data, Entry, Options};

let source = br#"["just-func", "0.1", ["export", "adult", ["fn", ["age"], [">=", ["$", "age"], 18]]]]"#;
let options = Options::default();
let program = load(source, &options).unwrap();
for (age, adult) in [(17.0, false), (30.0, true)] {
    let outcome = program.run(Entry::Call("adult", &[Data::Number(age)]));
    assert_eq!(outcome.result, Ok(Data::Bool(adult)));
}
```

The grant, the resolver and the budgets are those given to `load`.
A `Loaded` stays on the thread that made it.

### Measurement

`cargo run --release --example filter` times a filter with two conditions over an object of ten fields.
1000 such objects are built before the clock starts and used in turn.

| How | Calls | Total | Each call |
|---|---|---|---|
| loaded once | 1,000,000 | 1.01 to 1.08 s | 1.0 to 1.1 µs |
| loaded each time | 100,000 | 0.33 to 0.38 s | 3.3 to 3.8 µs |

One call charges 25 steps and 76 memory, under the default budgets (1000000 steps, depth 128, 1000000 memory, 100000 output, 262144 source bytes).
Two runs on 2026-12-27, one thread, on an AMD Ryzen 9 5900XT (32 threads) under WSL2 with other work running: load average 3.3 (1 minute), 6.1 (5 minutes).
The process was held to 4 GB and 9 minutes.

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
