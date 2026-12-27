# Angle: academic papers and established concepts

Researched 2026-12-26. Read-only web research.

Verification marks:
- **[P]** page opened and title/authors/year read (usually abstract only, not full text).
- **[S]** existence and bibliographic data confirmed by search index only; page not opened. Claims about content beyond the search snippet are background knowledge.
- **[B]** background knowledge, not verified in this pass.

"Implies" lines are my inference, not the paper's claim, unless stated.

## Top findings (ranked)

- F1. "Plain JSON/YAML" is not one format. Parsers disagree on duplicate keys, big integers, lone surrogates and depth; YAML adds anchors, tags and schema variants. Identical cross-host behaviour needs a normative input profile (I-JSON or stricter) before any language semantics.
- F2. In `[identifier, args...]`, data and code share one syntax and symbols are just strings. This forces an explicit quote rule, or data spliced into programs becomes code (injection), and it makes hygienic macros hard.
- F3. Receiver-side execution of sender code with receiver-injected host functions is the confused-deputy setup. Injection is only "secure by default" if there is zero ambient authority, lookup cannot reach the host object model, and authority is granted per program, not per interpreter.
- F4. Termination and boundedness are different properties. Total languages (Cedar/CEL/Starlark/Dhall) get the first by removing recursion, and still need limits for the second. First-class functions + dynamic typing + eval make termination-by-construction very hard; specify fuel.
- F5. Types as runtime set values with negation and function types: subtyping is exponential, function-type membership is not testable at run time, and type-level = value-level means checking can diverge.
- F6. Name-resolution at the receiver means the same program can mean different things per host and version. Haskell requires the same binary; Unison hashes definitions.
- F7. LLM claims: code-as-string-inside-JSON measurably hurts (Aider). No study found that isolates code-as-JSON-AST for a general language. A new language has no training data; in-context docs plus constrained decoding help, but semantic pass rates for DSLs are often low.

## 1. Mobile code and code shipping

- Fuggetta, Picco, Vigna, "Understanding Code Mobility", IEEE TSE 24(5), 1998. DOI 10.1109/32.685258. [S] https://apice.unibo.it/xwiki/bin/view/Publication/FuggettaTse24
  Taxonomy: weak mobility (code+data) vs strong (+execution state).
  Implies: the design is weak mobility / "remote evaluation". Say so; do not let captured continuations or live state creep in.
- Epstein, Black, Peyton Jones, "Towards Haskell in the Cloud", Haskell Symposium 2011. [P] https://www.microsoft.com/en-us/research/publication/towards-haskell-cloud/
  Plus GHC users guide, static pointers [P] https://ghc.gitlab.haskell.org/ghc/doc/users_guide/exts/static_pointers.html : only closed expressions; keys only guaranteed across processes from the same binary. distributed-static [P] https://hackage.haskell.org/package/distributed-static : send a label looked up in a remote table; all nodes need the same table.
  Implies: a host-function name is a label in a remote table. Polyglot hosts cannot rely on "same binary", so the table must be versioned and checked before execution.
- Unison, "The big idea" (docs, not a paper). [P] https://www.unison-lang.org/docs/the-big-idea/
  Definitions identified by content hash; receiver requests missing hashes; no version conflicts.
  Implies: hash the canonical JSON of each function/package; pin dependencies by hash; receiver negotiates missing ones against an allowlist. JSON makes this cheap.
- RFC 8785, JSON Canonicalization Scheme (Rundgren, Jordan, Erdtman, 2020, Informational). [P] https://www.rfc-editor.org/rfc/rfc8785
  Numbers serialised as IEEE 754 doubles per ECMAScript; keys sorted by UTF-16 code units; NaN/Infinity rejected.
  Implies: needed for hashing/signing. It bakes in double semantics.
- Dzik, Palladinos, Rontogiannis, Tsarpalis, Vathis, "MBrace: cloud computing with monads", PLOS 2013. [S] https://unpaywall.org/10.1145%2F2525528.2525531
  Cloud workflows as a monad make distribution explicit in the program.
  Implies: mark remote execution explicitly rather than making it transparent.
- Miller, Haller, Odersky, "Spores: a type-based foundation for closures in the age of concurrency and distribution", ECOOP 2014. [S] https://infoscience.epfl.ch/record/191239
  Closures whose captured environment is declared and checkable for serialisability.
  Implies: define what a shipped closure captures. Never serialise host functions/capabilities; reject or require explicit capture lists; avoid accidentally shipping secrets in an environment.
