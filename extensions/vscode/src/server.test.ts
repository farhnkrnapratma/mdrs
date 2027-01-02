import { afterAll, describe, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { assetName, download, parseSums, releaseTarget, resolveServer, sha256, type Fetch } from "./server.ts";

const dir = mkdtempSync(join(tmpdir(), "mdrs-vscode-"));
afterAll(() => rmSync(dir, { recursive: true, force: true }));

const response = (body: string | Uint8Array, status = 200) => ({
  ok: status < 400,
  status,
  text: async () => (typeof body === "string" ? body : new TextDecoder().decode(body)),
  arrayBuffer: async () => (typeof body === "string" ? new TextEncoder().encode(body) : body).buffer as ArrayBuffer,
});

function fakeRelease(files: Record<string, string | Uint8Array>): Fetch {
  return async (url) => {
    const name = url.split("/").pop() ?? "";
    return name in files ? response(files[name]) : response("not found", 404);
  };
}

describe("release names", () => {
  test("maps every built platform", () => {
    expect(releaseTarget("linux", "x64")).toBe("x86_64-unknown-linux-musl");
    expect(releaseTarget("linux", "arm64")).toBe("aarch64-unknown-linux-musl");
    expect(releaseTarget("darwin", "arm64")).toBe("aarch64-apple-darwin");
    expect(releaseTarget("win32", "x64")).toBe("x86_64-pc-windows-msvc");
    expect(releaseTarget("linux", "ia32")).toBeUndefined();
    expect(releaseTarget("freebsd", "x64")).toBeUndefined();
  });

  test("matches the release asset names", () => {
    expect(assetName("0.1.0-alpha.10", "x86_64-unknown-linux-musl")).toBe("mdrs-language-server-0.1.0-alpha.10-x86_64-unknown-linux-musl");
    expect(assetName("0.1.0-alpha.10", "aarch64-pc-windows-msvc")).toBe("mdrs-language-server-0.1.0-alpha.10-aarch64-pc-windows-msvc.exe");
  });

  test("reads sha256sum output, text and binary mode", () => {
    const a = "a".repeat(64);
    const b = "b".repeat(64);
    expect(parseSums(`${a}  one\n${b} *two\nnoise\n`)).toEqual(new Map([["one", a], ["two", b]]));
  });
});

describe("download", () => {
  const version = "0.1.0-alpha.10";
  const target = "x86_64-unknown-linux-musl";
  const name = assetName(version, target);
  const binary = new TextEncoder().encode("#!/bin/sh\necho ok\n");

  test("keeps a binary whose checksum matches, executable", async () => {
    const path = await download(version, target, dir, fakeRelease({ SHA256SUMS: `${sha256(binary)}  ${name}\n`, [name]: binary }));
    expect(readFileSync(path, "utf8")).toBe("#!/bin/sh\necho ok\n");
    expect(statSync(path).mode & 0o111).not.toBe(0);
  });

  test("refuses a binary whose checksum differs", async () => {
    const fetchFn = fakeRelease({ SHA256SUMS: `${"0".repeat(64)}  ${name}\n`, [name]: binary });
    expect(download(version, target, join(dir, "bad"), fetchFn)).rejects.toThrow("checksum mismatch");
  });

  test("refuses a release without a checksum for the asset", async () => {
    expect(download(version, target, dir, fakeRelease({ SHA256SUMS: "" }))).rejects.toThrow("no checksum");
    expect(download(version, target, dir, fakeRelease({}))).rejects.toThrow("HTTP 404");
  });
});

describe("resolveServer", () => {
  const exe = join(dir, "exe");
  writeFileSync(exe, "", { mode: 0o755 });
  const base = { cacheDir: join(dir, "cache"), version: "0.1.0-alpha.10", platform: "linux", arch: "x64" };
  const never = async () => {
    throw new Error("must not download");
  };

  test("prefers the configured path, and rejects a wrong one", async () => {
    expect(await resolveServer({ ...base, configured: exe, bundled: exe })).toEqual({ path: exe, source: "configured" });
    expect(resolveServer({ ...base, configured: join(dir, "missing") })).rejects.toThrow("mdrs.server.path");
  });

  test("then the bundled binary, then PATH", async () => {
    expect(await resolveServer({ ...base, bundled: exe }, { download: never })).toEqual({ path: exe, source: "bundled" });
    expect(await resolveServer({ ...base, bundled: join(dir, "missing") }, { onPath: async () => exe, download: never })).toEqual({ path: exe, source: "path" });
  });

  test("downloads only when nothing else is there, and reuses it after", async () => {
    let downloads = 0;
    const deps = {
      onPath: async () => undefined,
      download: async (v: string, t: string, d: string) => {
        downloads++;
        const path = join(d, assetName(v, t));
        mkdirSync(d, { recursive: true });
        writeFileSync(path, "", { mode: 0o755 });
        return path;
      },
    };
    expect((await resolveServer(base, deps)).source).toBe("download");
    expect((await resolveServer(base, deps)).source).toBe("cache");
    expect(downloads).toBe(1);
  });

  test("explains platforms without a prebuilt binary", async () => {
    expect(resolveServer({ ...base, arch: "ia32" }, { onPath: async () => undefined })).rejects.toThrow("No prebuilt");
  });
});
