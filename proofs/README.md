# Formal proofs

Machine-checked proofs, in [Lean 4](https://lean-lang.org/), about the security-critical kernels in
[`src/kernel`](../src/kernel). [Charon](https://github.com/AeneasVerif/charon) and
[Aeneas](https://github.com/AeneasVerif/aeneas) translate the Rust code into Lean, and the proofs are
about that translation. Production code calls the kernels directly, so the code that was proven is
the code that runs.

## What is proven

### URL scheme check (`src/kernel/url.rs`, proofs in `Mdrs/Url.lean`)

`sanitize_url` decodes character references in a link or image URL, then asks
`url_scheme_allowed` whether to keep it.

- **`url_scheme_allowed_spec`**: first the bytes a browser ignores are dropped (ASCII controls,
  space and DEL, bytes `0x00`–`0x20` and `0x7F`). Then the URL is kept **exactly when** one of these
  holds:
  - it has no `:`;
  - the text before the first `:` is not a scheme (a letter, then letters, digits, `+`, `.` or `-`);
  - that text is `http`, `https`, `mailto` or `tel`, in any ASCII case.

  This is an "if and only if": nothing outside the allowlist gets through, and nothing that is
  allowed is rejected.
- **`rejects_dangerous`**: a URL whose scheme spells `javascript`, `vbscript` or `data`, in any
  case and with any spaces or control characters mixed in, is rejected.
- Each kernel function has its own spec lemma: `is_dropped`, `is_alpha`, `is_scheme_byte`,
  `to_lower`, and the loops `filtered`, `first_colon`, `is_scheme` and `prefix_is`, with termination
  and no integer overflow.

### Heading ids (`src/kernel/slug.rs`, proofs in `Mdrs/Slug.lean`)

`slug()` in `src/headings.rs` lowercases the heading text and drops characters with a Unicode
regex; its result then passes through `id_bytes` before it becomes `id="mdrs-..."`.

- **`id_bytes_spec`**: the output is exactly the input's bytes that are ASCII `a`-`z`, `0`-`9`,
  `-` or `_`, or `0x80` and above, in order.
- **`id_bytes_safe`**: no byte of the output is `"`, `'`, `<`, `>`, `&`, `=`, a backtick,
  whitespace, a control character or DEL, so the id can never break out of its attribute, whatever
  the lowercasing and the regex produce.
- **`id_bytes_idem`**: running it again on its output changes nothing.

Only ASCII bytes are dropped, and they never occur inside a multi-byte UTF-8 sequence, so the
output stays valid UTF-8. On the slugs the regex produces today the filter changes nothing.

The proofs use no `sorry` or `admit`. They depend only on Lean's standard axioms (`propext`,
`Classical.choice`, `Quot.sound`); CI checks this with `Axioms.lean` against `axioms.expected`.

## What is not proven

- **Entity decoding.** `decode_entities` runs before the kernel. The proofs assume it decodes
  character references the way a browser does. If it misses an encoding a browser accepts, a hidden
  scheme could reach the browser without the kernel seeing it.
- **The rest of `sanitize_url`.** Trimming JavaScript whitespace and the rejection of the internal
  markers U+E000 and U+E001 happen outside the kernel and are covered only by tests.
- **Browser behaviour.** The proofs assume a browser drops no byte outside the kernel's set before
  reading a scheme. The WHATWG URL parser drops fewer: it strips leading and trailing C0 controls and
  spaces and removes tab and newline. Dropping more can only reject more URLs, for example
  `java script:x`, never let a dangerous one through.
- **The tools.** Charon, Aeneas, the Lean kernel and the Aeneas Lean library are trusted. A bug in
  the translation would make the Lean model differ from the Rust code.
- **The rest of heading ids.** Unicode lowercasing, the `\p{...}` character classes and agreement
  with GitHub's slugger are covered by tests only. So is uniqueness after the `-1`, `-2`
  suffixes. The `mdrs-` and `mdrs-heading-` prefixes and the numeric suffixes are a literal and
  ASCII digits; a unit test checks that whole ids hold only id bytes.
- **Everything else in mdrs.** Rendering, HTML sanitizing outside URLs and depth limits are not
  covered yet.

## Versions

| Tool | Version |
| --- | --- |
| Lean | `leanprover/lean4:v4.36.0` (`lean-toolchain`) |
| Aeneas and its Lean library | commit `e70d34ee2348bcac07f69e6ae5b0c874781d2965` (tag `nightly-2026.12.24-e70d34e`) |
| Charon | commit `bea3fcc27f625ee05ffe2a1acd1d761e8d2f32b9` (the `charon-pin` of that Aeneas commit) |
| Mathlib | `v4.36.0`, through the Aeneas library (`lake-manifest.json`) |

## Checking the proofs

Install [elan](https://github.com/leanprover/elan), then:

```sh
cd proofs
lake exe cache get   # prebuilt Mathlib, about 7 GB; do not build it locally
lake build
lake env lean Axioms.lean | diff - axioms.expected
```

`run proofs` runs the same commands.

## Regenerating the translation

`Mdrs/Types.lean` and `Mdrs/Funs.lean` are generated: never edit them by hand. After a change to
`src/kernel`, rebuild them and fix the proofs:

```sh
nix build -o charon 'github:aeneasverif/aeneas/e70d34ee2348bcac07f69e6ae5b0c874781d2965#charon'
nix build -o aeneas 'github:aeneasverif/aeneas/e70d34ee2348bcac07f69e6ae5b0c874781d2965#aeneas'
PATH="$PWD/charon/bin:$PWD/aeneas/bin:$PATH" bun scripts/extract-proofs.ts
```

The Nix builds take about 40 minutes the first time, because there is no binary cache. Kernel
code has to stay inside the subset Aeneas translates: byte slices and `Vec`, `while` loops without
an early `return`, `break` or `continue`, and no closures, iterators, trait generics or `unsafe`.

## CI

Both jobs end early unless `src/kernel`, `proofs/` or `scripts/extract-proofs.ts` changed, so other
pushes do not pay for them.

- `proofs` downloads the prebuilt Mathlib, builds the proofs and compares the axioms. The Lean
  toolchain, the compressed Mathlib files and the built Aeneas library are kept in the CircleCI
  cache, so only the first run after a version change compiles Aeneas.
- `proofs-extract` regenerates the translation with the pinned tools and fails if it differs from
  the committed files. It builds Charon and Aeneas on every run (about 40 minutes): their Nix
  closure is about 12 GB, too large to cache.
