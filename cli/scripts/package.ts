// Turns the release builds into npm packages and GitHub release assets.
//
//   bun scripts/package.ts <artifacts>
//
// Reads <artifacts>/cli-<rust target>/mdrs-language-server[.exe] for every target below, writes
// npm/<platform>/ (one @mdrs/cli-<platform> package each), sets the version of @mdrs/cli and its
// optional dependencies to the version of @mdrs/core, and puts the renamed binaries with a
// SHA256SUMS file in <artifacts>/release/.

import { createHash } from "node:crypto";
import { chmodSync, copyFileSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

export const TARGETS = {
  "x86_64-unknown-linux-musl": { os: "linux", cpu: "x64" },
  "aarch64-unknown-linux-musl": { os: "linux", cpu: "arm64" },
  "x86_64-apple-darwin": { os: "darwin", cpu: "x64" },
  "aarch64-apple-darwin": { os: "darwin", cpu: "arm64" },
  "x86_64-pc-windows-msvc": { os: "win32", cpu: "x64" },
  "aarch64-pc-windows-msvc": { os: "win32", cpu: "arm64" },
} as const;

const cli = join(dirname(fileURLToPath(import.meta.url)), "..");
const artifacts = process.argv[2];
if (!artifacts) throw new Error("usage: bun scripts/package.ts <artifacts>");

const readJson = (path: string) => JSON.parse(readFileSync(path, "utf8"));
const writeJson = (path: string, value: unknown) =>
  writeFileSync(path, `${JSON.stringify(value, null, 2)}\n`);

const { version } = readJson(join(cli, "..", "package.json"));
const manifest = readJson(join(cli, "package.json"));
manifest.version = version;
manifest.optionalDependencies = {};

const release = join(artifacts, "release");
rmSync(join(cli, "npm"), { recursive: true, force: true });
mkdirSync(release, { recursive: true });
const sums: string[] = [];

for (const [target, { os, cpu }] of Object.entries(TARGETS)) {
  const file = os === "win32" ? "mdrs-language-server.exe" : "mdrs-language-server";
  const binary = join(artifacts, `cli-${target}`, file);
  const name = `@mdrs/cli-${os}-${cpu}`;
  const folder = join(cli, "npm", `${os}-${cpu}`);
  mkdirSync(folder, { recursive: true });
  copyFileSync(binary, join(folder, file));
  chmodSync(join(folder, file), 0o755);
  writeJson(join(folder, "package.json"), {
    name,
    version,
    description: `The mdrs-language-server binary for ${os}-${cpu}, installed by @mdrs/cli.`,
    license: manifest.license,
    repository: manifest.repository,
    os: [os],
    cpu: [cpu],
    files: [file],
    publishConfig: { access: "public" },
  });
  manifest.optionalDependencies[name] = version;

  const asset = `mdrs-language-server-${version}-${target}${os === "win32" ? ".exe" : ""}`;
  copyFileSync(binary, join(release, asset));
  sums.push(`${createHash("sha256").update(readFileSync(binary)).digest("hex")}  ${asset}`);
}

writeJson(join(cli, "package.json"), manifest);
writeFileSync(join(release, "SHA256SUMS"), `${sums.join("\n")}\n`);
console.log(`packaged mdrs-language-server ${version} for ${sums.length} targets`);
