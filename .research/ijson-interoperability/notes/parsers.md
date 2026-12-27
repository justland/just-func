# Parser experiment

Run on 2026-12-27, Linux x86-64 under WSL2, each command held to 4 GB and a few minutes. Nothing was installed into the system.
Each input is one small file of bytes. Each parser reads it and writes it back. Harness: [try/](try/).

Cell meaning: `same` is byte for byte; `same value` wrote the escape as raw UTF-8; `refuses` is an error on reading; other text is what came out.

Java and .NET are not on this machine and were not tried. Deno was not run apart from Node (both use V8).

## Node 24 `JSON`

| Input | Result |
|---|---|
| `"\uffff"` escape | same value |
| U+FFFF raw | same |
| U+FDD0 raw | same |
| string starts with U+FFFE | same |
| document starts with U+FFFE | refuses |
| document starts with BOM | refuses |
| string starts with U+FEFF | same |
| `"\ud800"` escape | same |
| surrogate raw bytes | `["\ufffd\ufffd\ufffd"]` |
| `{"a":1,"a":2}` | `{"a":2}` |
| `9007199254740993` | `[9007199254740992]` |
| `1e400` | `[null]` |
| `-0` | `[0]` |
| `-0.0` | `[0]` |

## Bun 1.4.4 `JSON`

| Input | Result |
|---|---|
| `"\uffff"` escape | same value |
| U+FFFF raw | same |
| U+FDD0 raw | same |
| string starts with U+FFFE | same |
| document starts with U+FFFE | refuses |
| document starts with BOM | refuses |
| string starts with U+FEFF | same |
| `"\ud800"` escape | same |
| surrogate raw bytes | `["\ufffd\ufffd\ufffd"]` |
| `{"a":1,"a":2}` | `{"a":2}` |
| `9007199254740993` | `[9007199254740992]` |
| `1e400` | `[null]` |
| `-0` | `[0]` |
| `-0.0` | `[0]` |

## Node `TextDecoder` then `JSON`

| Input | Result |
|---|---|
| `"\uffff"` escape | same value |
| U+FFFF raw | same |
| U+FDD0 raw | same |
| string starts with U+FFFE | same |
| document starts with U+FFFE | refuses |
| document starts with BOM | `["a"]` |
| string starts with U+FEFF | same |
| `"\ud800"` escape | same |
| surrogate raw bytes | `["\ufffd\ufffd\ufffd"]` |
| `{"a":1,"a":2}` | `{"a":2}` |
| `9007199254740993` | `[9007199254740992]` |
| `1e400` | `[null]` |
| `-0` | `[0]` |
| `-0.0` | `[0]` |

## `jsonc` (in `ts/`)

| Input | Result |
|---|---|
| `"\uffff"` escape | same value |
| U+FFFF raw | same |
| U+FDD0 raw | same |
| string starts with U+FFFE | same |
| document starts with U+FFFE | refuses |
| document starts with BOM | refuses |
| string starts with U+FEFF | same |
| `"\ud800"` escape | same |
| surrogate raw bytes | `["\ufffd\ufffd\ufffd"]` |
| `{"a":1,"a":2}` | `{"a":2}` |
| `9007199254740993` | `[9007199254740992]` |
| `1e400` | `[null]` |
| `-0` | `[0]` |
| `-0.0` | `[0]` |

## Python 3.15 `json`

| Input | Result |
|---|---|
| `"\uffff"` escape | same value |
| U+FFFF raw | same |
| U+FDD0 raw | same |
| string starts with U+FFFE | same |
| document starts with U+FFFE | refuses |
| document starts with BOM | `["a"]` |
| string starts with U+FEFF | same |
| `"\ud800"` escape | reads, cannot write |
| surrogate raw bytes | reads, cannot write |
| `{"a":1,"a":2}` | `{"a":2}` |
| `9007199254740993` | same |
| `1e400` | `[Infinity]` |
| `-0` | `[0]` |
| `-0.0` | same |

## Go 1.27 `encoding/json`

