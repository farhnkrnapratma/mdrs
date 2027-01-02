# Contributing to MDRS

Everyone taking part in this project follows the [Code of Conduct](CODE_OF_CONDUCT.md).

## Setup

You need Rust (stable) with the `wasm32-unknown-unknown` target, and [Bun](https://bun.sh). `bun.lock` is the only lockfile.

```sh
bun install    # JavaScript dependencies, commitlint and the git hooks
```

## Build and test

```sh
cargo test --locked                                         # Rust tests
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo fmt --check
cargo deny check
cargo llvm-cov --locked --summary-only                      # must report no uncovered lines or functions
cargo check --features napi
cargo check --target wasm32-unknown-unknown --features wasm
bun run build:release                                       # Node.js addon for this platform
bun run test:bindings                                       # binding checks
bun run test:native                                         # build:release, then test:bindings
```

`test:bindings` checks the TypeScript declarations against both binding modules and the `napi` and `wasm` Cargo features. It reports, without failing, when the local `napi` or `wasm-pack` packagers are unavailable.

## The Rust renderer as the reference

This renderer is the reference implementation of MDRS, and the [syntax guide](docs/04-syntax/README.md) is its specification. Every `mdrs` example in the guide, the showcase document and the extra cases in `scripts/container-cases.ts` are rendered and stored in `tests/fixtures/render.json`:

```sh
bun run build                                  # Node.js addon for this platform
bun run gen:fixtures                           # render the guide's examples with it
cargo test --lib oracle                        # check the renderer still produces them
cargo bench --locked --offline --bench render  # rendering baseline
```

When a change alters the output on purpose, run `gen:fixtures` and review the diff of `render.json` together with the guide page it affects. Add an example to the guide, or a case to `container-cases.ts`, for any new syntax.

`api.json`, `containers.json`, `steps.json`, `math.json` and `language.json` are frozen regression snapshots recorded from the retired TypeScript engine and language server. `scripts/gen-ts-fixtures.ts` and `scripts/gen-language-fixtures.ts` can rebuild them, but nothing else depends on those engines.

To render a `.mdrs` file to HTML:

```sh
cargo run --example showcase_render -- path/to/file.mdrs > out.html
```

## Repository layout

```
src/lib.rs          public API
src/markdown.rs     CommonMark rendering
src/containers.rs   block directives (:::note, :::tabs, …)
src/define/         :::define variables, expressions and conditionals
src/headings.rs     heading ids and structure
src/sanitize.rs     HTML sanitization
src/bindings/       Node.js (napi) and WebAssembly (wasm) glue
docs/04-syntax/     the syntax guide; its examples are the render fixtures
examples/           showcase_render: renders a .mdrs file to HTML
benches/            rendering baseline
scripts/            binding checks and the fixture generator
ts/                 JavaScript entry points (built to dist/) over index.native.js
website/            mdrs.fkp.my.id, its own Bun project (see website/README.md)
```

## Submitting changes

- Branch from `develop` as `feature/<name>` or `bugfix/<name>`. The repository uses [git-flow-next](https://git-flow.sh/), and `main` only receives releases and hotfixes.
- Write commit messages in the [Conventional Commits](https://www.conventionalcommits.org) format and sign them off with `git commit -s`. The `commit-msg` hook and CI check both.
- Keep the tests, clippy, formatting and coverage passing, and add a regression test with every fix.

CI runs on CircleCI: `reuse lint`, formatting and lint, tests, the release gate tests (`bun test scripts/`), coverage, `cargo deny`, a secret scan and commitlint on every push. The test job also checks that the committed `index.native.js` and `index.native.d.ts` match what the build generates; when a change to the napi bindings or `@napi-rs/cli` changes them, commit the regenerated files.

## Releasing

Versions follow [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html), and a pre-release carries the day it was tagged: `X.Y.Z-(alpha|beta|rc).YYYYMMDD.N` (`-alpha.…` → `-beta.…` → `-rc.…` → `X.Y.Z`). Each release moves exactly one step: on the same day `N` goes up by one, and on a later day it starts again at 1. A final release tag must fall on a later calendar day (Asia/Jakarta) than the previous one, unless it is a hotfix: the tag message starts with `hotfix:` and the commit comes from a `hotfix/*` branch.

1. On a `release/X.Y.Z` branch, set `version` to `X.Y.Z` in `package.json`, `cli/package.json`, `mcp/package.json` (its version and its `@mdrs/mdrs` dependency), and `Cargo.toml`, run `bun extensions/version.ts` for the editor extensions, update the lockfiles (`cargo check`, and `cargo check` in `extensions/zed`), regenerate `index.native.js` with `bun run build`, and move the `## [Unreleased]` entries of `CHANGELOG.md` under `## [X.Y.Z] - YYYY-MM-DD`, dated the day you tag. The changelog is written for people who use MDRS, not copied from the commits.
2. Merge it into `main` and push the signed tag: `git tag -s vX.Y.Z -m "chore(release): X.Y.Z"`. `run release vX.Y.Z` runs the same check locally first.
3. The `release-gate` job checks the tag against these rules and its signature against `KEYS`. CircleCI then builds the native addon for the published platforms (Linux glibc, macOS and Windows, each x64 and arm64) and the language server, checks that every version matches the tag, publishes `@mdrs/mdrs`, then `@mdrs/mcp` (which depends on it) and `@mdrs/lsp`, creates the GitHub release with that changelog section as its notes, and packages and publishes the editor extensions. Versions with a `-` are marked as pre-releases. A manual pipeline with `release-builds` set builds every other target as well, without publishing.

To draft the changelog section, run `git cliff --unreleased --tag vX.Y.Z --with-tag-message "<one-paragraph summary>" --prepend CHANGELOG.md` (git-cliff 2.14.2, set up in `cliff.toml`). It lists `feat` commits under Added, `perf` and `revert` under Changed, `fix` under Fixed and `fix(security)` under Security, and marks breaking changes. Edit the draft by hand, and update the `[Unreleased]` and new version links at the bottom, which `--prepend` does not write. The `changelog` CI job shows the draft for each branch and fails when the header in `cliff.toml` no longer matches the top of `CHANGELOG.md`.

## Reporting security issues

Do not open a public issue for a vulnerability. Report it privately through [GitHub's security advisories](https://github.com/farhnkrnapratma/mdrs/security/advisories/new).
