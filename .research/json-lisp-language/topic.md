# JSON-based Lisp for portable logic (December 2026)

## Question

What resembles `just-func` in papers and real languages, and what feasibility, security and other concerns apply?

## Scope

In: prior languages, papers, threats, feasibility, a check of the existing schema and interpreters. Out: implementation and design decisions; the Rust and TypeScript repos and the web app were not read.

## Source angles

- Existing languages and products: notes/angle-languages.md
- Papers and concepts: notes/angle-papers.md
- Security incidents and advisories: notes/angle-security.md
- Feasibility and ergonomics: notes/angle-feasibility.md
- Local code check: evidence.md E1-E5

## Findings

See conclusion.md and evidence.md.

## Contradictions

- One Rust core with bindings (languages angle) versus one native TypeScript interpreter first (feasibility angle). Prisma's move off a Rust engine counts against the core; PHP FFI is often disabled.

## Open questions

- Q1. Are user functions and modules essential, or would rules alone serve the first consumer?
- Q2. Who authors and sends programs: your own services, or untrusted parties?
- Q3. Which host is the first real consumer?

## Sources consulted

In notes/.

## Answers from the owner (2026-12-26)

- Q1: user-defined functions and modules are essential.
- Q2: programs may come from untrusted parties.
- Q3: the hosts are the most popular server-side and client-side languages, plus Rust.
- Q4: PHP moves to the second phase, so the first release need not support it.

## Candidate consumers (unproven)

- Raised by the owner on 2026-12-26: Cyberfleet, Cyberlegion and Cyber-mux might use `just-func` for remote communication, and maybe "dna". Whether any of them needs it is not established.
