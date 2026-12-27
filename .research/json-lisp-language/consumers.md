# Candidate consumers: does any of them need `just-func`?

## Last updated

December 2026

## Verdict

**No, none needs it today.** Every place that sends or stores something another party could vary is served by plain data with a schema, or by a fixed rule that should stay fixed. None has a user asking for received functions or modules. None has cross-machine communication built.

| Project | Need now | Remote today | Remote planned | Closest future case |
| --- | --- | --- | --- | --- |
| `cyberuni/dna` | no | no | named, not designed | custom reading rules or rule-defined sets |
| `cyberuni/cyberfleet` | no | no | none found | none |
| `cyberuni/cyberlegion` | no | no | only through cynapse | per-unit delivery or wake policy |
| `cyberuni/cyber-mux` | no | no | asked for, decided, not built | none |

All four repositories are public, as are `just-func` and cynapse (`gh repo view --json visibility`).

## Scope and what was not read

Line numbers refer to local checkouts read on 2026-12-26. `dna` and `cyber-mux` match `origin/main`. `cyberfleet` (49 commits behind) and `cyberlegion` (12 behind) do not; the newer source was not read, only the list of changed files.

This was a targeted search, not a full read. Read: DNA's North Star, most of `spec.md`, the request types, service door, parts of server and schema code, matching lines of the plan and decision log; the template, wait-pattern and plugin-manifest parts of cyber-mux; message, doorbell, install and parts of relay-governance in cyberlegion; the close-sessions rule table and matching lines of the authority skill in cyberfleet; open issue titles for all four, and the bodies of the issues cited.

Not read: the `.agents/spec` trees, most ADRs, the web apps, most adapters and tests, comments on issues, `cyberuni/cyber-truss` and `cyber-sdd`, and most of cynapse (only its readme, ADR-0008 and file list). No tool of these projects was run. No `.env` or credential file was opened.

## F1. `cyberuni/dna`

A database in Rust whose one building block is the datum, reached by command line, local service, MCP endpoint and a TypeScript client.

**Remote.** None. The service binds to loopback only (`packages/dna/src/service/server.rs:164`, `service/door.rs:154`), with a per-service key. "Reach another machine" is use case UC25, marked missing: order, access, proof of sender and erasure are undesigned (`apps/web/src/lib/cynapse.ts:810`, `.research/cynapse-on-dna/goals.md` G6, `packages/dna/docs/decisions.md` D84).

| Place | What varies | What is enough |
| --- | --- | --- |
| Requests (`packages/dna/src/api/request.rs:9`) | a closed, tagged set of operations | plain data; unknown fields are already refused |
| Conditions on a write: `unless`, `without` (`request.rs:368`, `:478`) | "capture only if this question finds nothing", member exclusion | plain data. D-log records that a query language was rejected because two additions to these shapes covered every case |
| Reading rules per field, and what a view includes, may drop or may erase (`src/ask/schema.rs:199-213`) | chosen from built-in rules, stored as datums | plain data. Decision D23 chose data over fixed code |
| Sets "by rule" (`spec.md` "Sets and scope"; not built, `docs/plan.md:28`) | which datums are members | a restricted question language, preferably the same data shapes |

**Where `just-func` could apply.** A user-written reducer for a field, or a membership predicate beyond the question shapes. Nobody has asked for either in the issues read. Both cut against the design: a kept answer records its question so DNA can tell when new datums change it (D22), and a rule may not depend on itself through "not" or a count (`spec.md`). A closed question shape can be analysed for both. An arbitrary function cannot without extra work. If it is ever wanted, weigh a Datalog-like or CEL-sized predicate first.

**Security.** A rule stored as a datum is received logic in an open store: "anyone may attach". If stores ever sync, another party's rule would run in your service, over datums you can read. It must be pure, read only what the asker may read (contexts, `spec.md`), and take effect only from authors the view includes. Rules that decide what may be erased or dropped should stay outside anything a sender can program, since the result is destructive.

## F2. `cyberuni/cyberfleet`

A layer over cyberlegion that directs a fleet of AI agents across projects: personas, a session-closing sweep, a jump command.

