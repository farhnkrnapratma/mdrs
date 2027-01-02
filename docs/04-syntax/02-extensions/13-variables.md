# Variables

A document can declare typed variables in a `:::define` block and use them anywhere in the text with `${…}`. Expressions are evaluated on the server during rendering, so readers only ever see the result.

Interpolation is opt-in: `${…}` and inline conditionals (`${if …}`) only do anything in a document that starts with a `:::define` block holding at least one entry. In any other document they are ordinary text, exactly as in plain Markdown.

```mdrs
:::define
site_name: "my-site.example"
version: "2.1"
year: 2026
is_production: true
greeting: "Welcome to " + this.site_name
locales: ["en", "id"]
stats: { directives: 14, stable: true }
:::

**${greeting}.** Engine v${version}, © ${year}.

- First locale: ${locales[0]} of ${locales.length}
- Directives: ${stats.directives}
- ${if is_production}You are viewing the production build.${endif}
```

Renders "**Welcome to my-site.example.** Engine v2.1, © 2026.", then "First locale: en of 2", "Directives: 14" and "You are viewing the production build."

## The `:::define` block

- It must be the very first thing in the document (leading blank lines are fine, and [frontmatter](01-frontmatter.md) may come before it) and there can be only one. A `:::define` anywhere else is plain text, and `validate_define_for_save` reports it.
- It must hold at least one entry. An empty block (or one with only comments) is removed from the output but doesn't switch interpolation on, and save validation reports `A :::define block needs at least one entry.`
- Each entry is `name: expression`. Separate entries with new lines or commas.
- `//` starts a comment that runs to the end of the line.
- Entries are evaluated top to bottom. To use an earlier entry, write `this.name`; a bare `name` is an error inside the block.
- Names follow identifier rules (`[A-Za-z_][A-Za-z0-9_]*`) and can't be JavaScript reserved words (including `if` and `else`) or `this`, `get`, `elif`, `endif`, `null`, `undefined`, `NaN` or `Infinity`.
- Defining the same name twice keeps the first value and reports the second as an error.

```mdrs
:::define
price: 120000, discount: 0.15 // separated by a comma
final_price: this.price * (1 - this.discount)
:::

Final price: Rp ${final_price}
```

Renders "Final price: Rp 102000".

## Values

| Type | Literal | Displayed as |
| --- | --- | --- |
| string | `'text'` (literal) or `"text"` (expands `$name` and `${…}`) | the text |
| number | `42`, `3.14` (no exponent form; negatives via unary `-`) | JavaScript number formatting (`0.1 + 0.2` shows `0.30000000000000004`) |
| boolean | `true`, `false` | `true` / `false` |
| array | `[1, "two", true]` | JSON, e.g. `[1,"two",true]` |
| object | `{ key: "value", nested: { n: 1 } }` (keys are bare identifiers) | JSON |

Inside arrays and objects, items can be separated by commas or new lines.

## Strings

Strings follow shell quoting rules:

- **Single quotes are literal.** `'Hello $name'` is the text `Hello $name`. The only escapes are `\'` and `\\`.
- **Double quotes expand.** `"Hello $name"` inserts the variable `name`, and `"${expr}"` inserts the result of any expression. The escapes are `\"`, `\\`, `\n`, `\t` and `\$`.
- Either quote can hold the other without escaping: `"It's ready"`, `'Say "hi"'`.
- A `$` that isn't followed by a letter, `_` or `{` stays literal, so `"$5"` needs no escape.

Inside `:::define`, `$name` in a double-quoted string means `this.name`; in the body it means the defined variable.

```mdrs
:::define
name: "MDRS"
literal: 'Hello $name'
greeting: "Hello $name, version ${1 + 1}"
price: "Costs $5, not \$name"
:::

${literal} · ${greeting} · ${price}
```

Renders "Hello $name · Hello MDRS, version 2 · Costs $5, not $name".

## Expressions

From lowest to highest precedence:

