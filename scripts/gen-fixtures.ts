// SPDX-FileCopyrightText: 2026 Farhan Kurnia Pratama
//
// SPDX-License-Identifier: MIT OR Apache-2.0

import { readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import { containerCases, mathCases, renderCases, stepCases } from "./container-cases";

const idstead = resolve(process.env.IDSTEAD_DIR ?? "../idstead");
const { renderMarkdown } = (await import(
  join(idstead, "packages/mdrs/core/src/index.ts")
)) as {
  renderMarkdown: (
    markdown: string,
    fetcher?: unknown,
    options?: { internalOrigins?: string[] },
  ) => Promise<string>;
};
const docs = join(idstead, "docs/08-mdrs");
const options = { internalOrigins: ["https://my-site.example"] };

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
for (const file of files) {
  const page = relative(docs, file).replace(/\.md$/, "");
  const examples = [
    ...readFileSync(file, "utf8").matchAll(/```mdrs([^\n]*)\n([\s\S]*?)\n```/g),
  ];
  for (const [index, match] of examples.entries()) {
    const name = `${page}#${index + 1}`;
    if (match[1].includes("error")) continue;
    try {
      cases.push({ name, source: match[2], html: await renderMarkdown(match[2], undefined, options) });
    } catch (error) {
      skipped.push(`${name}: ${(error as Error).message}`);
    }
  }
}
for (const [index, source] of renderCases.entries()) {
  cases.push({ name: `extra#${index + 1}`, source, html: await renderMarkdown(source, undefined, options) });
}
const showcase = readFileSync(join(docs, "SHOWCASE.md"), "utf8");
try {
  cases.push({ name: "SHOWCASE", source: showcase, html: await renderMarkdown(showcase, undefined, options) });
} catch (error) {
  skipped.push(`SHOWCASE: ${(error as Error).message}`);
}

writeFileSync("tests/fixtures/render.json", `${JSON.stringify({ options, cases }, null, 2)}\n`);
console.log(`${cases.length} cases written; skipped ${skipped.length}`);
for (const line of skipped) console.log(`  skipped ${line}`);

const { parseContainers } = (await import(
  join(idstead, "packages/mdrs/core/src/render/containers.ts")
)) as { parseContainers: (markdown: string) => string };
const containers = containerCases.map((source) => ({ source, markdown: parseContainers(source) }));
writeFileSync("tests/fixtures/containers.json", `${JSON.stringify(containers, null, 2)}\n`);
console.log(`${containers.length} container cases written`);

const { parseSteps } = (await import(join(idstead, "packages/mdrs/core/src/render/steps.ts"))) as {
  parseSteps: (html: string) => string;
};
const steps = stepCases.map((source) => ({ source, html: parseSteps(source) }));
writeFileSync("tests/fixtures/steps.json", `${JSON.stringify(steps, null, 2)}\n`);
console.log(`${steps.length} step cases written`);

const { extractMath } = (await import(join(idstead, "packages/mdrs/core/src/render/math.ts"))) as {
  extractMath: (markdown: string, sources: Map<string, { source: string; display: boolean }>) => string;
};
const math = mathCases.map((source) => {
  const sources = new Map<string, { source: string; display: boolean }>();
  const markdown = extractMath(source, sources);
  return { source, markdown, sources: [...sources.entries()].map(([key, value]) => ({ key, ...value })) };
});
writeFileSync("tests/fixtures/math.json", `${JSON.stringify(math, null, 2)}\n`);
console.log(`${math.length} math cases written`);