- Necula, "Proof-Carrying Code", POPL 1997. DOI 10.1145/263699.263712. [S] https://bibtex.github.io/POPL-1997-Necula.html
  Receiver checks rather than trusts.
  Implies: receiver-side validation (names used, capabilities required, shape, size) is the realistic light version.
- Sayar, Bartel, Bodden, Le Traon, "An In-depth Study of Java Deserialization Remote-Code Execution Exploits and Vulnerabilities", ACM TOSEM 2022. [S] https://arxiv.org/abs/2208.08173 (author list [B])
  Innocent-looking class changes create gadgets.
  Implies: any path from data to host constructors/methods is a gadget surface. Additions to the injected library change the attack surface.

## 2. Capability security

- M. S. Miller, "Robust Composition", PhD thesis, Johns Hopkins, 2006. [S] https://papers.agoric.com/papers/robust-composition/full-text
- Miller, Yee, Shapiro, "Capability Myths Demolished", 2003. [S] https://classpages.cselabs.umn.edu/Fall-2024/csci5271/papers/SRL2003-02.pdf
- Hardy, "The Confused Deputy", 1988. [S] https://crypto.stanford.edu/cs155old/cs155-spring09/papers/ConfusedDeputy.html
  Implies: pass specific, attenuated objects (a handle to one table), not `db.query(string)` or `fetch(url)`; designation and authority travel together.
- Maffeis, Mitchell, Taly, "Object Capabilities and Isolation of Untrusted Web Applications", IEEE S&P 2010. [S] https://spiral.imperial.ac.uk/entities/publication/0b42a1c6-b132-4dca-8b8e-df69f76fa13d
  Authority safety gives isolation; proven for a restricted JavaScript subset.
  Implies: in a JS host, identifier lookup must not traverse prototypes (`__proto__`, `constructor`) [B for the attack names]; each host language has its own escape hatches (Python dunders, reflection).
- Devriese, Birkedal, Piessens, "Reasoning about Object Capabilities with Logical Relations and Effect Parametricity", EuroS&P 2016. [S] https://lirias.kuleuven.be/handle/123456789/529252
  Formalises that effects are bounded by the capabilities held.
  Implies: state this as the security theorem and test it per host.
- Melicher, Shi, Potanin, Aldrich, "A Capability-Based Module System for Authority Control", ECOOP 2017. [S] https://drops.dagstuhl.de/entities/document/10.4230/LIPIcs.ECOOP.2017.20
  Modules as first-class capabilities (Wyvern).
  Implies: packages should not import host effects; they receive them.
- Odersky, Boruch-Gruszecki, Lee, Brachthäuser, Lhoták, "Scoped Capabilities for Polymorphic Effects", 2022. [P] https://arxiv.org/abs/2207.03402
  Tracks captured variables in types.
  Implies: if the optional type system later claims effect safety, capture matters, not just shape.
- Odersky, Zhao, Xu, Bračevac, Pham, "Tracking Capabilities for Safer Agents", 2026. [P] https://arxiv.org/abs/2603.00991
  Agents write Scala 3 with capture checking; little loss in task performance; blocks leaks. Closest modern framing.
- Debenedetti, Shumailov, Fan, Hayes, Carlini, Fabian, Kern, Shi, Terzis, Tramèr, "Defeating Prompt Injections by Design" (CaMeL), 2025. [P] https://arxiv.org/abs/2503.18813
  Interpreter separates control and data flow, attaches capabilities to values; 77% vs 84% AgentDojo utility.
  Implies: if LLMs author programs, capability on functions is not enough; data provenance/flow policies need interpreter support (value metadata). Design the value representation so it can carry labels.
- Birgisson, Politz, Erlingsson, Taly, Vrable, Lentczner, "Macaroons", NDSS 2014. [S] https://www.ndss-symposium.org/ndss2014/macaroons-cookies-contextual-caveats-decentralized-authorization-cloud
  Attenuable bearer credentials for cross-service delegation.
  Implies: object references do not cross the wire. Cross-service authority needs tokens plus program authentication (signing). The language alone does not provide this.

## 3. Total / terminating policy and configuration languages