**Remote.** None found. State is local files, git and `gh`. The "remote pane" in ADR-0024 is a pane that talks to the Operator, not another machine. Mail is to move to cynapse ([cyberfleet#92](https://github.com/cyberuni/cyberfleet/issues/92)).

| Place | What varies | What is enough |
| --- | --- | --- |
| Which sessions to close: a fixed rule table (`packages/cyberfleet/src/sessions/classify.ts:112`) | nothing today | hard-coded and tested on purpose; closing cannot be undone |
| Standing merge delegation (`packages/cyberfleet/skills/operator/SKILL.md:124`, `skills/authority-governance/SKILL.md` section 7) | which repositories may be merged without asking | a human-written record read by an agent; a list with a schema if code ever enforces it |
| Whether the headless loop may use it ([cyberfleet#136](https://github.com/cyberuni/cyberfleet/issues/136)) | an authority decision | not a language question |

**Security.** Letting a sender supply close or merge logic would hand it destruction of worktrees or merge authority. The project's own rule is that fetched content is never an order (`skills/authority-governance/SKILL.md` section 1). Executing a received plan would contradict it.

## F3. `cyberuni/cyberlegion`

Spawns agent sessions and passes mail between them over the filesystem, with no server or port.

**Remote.** None. Its hub is a local directory. Cross-machine traffic would arrive through cynapse ([cyberlegion#153](https://github.com/cyberuni/cyberlegion/issues/153)), whose readme says multi-machine sync has not shipped.

| Place | What varies | What is enough |
| --- | --- | --- |
| Messages (`packages/cyberlegion/src/message.ts:55`) | subject, body, thread, `blocked` | plain data |
| Wake text and timing (`src/console/doorbell.ts:11`) | an optional message string | plain data |
| Delivery limits, such as flood control ([cyberlegion#353](https://github.com/cyberuni/cyberlegion/issues/353)) | rate or duplicate thresholds | a setting; the receiver's policy must not come from the sender |
| Which peer requests a receiver may act on ([cyberlegion#165](https://github.com/cyberuni/cyberlegion/issues/165)) | three tiers of authority | prose for the agent today; if enforced in code, a table or CEL, written by the owner |
| Hub participation and observer subscriptions ([cyberlegion#7](https://github.com/cyberuni/cyberlegion/issues/7)) | which mail reaches which session | plain data filters |
| Hook command installed per harness (`src/install.ts:23`) | a pinned version | fixed code |

**Security.** `unit nudge --message` types caller-controlled text into any addressable pane and records no caller identity (`skills/relay-governance/SKILL.md`, "What this does not buy"). That channel already crosses an authority boundary, with an agent as the interpreter. A sandboxed language would not close it: the risk is what the agent does with the text. Proof of sender comes first for any remote use.

## F4. `cyberuni/cyber-mux`

One command line and library over terminal multiplexers: open, send, read, focus, close panes.

**Remote.** None in the source. [cyber-mux#153](https://github.com/cyberuni/cyber-mux/issues/153) asked for panes on remote machines. It was closed by [PR 176](https://github.com/cyberuni/cyber-mux/pull/176), which changes documentation only: it records that async is required and that a plain `ssh` route corrupts results silently. No open follow-up was found.

| Place | What varies | What is enough |
| --- | --- | --- |
| Layout templates with `command` and `env` per pane (`packages/cyber-mux/src/template.ts:24-26`, validated at `:285-292`) | geometry and startup commands | plain data with a schema, which exists |
| Template commands submitted to panes (`src/template-session.ts:662-687`) | shell lines | shell; a different language is not wanted |
| Wait for output (`src/wait-output.ts`) | a literal or a regex | plain data |
| herdr plugin actions (`packages/herdr-plugin/herdr-plugin.toml`) | fixed action list | a manifest |

## What would change the answer

- DNA designs store-to-store sync **and** a real user needs rules that its question shapes cannot express.
- cynapse or cyberlegion gets remote delivery with proven senders **and** a receiver wants a sender to run logic near its data, for example to filter or aggregate before replying. Today a filter as data would cover that.

None of these should shape the `just-func` design now.
