import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { chmodSync, copyFileSync, mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

// Installs the built launcher next to a fake platform package, as npm lays them out.
function install(withBinary: boolean) {
  const root = mkdtempSync(join(tmpdir(), "mdrs-cli-"));
  const launcher = join(root, "node_modules/@mdrs/cli/dist/mdrs-language-server.js");
  mkdirSync(join(launcher, ".."), { recursive: true });
  copyFileSync(join(import.meta.dir, "../dist/mdrs-language-server.js"), launcher);
  writeFileSync(join(launcher, "../../package.json"), '{ "type": "module" }');
  if (withBinary) {
    const folder = join(root, `node_modules/@mdrs/cli-${process.platform}-${process.arch}`);
    mkdirSync(folder, { recursive: true });
    writeFileSync(join(folder, "package.json"), "{}");
    writeFileSync(join(folder, "mdrs-language-server"), '#!/bin/sh\necho "args: $*"\nexit 3\n');
    chmodSync(join(folder, "mdrs-language-server"), 0o755);
  }
  return launcher;
}

test.skipIf(process.platform === "win32")("runs the platform binary with the arguments", () => {
  const run = spawnSync("node", [install(true), "--stdio", "x"], { encoding: "utf8" });
  expect(run.stdout).toBe("args: --stdio x\n");
  expect(run.status).toBe(3);
});

test("explains a missing platform package", () => {
  const run = spawnSync("node", [install(false)], { encoding: "utf8" });
  expect(run.status).toBe(1);
  expect(run.stderr).toContain(`@mdrs/cli-${process.platform}-${process.arch} is not installed`);
});