- Turner, "Total Functional Programming", J.UCS 10(7), 2004. [S] https://www.jucs.org/jucs_10_7/total_functional_programming/abstract.html
- Cutler et al., "Cedar: A New Language for Expressive, Fast, Safe, and Analyzable Authorization", 2024. [P] https://arxiv.org/abs/2403.04651
  Deliberately restricted, optional validator, modelled in Lean, implemented in Rust.
- Starlark spec. [P, first 100k chars] https://github.com/bazelbuild/starlark/blob/master/spec.md : deterministic, hermetic, no recursion or unbounded loops (recursion is a dynamic error), freezing; spec comment says this does not stop excessive time/space.
- CEL language definition. [P] https://github.com/google/cel-spec/blob/master/doc/langdef.md : terminating, side-effect free; macros can be exponential; cost defined; extensions must be side-effect free and document complexity; JSON number mapping rules spelled out (ints beyond 2^53-1 become strings).
- Dhall safety guarantees. [P] https://docs.dhall-lang.org/discussions/Safety-guarantees.html : total, but evaluation may take longer than the universe's lifetime; import restrictions; hash of normal form pins imports.
  Implies: decide which side the language is on. A policy/config subset (no recursion, pure) and a general effectful language are different security products. Offer a restricted profile. Require host functions to declare purity and cost, as CEL does.

## 4. Resource bounding

- Perez, Livshits, "Broken Metre: Attacking Resource Metering in EVM", NDSS 2020. [P] https://arxiv.org/abs/1909.07220
  Mispriced operations let generated contracts run about 200x slower per gas.
  Implies: charge by size of inputs for builtins (concat, equality, set ops, subtype check), meter allocation and depth, count parse cost. Specify units in the language spec so all hosts run out at the same point; keep a separate host wall-clock limit. Host functions are outside the meter.
- WebAssembly nondeterminism note. [P] https://github.com/WebAssembly/design/blob/main/Nondeterminism.md : resource exhaustion and NaN bits are listed sources.
  Implies: stack depth differs per host; define a language-level max depth and whether tail calls are guaranteed.

## 5. Set-theoretic and gradual types

- Frisch, Castagna, Benzaken, "Semantic subtyping", JACM 55(4), 2008. [S] https://www.irif.fr/~gc/papers/semantic_subtyping.pdf
- Castagna, "Programming with union, intersection, and negation types", 2021 (v4 2024). [P] https://arxiv.org/abs/2111.03354 : the full framework cannot be effectively implemented; three restricted variants are given.
- Castagna, Duboc, Valim, "The Design Principles of the Elixir Type System", 2023. [P] https://arxiv.org/abs/2306.06391 : gradual set-theoretic types with no compiler-inserted runtime checks; relies on VM and programmer type tests.
- Gesbert, Genevès, Layaïda, "A Logical Approach to Deciding Semantic Subtyping", TOPLAS 2015. [S] http://tyrex.inria.fr/publications/toplas15.pdf : EXPTIME decision procedure.
- Laurent, Nguyen, "Implementing Set-Theoretic Types", 2026. [P] https://arxiv.org/abs/2611.09927 : implementation complexity has limited adoption.
- Takikawa, Feltey, Greenman, New, Vitek, Felleisen, "Is Sound Gradual Typing Dead?", POPL 2016. [S] https://popl16.sigplan.org/details/POPL-2016-papers/19/Is-Sound-Gradual-Typing-Dead- : very large slowdowns in mixed typed/untyped Typed Racket (over 100x reported in a summary). Result is for one implementation.
  Implies: (a) pick Elixir-like erasable/no-inserted-checks, or accept boundary-check cost in N interpreters; (b) say whether types are enforced or advisory, identically across hosts; (c) don't advertise types as a security boundary unless sound; (d) N independent subtype checkers is a large conformance burden: fix the type fragment (e.g. first-order data types first), bound the check.

## 6. Type:Type, first-class types

- Cardelli, "A Polymorphic λ-calculus with Type:Type", DEC SRC RR 10, 1986. [S] https://ftp.mirrorservice.org/sites/www.bitsavers.org/pdf/dec/tech_reports/SRC-RR-10.pdf : types as values; notes tension with static checking.
- Augustsson, "Cayenne – a language with dependent types", 1998. [S] https://www.cs.tufts.edu/~nr/cs257/archive/lennart-augustsson/cayenne.pdf : type checking undecidable because of unrestricted recursion at type level.
  Implies: "type-level = value-level" means the checker runs user code. Run it in the same sandbox with fuel and no effects; define the result "unknown/out of fuel" and make every host give it identically. Type:Type inconsistency matters for proofs, not ordinary execution [B]. A received program's types are attacker-controlled code.

