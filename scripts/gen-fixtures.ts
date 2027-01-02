// SPDX-FileCopyrightText: 2026 Farhan Kurnia Pratama
//
// SPDX-License-Identifier: MIT OR Apache-2.0

import { readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join, relative } from "node:path";
import { renderMarkdown } from "../index.native.js";
import { renderCases } from "./container-cases";

const docs = "docs/04-syntax";
const options = { internalOrigins: ["https://my-site.example"] };
const render = (source: string) => renderMarkdown(source, { ...options, diagrams: "placeholder" });

const files: string[] = [];
const walk = (dir: string) => {
  for (const name of readdirSync(dir).sort()) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) walk(path);
    else if (name.endsWith(".md")) files.push(path);
  }
};
walk(docs);

const cases: { name: string; source: string; html: string }[] = [];
const skipped: string[] = [];
const add = (name: string, source: string) => {
  try {
    cases.push({ name, source, html: render(source) });
  } catch (error) {
    skipped.push(`${name}: ${(error as Error).message}`);
  }
};
for (const file of files) {
  const page = relative(docs, file).replace(/\.md$/, "");
  const examples = [...readFileSync(file, "utf8").matchAll(/```mdrs([^\n]*)\n([\s\S]*?)\n```/g)];
  for (const [index, match] of examples.entries()) {
    if (!match[1].includes("error")) add(`${page}#${index + 1}`, match[2]);
  }
}
for (const [index, source] of renderCases.entries()) add(`extra#${index + 1}`, source);
add("SHOWCASE", readFileSync(join(docs, "SHOWCASE.md"), "utf8"));

writeFileSync("tests/fixtures/render.json", `${JSON.stringify({ options, cases }, null, 2)}\n`);
console.log(`${cases.length} cases written; skipped ${skipped.length}`);
for (const line of skipped) console.log(`  skipped ${line}`);