| Operators | Operands | Result |
| --- | --- | --- |
| `? :` | a boolean, then any two values | the second or third operand (right-associative) |
| `\|\|` | booleans | boolean (short-circuit) |
| `&&` | booleans | boolean (short-circuit) |
| `==` `!=` | any | deep equality, the type must match (`"1" == 1` is `false`) |
| `>` `<` `>=` `<=` | numbers | boolean |
| `+` | two numbers, or anything with at least one string | sum, or string concatenation |
| `-` | numbers | number |
| `*` `/` `%` | numbers | number (`1 / 0` is `Infinity`) |
| `!` (unary) | boolean | boolean |
| `-` (unary) | number | number |

Parentheses group. Paths walk into values: `obj.key`, `obj["key"]`, `list[0]`, and `list.length` for an array's length. There are no function calls and no implicit type conversion: `true + 1` is an error. `cond ? a : b` picks a value for short text: `${stable ? "stable" : "preview"}`.

## Interpolation: `${expression}`

Anywhere in the body, `${…}` evaluates an expression and inserts its display value. Variables are referenced by their bare name here (`this.` is only for inside `:::define`):

```mdrs
:::define
n: 3
:::

${n} × 2 + 1 = ${n * 2 + 1}, and n ≥ 3 is ${n >= 3}.
```

The inserted text is treated as Markdown, so a string variable can carry `**bold**` or a link. HTML inside it goes through the sanitizer like any other HTML.

## Conditionals

`${if cond}…${elif cond}…${else}…${endif}` chooses text inside a paragraph, and `:::if` / `:::elif` / `:::else` / `:::endif` choose whole blocks. See [Conditionals](16-conditionals.md).

## Where interpolation applies

- Body text, headings, lists, tables, link text, directive bodies and attribute values (`:::callout title="${name}"`), and math (`$$ x = ${n} $$`).
- Not in code spans or fenced code blocks: `` `${name}` `` stays literal.
- Not after a backslash: `\${name}` renders `${name}`. See [Escaping](15-escaping.md).

## Errors

At render time, an expression that fails, such as an unknown name, a type mismatch or an out-of-range index, renders a red `[define error]` marker whose tooltip holds the message:

```mdrs error
:::define
name: "MDRS"
:::

${missing_variable}
```

```html
<span
    class="mdrs-define-error"
    title="'missing_variable' is undefined"
    >[define error]</span
>
```

A broken `:::define` entry doesn't show anything by itself: the variable is simply undefined, so the error appears where it is used.

`validateDefineForSave` checks the whole document: the frontmatter YAML, a misplaced or empty `:::define`, every define entry, every `${…}` in the body (including inside conditionals), every `:::if` and `${if}` condition and their structure, and the `:::references` structure. A document without a `:::define` block has no interpolation to check.

It returns every problem with its message and, for a define entry, its key, so an editor can show them while you type and a host can refuse to save a document that has any. The language server reports the same problems as diagnostics ([Language server](../../03-language-server.md)).

Common messages:

| Message | Cause |
| --- | --- |
| `'x' is undefined` | Unknown variable in the body |
| `'x' is undefined, or referenced before it was defined` | Unknown variable, or used before its definition, inside `:::define` |
| `'x' is not valid here — use this.x inside :::define` | Bare name inside `:::define` |
| `this.* is only valid inside a :::define block` | `this.` in the body |
| `'x' is already defined` | Duplicate name |
| `'x' is not a valid variable name (check reserved words / naming rules)` | Reserved word or invalid name |
| `'+' requires two numbers or at least one string` | `true + 1` and similar |
| `'? :' requires a boolean condition` | `1 ? a : b` |
| `Unterminated string literal at position N` | A string without its closing quote |
| `Property 'k' does not exist`, `Index [3] is out of range` | Bad path |
| `Only one :::define block is allowed, and it must be the first thing in the document.` | Misplaced or second block (save validation) |
| `A :::define block needs at least one entry.` | Empty block (save validation) |

To read values from a JSON API, such as a site's own public API, see [Live data: `get()`](14-live-data.md).

Source: `src/define/lexer.rs`, `src/define/parser.rs`, `src/define/evaluate.rs`, `src/define/block.rs` (`extract_define_block`, `has_define_entries`), `src/define/interpolation.rs`, `src/lib.rs` (`validate_define_for_save`).

---

[← References](12-references.md) · [Syntax reference](../README.md) · [Documentation index](../../README.md) · [Live data: `get()` →](14-live-data.md)