## 7. Multiple implementations and conformance

- Seriot, "Parsing JSON is a Minefield", 2016 (updated 2018). [P] https://seriot.ch/security/parsing_json.html : over 30 parsers, no two identical; depth crashes; duplicate keys.
- Möller, Weißberg, Pirch, Eisenhofer, Rieck, "Cross-Language Differential Testing of JSON Parsers", ASIA CCS 2024. [P, PDF text extracted] https://www.mlsec.tu-berlin.de/docs/2024b-asiaccs.pdf : 22 parsers in C/C++/Rust/Java/Python; serious confusions on object keys and values.
- Harrand, Durieux, Broman, Baudry, "The Behavioral Diversity of Java JSON Libraries", ISSRE 2021. [P] https://arxiv.org/abs/2104.14323 : 20 libraries; differ on numbers, object representation, edge cases.
- Bishop Fox, "An Exploration of JSON Interoperability Vulnerabilities" (blog; page metadata date 2022-12-27, possibly a republish). [P] https://bishopfox.com/blog/json-interoperability-vulnerabilities : duplicate-key and number differences enable business-logic bypass and privilege escalation.
- RFC 7493 I-JSON. [P] https://www.rfc-editor.org/rfc/rfc7493 : UTF-8, no duplicate names, no unpaired surrogates, double-safe numbers.
- YAML 1.2.2. [P, first 100k chars] https://yaml.org/spec/1.2.2/ : anchors/aliases, tags, unique keys. Alias expansion bombs, unsafe tag construction, and the 1.1 yes/no coercion are [B].
  Implies: restrict YAML to a JSON-equivalent subset (no tags, no aliases or bounded, core/JSON schema, unique keys), or treat YAML as authoring format only and ship canonical JSON. Specify int vs float, big ints, NaN, string length/indexing units, object key order, sort stability, regex dialect, error values.
- Disselkoen et al., "How We Built Cedar: A Verification-Guided Approach", 2024. [P] https://arxiv.org/abs/2407.01688 : executable Lean model + differential random testing + property tests; 4 validator bugs from proofs, 21 more from DRT/PBT. Best template.
- Haas et al., "Bringing the Web up to Speed with WebAssembly", PLDI 2017 [S] https://research.google/pubs/bringing-the-web-up-to-speed-with-webassembly/ ; Youn et al., SpecTec, PLDI 2024 [S] https://pldi24.sigplan.org/details/pldi-2024-papers/64/Bringing-the-WebAssembly-Standard-up-to-Speed-with-SpecTec : one formal source generates spec and interpreter; generated interpreter passes the applicable 2.0 tests.
- McKeeman, "Differential Testing for Software", Digital Technical Journal 10(1), 1998. [S] https://en.wikipedia.org/wiki/Differential_testing
- Knight, Leveson, "An Experimental Evaluation of the Assumption of Independence in Multiversion Programming", IEEE TSE 12(1), 1986. [S] https://libraopen.lib.virginia.edu/public_view/jd472w463 : independently written versions fail in correlated ways.
  Implies: agreement between interpreters is not correctness; need a reference semantics. Spec tests alone cover examples; add fuzzing across hosts.
- JSON Logic (jsonlogic.com) is a practical prior art; no academic study found. [B]

## 8. Tierless / multitier

- Weisenburger, Wirth, Salvaneschi, "A Survey of Multitier Programming", ACM CSUR 53(4), 2020. [S] https://scala-loci.github.io/publications/2020-csur/paper.pdf
- Cooper, Lindley, Wadler, Yallop, "Links: Web Programming Without Tiers", FMCO 2006. [S] (seen only in reference lists)
  Implies: these compile both sides from one program, so trust and versions are aligned. Sending programs as data between independently deployed services loses that; treat every received program as untrusted input, including one "you" sent that came back through a client. [B for the client-tampering point]

## 9. LLM code generation

