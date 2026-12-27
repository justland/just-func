# `just-func` 0.1 grammar

Status: draft for review. Normative together with [semantics.md](./semantics.md).
The key words MUST, MUST NOT and MAY are used as in [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119).

A `just-func` source document is a JSON text.
This page defines which JSON texts are accepted (the parsing profile) and which accepted texts are programs (the grammar).
What a program means is in [semantics.md](./semantics.md).

## 1. Parsing profile

The profile is [I-JSON (RFC 7493)](https://www.rfc-editor.org/rfc/rfc7493) with these differences, spelled out in the rules below.

- **Stricter:** a byte order mark, a number that is not finite in binary64, and an integer token past 2^53 - 1 are refused, and depth and size are limited.
- **Looser:** noncharacters are accepted, and a number with more precision than binary64 holds is rounded.

The advice RFC 7493 gives to protocol designers (ignoring unknown members, how to write times and binary data) is not part of the profile.
An implementation MUST reject a document that breaks any rule below, and MUST NOT repair it.

| # | Rule |
|---|---|
| P1 | The document is one JSON value as defined by [RFC 8259](https://www.rfc-editor.org/rfc/rfc8259), with optional whitespace (space, tab, line feed, carriage return) around it and nothing else. No comments, trailing commas, single quotes, `NaN`, `Infinity`, hexadecimal numbers or leading zeros. |
| P2 | The text is UTF-8 without a byte order mark. |
| P3 | Names within one object are unique. Names are compared after unescaping, by code point. |
| P4 | Every string is a sequence of Unicode scalar values. A `\u` escape of a surrogate is accepted only as a high surrogate followed at once by a low surrogate; the pair denotes one scalar value. Noncharacters, such as U+FFFF and U+FDD0, are scalar values and are accepted. |
| P5 | Control characters U+0000 to U+001F appear in strings only as escapes. |
| P6 | A number token is converted to the nearest binary64 value, ties to even. The result MUST be finite. |
| P7 | A number token without a fraction and without an exponent MUST denote an integer of magnitude at most 9007199254740991 (2^53 - 1). |
| P8 | Negative zero does not exist: `-0`, `-0.0` and the like denote the number 0. |
| P9 | At most *depth* arrays and objects are open at any point (the depth budget, [semantics.md §9](./semantics.md#9-budgets)). |
| P10 | The total size of the documents of one run, in UTF-8 bytes, is at most the *source-bytes* budget. |

Errors, in the order they are checked:

1. P10 is checked before anything else is read: `source-limit-exceeded`.
2. P2 is checked on the whole text: `invalid-json`.
3. The text is then read from left to right, and the first violation found decides the error: `depth-limit-exceeded` for P9, `invalid-json` for every other rule. A duplicate name is found when its second occurrence has been read; a bad number when its token has been read.

A host whose JSON library cannot enforce P3, P4, P6 or P7 MUST NOT use it to read programs.
YAML, JSONC and JSON5 are not source formats. A tool may convert them to JSON ahead of time.

## 2. Notation

The grammar is written over the JSON data model, not over characters.

- `[A, B]` is a JSON array holding exactly A then B. `{ }` is a JSON object.
- `"abc"` is the JSON string `abc`. `null`, `true`, `false` are the JSON literals.
- `A | B` is A or B. `E?` is zero or one E. `E*` is zero or more. `E+` is one or more.
- `string`, `number`, `boolean` stand for any JSON value of that type; `json` stands for any JSON value.
- A rule in `<angle brackets>` constrains the characters inside a JSON string.

## 3. Documents

```ebnf
document   := ["just-func", version, use*, definition*, expression?] ;
version    := "0.1" ;
use        := ["use", identifier, specifier] ;
specifier  := string ;                       (* not empty; opaque to the language *)
definition := ["def", identifier, expression]
            | ["export", identifier, expression] ;
```

Every document names the language version it is written in.
The trailing `expression` is the document's *body*.

## 4. Expressions

```ebnf
expression  := literal | object | quote | variable
             | if | cond | and | or | let | do | fn
             | call ;

literal     := null | boolean | number | string ;
object      := { (string : expression)* } ;
quote       := ["quote", json] ;
variable    := ["$", name] ;
if          := ["if", expression, expression, expression?] ;
cond        := ["cond", clause+] ;
clause      := [expression, expression] ;
and         := ["and", expression+] ;
or          := ["or", expression+] ;
let         := ["let", [binding*], expression] ;
binding     := [identifier, expression] ;
do          := ["do", expression+] ;
fn          := ["fn", [parameter*], expression] ;
parameter   := identifier | [identifier, type] ;
type        := "any" | "null" | "boolean" | "number" | "integer"
             | "string" | "list" | "object" | "function" ;
call        := [name, expression*] ;         (* name is not a keyword *)
```

The three cases the earlier drafts left open are told apart by shape alone:

| JSON | Meaning |
|---|---|
| `"total"` | the text `total`. A JSON string is always text. |
| `["$", "total"]` | the value bound to the name `total`. |
| `["total", 1, 2]` | a call of the function bound to the name `total`. `["total"]` is a call with no arguments. |
| `["quote", ["total", 1, 2]]` | the list `["total", 1, 2]`. Nothing inside `quote` is evaluated. |

An array is never a list literal. `[]`, `[1, 2]` and `[["f"], 1]` are not expressions; write `["list"]`, `["list", 1, 2]` or `["quote", [1, 2]]`.
The first element of a call is a name written in the source. It is never computed.

## 5. Names

```ebnf
name        := <identifier> | <qualified> | <operator> ;
identifier  := <lower (lower | digit)* ("-" (lower | digit)+)*> ;
qualified   := <identifier ("/" identifier)+> ;
operator    := "+" | "-" | "*" | "/" | "==" | "!=" | "<" | "<=" | ">" | ">=" ;
lower       := <"a" … "z"> ;
digit       := <"0" … "9"> ;
```

- An `identifier` is what a program can bind: a module alias, a definition, a `let` binding, a parameter.
- A `qualified` name refers to an export of an imported module (`alias/name`) or to a host function (`namespace/name`, `namespace/sub/name`).
- An `operator` is the name of a core function.
- A segment of a `qualified` name MAY be a keyword or a reserved word, as in `test/eval` or `if/then`. The two lists below apply to a whole name.

### Keywords

These strings select a form when they are the first element of an array, and cannot be used as names:

```text
just-func  use  def  export  quote  $  if  cond  and  or  let  do  fn
```

### Reserved words

These identifiers are reserved for later versions. A 0.1 program can neither bind them nor refer to them:

```text
any  apply  boolean  catch  class  const  declare  doc  eval  false  for  function
impl  import  integer  interface  lambda  loop  macro  match  module  null  number
object  partial  pub  ratio  recur  set  string  take  throw  true  try  type  while
```

The names of the core functions ([semantics.md §7](./semantics.md#7-core-library)) cannot be bound either.
