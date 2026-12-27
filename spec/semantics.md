# `just-func` 0.1 semantics

Status: draft for review. Normative together with [grammar.md](./grammar.md).
The key words MUST, MUST NOT and MAY are used as in [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119).

The aim of this page is that two implementations in different host languages give the same result, or the same error, for every program and every budget.
Where a rule looks arbitrary, it is there to remove a difference between hosts; the reasons are in [decisions.md](./decisions.md).

## 1. Model

A *host* is the program that embeds an implementation. A *run* takes:

- an *entry document* and, through a resolver, the documents it imports (§6);
- an *entry*: either "evaluate the body" or "call export *name* with these arguments" (§11);
- a *grant*: the host functions this run may call (§8);
- *budgets* (§9).

A run has two phases.

1. **Load.** Every document is read and checked (§3). Nothing is evaluated. A program with any load error does not start, even when the faulty part could never be reached.
2. **Evaluate.** Definitions are evaluated, then the entry (§4, §11).

The run ends with one value or one error (§10). There is no way for a program to catch an error.

Three rules hold everywhere:

- **Text is never code.** A string is text wherever it appears. No operation turns a string into a name, a function or a program.
- **Values are never code.** Evaluation applies to expressions written in a source document. A value produced at run time (an argument from the host, the result of a host function, a quoted list) is never evaluated, whatever its shape.
- **Names reach only the language.** A name resolves to a binding of the program, a core function, or a granted host function. An implementation MUST NOT look a name up in any host object, global, class, prototype or symbol table, and MUST hold its own tables in structures without inherited members.

## 2. Values

| Type | `type-of` | Values |
|---|---|---|
| null | `"null"` | `null` |
| boolean | `"boolean"` | `true`, `false` |
| number | `"number"` | finite IEEE 754 binary64 values, without negative zero |
| string | `"string"` | finite sequences of Unicode scalar values |
| list | `"list"` | finite sequences of values |
| object | `"object"` | finite sets of entries, each a string key and a value, keys unique |
| function | `"function"` | closures, core functions, host functions |

Values are immutable. A value that is not a function and contains no function is *data*. Data is exactly what JSON can carry under the parsing profile.

### 2.1 Numbers

There is one number type. An *integer* is a number with no fractional part and magnitude at most 9007199254740991.

- `+`, `-`, `*`, `/` are the IEEE 754 operations, round to nearest, ties to even.
- No operation yields NaN or an infinity. An operation whose IEEE result is not finite fails with `number-out-of-range`, except where this page names another error.
- An operation whose IEEE result is negative zero yields 0.

### 2.2 Strings

The unit of a string is the Unicode scalar value ("code point" below). Length, positions and costs count code points, never bytes or UTF-16 units. Strings are not normalized. Strings are ordered code point by code point; a proper prefix comes first.

### 2.3 Objects

The entries of an object are ordered by key, in string order (§2.2). This order is the only one: it is the order of `keys` and `values`, of evaluation inside an object expression, and of every traversal this page describes. The order in which a source document writes the keys has no effect.

### 2.4 Number to text

`str` writes a number as follows (the algorithm of ECMAScript `Number::toString`, radix 10).
Zero is `0`. A negative number is `-` followed by the text of its magnitude.
Otherwise let `k`, `n` and the digits `d1…dk` be such that `0.d1…dk × 10^n`, `d1 ≠ 0`, converts back to the same binary64 value, and `k` is as small as possible. If several digit strings of that length qualify, take the one closest to the number; if two are equally close, the one whose last digit is even.

The tie is real and hosts differ on it: `1125899906842624.25` is `1125899906842624.2`, although some number formatters give `…24.3`.

| Case | Text |
|---|---|
| `k ≤ n ≤ 21` | the digits, then `n − k` zeros |
| `0 < n < k` and `n ≤ 21` | the first `n` digits, `.`, the remaining digits |
| `−6 < n ≤ 0` | `0.`, then `−n` zeros, then the digits |
| otherwise, `k = 1` | `d1`, `e`, the sign of `n − 1` (`+` or `-`), the magnitude of `n − 1` |
| otherwise | `d1`, `.`, `d2…dk`, `e`, the sign of `n − 1`, the magnitude of `n − 1` |

