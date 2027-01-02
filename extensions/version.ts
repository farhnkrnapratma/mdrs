// Keeps the editor extensions in step with the language server they start.
//
// Each extension downloads (or bundles) the mdrs-language-server binary of the GitHub release
// `v<mdrs version>`, so the server version is the root Cargo.toml version. The VS Code
// Marketplace only accepts `major.minor.patch`, so the extension version is mapped. A pre-release is
// `X.Y.Z-(alpha|beta|rc).YYYYMMDD.N`; its day counts from 2027-01-01:
//
//   patch * 1200000 + stage offset + day * 100 + N     (alpha 0, beta 400000, rc 800000; N < 100)
//   patch * 1200000 + 1199999                          (release, lts)
//
// 0.1.0-alpha.20270104.1 -> 0.1.301, 0.1.0-beta.20270110.2 -> 0.1.400902, 0.1.0 -> 0.1.1199999,
// 0.1.1-alpha.20270201.1 -> 0.1.1203101. Every patch stays below 2^31 up to patch 1788.
// The mapping only grows, as the registries require. Pre-releases are published as pre-releases.
// shortcut: day must be below 3999 (up to 2037-12-12) and N below 100, so rc stays under a release; widen the windows before then.
//
//   bun extensions/version.ts          write the versions into both extensions
//   bun extensions/version.ts --check  fail when they are out of date (CI)

import { readFileSync, writeFileSync } from "node:fs";

const WINDOW = 1_200_000;
const STAGES: Record<string, number> = { alpha: 0, beta: 400_000, rc: 800_000 };
const DAY0 = Date.UTC(2027, 0, 1);

export function extensionVersion(server: string): { version: string; preRelease: boolean } {
  const m = /^(\d+)\.(\d+)\.(\d+)(?:-(lts)|-(alpha|beta|rc)\.(\d{4})(\d{2})(\d{2})\.([1-9]\d*))?$/.exec(server);
  if (!m) throw new Error(`Unsupported server version: ${server}`);
  const [, major, minor, patchText, lts, stage, y, mo, d, nText] = m;
  const base = Number(patchText) * WINDOW;
  if (!stage || lts) return { version: `${major}.${minor}.${base + WINDOW - 1}`, preRelease: false };
  const day = (Date.UTC(Number(y), Number(mo) - 1, Number(d)) - DAY0) / 86_400_000;
  const n = Number(nText);
  const valid = new Date(Date.UTC(Number(y), Number(mo) - 1, Number(d))).getUTCDate() === Number(d);
  if (!valid || day < 0 || day >= 3999 || n >= 100) throw new Error(`Unsupported pre-release: ${server}`);
  return { version: `${major}.${minor}.${base + STAGES[stage] + day * 100 + n}`, preRelease: true };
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
