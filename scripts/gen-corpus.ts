// SPDX-FileCopyrightText: 2026 Farhan Kurnia Pratama
//
// SPDX-License-Identifier: MIT OR Apache-2.0

import { readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

const [output, ...files] = process.argv.slice(2);
if (!output || files.length === 0) {
  console.error("usage: bun scripts/gen-corpus.ts <output.json> <file.md>...");
  process.exit(2);
}
const idstead = resolve(process.env.IDSTEAD_DIR ?? "../idstead");
const { renderMarkdown } = (await import(join(idstead, "packages/mdrs/core/src/index.ts"))) as {
  renderMarkdown: (
    markdown: string,
    fetcher?: unknown,
    options?: { internalOrigins?: string[] },
  ) => Promise<string>;
};
const options = { internalOrigins: ["https://my-site.example"] };
const cases: { name: string; source: string; html: string | null }[] = [];
for (const file of files) {
  const source = readFileSync(file, "utf8");
  const html = await renderMarkdown(source, undefined, options).catch(() => null);
  cases.push({ name: file, source, html });
}
writeFileSync(output, `${JSON.stringify({ options, cases })}\n`);
console.log(`${cases.length} documents written to ${output}`);
