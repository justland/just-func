# Evidence

Checked on 2026-12-27.

| ID | Claim | Status | Confidence | Source | Type |
|---|---|---|---|---|---|
| E1 | 11 parser setups read U+FFFF and U+FDD0, escaped or raw, and write them back | verified (run) | high | notes/parsers.md | experiment |
| E2 | Parsers differ on lone surrogates, duplicate names, a leading BOM, integers past 2^53, `1e400` and `-0` | verified (run) | high | notes/parsers.md | experiment |
| E3 | Node and Go write `1e20` as an integer token, which `just-func` refuses | verified (run) | high | notes/parsers.md | experiment |
| E4 | No stated reason for the ban on noncharacters in RFC 7493, its drafts or the JSON list | absence in what was searched | medium | notes/history.md, part 2 | mail archive |
| E5 | XML, a Pascal UTF-8 decoder and one JSON parser reject or alter some noncharacters | pages fetched by a subagent | medium | notes/history.md, part 3 | issue reports |
| E6 | Unicode: noncharacters are not illegal in interchange | verified | high | unicode.org/versions/corrigendum9.html | standard |
| E7 | "Noncharacters are not a problem; I don't know why these are mentioned in I-JSON" (2026) | verified | high | mailarchive.ietf.org/arch/msg/json/DeB_XhFIH_sCpRV839z1XGYr6mw/ | mail |
| E8 | The spec accepts noncharacters while naming I-JSON | verified | high | spec/grammar.md §1; conformance 02, 08, 18 | code |
