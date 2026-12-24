# Changelog

All notable changes to MDRS are recorded here: the `mdrs` crate, `@mdrs/core`, `@mdrs/cli` and the
`mdrs-language-server` binary, which share one version. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions are zero-based pre-releases
until 1.0.0.

## [0.1.0-alpha.10]

### BREAKING

- Heading ids follow GitHub's rules, so `#links` written against GitHub or github-slugger
  resolve. The heading text is decoded before it is slugged (`Raw <details>` gives
  `mdrs-raw-details`, not `mdrs-raw-ltdetailsgt`; `Don't` gives `mdrs-dont`), letters and digits
  in every script are kept (`Café` gives `mdrs-café`), each space becomes one hyphen, and
  leading or trailing spaces and runs of hyphens are no longer trimmed or merged (`A - B` gives
  `mdrs-a---b`). Headings whose text is plain ASCII words keep their ids. `RENDER_VERSION` is now
  10: rebuild stored renders, and check links to headings with punctuation or non-ASCII text.

## [0.1.0-alpha.9]

### BREAKING

- `:::verbatim` is renamed to `:::literal`, with the same output, and the longer `::::literal`
  fence works as before. The old name is removed with no alias. A `:::verbatim` block is now an
  unknown directive and renders as plain text. Replace `:::verbatim` with `:::literal` in your
  documents. The language server, completions, hovers and the highlight grammar use the new name.

### Fixed

- Rendering is linear in the document size again. Each unclosed `:::verbatim` opener scanned to
  the end of the document, restoring the blocks searched the whole output once per block, and the
  sanitizer scanned the open-element stack for every tag. A document of 8,000 unclosed openers
  took 633 ms and now takes 39 ms. The output does not change.

### Changed

- The crate depends on `pelers` 0.1.0-alpha.5. The pelers 1.0.0-alpha releases are yanked, so
  a fresh resolve of `mdrs` 0.1.0-alpha.8 fails; use 0.1.0-alpha.9.
- `RenderOptions.internalOrigins` accepts a `readonly string[]` in the TypeScript types.

[0.1.0-alpha.10]: https://github.com/farhnkrnapratma/mdrs/releases/tag/v0.1.0-alpha.10
[0.1.0-alpha.9]: https://github.com/farhnkrnapratma/mdrs/releases/tag/v0.1.0-alpha.9