- Gauthier / Aider, "LLMs are bad at returning code in JSON", 2024-08-14 (blog, vendor benchmark; author name [B]). [P] https://aider.chat/2024/08/14/code-in-json.html : 133 Python exercises; all tested models worse with code inside a JSON tool call, more syntax errors; strict mode didn't help. **Scope: Python source as a JSON string, not code expressed as JSON structure.**
- Tam et al., "Let Me Speak Freely?", 2024. [P] https://arxiv.org/abs/2408.02442 : format restrictions degrade reasoning; stricter = worse. Not a code study. (Rebuttals exist [B], not verified.)
- Zhang et al., "Benchmarking LLM Code Generation for Audio Programming with Visual Dataflow Languages", 2024. [P] https://arxiv.org/abs/2409.00856 : text metaprogramming more semantically correct than direct JSON graph generation. Confounded: JSON graph format vs a different language. Search snippet gave pass@1 0.345 (MaxMSP JSON) vs 0.463/0.417 (Python); Web Audio 0.080 vs 0.380/0.410 [S for numbers].
- Song et al., "Empirical Study for Structured Output Control in LLMs for Software Engineering", 2026. [P partial] https://arxiv.org/html/2606.09395v1 : syntax enforcement removes format errors, only modest correctness gains. No code-in-JSON comparison.
- **Gap:** no controlled study found comparing the same general-purpose semantics written as JSON AST vs textual syntax. Run this eval early; it tests a core claim.
- Cassano et al., "Knowledge Transfer from High-Resource to Low-Resource Programming Languages for Code LLMs" (MultiPL-T), 2023. [P] https://arxiv.org/abs/2308.09895
- Joel, Wu, Fard, "A Survey on LLM-based Code Generation for Low-Resource and DSL Programming Languages", 2024 (v3 2025). [P] https://arxiv.org/abs/2410.03981
- Zhou, Ye, Gao, Wei, Zheng, "DSL-Bench", Nov 2026 preprint. [P] https://arxiv.org/abs/2611.05168 : 18 DSLs, mean syntax pass 31.37%, semantic 11.64%; language matters far more than model; retrieval refinement +~16 points.
- Al Mazrouei, "Anka", Dec 2025 single-author preprint. [P] https://arxiv.org/abs/2512.23214 : new DSL learned from prompt, 99.9% parse, 95.8% on 100 tasks, beat Python on multi-step pipelines. Weak evidence (self-designed benchmark).
- Wang et al., "Grammar Prompting for DSL Generation", 2023. [P] https://arxiv.org/abs/2305.19234
- Geng, Josifoski, Peyrard, West, "Grammar-Constrained Decoding...", EMNLP 2023. [P] https://arxiv.org/abs/2305.13971
- Mündler, He, Wang, Sen, Song, Vechev, "Type-Constrained Code Generation with Language Models", 2025. [P] https://arxiv.org/abs/2504.09246 : compile errors more than halved.
  Implies: never ask the model to put the program in a JSON string; have it emit the structure itself (or fenced YAML). Publish a JSON Schema of the grammar for constrained decoding (recursive-schema support varies by provider [B]). Schema fixes shape, not names, arity or meaning. Keep semantics unsurprising (Lisp/JSON conventions), ship a short spec for in-context use, return structured errors with paths for repair. Bracket-heavy syntax: only anecdotes found about LLM paren errors.

## 10. Homoiconicity, macros, hygiene

- Kohlbecker, Friedman, Felleisen, Duba, "Hygienic Macro Expansion", LFP 1986. [S]
- Flatt, "Binding as Sets of Scopes", POPL 2016. DOI 10.1145/2837614.2837620. [S] https://users.cs.utah.edu/plt/scope-sets (needs identifiers carrying scope sets)
- Wand, "The Theory of Fexprs is Trivial", Lisp and Symbolic Computation 10(3), 1998. [S] https://en.wikipedia.org/wiki/Fexpr : adding fexprs makes contextual equivalence trivial.
  Implies: (a) plain strings cannot carry scopes; either no macros, expansion before shipping, or a defined gensym/resolution rule; (b) if operators can receive unevaluated arguments, static typing, validation and optimisation break; keep special forms a closed set, not injectable by host or sender; (c) macro expansion at the receiver is attacker-controlled computation: meter it; (d) string-vs-symbol-vs-literal-array ambiguity needs one normative rule.

## Questions the design should answer

- Q1. How is a literal array/string distinguished from a call/identifier?
- Q2. Who authenticates a shipped program, and which capabilities does it get (per program, not per interpreter)?
- Q3. Is termination promised? If not, what is the normative fuel/depth/size model?
- Q4. Are types enforced, advisory, or erased? What happens when type evaluation runs out of fuel?
- Q5. What is the normative JSON/YAML profile and number model?
- Q6. How are host-function and package versions identified and matched?
