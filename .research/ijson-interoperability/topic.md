# I-JSON and interoperability (December 2026)

## Question

When a `just-func` program or value goes from one language to another as JSON, does it get lost, changed or refused?
Is I-JSON (RFC 7493), whole, the right promise, or I-JSON with exceptions?

## Scope

In: each rule of RFC 7493 and the reason for it; how parsers on this machine behave; what the spec and the Rust parser do.
Out: any change to the spec or the code. The owner decides.

## Sources

- The standard, its drafts and working group mail: [notes/history.md](notes/history.md)
- The parser experiment: [notes/parsers.md](notes/parsers.md)

## The owner's hypothesis

The owner, 2026-12-27: "Let's tell JustFun to go deeper with the I-JSON standard. I think one thing is about like you say, is interoperability between languages and their ability to parse JSON."
The part about languages is a hypothesis to test.
