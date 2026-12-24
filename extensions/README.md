# Editor extensions

| Folder | Editor | Published to |
| --- | --- | --- |
| [`vscode`](vscode/README.md) | VS Code, VSCodium, Cursor | Visual Studio Marketplace, Open VSX, `.vsix` on the GitHub release |
| [`zed`](zed) | Zed | [zed-industries/extensions](https://github.com/zed-industries/extensions) |

Both start [`mdrs-language-server`](../docs/03-language-server.md) over stdio and add highlighting for MDRS on top of Markdown.

## Versions

Each extension starts the server of the same MDRS release, so its version follows the root `Cargo.toml`. The registries only accept `major.minor.patch`, so [`version.ts`](version.ts) maps the MDRS version:

| MDRS | Extension | Kind |
| --- | --- | --- |
| `0.1.0-alpha.10` | `0.1.10` | pre-release |
| `0.1.0-beta.2` | `0.1.302` | pre-release |
| `0.1.0-rc.1` | `0.1.601` | pre-release |
| `0.1.0` | `0.1.999` | release |
| `0.1.1-alpha.1` | `0.1.1001` | pre-release |

After a version bump, run `bun extensions/version.ts`. CI fails while the extensions are out of date.

## Release

On a `v*` tag, CircleCI (`extensions-release`, after `publish`):

1. Packages one `.vsix` per platform with the server inside, plus a universal `.vsix` that downloads it.
2. Packs the Zed extension source and writes `SHA256SUMS`. All of these are job artifacts to attach to the GitHub release.
3. Publishes every `.vsix` to the Marketplace and Open VSX, as a pre-release for `-alpha`/`-beta`/`-rc` tags. This needs `VSCE_PAT` and `OVSX_PAT` in the `vscode-publish` context; without them the step is skipped.

Zed builds extensions from source. To release one, point the `mdrs` submodule of `zed-industries/extensions` at the tag and set `version` in its `extensions.toml`:

```toml
[mdrs]
submodule = "extensions/mdrs"
path = "extensions/zed"
version = "0.1.10"
```

## Develop

```sh
cd extensions/vscode && bun install && bun run check && bun run test && bun run package
cd extensions/zed && cargo test && cargo build --release --target wasm32-wasip2
```

In Zed, **zed: install dev extension** on `extensions/zed` loads the local copy.
