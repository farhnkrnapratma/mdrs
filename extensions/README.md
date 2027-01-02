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
| `0.1.0-alpha.20270104.1` | `0.1.301` | pre-release |
| `0.1.0-beta.20270110.2` | `0.1.400902` | pre-release |
| `0.1.0-rc.20270101.1` | `0.1.800001` | pre-release |
| `0.1.0` | `0.1.1199999` | release |
| `0.1.1-alpha.20270201.1` | `0.1.1203101` | pre-release |

The patch is `patch × 1200000 + stage + day × 100 + N`, with stage 0 (alpha), 400000 (beta) or 800000 (rc), and day counted from 2027-01-01; a release is `patch × 1200000 + 1199999`. It only grows, and stays below 2³¹.

After a version bump, run `bun extensions/version.ts`. CI fails while the extensions are out of date.

## Release

On a `v*` tag, CircleCI (`extensions-release`, after `publish`):

1. Packages one `.vsix` per platform with the server inside, plus a universal `.vsix` that downloads it.
2. Packs the Zed extension source and writes `SHA256SUMS-extensions`. `github-release` attaches them to the GitHub release, with the language server binaries and their `SHA256SUMS`.
3. `extensions-publish` publishes every `.vsix` to the Marketplace and Open VSX, as a pre-release for `-alpha`/`-beta`/`-rc` tags.

The Marketplace accepts no token from CircleCI: global Azure DevOps PATs are retired on 2027-01-27. The job signs in to Microsoft Entra ID instead, with the app registration `mdrs-vsce-publish` (`AZURE_CLIENT_ID` and `AZURE_TENANT_ID` in the `vscode-publish` context). Its federated credential trusts CircleCI OIDC tokens of this project:

- Issuer: `https://oidc.circleci.com/org/<organization id>`
- Subject: `org/<organization id>/project/<project id>/user/<user id>` (the V1 token, so only releases started by that CircleCI user can publish)
- Audience: `api://AzureADTokenExchange`

The identity is a Contributor of the `farhnkrnapratma` publisher. To find its id, trigger a pipeline with `azure-whoami: true`. Open VSX still takes `OVSX_PAT`; without it that step is skipped.

Zed builds extensions from source. To release one, point the `mdrs` submodule of `zed-industries/extensions` at the tag and set `version` in its `extensions.toml`:

```toml
[mdrs]
submodule = "extensions/mdrs"
path = "extensions/zed"
version = "0.1.101"
```

## Develop

```sh
cd extensions/vscode && bun install && bun run check && bun run test && bun run package
cd extensions/zed && cargo test && cargo build --release --target wasm32-wasip2
```

In Zed, **zed: install dev extension** on `extensions/zed` loads the local copy.
