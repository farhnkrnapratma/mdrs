import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const native = await import("../dist/index.js");
const wasm = await import("../dist/lazy.js");

await wasm.load(readFileSync(join(root, "wasm/mdrs_bg.wasm")));
const sanitize = await import("../dist/sanitize.js");
await sanitize.load(readFileSync(join(root, "wasm/mdrs_sanitize_bg.wasm")));

const documents = [
  "",
  "# Title\n\nPlain **bold** and _em_ with `code` and a [link](https://outside.example/x).",
  ":::define\nproject: \"MDRS\"\ncount: 3\n:::\n\n## ${project}\n\nThere are ${count} items.",
  ":::note\nA note.\n:::\n\n:::warning\nCareful.\n:::\n\n:::details summary=\"More\"\nHidden.\n:::",
  ":::tabs\n::Rust\n```rust\nfn main() {}\n```\n::JavaScript\n```js\nconsole.log(1);\n```\n:::",
  "Inline $e^{i\\pi}+1=0$ and block:\n\n$$\n\\int_0^1 x\\,dx\n$$",
  "```mermaid\nflowchart LR\n  A[Start] --> B{Choice}\n  B -->|yes| C\n```\n\n```mermaid\nnot a diagram\n```",
  "```chart\ntype: bar\ndata: [1, 2, 3]\n```",
  ":::define\nname: get('https://data.example/site.json', '.name')\nmissing: get('https://data.example/other.json', '.x')\n:::\n\nHello ${name} ${missing}.",
  "- [x] done\n- [ ] todo\n- [-] dropped\n\n| a | b |\n| - | - |\n| 1 | 2 |\n\nNote[^1].\n\n[^1]: Footnote.",
  "<script>alert(1)</script><a href=\"javascript:alert(1)\">x</a><b onclick=\"x\">y</b>",
  "## One\n\n### Two\n\n[jump](#two)\n\n## Café \u{1F600}",
  "---\ntitle: \" Post \"\ntags: a, b\nextra: 1\n---\n\n# Body &amp; more",
  "---\n- not a mapping\n---\nBody",
  ":::define\n:::\n\n:::define\nx: 1\n:::\n:::if missing\nA\n:::elif\nB\n${nope}",
];
const optionSets = [
  undefined,
  { internalOrigins: ["https://outside.example"] },
  { diagrams: "placeholder" },
  { diagrams: "pelers", internalOrigins: [] },
];
const site = { name: "Ada", items: [1, 2] };
const data = JSON.stringify({
  "https://data.example/site.json": { data: site },
  "https://data.example/other.json": { error: "HTTP 404" },
});

type Api = typeof native;

let checks = 0;
const same = (call: (api: Api) => unknown) => {
  let expected;
  let actual;
  try {
    expected = { value: call(native) };
  } catch (error) {
    expected = { error: String((error as Error).message ?? error) };
  }
  try {
    actual = { value: call(wasm) };
  } catch (error) {
    actual = { error: String((error as Error).message ?? error) };
  }
  assert.deepEqual(actual, expected);
  checks += 1;
};

for (const source of documents) {
  same((api) => api.resolveDefines(source));
  same((api) => api.resolveDefinesWithResponses(source, data));
  same((api) => api.getUrls(source, data));
  same((api) => api.markdownToPlainText(source));
  same((api) => api.usesLiveData(source));
  same((api) => api.extractFrontmatter(source));
  same((api) => api.importPostDocument(source));
  same((api) => api.extractDefineBlock(source));
  same((api) => api.decodeHtmlEntities(source));
  same((api) => api.sanitizeHtml(source));
  for (const options of optionSets) {
    same((api) => api.renderMarkdown(source, options));
    same((api) => api.renderMarkdownWithResponses(source, data, options));
    same((api) => api.renderMarkdownUnsafe(source, options));
    same((api) => api.renderMarkdownUnsafeWithResponses(source, data, options));
    same((api) => {
      const html = api.renderMarkdown(source, options);
      return [api.injectHeadingIds(html), api.prefixHashLinks(api.injectHeadingIds(html)), api.extractHeadings(html)];
    });
    same((api) => structuredClone(api.prepareMarkdownPage(source, options)));
    same((api) => structuredClone(api.prepareMarkdownPageWithResponses(source, data, options)));
  }
}
same((api) => api.renderMarkdown("x", { diagrams: "svg" }));
same((api) => api.renderMarkdownWithResponses("x", "{not json"));
same((api) => api.renderMarkdown("Hello ${missing}"));
for (const href of ["https://a.example/x", "http://a.example", "javascript:alert(1)", " mailto:a@b.example ", "#top"])
  same((api) => api.sanitizeUrl(href));
for (const value of ["https://a.example/x", "http://a.example", "https://10.0.0.1/", "https://u:p@a.example/", "nope"])
  same((api) => api.checkGetUrl(value));
for (const api of [native, wasm]) {
  assert.equal(api.decodeHtmlEntities(null), "");
  assert.throws(() => api.checkGetUrl("http://a.example"), (error: unknown) => error instanceof api.DefineError && /must use https/.test((error as Error).message));
  await assert.rejects(api.unavailableFetcher()("https://a.example/"), (error: unknown) => error instanceof api.DefineError);
  assert.equal(api.RENDER_VERSION, 9);
  assert.equal(api.MAX_DOCUMENT_LENGTH, 500_000);
  checks += 5;
}
const fetcher = async (url: string) => {
  if (url.endsWith("/site.json")) return site;
  throw new Error(`HTTP 404 for ${url}`);
};
const dependent =
  ":::define\nname: get('https://data.example/site.json', '.name')\n:::\n:::if name == 'Ada'\n${get('https://data.example/' + name + '.json', '.x')}\n:::endif\nHi ${name}.";
