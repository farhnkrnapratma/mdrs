// SPDX-FileCopyrightText: 2026 Farhan Kurnia Pratama
//
// SPDX-License-Identifier: MIT OR Apache-2.0

// FROZEN. Regenerates the legacy fixtures api.json, containers.json, steps.json and math.json
// from the retired TypeScript engine in idstead (`packages/mdrs/core`, or IDSTEAD_DIR). That
// engine is not the reference: the Rust renderer is. These fixtures are kept as regression
// snapshots and this script only to rebuild them; `bun run gen:fixtures` does not use it.
//
// bun scripts/gen-ts-fixtures.ts                      writes all four fixtures
// bun scripts/gen-ts-fixtures.ts <output> <file>...   writes an API corpus for MDRS_API_CORPUS

import { readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { containerCases, mathCases, renderCases, stepCases } from "./container-cases";

const [output = "tests/fixtures/api.json", ...files] = process.argv.slice(2);
const idstead = resolve(process.env.IDSTEAD_DIR ?? "../idstead");
const core = await import(join(idstead, "packages/mdrs/core/src/index.ts"));
const { importPostDocument } = await import(join(idstead, "packages/mdrs/core/src/frontmatter.ts"));
const options = { internalOrigins: ["https://my-site.example"] };

const sources: string[] = [];
if (files.length) {
  for (const file of files) {
    const text = readFileSync(file, "utf8");
    sources.push(text, text.replace(/\n/g, "\r\n"));
  }
} else {
  const docs = "docs/04-syntax";
  const walk = (dir: string): string[] =>
    readdirSync(dir)
      .sort()
      .flatMap((name: string) => {
        const path = join(dir, name);
        return statSync(path).isDirectory() ? walk(path) : name.endsWith(".md") ? [path] : [];
      });
  for (const file of walk(docs)) {
    for (const match of readFileSync(file, "utf8").matchAll(/```mdrs[^\n]*\n([\s\S]*?)\n```/g)) {
      sources.push(match[1]);
    }
  }
  sources.push(...containerCases, ...stepCases, ...renderCases, ...mathCases);
  sources.push(
    "---\ntitle: Hi\ntags: [a, 2]\nother: x\n---\n\nBody **bold** _it_ ~~gone~~ `code` [link](https://x.example)",
    "---\ntitle: a: b\n---\nBody",
    "---\n- a\n---\nBody",
    "---\n# only a comment\n---\nBody",
    "---\na: 1\na: 2\n---\nBody",
    "---\ntitle: !!binary aGk=\n---\nBody",
    "---\n\n---\nBody",
    "---\r\ntitle: CRLF\r\n...\r\n\r\nBody",
    "# Heading\n\n> quote\n\n- item\n1. one\n\n---\n\n***\n\n![alt](x.png) [ref][r]\n\n[r]: https://x.example",
    ":::callout title=\"T &amp; t\"\nx\n:::\n::tab label=\"L\"\n:::details summary=\"S\"\n:::",
    "```js\nconst a = 1;\n```\n\n~~~\n```\n~~~\n\n````\n```\n````\n\n``` unclosed",
    ":::math\nE = mc^2\n:::\n\nInline $$a + b$$ and $x$.",
    "<!-- hidden -->Text &lt;b&gt; &AMP; &#x2F; &nbsp; &mdash; &#8212; &copy; &amp;lt;",
    "a\n\n\n\n\nb",
    "**a** __b__ *c* _d_ ***e*** **un*closed",
    "\u{E000}x\u{E001} \u{E000}99\u{E001}",
    ":::define\nname: 'Ada'\nn: get('https://api.example/x', '.n')\n:::\nHi ${name}",
    ":::define\n:::\nBody",
    ":::define\na: 1\n:::\n:::define\nb: 2\n:::",
    ":::define\na: 1\n:::\n```\n:::define\n:::\n```",
    ":::define\nget: 1\na: 1\na: 2\nb: missing\nc: 1 +\n:::\n${a} ${nope} ${1 +}",
    ":::define\nx: 1\n:::\n:::if x == 1\nA ${x}\n:::elif y\nB\n:::else\nC ${z}\n:::endif",
    ":::if get('https://api.example/flag', '.on')\nlive\n:::endif",
    ":::else\nstray\n:::endif\n:::if open",
    ":::define\nflag: true\n:::\n${if flag}a${else}b${endif} ${elif x} ${if open}",
    "Text with get('https://api.example/a', '.b') but no define.",
    ":::define\nurl: 'https://api.example/'\n:::\n${get(url + 'a', '.v')}",
    "[^1]\n\n[^1]: note\n\n:::references\n:::\n\n:::references\n:::",
    ":::references\nunclosed",
    "<h2>Raw</h2>\n\n## Same\n\n## Same\n\n## $x$\n\n<h3 id=\"kept\">K</h3>\n\n[to](#same) [kept](#kept) [x](#mdrs-x)",
  );
}

const sanitizeInputs = [
  '<p>a</p><script>alert(1)</script><p>b</p>',
  "<img src=x onerror=alert(1)>",
  '<a href="/x" onclick="alert(1)">x</a>',
  '<a href="javascript:alert(1)">x</a>',
  '<a href="javascript&colon;alert(1)">x</a>',
  '<a href="&#106;avascript:alert(1)">x</a>',
  '<a href="java&Tab;script:alert(1)">x</a>',
  '<a href="data:text/html,<b>x</b>">x</a>',
  "<svg onload=alert(1)></svg>",
  "<style>*{display:none}</style>x",
  '<iframe src="https://evil.test"></iframe>',
  '<iframe src="https://www.youtube.com/embed/abc_123"></iframe>',
  '<object data="x"></object>',
  "<custom>kept</custom>",
  "1 < 2 and <3",
  '<a href="https://x.test" target="_blank" rel="opener">x</a>',
  "<div><span>x",
  "x</div></span>",
  "<!-- <script>alert(1)</script> -->ok",
  '<span class="mdrs-x tw-bad katex" style="color:red;position:absolute">s</span>',
  '<span class="katex"><span class="mord" style="height:1em;margin-right:2px">x</span></span>',
];
const urlInputs = [
  "https://x.example/a?b#c",
  "  /relative  ",
  "\ufeffhttps://x.example\ufeff",
  "mailto:a@x.example",
  "tel:+1",
  "JAVASCRIPT:alert(1)",
  "java\nscript:alert(1)",
  "&#106;avascript:x",
  "data:text/html,x",
  "vbscript:x",
  "#anchor",
  "a\u{E000}b",
  "ftp://x.example",
];
const getUrlInputs = [
  "https://api.example/x",
  "http://api.example/x",
  "https://user:pw@api.example/",
  "https://localhost/",
  "https://127.0.0.1/",
  "https://10.0.0.1/",
  "https://[::1]/",
  "not a url",
  "https://API.example:443/a/../b?q=1#f",
];

const settle = async <T>(work: () => Promise<T> | T): Promise<{ ok: T } | { error: string }> => {
  try {
    return { ok: await work() };
  } catch (error) {
    return { error: (error as Error).message };
  }
};

const fixture = {
  options,
  documents: [] as unknown[],
  entities: sources.map((source) => ({ source, text: core.decodeHtmlEntities(source) })),
  sanitizeHtml: [...sanitizeInputs, ...sources.slice(0, files.length ? 0 : sources.length)].map(
    (source) => ({ source, html: core.sanitizeHtml(source) }),
  ),
  sanitizeUrl: urlInputs.map((source) => ({ source, url: core.sanitizeUrl(source) })),
  checkGetUrl: await Promise.all(
    getUrlInputs.map(async (source) => ({ source, ...(await settle(() => core.checkGetUrl(source))) })),
  ),
};
for (const source of sources) {
  const frontmatter = core.extractFrontmatter(source);
  fixture.documents.push({
    source,
    plainText: core.markdownToPlainText(source),
    live: core.usesLiveData(source),
    validate: (await core.validateDefineForSave(source, core.unavailableFetcher())).errors,
    frontmatter: {
      data: frontmatter.data,
      bodyStart: source.length - frontmatter.body.length,
      error: frontmatter.error ?? null,
    },
    imported: importPostDocument(source),
    page: await settle(() => core.prepareMarkdownPage(source, undefined, options)),
    unsafe: await settle(() => core.renderMarkdownUnsafe(source, undefined, options)),
    resolved: await settle(() => core.resolveDefines(source)),
  });
}
writeFileSync(output, `${JSON.stringify(fixture, null, files.length ? 0 : 1)}\n`);
console.log(`${fixture.documents.length} documents written to ${output}`);

if (!files.length) {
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
}