### 2.5 Equality

`equal(a, b)` is defined by this procedure. Each time it starts, it charges 1 step (§9).

1. If `a` or `b` is a function: `type-mismatch`.
2. If the types differ: false.
3. null: true. boolean, number: same value.
4. string: if the lengths differ, false. Otherwise charge `len(a)` steps; true when the code points are the same.
5. list: if the lengths differ, false. Otherwise `equal` each pair of items in index order; false at the first pair that is not equal; else true.
6. object: if the numbers of entries differ, false. Otherwise charge the total `len` of the keys of `a`, in steps. If the key sequences differ, false. Otherwise `equal` each pair of values in key order; false at the first pair that is not equal; else true.

There is no coercion: `1` is not equal to `"1"`, `0` is not equal to `false`, `null` is equal only to `null`.

### 2.6 Size

Budgets measure values in *units*. `len(s)` is the length of the string `s`; `n(c)` is the number of items of a list or entries of an object.

- `size(v)`, the size of a whole value: 1 for null, a boolean, a number or a function; `1 + len(v)` for a string; 1 plus the sizes of the items for a list; 1 plus, for each entry, `len(key)` and the size of the value, for an object.
- The *nesting* of a value: 0 for anything that is not a list or an object; otherwise 1 more than the largest nesting among its items or values (1 when empty).

## 3. Load