for (const api of [native, wasm]) {
  const html = await api.renderMarkdownWithFetcher(dependent, fetcher);
  assert.match(html, /Hi Ada\./);
  assert.match(html, /HTTP 404 for https:\/\/data\.example\/Ada\.json/);
  const page = await api.prepareMarkdownPageWithFetcher(dependent, fetcher);
  assert.match(page.html, /Hi Ada\./);
  assert.match(await api.resolveDefinesWithFetcher(dependent, fetcher), /Hi Ada\./);
  assert.match(await api.renderMarkdownUnsafeWithFetcher(dependent, fetcher), /Hi Ada\./);
  const validation = await api.validateDefineForSave(
    ":::define\nname: get('https://data.example/site.json', '.name')\n:::\n:::if false\n${get('https://data.example/nope.json', '.x')}\n:::endif",
    fetcher,
  );
  assert.equal(validation.ok, false);
  assert.match(validation.errors[0].message, /HTTP 404 for https:\/\/data\.example\/nope\.json/);
  assert.deepEqual(await api.validateDefineForSave(":::define\nx: 1\n:::\n${x}", api.unavailableFetcher()), { ok: true, errors: [] });
  checks += 6;
}
for (const path of ["a/b.mdrs", "C.MDRS", ".mdrs", "a.md"]) same((api) => api.isMdrsPath(path));
assert.equal(wasm.FILE_EXTENSION, native.FILE_EXTENSION);

assert.match(native.renderMarkdown(documents[6]), /<svg[^>]*class="pelers pelers-flowchart"/);

// The small sanitizer module must agree with the full one on every rendered document.
for (const markdown of documents) {
  const html = native.renderMarkdownUnsafe(markdown);
  for (const input of [html, markdown]) {
    assert.equal(sanitize.sanitizeHtml(input), native.sanitizeHtml(input));
    assert.equal(sanitize.decodeHtmlEntities(input), native.decodeHtmlEntities(input));
    checks += 2;
  }
}
for (const href of ["https://x.test/a", "javascript:alert(1)", "/rel", "mailto:a@b.test"]) {
  assert.equal(sanitize.sanitizeUrl(href), native.sanitizeUrl(href));
  checks += 1;
}
assert.equal(sanitize.decodeHtmlEntities(null), "");

// The language module must reproduce the TypeScript language server's recorded results
// (`tests/fixtures/language.json`, the oracle of `src/language/tests.rs`).
const language = await import("../dist/language.js");
await language.load(readFileSync(join(root, "wasm/mdrs_language_bg.wasm")));
const oracle = JSON.parse(
  readFileSync(join(root, "tests/fixtures/language.json"), "utf8"),
);
assert.deepEqual(language.DIRECTIVES, oracle.directives);
assert.equal(language.directiveSpec("NOTE")?.name, "note");
for (const [url, problem] of oracle.urls)
  assert.equal(language.getUrlProblem(url) ?? null, problem);
for (const [path, problem] of oracle.paths)
  assert.equal(language.getPathProblem(path) ?? null, problem);
// yaml-rust2 words YAML errors differently from js-yaml; only their presence is compared.
const yamlWording = (analysis: { diagnostics: { message: string; range: unknown }[] }) => {
  for (const diagnostic of analysis.diagnostics)
    if (diagnostic.message.startsWith("Invalid frontmatter YAML: ")) {
      diagnostic.message = "Invalid frontmatter YAML";
      diagnostic.range = null;
    }
  return analysis;
};
const isWord = (char: string | undefined) => char !== undefined && /[\w-]/.test(char);
const uri = "file:///doc.mdrs";
for (const document of oracle.documents) {
  const analysis = language.analyze(document.text);
  assert.deepEqual(yamlWording(structuredClone(analysis)), yamlWording(document.analysis));
  assert.deepEqual(language.documentSymbols(analysis), document.symbols);
  assert.deepEqual(language.foldingRanges(analysis), document.folding);
  checks += 3;
  let index = 0;
  analysis.lines.forEach((text: string, line: number) => {
    for (let character = 0; character <= text.length; character++) {
      const before = text[character - 1];
      const at = text[character];
      const edge = character === 0 || character === text.length || isWord(before) !== isWord(at);
      const second = isWord(before) && !isWord(text[character - 2]) && isWord(at);
      if (!edge && !second) continue;
      const expected = document.at[index++] ?? {};
      const position = { line, character };
      const value = (name: string) => {
        const id = expected[name];
        return id === undefined ? undefined : oracle.values[id];
      };
      const items = language.complete(analysis, position);
      const completion = value("complete");
      assert.equal(items.length, completion?.items.length ?? 0);
      items.forEach((item: { textEdit: { range: unknown; newText: string } }, n: number) => {
        assert.deepEqual(item.textEdit.range, completion.range);
        assert.deepEqual(
          { ...item, textEdit: { newText: item.textEdit.newText } },
          oracle.values[completion.items[n]],
        );
      });
      assert.deepEqual(language.hover(analysis, position) ?? undefined, value("hover"));
      assert.deepEqual(language.definition(analysis, uri, position) ?? undefined, value("definition"));
      const references = language.references(analysis, uri, position, true);
      assert.deepEqual(references.length ? references : undefined, value("references"));
      const highlights = language.documentHighlights(analysis, position);
      assert.deepEqual(highlights.length ? highlights : undefined, value("highlights"));
      checks += 5;
    }
  });
}
console.log(`wasm matches the native addon on ${checks} checks`);
