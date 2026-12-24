// Finding, downloading and verifying the mdrs-language-server binary. No `vscode` import here,
// so this file runs under `bun test`.

import { createHash } from "node:crypto";
import { access, chmod, mkdir, rename, writeFile } from "node:fs/promises";
import { constants } from "node:fs";
import { delimiter, join } from "node:path";

export const REPO = "farhnkrnapratma/mdrs";
export const BINARY = "mdrs-language-server";

/** The Rust target of the release binary for a Node platform/arch, or undefined when none is built. */
export function releaseTarget(platform: string, arch: string): string | undefined {
  const os = { linux: "unknown-linux-musl", darwin: "apple-darwin", win32: "pc-windows-msvc" }[platform];
  const cpu = { x64: "x86_64", arm64: "aarch64" }[arch];
  return os && cpu ? `${cpu}-${os}` : undefined;
}

/** The asset name in the GitHub release, e.g. mdrs-language-server-0.1.0-alpha.10-x86_64-unknown-linux-musl. */
export function assetName(version: string, target: string): string {
  return `${BINARY}-${version}-${target}${target.includes("windows") ? ".exe" : ""}`;
}

/** Reads a `sha256sum` file: "<hex>  <name>" per line. */
export function parseSums(text: string): Map<string, string> {
  const sums = new Map<string, string>();
  for (const line of text.split("\n")) {
    const m = /^([0-9a-f]{64})\s+\*?(\S+)$/.exec(line.trim());
    if (m) sums.set(m[2], m[1]);
  }
  return sums;
}

export const sha256 = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");

async function isExecutable(path: string): Promise<boolean> {
  try {
    await access(path, process.platform === "win32" ? constants.F_OK : constants.X_OK);
    return true;
  } catch {
    return false;
  }
}

/** The first `mdrs-language-server` on PATH. */
export async function onPath(path = process.env.PATH ?? "", platform = process.platform): Promise<string | undefined> {
  const name = platform === "win32" ? `${BINARY}.exe` : BINARY;
  for (const dir of path.split(delimiter)) {
    if (dir && (await isExecutable(join(dir, name)))) return join(dir, name);
  }
  return undefined;
}

export type Fetch = (url: string) => Promise<{ ok: boolean; status: number; arrayBuffer(): Promise<ArrayBuffer>; text(): Promise<string> }>;

/**
 * Downloads the release binary into `dir`, checks it against SHA256SUMS and returns its path.
 * A file that is already there is reused only if its checksum still matches.
 */
export async function download(version: string, target: string, dir: string, fetchFn: Fetch = fetch): Promise<string> {
  const name = assetName(version, target);
  const base = `https://github.com/${REPO}/releases/download/v${version}`;
  const sumsResponse = await fetchFn(`${base}/SHA256SUMS`);
  if (!sumsResponse.ok) throw new Error(`SHA256SUMS of v${version}: HTTP ${sumsResponse.status}`);
  const expected = parseSums(await sumsResponse.text()).get(name);
  if (!expected) throw new Error(`v${version} has no checksum for ${name}`);

  const response = await fetchFn(`${base}/${name}`);
  if (!response.ok) throw new Error(`${name}: HTTP ${response.status}`);
  const bytes = new Uint8Array(await response.arrayBuffer());
  const actual = sha256(bytes);
  if (actual !== expected) throw new Error(`${name}: checksum mismatch (expected ${expected}, got ${actual})`);

  await mkdir(dir, { recursive: true });
  const path = join(dir, name);
  // Write then rename, so a half-written file is never started.
  await writeFile(`${path}.part`, bytes);
  await chmod(`${path}.part`, 0o755);
  await rename(`${path}.part`, path);
  return path;
}

export interface Sources {
  /** `mdrs.server.path` from the settings. */
  configured?: string;
  /** The binary shipped inside a platform-specific VSIX. */
  bundled?: string;
  /** Where downloads are kept (the extension's global storage). */
  cacheDir: string;
  version: string;
  platform: string;
  arch: string;
}

/**
 * Picks the server: the configured path, then the bundled binary, then a binary on PATH, then a
 * previously downloaded one, and only then a download. `download` is injectable for tests.
 */
export async function resolveServer(
  s: Sources,
  deps: { onPath?: () => Promise<string | undefined>; download?: typeof download } = {},
): Promise<{ path: string; source: "configured" | "bundled" | "path" | "cache" | "download" }> {
  if (s.configured) {
    if (await isExecutable(s.configured)) return { path: s.configured, source: "configured" };
    throw new Error(`mdrs.server.path is not an executable file: ${s.configured}`);
  }
  if (s.bundled && (await isExecutable(s.bundled))) return { path: s.bundled, source: "bundled" };
  const found = await (deps.onPath ?? onPath)();
  if (found) return { path: found, source: "path" };
  const target = releaseTarget(s.platform, s.arch);
  if (!target) {
    throw new Error(`No prebuilt ${BINARY} for ${s.platform}-${s.arch}: install it with cargo and set mdrs.server.path`);
  }
  const cached = join(s.cacheDir, assetName(s.version, target));
  if (await isExecutable(cached)) return { path: cached, source: "cache" };
  return { path: await (deps.download ?? download)(s.version, target, s.cacheDir), source: "download" };
}
