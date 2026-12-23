## Git workflow

This repo uses **git-flow-next** (classic preset — https://git-flow.sh/). The config is committed in `.gitflow`; on a fresh clone run `git flow config sync` to activate it (and create `develop` with `git branch develop origin/develop` if it is missing locally), then `bash .githooks/install.sh` to install the git hooks (`bun install` does the hooks and the commitlint tooling through the `prepare` script).

- `main` — release only. Never commit directly; only `release/*` and `hotfix/*` branches merge into it (and get tagged).
- `develop` — integration branch. `feature/*` and `bugfix/*` branch from and merge back into it.
- `feature/<name>`, `bugfix/<name>` — parent `develop`. `git-flow feature start <name>` / `git-flow feature finish <name>`.
- `release/<name>`, `hotfix/<name>` — parent `main`, started from `develop`/`main` respectively, merge into `main`, tagged on finish.

**Always sign off commits** (`git commit -s ...`, including on `git-flow` `feature`/`release`/`hotfix` finish operations).

Commit messages must follow [Conventional Commits](https://www.conventionalcommits.org), enforced by commitlint (`commitlint.config.ts`) in the `commit-msg` hook and in CI; validate a candidate message with `printf '%s' "<message>" | bunx commitlint`.

CI runs on CircleCI (`.circleci/config.yml`): `reuse lint`, format/lint, tests, coverage (`cargo llvm-cov --locked --summary-only` must report zero uncovered lines and functions), `cargo deny`, secret scan (trufflehog) and commitlint on every push.

## Tasks

Common tasks live in `run.toml` and run with [`run`](https://github.com/farhnkrnapratma/easyutils) from easyutils: `run --list` shows them (for example `run check`, `run test`, `run fmt`). Each target wraps the matching `package.json` script or tool command, so the underlying command still works on its own.

## graphify

This project has a knowledge graph at graphify-out/ with god nodes, community structure, and cross-file relationships.

Rules:
- When graphify-out/graph.json exists, use the graph before your first grep, search or source-file read for a codebase question, and put this rule in every subagent prompt that explores code. For a precise structural lookup, run a terse `file:line` command — `graphify def NAME`, `graphify callers NAME` / `graphify callees NAME` (add `--depth 3` for callers of callers), `graphify chain FROM TO`, `graphify importers FILE`, `graphify tests NAME`, or `graphify outline FILE`; `callers` already cross-checks with rg, so do not grep again to confirm. Use `graphify query "<question>"` for a broad question about how a feature spans files. Read raw files only for the lines these commands point to. Use `graphify path "<A>" "<B>"` for relationships and `graphify explain "<concept>"` for focused concepts. When the answer is under a Markdown heading, `graphify section "<heading>"` prints that section's text, so the .md need not be opened. These return a scoped subgraph, usually much smaller than GRAPH_REPORT.md or raw grep output.
- If graphify-out/wiki/index.md exists, use it for broad navigation instead of raw source browsing.
- Read graphify-out/GRAPH_REPORT.md only for broad architecture review or when query/path/explain do not surface enough context.
- After modifying code, run `graphify update .` to keep the graph current (AST-only, no API cost).
- A committed graphify-out/graph.json is rewritten whole on every build, so a large diff to it in a pull request is expected. Do not flag it as churn or suggest skipping the graph rebuild or its hooks.
