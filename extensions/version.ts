// Keeps the editor extensions in step with the language server they start.
//
// Each extension downloads (or bundles) the mdrs-language-server binary of the GitHub release
// `v<mdrs version>`, so the server version is the root Cargo.toml version. The VS Code
// Marketplace only accepts `major.minor.patch`, so the extension version is mapped:
//
//   patch * 1000 + stage offset + N     (alpha 0, beta 300, rc 600; N < 300)
//   patch * 1000 + 999                  (stable, lts)
//
// 0.1.0-alpha.10 -> 0.1.10, 0.1.0-rc.2 -> 0.1.602, 0.1.0 -> 0.1.999, 0.1.1-alpha.1 -> 0.1.1001.
// The mapping only grows, as the registries require. Pre-releases are published as pre-releases.
//
//   bun extensions/version.ts          write the versions into both extensions
//   bun extensions/version.ts --check  fail when they are out of date (CI)

import { readFileSync, writeFileSync } from "node:fs";

const STAGES: Record<string, number> = { alpha: 0, beta: 300, rc: 600 };

export function extensionVersion(server: string): { version: string; preRelease: boolean } {
  const m = /^(\d+)\.(\d+)\.(\d+)(?:-([a-z]+)(?:\.(\d+))?)?$/.exec(server);
  if (!m) throw new Error(`Unsupported server version: ${server}`);
  const [, major, minor, patchText, stage, nText] = m;
  const patch = Number(patchText) * 1000;
  if (stage === undefined || stage === "lts") return { version: `${major}.${minor}.${patch + 999}`, preRelease: false };
  const offset = STAGES[stage];
  const n = Number(nText ?? 0);
  if (offset === undefined || n >= 300) throw new Error(`Unsupported pre-release: ${server}`);
  return { version: `${major}.${minor}.${patch + offset + n}`, preRelease: true };
}

const root = new URL("../", import.meta.url);
const read = (path: string) => readFileSync(new URL(path, root), "utf8");

function targets(server: string): Record<string, string> {
  const { version } = extensionVersion(server);
  const vscode = JSON.parse(read("extensions/vscode/package.json"));
  vscode.version = version;
  vscode.mdrsServerVersion = server;
  return {
    "extensions/vscode/package.json": `${JSON.stringify(vscode, null, 2)}\n`,
    "extensions/zed/extension.toml": read("extensions/zed/extension.toml").replace(/^version = ".*"$/m, `version = "${version}"`),
    "extensions/zed/Cargo.toml": read("extensions/zed/Cargo.toml").replace(/^version = ".*"$/m, `version = "${version}"`),
    "extensions/zed/src/server_version.txt": `${server}\n`,
  };
}

if (import.meta.main) {
  const server = /^version = "(.+)"$/m.exec(read("Cargo.toml"))?.[1];
  if (!server) throw new Error("No version in Cargo.toml");
  const stale = Object.entries(targets(server)).filter(([path, text]) => {
    try {
      return read(path) !== text;
    } catch {
      return true;
    }
  });
  if (process.argv.includes("--check")) {
    for (const [path] of stale) console.error(`${path} is out of date: run bun extensions/version.ts`);
    process.exit(stale.length ? 1 : 0);
  }
  for (const [path, text] of stale) writeFileSync(new URL(path, root), text);
  console.log(`server ${server} -> extension ${extensionVersion(server).version} (${stale.length} file(s) updated)`);
}
