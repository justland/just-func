# RFC 7493 (I-JSON): rules, reasons, and why noncharacters

Fetched 2026-12-27. All sources below were fetched unless marked "not verified".

## Source keys

- [7493] https://www.rfc-editor.org/rfc/rfc7493.txt 
- [7159] https://www.rfc-editor.org/rfc/rfc7159.txt
- [8259] https://www.rfc-editor.org/rfc/rfc8259.txt
- [3339] https://www.rfc-editor.org/rfc/rfc3339.txt
- [9839] https://www.rfc-editor.org/rfc/rfc9839.txt
- Drafts: https://www.ietf.org/archive/id/draft-bray-i-json-00.txt (also -01) and https://www.ietf.org/archive/id/draft-ietf-json-i-json-00.txt (to -06)
- Mail: official list archive, one file per month, via `rsync rsync.ietf.org::mailman-archive/json/`. Cited as [mail YYYY-MM]. Web copy for some months: https://www.ietf.org/ietf-ftp/ietf-mail-archive/json/YYYY-MM.mail (checked for 2013-06/07/08, 2014-04, 2015-01, 2022-02). The mailarchive.ietf.org search page returned 403.

## Part 1: each rule

The RFC's only general reason: these idioms "are likely to lead to interoperability problems and software breakage, particularly when a program receiving JSON data uses automated software to map it into native programming-language structures or database records" (section 1). [7493]

### R1. UTF-8
- Asks: "I-JSON messages MUST be encoded using UTF-8".
- Prevents: a receiver that only reads UTF-8 failing on UTF-16 or UTF-32.
- Reason: not in 7493. 7159 8.1 gives it: "there are many implementations that cannot successfully read texts in other encodings". [7159]
- BOM: 7493 says nothing. 7159 and 8259 say senders MUST NOT add one, parsers MAY ignore it. [7159] [8259]

### R2. No surrogates
- Asks: names and strings "MUST NOT include code points that identify Surrogates or Noncharacters". Escapes count too: "\uDEAD" is invalid, "\uD800\uDEAD" is legal.
- Prevents: a lone surrogate cannot be stored in well-formed UTF-8. Languages with UTF-16 strings can hold it, others cannot.
- Reason: 7493 gives only the example. 7159 8.2: behaviour is "unpredictable", for example different string lengths or "fatal runtime exceptions". [7159]
- 9839 section 3: behaviour "differs among programming-language implementations, even between different API calls in the same language". [9839]

### R3. No noncharacters
- Asks: same sentence as R2. These are 66 code points: U+FDD0..U+FDEF and the last two of each plane.
- Prevents: no concrete problem is named anywhere I found. See Part 2.
- Reason: none in 7493.

### R4. Number magnitude and precision
- Asks: messages "SHOULD NOT include numbers that express greater magnitude or precision than an IEEE 754 double precision number provides". A sender "cannot expect a receiver to treat" an integer outside [-(2**53)+1, (2**53)-1] as exact. For more, "it is RECOMMENDED to encode them in JSON string values".
- Prevents: languages with doubles (JavaScript) silently rounding large integers that int64 or bignum languages keep.
- Reason: yes, in 2.2: double is widely used, and "the limited scope of JavaScript numbers". [7493]
- Erratum 5354 (Reported, not verified by the RFC Editor) says the bound should be 2**53. https://www.rfc-editor.org/errata/rfc7493

### R5. No duplicate member names
- Asks: "Objects in I-JSON messages MUST NOT have members with duplicate names", compared after unescaping.
- Prevents: parsers disagreeing on which value wins.
- Reason: not in 7493. 7159 section 4: many report the last pair, others fail, others report all. [7159]

### R6. Member order
- Asks: order "does not change the meaning". A receiver "MAY treat" two messages that differ only in order as equivalent. This is not a MUST on senders.
- Prevents: protocols that depend on order, which some libraries do not expose.
- Reason: not in 7493. 7159 section 4: libraries "differ as to whether or not they make the ordering of object members visible". [7159]

### R7. Reject and signal errors
- Asks: receivers may reject bad messages. Protocols can require it. Designers "SHOULD provide a way" to tell the sender.
- Reason: yes, section 3: receivers "can avoid ambiguous semantics". Section 5 adds a possible security benefit. [7493]
- Early draft was stricter: "software MUST NOT trust nor act on" the content (bray-00 section 3).

