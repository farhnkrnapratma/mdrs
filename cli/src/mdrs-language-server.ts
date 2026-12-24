#!/usr/bin/env node
// Runs the native mdrs-language-server from the @mdrs/cli-<platform>-<arch> package that npm or
// bun installed as an optional dependency, passing arguments, standard streams and the exit code.

import { spawn } from "node:child_process";
import { createRequire } from "node:module";

const target = `${process.platform}-${process.arch}`;
const name = `@mdrs/cli-${target}`;
const file = process.platform === "win32" ? "mdrs-language-server.exe" : "mdrs-language-server";

let binary: string;
try {
  binary = createRequire(import.meta.url).resolve(`${name}/${file}`);
} catch {
  console.error(
    `mdrs-language-server: ${name} is not installed. It is the binary for ${target}; ` +
      "reinstall @mdrs/cli without --omit=optional, or run cargo install mdrs-language-server --version <version>.",
  );
  process.exit(1);
}

const child = spawn(binary, process.argv.slice(2), { stdio: "inherit" });
for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"] as const) {
  process.on(signal, () => child.kill(signal));
}
child.on("error", (error) => {
  console.error(`mdrs-language-server: ${error.message}`);
  process.exit(1);
});
child.on("exit", (code, signal) => {
  if (signal) process.kill(process.pid, signal);
  else process.exit(code ?? 1);
});
