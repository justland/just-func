# Evidence

Full source lists and verification marks are in `notes/angle-*.md`. E1-E5 were checked locally on 2026-12-26 against default-branch heads.

| ID | Claim | Status | Confidence | Source | Type |
|---|---|---|---|---|---|
| E1 | `["/",25,3,2]`: schema text says 4; Python returns 4.1666...; PHP builds ratio 25/6 | verified (Python run, PHP read) | high | schema, just-func-python, just-func-php | code |
| E2 | A bare string is a literal in the schema and PHP, a variable in Python (literals need inner quotes) | verified | high | `justfunc/reader.py` | code |
| E3 | Python: `["==",2,2,2]` is false; 3-element `if` fails; a null binding reads as unbound | verified (run) | high | `notes/p3.py` | code |
| E4 | Schema rejects `["str","a"]`, `["not",true]`, `["list",1]`, `["partial",["+",1]]` (two `oneOf` branches match) and accepts `["system","rm"]` as a variable assignment | verified (run, ajv 8) | high | `notes/p2.mjs.txt` | code |
| E5 | PHP `execute` takes any array and uses its first value as the operator, so an object decoded as an associative array runs as code | read only, PHP not installed | medium | `php/ExecutionContext.php` | code |
| E6 | Name lookup reaching host objects has caused code execution in JSON expression engines | verified | high | GHSA-8gq3-vp5j-2grp, GHSA-m9hw-7xfv-wqg7 | advisory |
| E7 | JSONLogic implementations diverge widely on a shared suite | page fetched | high | json-logic.github.io/compat-tables | benchmark |
| E8 | JSON parsers disagree with each other | abstract/index | medium | Seriot 2016; Moller et al. 2024 | paper |
| E9 | Terminating languages still do not bound time or memory | index | medium | Dhall, Starlark docs | official docs |
| E10 | LLM authorship of JSON-AST code is unstudied | absence | low | notes/angle-papers.md | survey |
| E11 | datalogic-rs ships PHP, Python, Node, Wasm bindings; 97 stars, pushed 2026-12-23 | verified | high | GitHub API | code |