### R8. Top-level value
- Asks: any value is allowed. Designers "SHOULD NOT use top-level JSON texts that are neither objects nor arrays".
- Prevents: old RFC 4627 parsers that reject a bare string or number.
- Reason: yes, stated in 4.1. [7493]
- History: drafts first wanted an object at top level. Bray wrote that objects suit Must-Ignore [mail 2014-04]. Others said the limit rejects what nearly all parsers accept [mail 2014-04, 2014-05]. It was dropped in ietf-01 [mail 2014-05].

### R9. Must-Ignore
- Asks: no I-JSON MUST on all messages. It defines the policy ("MUST NOT treat this as an error condition") and suggests objects at top level and ignoring unknown names.
- Prevents: old receivers breaking when a protocol adds fields. Strict decoders in typed languages are the usual case (that last sentence is my inference).
- Reason: yes, 4.2: Must-Understand is "overly restrictive and brittle". [7493]

### R10. Time and duration
- Asks: "RECOMMENDED" strings in ISO 8601 as in RFC 3339, uppercase letters, timezone "included not defaulted", seconds kept even when "00". Durations use the RFC 3339 Appendix A "duration" production.
- Prevents: JSON has no date type, so each language guesses the format, case, or zone.
- Reason: not in 7493. 3339 allows lowercase t and z [3339]. In IESG review Stephen Farrell asked about "00" seconds and default timezone [mail 2015-01]. Bray then added both rules, "Per Stephen" [mail 2015-01].

### R11. Binary as base64url
- Asks: "RECOMMENDED" base64url in a string (RFC 4648 section 5).
- Prevents: each side picking a different binary encoding.
- Reason: not in 7493. In the WG, Carsten Bormann said base64url "has advantages" elsewhere and should be the one if one is picked [mail 2014-07]. Ladislav Lhotka asked why not base64. The chairs found no consensus to change [mail 2014-08].

### R12. Other items
- Security: "no additional security considerations specific to I-JSON". [7493]
- Gone before the RFC: self-identification member "urn:ietf:i-json", a media type profile, and SHOULD NOT for compatibility and control characters (bray-00). The SHOULD NOTs are absent from bray-01.
- NaN and Infinity are already banned by the JSON grammar. [7159]

## Part 2: why noncharacters

### Answer
No stated reason exists in the RFC, the drafts, or the list mail I searched (json list 2013 to 2026). The ban was Tim Bray's choice, part of a general "no bad Unicode" rule. No incident or parser failure was offered for it. That last part is a reading of the record, not a quote.

### Timeline
- 2013-06-07: Paul Hoffman argued against banning them in base JSON: "Do we *really* want to prohibit" {"End of data marker":"\uFFFF"}. [mail 2013-06]
- 2013-06-09: Bray listed "non-character codepoints and naked surrogates" as abuse that "will predictably lead to consequences". His example was a Python failure raised by Bormann. I did not check that the example involved noncharacters. [mail 2013-06]
- 2013-06-24: Bray: "I meant Surrogates or Noncharacters (per Unicode section 2.4)". John Cowan preferred "to exclude only the surrogates, not the non-characters". [mail 2013-06]
- 2013-06-26: Bormann, on noncharacters: "Is that an actual interoperability issue? I haven't seen it." [mail 2013-06]
- 2013-07-03: Bray's first outline left "BOMs? Non-characters?" open. It linked a strawman at tbray.org/tmp/i-json.html, which now returns 404. [mail 2013-07]
- 2013-07-11: draft-bray-i-json-00 is the first Internet-Draft with the word. It already has the MUST NOT, section 2.2. [drafts]
- 2013-07-17: Bray: "I've never met anyone who regarded payloads containing non-characters as anything but an egregious bug." This is the closest thing to a reason. [mail 2013-07]
- 2013-08-22: After draft-00, Bray asked whether noncharacters belong with surrogates and whether software is apt to "barf". He quoted Unicode 6.2 text saying they are "forbidden for use in open interchange". [mail 2013-08]
- Same day: Cowan replied that Corrigendum #9 had changed that text, "I know of no APIs that treat them specially. So I would say no to both questions." Nico Williams agreed that only surrogates matter. Bormann pointed to a parser that rejected them: https://github.com/couchdeveloper/JPJson/issues/4 [mail 2013-08]
- 2013-10: Bray said draft-01 says little more than that the interop problems "called out in 4627 draft, you MUST NOT do". [mail 2013-10] But 7159 never mentions noncharacters. [7159]
- 2014-04/05: WG topic "Unicode" asked if the wording was correct. Only Cowan and Bray answered, about wording. The chair noted this. [mail 2014-04, 2014-05]
- 2014-05-21: Jacob Davies: most Java libraries fail on at least one of number range, duplicate keys, "and non-characters". This reports that libraries do not enforce or handle them; no detail given. [mail 2014-05]
- 2015-01: IESG (Barry Leiba, Farrell) asked only where the terms are defined. The Unicode reference was added. [mail 2015-01]

