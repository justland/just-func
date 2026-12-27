# Dhall compared with `just-func`

Researched 2026-12-26 by reading specs, docs, source and issues. No code was installed or run.
Marks: **[V]** read at the cited source; **[U]** unverified (README claim, registry listing, or background knowledge); **[I]** my inference.

## Verdict

**Do not adopt or build on it; borrow its standard-writing and import-integrity design.** Dhall is the best example here of a language specified for several implementations, but it is a typed configuration language with very limited arithmetic and text operations, explicit type annotations, a hazardous default for untrusted top-level programs, and bindings that are stale outside Haskell.

## What exists today

| | Dhall | `just-func` |
|---|---|---|
| Spec | [Formal standard](https://github.com/dhall-lang/dhall-lang/blob/master/standard/README.md) with grammar and judgments, v23.1.0 [V] | [Partial book](../../../books/just-func-specification/src/grammar.md) [V] |
| Tests | [Acceptance suite](https://github.com/dhall-lang/dhall-lang/tree/master/tests): parser, type inference, normalization, imports, hashes [V] | Schema specs; no cross-host evaluation suite [I] |
| Interpreters | Haskell maintained; others behind | Python and PHP "in progress" and disagreeing ([evidence](../evidence.md)); TypeScript, Rust not started |
| Modules | Imports of files, URLs, env, hash-pinned | Planned, undesigned |
| Types | Full static, mandatory | Planned, optional, syntax undefined |

## Syntax: the same program

Order total in cents, 500 off from 10000.

Dhall:

```dhall
let Item = { price : Natural, qty : Natural }

let lineTotal = \(i : Item) -> i.price * i.qty

in  \(items : List Item) ->
      let total =
            List/fold
              Item
              items
              Natural
              (\(i : Item) -> \(sum : Natural) -> lineTotal i + sum)
              0

      in  if    Natural/isZero (Natural/subtract total 10000)
          then  Natural/subtract 500 total
          else  total
```

There is no `>=`: the test reads "10000 minus total, floored at zero, is zero".

`just-func`, **illustrative only and not runnable** (`reduce`, field access, `let` not specified):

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

- Source is text ([ABNF](https://github.com/dhall-lang/dhall-lang/blob/master/standard/dhall.abnf)). There is also a standard [CBOR binary encoding](https://github.com/dhall-lang/dhall-lang/blob/master/standard/binary.md) of expressions, so a wire form of code exists, but it is binary and not meant for authoring [V].
- No `eval` and no quoting; computed imports are forbidden ([safety](https://docs.dhall-lang.org/discussions/Safety-guarantees.html)) [V].
- Data results export to JSON/YAML with separate tools ([integration](https://docs.dhall-lang.org/howtos/How-to-integrate-Dhall.html)); functions have no JSON form [V/I].
- `just-func` is JSON and homoiconic; that is its main difference, and it also creates the data-as-code risk Dhall does not have.

## Semantics

- Pure, total, statically typed; every well-typed expression reduces to a normal form ([safety](https://docs.dhall-lang.org/discussions/Safety-guarantees.html), [β-normalization](https://github.com/dhall-lang/dhall-lang/blob/master/standard/beta-normalization.md)) [V].
- No recursion; lists are consumed with `List/fold`, naturals with `Natural/fold` [V].
- The built-in list is short ([ABNF](https://github.com/dhall-lang/dhall-lang/blob/master/standard/dhall.abnf)): for numbers `Natural` fold/subtract/even/odd and friends, `Integer` negate/clamp/convert, `Double/show` only; for text `Text/show` and `Text/replace` [V]. So **no division, no Double arithmetic, no ordering or numeric comparison operators** (they are built by hand from `subtract`) [I from that list and the operator grammar].
- "you cannot even compare strings for equality" ([README](https://github.com/dhall-lang/dhall-lang#design-philosophy)) [V]; see the open request for [`Text/contains`](https://github.com/dhall-lang/dhall-lang/issues/1035).
- The standard leaves host marshalling, including integer ranges, to each implementation ([standard](https://github.com/dhall-lang/dhall-lang/blob/master/standard/README.md)) [V]. That is a portability gap at the host boundary.

## Functions, modules, types

- Functions are explicit lambdas with annotated parameters; generics pass types as arguments ("Type abstraction and type application are explicit and not inferred", [standard](https://github.com/dhall-lang/dhall-lang/blob/master/standard/README.md#summary)) [V].
- A module is an expression, imported by path, URL or `env:`, optionally pinned with `sha256:` over the **normal form**, so transitive changes are detected and whitespace changes are not ([safety](https://docs.dhall-lang.org/discussions/Safety-guarantees.html#code-injection)) [V]. A versioned [Prelude](https://github.com/dhall-lang/dhall-lang/tree/master/Prelude) ships with the standard. No package manager; URL plus hash is the mechanism [I].
- Types: records, unions, `Optional`, dependent-style functions from types; types are values that can sit in records. No inference of parameter types, no row polymorphism yet ([proposal#1381](https://github.com/dhall-lang/dhall-lang/issues/1381)) [V].

## Sandboxing and budgets

Good:

- The only effects are imports [V].
- A remote import cannot import local files or environment variables; headers do not cross origins; transitive remote imports need CORS opt-in ([safety](https://docs.dhall-lang.org/discussions/Safety-guarantees.html), [imports](https://github.com/dhall-lang/dhall-lang/blob/master/standard/imports.md)) [V].

Hazards for untrusted programs:

- **Those rules restrict remote parents only.** The referential check stops a remote parent importing local or env values ([imports](https://github.com/dhall-lang/dhall-lang/blob/master/standard/imports.md)); a program you evaluate as a local expression may read `env:SECRET as Text`, local files, or fetch URLs. A host must disable imports for untrusted input [I from the rules].
  - `serde_dhall`: imports are **on by default**; turn off with `.imports(false)` ([source](https://github.com/Nadrieril/dhall-rust/blob/master/serde_dhall/src/options/de.rs)) [V].
  - dhall-haskell: `assertNoImports` exists in [Dhall.Import](https://github.com/dhall-lang/dhall-haskell/blob/main/dhall/src/Dhall/Import.hs) [V export]; `--no-remote` blocks only HTTP, not env or files ([changelog](https://github.com/dhall-lang/dhall-haskell/blob/main/dhall/CHANGELOG.md), [#2882](https://github.com/dhall-lang/dhall-haskell/issues/2882)) [V].
- **Total is not cheap.** Short programs can run "longer than the heat death of the universe" ([safety](https://docs.dhall-lang.org/discussions/Safety-guarantees.html#turing-completeness)) [V]. Normal forms can explode to hundreds of megabytes ([#1385](https://github.com/dhall-lang/dhall-lang/issues/1385), [#1286](https://github.com/dhall-lang/dhall-lang/issues/1286), [#1422](https://github.com/dhall-lang/dhall-lang/issues/1422), all open) [V].
- **No budget in the standard** [I]. dhall-haskell 1.42.4 adds `--max-allocation`, `--max-evaluation-time` and `--max-output-size`; import resolution is not covered by the time limit ([changelog](https://github.com/dhall-lang/dhall-haskell/blob/main/dhall/CHANGELOG.md)). **1.42.4 was not on Hackage** when checked (1.42.3 is) [V]. I found no such limits in the other implementations [U].
- The same safety page says a type-checked file will never "crash" or "hang or time out", which its own Turing-completeness section and the issues above contradict in practice.
- Design issues still open: [`using` headers may defeat CORS via `Host`](https://github.com/dhall-lang/dhall-lang/issues/543) (2019, theoretical report), [symlink import recursion](https://github.com/dhall-lang/dhall-lang/issues/370), [cache may hold secrets](https://github.com/dhall-lang/dhall-haskell/issues/1535) [V that they are open; current exploitability U].

## Hosts and consistency

| Host | Implementation | Standard supported | Activity |
|---|---|---|---|
| Haskell | [dhall-haskell](https://github.com/dhall-lang/dhall-haskell) | tracks standard | pushed 2026-12-26 [V] |
| Rust | [dhall-rust / serde_dhall](https://github.com/Nadrieril/dhall-rust) | "most of" 20.0.0, parsing only | README: "I am no longer maintaining this project" [V] |
| Go | [dhall-golang](https://github.com/philandstuff/dhall-golang) | not checked [U] | pushed 2023-02 [V] |
| Java/Scala | [dhallj](https://github.com/travisbrown/dhallj) | 21.0.0 | pushed 2024-08 [V] |
| Python | [dhall-python](https://github.com/s-zeng/dhall-python), via `serde_dhall` 0.12 | behind | pushed 2024-11; [PyPI](https://pypi.org/project/dhall/) latest release 2021 [V] |
| Clojure | [dhall-clj](https://github.com/f-f/dhall-clj) | not checked | pushed 2019 [V] |
| Ruby | [dhall-ruby](https://git.sr.ht/~singpolyma/dhall-ruby) | not checked [U] | not checked |
| JavaScript, PHP, C#, Swift, Dart | no maintained native implementation found ([language support list](https://docs.dhall-lang.org/howtos/How-to-integrate-Dhall.html#language-support), GitHub and npm search) | | |

Hosts without a binding must shell out to `dhall-to-json`, which cannot call Dhall functions ([integration](https://docs.dhall-lang.org/howtos/How-to-integrate-Dhall.html)) [V].

Consistency method: a formal standard, semantic versioning, an [acceptance suite](https://github.com/dhall-lang/dhall-lang/blob/master/tests/README.md) (roughly 300 parser, 290 normalization, 365 type-inference, 75 import and 150 hash success cases [V, tree count]), and a rule that an implementation MUST support the latest version ([versioning](https://github.com/dhall-lang/dhall-lang/blob/master/standard/versioning.md)). The table shows the rule is not met outside Haskell: **a good standard did not keep implementers**. Semantic hashes change with each standard release ([versioning](https://github.com/dhall-lang/dhall-lang/blob/master/standard/versioning.md)), so lagging hosts disagree on pins [V/I].

## Maintenance, adoption, license

- [dhall-lang](https://github.com/dhall-lang/dhall-lang): 4,500 stars, pushed 2026-12-16, last tagged release v23.1.0 in 2025-01; 23.2.0 pending in the [changelog](https://github.com/dhall-lang/dhall-lang/blob/master/CHANGELOG.md). BSD-3-Clause [V].
- [dhall-haskell](https://github.com/dhall-lang/dhall-haskell): 976 stars, very active in 2026-12, BSD-3-Clause [V]. Activity is concentrated in few contributors [V, [contributors](https://github.com/dhall-lang/dhall-haskell/graphs/contributors)].
- [dhall-rust](https://github.com/Nadrieril/dhall-rust): BSD-2-Clause; `serde_dhall` about 1.0M downloads, 68k recent ([crates.io](https://crates.io/crates/serde_dhall)) [V].
- Adoption is mostly configuration generation, e.g. [dhall-kubernetes](https://github.com/dhall-lang/dhall-kubernetes) (650 stars, pushed 2026-03) [V].

## Known vulnerabilities

**No CVE or GHSA id found.** NVD keyword search for `dhall` returned 0 ([NVD](https://nvd.nist.gov/vuln/search)); [OSV](https://osv.dev/list?q=dhall) / [GitHub advisories](https://github.com/advisories?query=dhall) queries for the Hackage and crates packages and the two main repos' advisory lists returned nothing [V, 2026-12-26]. The open design issues above are not advisories.

## Strengths over `just-func`

- S1. A real formal standard with an acceptance suite covering parsing through hashing.
- S2. Guaranteed termination and static types: whole classes of runtime errors are impossible.
- S3. Content-addressed, semantically hashed imports with a written threat model.
- S4. Canonical binary encoding and normal form, so programs can be compared, audited and pinned.
- S5. Exists and works today for configuration.

## Weaknesses against `just-func`'s goals

- W1. Awkward or impossible for ordinary business logic: no division or floating arithmetic, no comparison operators, no string equality.
- W2. Heavy to write: explicit type annotations and type arguments, no inference of parameters.
- W3. Text source; no JSON form of code.
- W4. Imports enabled by default; the protections assume the root program is trusted.
- W5. No portable budgets; normal-form explosion.
- W6. Weak host coverage: nothing maintained for JavaScript or PHP, Rust unmaintained.

## `just-func` strengths and weaknesses against it

Strengths (mostly **design intent**):

- J1. JSON/YAML source that any host can parse, store, generate and schema-validate (the [schema](../../../schema/draft-07/schema.jsonc) exists, with bugs E4).
- J2. Dynamic with optional types: easier to start.
- J3. Free to define a practical standard library and portable budgets.
- J4. Imports can be designed host-resolved from the start.

Weaknesses:

- K1. No formal semantics; Dhall's standard is far ahead.
- K2. No conforming interpreter; the two partial ones disagree (E1-E3).
- K3. No termination argument for the planned `eval`, `lambda` and recursion.
- K4. No integrity or versioning design for packages.
- K5. No types yet, so no static guarantee at all.

## What to borrow

- B1. Specification layout: grammar, evaluation judgments, and acceptance tests as `inputA` / `expectedB` pairs plus failure cases.
- B2. Hash pinning of modules over a canonical form. Hash canonical JSON of the program rather than an evaluated normal form, which avoids explosion and hash churn [I].
- B3. No computed or conditional imports; all imports resolved before evaluation, so fetching cannot leak program state.
- B4. Referential rule: an untrusted or remote module can never import something more privileged than itself. Apply it to the **root** program too.
- B5. A version string implementations declare, with semantic versioning of the standard.
- B6. A canonical wire encoding.
- B7. Keep the core small; Dhall's README ties language size to the cost of each new binding. Its binding decay says even a small one needs maintainers.

## Recommendation

- R1. **Do not adopt**: it is a poor fit for the logic `just-func` targets and lacks the hosts.
- R2. **Do not build on it**: translating to Dhall inherits mandatory types and the missing operators.
- R3. **Borrow** B1 to B5.
