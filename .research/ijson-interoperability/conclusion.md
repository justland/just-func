# I-JSON and interoperability: conclusion

## Last updated

December 2026

## Verdict

**Promise I-JSON with named exceptions, not I-JSON whole. Keep noncharacters accepted.** (Recommendation; the owner decides.)

- No security danger was found in noncharacters. Every parser tried reads them and writes them back unchanged (E1). Some other software rejects or alters them (E5).
- The larger loss is elsewhere. A whole number above 2^53 - 1 written by JavaScript or Go as an integer token is refused by `just-func` (E3). That follows rule P7, and I-JSON itself only advises against such numbers.
- The hypothesis holds for most rules: surrogates, duplicate names and large numbers are where languages differ (E2). It does not hold for noncharacters: no difference between parsers was seen, and no reason for the ban is recorded (E4).

## Proposed wording

> A source document is an I-JSON message (RFC 7493), with these differences.
> Stricter: every recommendation on numbers is enforced for integer tokens and for range, a byte order mark is refused, and depth and size are limited.
> Looser: noncharacters are accepted, and a number with more precision than binary64 holds is rounded.

## Each rule

"TypeScript" is absent from the table: `ts/` validates the old schema and has no implementation of 0.1.
It reads its schema files with `jsonc`, which behaved as `JSON.parse` on every input of the experiment.
So there is no second implementation to agree or disagree with the Rust parser.

| RFC 7493 rule | Problem between languages | Reason given | Spec | Rust parser | Agree |
|---|---|---|---|---|---|
| UTF-8 (MUST) | a reader that knows only UTF-8 | RFC 7159 §8.1 | P2, and no BOM | holds | yes |
| No surrogates (MUST NOT) | a lone one cannot be UTF-8; parsers replace, keep or refuse it | RFC 7159 §8.2 | P4 | holds | yes |
| No noncharacters (MUST NOT) | none seen | none found | P4 accepts them, against the sentence in §1 | accepts | with P4 |
| Numbers within binary64 (SHOULD NOT exceed) | large integers rounded without notice | RFC 7493 §2.2 | P6 refuses `1e400`, rounds extra digits; P7 refuses integer tokens past 2^53 - 1 | holds | yes |
| Unique names (MUST) | first wins, last wins or error | RFC 7159 §4 | P3 | holds | yes |
| Order of members has no meaning | some libraries keep order, some do not | RFC 7159 §4 | keys ordered by code point (D8) | holds | yes |
| A receiver may reject; say so to the sender | silent repair reads two ways | RFC 7493 §3 | MUST reject, never repair | holds | yes |
| Top level object or array (SHOULD) | old parsers reject a bare value | RFC 7493 §4.1 | a document is an array | holds | yes |
| Must-ignore policy (for protocols that choose it) | old receivers break on new fields | RFC 7493 §4.2 | not taken: unknown forms are errors, and the version is declared | holds | yes |
| Time as RFC 3339 (RECOMMENDED) | no date type in JSON | IESG review | no date type | none | n/a |
| Binary as base64url (RECOMMENDED) | each side picks an encoding | working group mail | no binary type | none | n/a |

`-0` is not an I-JSON rule. `just-func` turns it into `0` (P8). Go, jq and `serde_json` keep it; JavaScript writes `0`.

## Noncharacters

- Came into `just-func` with the reference to I-JSON: the research notes list I-JSON's other rules and never this one (commit `e73c46e`, [angle-security.md](../json-lisp-language/notes/angle-security.md)).
- Came into I-JSON with its first draft (2013). No reason is stated in the RFC, the drafts or the list mail searched. In 2026 a working group member wrote that he does not know why they are there.
- Unicode: not intended for open interchange, but not illegal in it (Corrigendum #9).
- **If allowed** (today): the words "I-JSON" alone are wrong, and a strict I-JSON tool may refuse a program.
- **If forbidden:** text from outside that holds one is refused; host arguments and results need the same check, or a program can receive what it cannot write; four conformance cases that use them must change.

## Open

- Q1: the owner's choice between the wording above and forbidding noncharacters.
- Java and .NET were not tried.