### Later
- 2022 erratum 6861 (Reported): the rule misses a top-level string. Bray leaned to accept, Hoffman said reject as a breaking change. [mail 2022-02] https://www.rfc-editor.org/errata/rfc7493
- The errata page shows only 5354 and 6861. Neither questions noncharacters.
- 2026-05: Bormann: "Noncharacters are not a problem; I don't know why these are mentioned in I-JSON." https://mailarchive.ietf.org/arch/msg/json/DeB_XhFIH_sCpRV839z1XGYr6mw/ (also [mail 2026-05])

### RFC 9839 (2025, Bray and Hoffman)
- Calls noncharacters "problematic". Unicode "asserts repeatedly that they are not designed or used for open interchange" (2.2.3).
- "Noncharacters and legacy controls are unlikely to cause software failures, but they cannot usefully be displayed to humans, and they can be used in attacks based on attempting to display text that includes them" (section 3). No attack is cited there.
- Its "Unicode Scalars" subset keeps them; "XML Characters" drops only U+FFFE and U+FFFF; "Unicode Assignables" drops all. [9839]
- Bray's blog lists I-JSON as excluding surrogates and noncharacters: https://www.tbray.org/ongoing/When/202x/2025/08/14/RFC9839

### Unicode
- Corrigendum #9 (2013-01): noncharacters "are not illegal in interchange nor do they cause ill-formed Unicode text". The old wording had led to "inappropriate over-rejection". https://www.unicode.org/versions/corrigendum9.html
- Core spec 16.0, 23.7: "not recommended for use in open interchange", yet "not illegal in interchange". Do not just delete them. U+FFFD replacement is good practice. U+FFFF is useful as a sentinel. https://www.unicode.org/versions/Unicode16.0.0/core-spec/chapter-23/
- FAQ: not intended for interchange; deleting them "can lead to security problems". https://www.unicode.org/faq/private_use.html

## Part 3: reported dangers (noncharacters, U+FFFE, BOM)

- Deletion by a filter is a security risk (Unicode, above). That is a risk of silent removal, not of passing them through.
- U+FFFE is the byte-swapped form of the BOM U+FEFF. At the start of a UTF-16 stream it signals reversed byte order (core spec 23.7). Not an issue for correct UTF-8.
- XML 1.0 forbids U+FFFE and U+FFFF. A tool's XML output with U+FFFF was rejected by expat: https://github.com/redhat-et/ripwire/pull/1041
- A Free Pascal UTF-8 decoder turns raw U+FFFE/U+FFFF into "?", also in JSON imports: https://github.com/frostney/GocciaScript/issues/2207
- JPJson rejected them by default while other parsers passed them (2013, link above).
- So the real interop risk found is that some software rejects or alters them. I found no CVE or JSON parser exploit caused by noncharacters. I only did two web searches and did not search a CVE database, so absence is not proven.
- BOM: the JSON RFCs cover it (R1). I did not research BOM bug reports further.

## Not verified / not found
- Bray's 3 July 2013 strawman page: 404, content unknown.
- Any private or in-meeting discussion: not searched (IETF meeting minutes not read).
- Other lists (for example apps-discuss): not searched.
- "Why" items marked as inference above.