Load reads each document under the [parsing profile](./grammar.md#1-parsing-profile), then checks it against the grammar and resolves every name. The checks below are made in the order given, and the first failure is the error of the run.

### 3.1 Scopes

A *scope* maps identifiers to bindings. Scopes nest:

- The **module scope** of a document holds its definitions. A definition is in scope in the items after it, and in the body. It is not in scope in its own expression, nor in earlier items.
- The aliases of a document are not bindings. An alias has no value; it is only the first segment of a qualified name (§3.3). It is known in the items after its `use`.
- `fn` adds a scope holding its parameters, around its body.
- Each binding of a `let` adds a scope holding its name, around the bindings after it and the body.

An inner binding hides an outer binding of the same name.

### 3.2 Checking a binding name

Applied to aliases, definition names, `let` names and parameter names.

1. The name is not a string, or not an `identifier`: `invalid-form` for a non-string, `invalid-identifier` otherwise.
2. The name is a keyword, a reserved word, or the name of a core function: `reserved-identifier`.
3. The name repeats an alias or definition of the same document, or a parameter of the same `fn`: `duplicate-definition`. (A `let` may bind a name twice; the later binding hides the earlier.)

### 3.3 Resolving a name

Applied to the name of a `variable` and of a `call`.

1. The name is not a `name`: `invalid-identifier`.
2. The name is a keyword or a reserved word: `reserved-identifier`.
3. An `identifier` resolves to the innermost binding in scope with that name; failing that, to the core function of that name. An `operator` resolves to its core function. An alias is not a binding: `["$", "m"]` and `["m"]` resolve to nothing when `m` is only an alias.
4. A `qualified` name whose first segment is an alias of this document resolves to the export of that module named by the rest, which MUST be a single identifier that the module exports. Any other `qualified` name resolves to the granted host function with exactly that name.
5. A name that resolves to nothing: `unknown-identifier`.

A host function that is registered but not granted does not exist for the run: step 5 applies.

### 3.4 Checking a document

1. The document is read (parsing profile).
2. It is not an array, has fewer than two elements, its first element is not `"just-func"`, or its second is not a string: `invalid-form`.
3. The version is not one the implementation supports: `unsupported-version`. This page defines `"0.1"`.
4. The remaining elements are checked in order, each one completely (steps 5 to 7) before the next is looked at. An array whose first element is `"use"` is an import; one whose first element is `"def"` or `"export"` is a definition; anything else is the body. An import after a definition or the body, a definition after the body, or anything after the body: `invalid-form`, found when that element is reached.
5. Import `["use", alias, specifier]`: not exactly three elements: `invalid-form`. The alias is checked (§3.2). The alias equals the first segment of the name of a granted host function: `reserved-identifier`. The specifier is not a string, or is empty: `invalid-form`. The module is loaded (§6).
6. Definition `[keyword, name, expression]`: not exactly three elements: `invalid-form`. The name is checked (§3.2). The expression is checked (§3.5) in the module scope as it stands before this definition. The name is then added.
7. The body is checked (§3.5).

### 3.5 Checking an expression

- null, boolean, number, string: nothing to check.
- Object: each value is checked, in key order.
- Array: it is empty, or its first element is not a string: `invalid-form`. If the first element is a keyword, the rule of that form below applies; `just-func`, `use`, `def` and `export` are not expressions: `invalid-form`. Otherwise the array is a call: its name is resolved (§3.3), then its arguments are checked from left to right.

| Form | Checks, in order |
|---|---|
| `quote` | Exactly two elements, else `invalid-form`. The second is not checked. |
| `$` | Exactly two elements and the second a string, else `invalid-form`. The name is resolved (§3.3). |
| `if` | Three or four elements, else `invalid-form`. Each expression, left to right. |
| `cond` | At least two elements, else `invalid-form`. For each clause in order: an array of exactly two elements, else `invalid-form`; then its two expressions. |
| `and`, `or`, `do` | At least two elements, else `invalid-form`. Each expression, left to right. |
| `let` | Exactly three elements and the second an array, else `invalid-form`. For each binding in order: an array of exactly two elements, else `invalid-form`; its name (§3.2); its expression, in the scope before this binding. Then the body. |
| `fn` | Exactly three elements and the second an array, else `invalid-form`. For each parameter in order: a string, or an array of exactly two elements, else `invalid-form`; its name (§3.2); its type, if given, is one of the `type` strings, else `invalid-form`. Then the body. |

## 4. Evaluation

### 4.1 Order, depth and steps

Evaluation is strict and sequential. Sub-expressions are evaluated from left to right, object values in key order, and all arguments before the function is applied. Nothing is evaluated twice, and nothing is evaluated that these rules do not require.

Each evaluation has a *depth*. The expression of a definition and the body are evaluated at depth 1. A sub-expression is evaluated at one more than the depth of the expression it is part of. The body of a closure is evaluated at one more than the depth of the call expression that applied it; when a core function (`map`, `filter`, `reduce`) applies it, that is the call expression of the core function; when the host applies it (§11), that depth is 0.

To evaluate an expression at depth `d`:

1. If `d` exceeds the depth budget: `depth-limit-exceeded`.
2. Charge 1 step.
3. Proceed by form (§4.2).

### 4.2 Forms

| Form | Value |
|---|---|
| literal | The value written. |
| object | Evaluate each value in key order. Charge `1 + n` memory. The object with those entries. |
| `["quote", j]` | `j` as data: arrays are lists, objects are objects. No part of it is evaluated; no memory is charged. |
| `["$", name]` | The value the name resolves to. A core or host function name gives that function as a value. |
| `["if", c, a, b]` | Evaluate `c`. It MUST be a boolean, else `type-mismatch`. When true, the value of `a`; when false, the value of `b`, or null when `b` is absent. Only one branch is evaluated. |
| `["cond", [c1, e1], …]` | Evaluate `c1`, `c2`, … in order; each MUST be a boolean, else `type-mismatch`. At the first true `ci`, the value of `ei`. If none is true, null. |
| `["and", e1, …]` | Evaluate in order; each value MUST be a boolean, else `type-mismatch`. False at the first false; otherwise true. |
| `["or", e1, …]` | Evaluate in order; each value MUST be a boolean, else `type-mismatch`. True at the first true; otherwise false. |
| `["let", [[x1, e1], …], body]` | Evaluate `e1`, bind `x1`, evaluate `e2` with `x1` in scope, and so on. The value of `body`. |
| `["do", e1, …, en]` | Evaluate all in order. The value of `en`. |
| `["fn", params, body]` | Charge 1 memory. A closure over the current bindings. The body is not evaluated. |
| `[name, a1, …, an]` | Evaluate `a1` … `an`. Take the value the name resolves to; if it is not a function: `not-callable`. Apply it to the argument values (§5). |

There is no truthiness: a condition that is not a boolean is an error, never "falsy".

## 5. Functions

A function value is a closure, a core function or a host function. Functions can be bound, passed and returned like any value. They cannot be compared (§2.5), passed to a host function (§8) or returned to the host (§11).

### 5.1 Applying a closure

1. The number of arguments differs from the number of parameters: `arity-mismatch`.
2. For each parameter with a type, from left to right, the argument MUST have that type, else `type-mismatch`. `any` accepts every value; `integer` accepts integers (§2.1); the other types are those of §2.
3. The `fn` expression that created the closure is already being applied in this run: `recursion-not-allowed` (§5.2).
4. The body is evaluated with the parameters bound, in the scope where the `fn` expression was evaluated.

### 5.2 No recursion

A program cannot recurse, by two rules:

- A definition is not in scope in its own expression (§3.1), so a function cannot name itself.
- A closure cannot be applied while another application of a closure created by the *same `fn` expression* is in progress, even if the two closures differ. This stops recursion built from self-application.

With no recursion and no loop construct, every program terminates. The budgets (§9) bound how long that takes.

### 5.3 Applying a core or host function

A core function checks, in this order: the number of arguments (`arity-mismatch`); the type of each argument, from left to right (`type-mismatch`); then the conditions listed for it in §7. It then charges its cost and computes.
Host functions are applied as described in §8.

## 6. Modules

A document is a module. `["use", alias, specifier]` imports the module the *resolver* returns for the specifier.

The resolver is supplied by the host. It takes the specifier and the id of the importing document and returns either nothing, or an *id* and the document text. The language gives a specifier no meaning. Without a resolver from the host, nothing resolves. The id identifies the module for the run; the host gives the entry document an id as well.

The *import chain* of a document is the entry document, then each importer in turn, down to and including the document itself. The chain of the entry document has length 1; that of a module it imports has length 2. An import is handled in this order:

1. The resolver returns nothing: `module-not-found`.
2. The id is that of a document on the import chain of the importer (the document imports itself, directly or through others): `import-cycle`.
3. The id is that of a module already loaded in this run: that module is used. It is not read, charged or evaluated again.
4. The import chain of the new module would be longer than the depth budget: `depth-limit-exceeded`.
5. The document is charged to the source-bytes budget (§9), then read and checked (§3.4), its own imports included.

A program refers to an export as `alias/name`. Definitions made with `def` are private; only `export` definitions can be reached from another document.

An implementation MUST NOT fetch anything over a network to resolve an import. Remote modules are not part of 0.1.

Evaluation order: before a document's own definitions are evaluated, the modules it imports are evaluated, in the order of its `use` items, each at most once per run. Then its definitions, in order. The body of an imported module is not evaluated.

All modules of a run share the run's grant and budgets.

## 7. Core library

These 43 functions are the whole default environment. All are pure. None reads a clock, a random source, the environment, the file system or the network.

In the tables, "steps" and "memory" are charged in addition to the step of the call expression (§9). `len` and `n` are as in §2.6. An *integer* is as in §2.1. Arguments are named in order.

### 7.1 Numbers

| Function | Arguments | Result | Errors after type checks |
|---|---|---|---|
| `+` | 0 or more numbers | the sum, added left to right; 0 for none | `number-out-of-range` |
| `-` | 1 or more numbers | one: its negation; else the first minus each of the others, left to right | `number-out-of-range` |
| `*` | 0 or more numbers | the product, multiplied left to right; 1 for none | `number-out-of-range` |
| `/` | 2 or more numbers | the first divided by each of the others, left to right | a divisor is 0: `division-by-zero`; `number-out-of-range` |
| `div` | integer `a`, integer `b` | `floor(a / b)`, exactly | `b` is 0: `division-by-zero` |
| `mod` | integer `a`, integer `b` | `a − b × floor(a / b)`; has the sign of `b` | `b` is 0: `division-by-zero` |
| `rem` | integer `a`, integer `b` | `a − b × trunc(a / b)`; has the sign of `a` | `b` is 0: `division-by-zero` |
| `abs` | number | the magnitude | |
| `floor` | number | the largest whole number not above it | |
| `ceil` | number | the smallest whole number not below it | |
| `round` | number | the nearest whole number; a tie goes away from zero | |
| `trunc` | number | the whole part | |
| `min`, `max` | 1 or more numbers | the smallest, the largest | |

In a left-to-right chain, each step is checked before the next: `["/", 1, 0, 0]` fails at the first divisor. Steps 0, memory 0 for all of them.

### 7.2 Comparison and logic

| Function | Arguments | Result | Steps |
|---|---|---|---|
| `==` | 2 or more values | `equal` (§2.5) on each neighbouring pair, left to right; false at the first pair that is not equal, without comparing the rest; else true | those of `equal` |
| `!=` | 2 values | the negation of `equal` | those of `equal` |
| `<`, `<=`, `>`, `>=` | 2 or more values, all numbers or all strings | true when every neighbouring pair is in that order | for strings, the sum over all neighbouring pairs of the smaller `len`; for numbers 0 |
| `not` | boolean | the other boolean | 0 |

Arguments to an ordering function that are neither all numbers nor all strings: `type-mismatch`. Memory 0 for all.

### 7.3 Strings

| Function | Arguments | Result | Steps | Memory |
|---|---|---|---|---|
| `str` | 0 or more of string, number, boolean | the texts joined: a string as is, a number by §2.4, a boolean as `true` or `false` | `len(result)` | `1 + len(result)` |
| `split` | string `s`, string `sep` | the list of pieces of `s` between occurrences of `sep`, found left to right without overlap; `k` pieces | `len(s) + len(sep)` | `1 + k`, plus `1 + len(piece)` for each piece |
| `join` | list of strings, string `sep` | the items joined with `sep` between them | `n(list) + len(result)` | `1 + len(result)` |
| `contains` | string `s`, string `sub` | whether `sub` occurs in `s` | `len(s) + len(sub)` | 0 |
| `to-number` | string | the number the string denotes, or null | `len(s)` | 0 |

- `split`: an empty `sep` is `invalid-argument`. `["split", "", ","]` is `[""]`.
- `join`: an item that is not a string is `type-mismatch`.
- `to-number`: the string denotes a number when it is, in full, a number token accepted by parsing rules P1, P6 and P7. No surrounding whitespace, no `+` sign.

### 7.4 Strings, lists and objects

| Function | Arguments | Result | Steps | Memory |
|---|---|---|---|---|
| `length` | string, list or object | `len` or `n` | 0 | 0 |
| `slice` | string or list `c`, integer `start`, optional integer `end` (default: the length) | the part from position `start` up to, not including, `end` | string: `end`; list: `end − start` | `1 + end − start` |
| `get` | list and integer, or object and string; optional default | the item at that 0-based position, or the value of that key; when there is none, the default, or null | object: `len(key)`; list: 0 | 0 |
| `type-of` | any value | the type name of §2 | 0 | 0 |

- `slice`: unless `0 ≤ start ≤ end ≤ length`: `invalid-argument`.
- `get`: a list with a key that is not an integer, or an object with a key that is not a string: `type-mismatch`. A negative position has no item.

### 7.5 Lists

| Function | Arguments | Result | Steps | Memory |
|---|---|---|---|---|
| `list` | 0 or more values | the list of them | 0 | `1 + n` |
| `concat` | 0 or more lists | the items of each, in order | `n(result)` | `1 + n(result)` |
| `range` | integers `end`; or `start`, `end`; or `start`, `end`, `step` | `start`, `start + step`, … for as long as the value is below `end` (`step > 0`) or above `end` (`step < 0`); `start` defaults to 0, `step` to 1 | `n(result)` | `1 + n(result)` |
| `reverse` | list | the items in reverse order | `n` | `1 + n` |
| `map` | function `f`, list | the list of `f(item)` for each item, in order | `n(list)` | `1 + n(list)` |
| `filter` | function `f`, list | the items for which `f(item)` is true, in order | `n(list)` | `1 + n(result)` |
| `reduce` | function `f`, value `init`, list | `acc` after setting `acc = init` and then `acc = f(acc, item)` for each item, in order | `n(list)` | 0 |

- `range`: a `step` of 0 is `invalid-argument`.
- `filter`: a result of `f` that is not a boolean is `type-mismatch`.
- `map`, `filter` and `reduce` charge their steps, and `map` its memory, before the first application. `filter` charges its memory after the last application. Applications are made one after another (§5).
- `map` and `filter` build their list after the last application. A result nested too deep (§9) is found then, not when the item that makes it so is produced.
- `range` charges before it builds anything.

### 7.6 Objects

| Function | Arguments | Result | Steps | Memory |
|---|---|---|---|---|
| `has` | object, string `key` | whether the object has that key | `len(key)` | 0 |
| `keys` | object | the list of keys, in order | `n` | `1 + n` |
| `values` | object | the list of values, in key order | `n` | `1 + n` |
| `assoc` | object, string `key`, value | the object with that key set to the value | `n(object) + len(key)` | `1 + n(result)` |
| `dissoc` | object, string `key` | the object without that key | `n(object) + len(key)` | `1 + n(result)` |
| `merge` | 0 or more objects | one object with the entries of all; for a repeated key the last wins | for each argument, `n` plus the total `len` of its keys | `1 + n(result)` |

Object keys are text. `"__proto__"`, `"constructor"`, `""` and every other string are ordinary keys.

## 8. Capabilities

A program can do nothing but compute, unless the host gives it more.

- The host keeps a *registry* of host functions. Each has a `qualified` name, a function over data, and a *cost* in steps (0 or more).
- Each run has a *grant*: the names of the registry entries that run may use. The grant belongs to the run, not to the interpreter. The default grant is empty.
- A granted host function is called like any function: `["ns/name", …]`, or taken as a value with `["$", "ns/name"]`.

Applying a host function:

1. Every argument MUST be data, else `type-mismatch`.
2. Charge the function's cost plus the `size` of every argument, in steps.
3. The host function runs. If it reports failure, or returns something that is not data (for example a non-finite number, anywhere in the result): `host-failure`. Nothing of the host's own error (text, type, stack) is given to the program, and none of it need be put in the error.
4. A result whose nesting exceeds the depth budget: `depth-limit-exceeded`.
5. Charge the `size` of the result, in memory. Negative zero in the result becomes 0.

A function that is charged past the step budget in step 2 does not run.

The registry MUST NOT change during a run. A host function receives values and returns a value; it is not given access to the program, the scope or the interpreter.

What a granted function does with its arguments (open a file, send a request) is the host's responsibility. The language limits what a program can ask for, not whether the asking is wise.

## 9. Budgets

Every run is bounded by five budgets. Each has a default, and a host MAY set any of them per run. The counters and what is charged to them are part of the language: two implementations given the same program and the same budgets MUST fail at the same point with the same error, or both succeed.

| Budget | Default | Bounds | Error |
|---|---|---|---|
| steps | 1000000 | work done | `step-limit-exceeded` |
| depth | 128 | nesting, see below | `depth-limit-exceeded` |
| memory | 1000000 | units allocated, in total | `memory-limit-exceeded` |
| output | 100000 | `size` of the result | `output-limit-exceeded` |
| source-bytes | 262144 | UTF-8 bytes of all documents loaded | `source-limit-exceeded` |

**Steps.** The counter starts at 0. It is charged:

- 1 for each evaluation of an expression (§4.1);
- the steps of each core function applied (§7), and of `equal` (§2.5);
- for each host function applied, its cost plus the size of its arguments (§8).

**Memory.** The counter starts at 0 and never decreases; it measures allocation, not what is still in use. It is charged:

- `1 + n` for each object expression evaluated, 1 for each `fn` expression evaluated;
- the memory of each core function applied (§7);
- the `size` of each result of a host function (§8), and of each argument the host passes to an export (§11).

A charge is made before the work it pays for. If a charge would take a counter above its budget, the run fails with that budget's error and the work is not done. A counter exactly equal to its budget is within it. When one operation charges both, steps are charged first.

**Depth.** One number bounds four things; exceeding any is `depth-limit-exceeded`:

1. the arrays and objects open at any point of a source document (parsing rule P9);
2. the depth of an evaluation (§4.1);
3. the nesting of a list or object (§2.6): a value nested deeper cannot be built, by the program or by the host. The check is made when the value is built, after the charges of the operation that builds it;
4. the length of an import chain (§6).

**Output.** When the entry has produced its value, its `size` MUST NOT exceed the output budget (§11).

**Source bytes.** Each document is charged when it is first loaded, before it is read.

Loading charges no steps and no memory. Limit errors cannot be caught, like every other error.

Time is not a budget of the language, because two hosts cannot agree on it. A host MAY stop a run from outside, for example on a deadline; that outcome is outside this specification. An implementation MAY refuse a budget larger than it can honour, before the run starts.

## 10. Errors

A failed run reports one error: an object with a `type` and a `message`.

```json
{ "type": "type-mismatch", "message": "if: the condition must be a boolean" }
```

`type` is one of the codes below and is the only normative part. `message` is for people; its wording is not specified, and it MUST NOT contain host stack traces, host paths or other host internals. An implementation MAY add other members, such as the location of the expression.

| Code | Raised when |
|---|---|
| `source-limit-exceeded` | the documents are larger than the source-bytes budget |
| `invalid-json` | a document breaks the parsing profile |
| `invalid-form` | a document or one of its forms does not match the grammar |
| `unsupported-version` | a document names a version the implementation does not support |
| `invalid-identifier` | a name is not written as the grammar requires |
| `reserved-identifier` | a keyword, reserved word or core function name is bound, or a keyword or reserved word is used as a name |
| `duplicate-definition` | a document defines a name twice, or a `fn` repeats a parameter |
| `unknown-identifier` | a name resolves to nothing, including a host function that is not granted and an export that does not exist |
| `module-not-found` | the resolver has no module for a specifier |
| `import-cycle` | a document imports itself, directly or through others |
| `type-mismatch` | a value has the wrong type for where it is used |
| `arity-mismatch` | a function is applied to the wrong number of arguments |
| `not-callable` | the name of a call is bound to a value that is not a function |
| `invalid-argument` | an argument has the right type and a value the function cannot accept |
| `division-by-zero` | a divisor is 0 |
| `number-out-of-range` | arithmetic produced a value that is not finite |
| `recursion-not-allowed` | a function was applied while already being applied |
| `host-failure` | a host function failed or returned something that is not data, or the host passed an argument that is not data |
| `invalid-result` | the value of the entry is, or contains, a function |
| `step-limit-exceeded`, `depth-limit-exceeded`, `memory-limit-exceeded`, `output-limit-exceeded` | a budget was exceeded (§9) |

## 11. Host interface

How a host passes these things is up to each implementation. What happens is not.

1. **Load** the entry document and everything it imports (§3, §6).
2. If the entry is a call: the name MUST be an export of the entry document, else `unknown-identifier`. Each argument is data supplied by the host, taken in order: one that is not data (for example a non-finite number) is `host-failure`; one nested deeper than the depth budget is `depth-limit-exceeded`. Then charge the `size` of all the arguments, in memory. Negative zero in an argument becomes 0.
3. **Evaluate** the modules (§6), ending with the definitions of the entry document.
4. If the entry is the body: evaluate it; a document without a body gives null. If the entry is a call: the export's value MUST be a function, else `not-callable`; apply it to the arguments (§5).
5. **Result.** If the value is or contains a function: `invalid-result`. If its `size` exceeds the output budget: `output-limit-exceeded`. Otherwise the value is the result of the run.

A program receives outside input in two ways only: as arguments to an export, and as results of host functions. Both are data and stay data (§1). A host MUST NOT build a program by inserting outside input into a document.

Each run starts from nothing: no binding, value or counter carries over from another run.

An implementation MUST be able to report the steps and memory charged by a run that succeeded. The conformance suite uses them to check the cost rules.

## 12. Conformance

An implementation conforms to 0.1 when it gives the expected result or error `type` for every case of the [conformance suite](../conformance/README.md), run as that page describes.
The suite is data, so that an implementation in any host language can run it.
Where this page and the suite disagree, that is a defect in one of them; report it rather than follow either.