| Input | Result |
|---|---|
| `"\uffff"` escape | same value |
| U+FFFF raw | same |
| U+FDD0 raw | same |
| string starts with U+FFFE | same |
| document starts with U+FFFE | refuses |
| document starts with BOM | refuses |
| string starts with U+FEFF | same |
| `"\ud800"` escape | `["\ufffd"]` |
| surrogate raw bytes | `["\ufffd\ufffd\ufffd"]` |
| `{"a":1,"a":2}` | `{"a":2}` |
| `9007199254740993` | `[9007199254740992]` |
| `1e400` | refuses |
| `-0` | same |
| `-0.0` | `[-0]` |

## Go 1.27 `json/v2`

| Input | Result |
|---|---|
| `"\uffff"` escape | same value |
| U+FFFF raw | same |
| U+FDD0 raw | same |
| string starts with U+FFFE | same |
| document starts with U+FFFE | refuses |
| document starts with BOM | refuses |
| string starts with U+FEFF | same |
| `"\ud800"` escape | refuses |
| surrogate raw bytes | refuses |
| `{"a":1,"a":2}` | refuses |
| `9007199254740993` | `[9007199254740992]` |
| `1e400` | refuses |
| `-0` | same |
| `-0.0` | `[-0]` |

## jq 1.8.2

| Input | Result |
|---|---|
| `"\uffff"` escape | same value |
| U+FFFF raw | same |
| U+FDD0 raw | same |
| string starts with U+FFFE | same |
| document starts with U+FFFE | refuses |
| document starts with BOM | `["a"]` |
| string starts with U+FEFF | same |
| `"\ud800"` escape | refuses |
| surrogate raw bytes | `["\ufffd"]` |
| `{"a":1,"a":2}` | `{"a":2}` |
| `9007199254740993` | same |
| `1e400` | `[1E+400]` |
| `-0` | same |
| `-0.0` | same |

## Perl `JSON::PP` 4.16

| Input | Result |
|---|---|
| `"\uffff"` escape | same value |
| U+FFFF raw | same |
| U+FDD0 raw | same |
| string starts with U+FFFE | same |
| document starts with U+FFFE | refuses |
| document starts with BOM | refuses |
| string starts with U+FEFF | same |
| `"\ud800"` escape | refuses |
| surrogate raw bytes | same |
| `{"a":1,"a":2}` | `{"a":2}` |
| `9007199254740993` | same |
| `1e400` | `[Inf]` |
| `-0` | `[0]` |
| `-0.0` | `[0]` |

## Rust `serde_json` 1.0.157

| Input | Result |
|---|---|
| `"\uffff"` escape | same value |
| U+FFFF raw | same |
| U+FDD0 raw | same |
| string starts with U+FFFE | same |
| document starts with U+FFFE | refuses |
| document starts with BOM | refuses |
| string starts with U+FEFF | same |
| `"\ud800"` escape | refuses |
| surrogate raw bytes | refuses |
| `{"a":1,"a":2}` | `{"a":2}` |
| `9007199254740993` | same |
| `1e400` | refuses |
| `-0` | `[-0.0]` |
| `-0.0` | same |

## just-func (Rust)

| Input | Result |
|---|---|
| `"\uffff"` escape | same value |
| U+FFFF raw | same |
| U+FDD0 raw | same |
| string starts with U+FFFE | same |
| document starts with U+FFFE | refuses |
| document starts with BOM | refuses |
| string starts with U+FEFF | same |
| `"\ud800"` escape | refuses |
| surrogate raw bytes | refuses |
| `{"a":1,"a":2}` | refuses |
| `9007199254740993` | refuses |
| `1e400` | refuses |
| `-0` | `[0]` |
| `-0.0` | `[0]` |

## Who writes a large whole number as an integer token

The value `1e20`, a whole number past 2^53 - 1, written by each:

| Writer | Text | just-func reads it as source |
|---|---|---|
| Node, Go `encoding/json` | `100000000000000000000` | refuses (`invalid-json`, rule P7) |
| Python, jq, Perl, `serde_json` | `1e+20` or `1E+20` | yes |
| just-func `Data::to_json` | `100000000000000000000.0` | yes |

Inside the language, `["str", ["*", 10000000000, 10000000000]]` gives `"100000000000000000000"`, and `["to-number", …]` of that text gives `null`.
