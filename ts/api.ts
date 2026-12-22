import { DefineError } from "./errors.js";
import type {
  DefineBlock,
  DefineValidation,
  Engine,
  Frontmatter,
  HeadingItem,
  ImportedPost,
  JsonFetcher,
  PreparedMarkdownPage,
  RenderOptions,
  Responses,
} from "./types.js";

const MAX_PASSES = 11;

/** Fetches every `get()` URL `listUrls` reaches, pass by pass, and returns the responses as JSON. */
async function collect(
  listUrls: (markdown: string, responsesJson: string) => string[],
  markdown: string,
  fetcher: JsonFetcher,
): Promise<string> {
  const responses: Responses = {};
  for (let pass = 0; pass < MAX_PASSES; pass += 1) {
    const missing = listUrls(markdown, JSON.stringify(responses)).filter(
      (url) => !Object.hasOwn(responses, url),
    );
    if (missing.length === 0) break;
    await Promise.all(
      missing.map(async (url) => {
        try {
          responses[url] = { data: await fetcher(url) };
        } catch (error) {
          responses[url] = {
            error: error instanceof Error ? error.message : String(error),
          };
        }
      }),
    );
  }
  return JSON.stringify(responses);
}

/** Builds the public API on top of the native addon or the WebAssembly module. */
export type SanitizeEngine = Pick<
  Engine,
  "sanitizeHtml" | "sanitizeUrl" | "decodeHtmlEntities"
>;

export function bindSanitize(engine: SanitizeEngine) {
  return {
    /** Cleans HTML down to the MDRS allowlist of tags, attributes, classes and URLs. */
    sanitizeHtml: (html: string): string => engine.sanitizeHtml(html),
    /** Returns the URL when its scheme is allowed, otherwise `null`. */
    sanitizeUrl: (href: string): string | null =>
      engine.sanitizeUrl(href) ?? null,
    decodeHtmlEntities: (text?: string | null): string =>
      text ? engine.decodeHtmlEntities(text) : "",
  };
}

export function bind(engine: Engine) {
  const urls = (markdown: string, responsesJson: string) =>
    engine.getUrls(markdown, responsesJson);
  const validationUrls = (markdown: string, responsesJson: string) =>
    engine.getValidationUrls(markdown, responsesJson);
  return {
    renderMarkdown: (markdown: string, options?: RenderOptions): string =>
      engine.renderMarkdown(markdown, options),
    renderMarkdownWithResponses: (
      markdown: string,
      responsesJson: string,
      options?: RenderOptions,
    ): string =>
      engine.renderMarkdownWithResponses(markdown, responsesJson, options),
    /** Renders Markdown, fetching each `get()` URL the document reaches with `fetcher`. */
    renderMarkdownWithFetcher: async (
      markdown: string,
      fetcher: JsonFetcher,
      options?: RenderOptions,
    ): Promise<string> =>
      engine.renderMarkdownWithResponses(
        markdown,
        await collect(urls, markdown, fetcher),
        options,
      ),
    /** Renders without the final sanitizing pass; only use the result after `sanitizeHtml` or for trusted input. */
    renderMarkdownUnsafe: (markdown: string, options?: RenderOptions): string =>
      engine.renderMarkdownUnsafe(markdown, options),
    renderMarkdownUnsafeWithResponses: (
      markdown: string,
      responsesJson: string,
      options?: RenderOptions,
    ): string =>
      engine.renderMarkdownUnsafeWithResponses(
        markdown,
        responsesJson,
        options,
      ),
    renderMarkdownUnsafeWithFetcher: async (
      markdown: string,
      fetcher: JsonFetcher,
      options?: RenderOptions,
    ): Promise<string> =>
      engine.renderMarkdownUnsafeWithResponses(
        markdown,
        await collect(urls, markdown, fetcher),
        options,
      ),
    prepareMarkdownPage: (
      markdown: string,
      options?: RenderOptions,
    ): PreparedMarkdownPage => engine.prepareMarkdownPage(markdown, options),
    prepareMarkdownPageWithResponses: (
      markdown: string,
      responsesJson: string,
      options?: RenderOptions,
    ): PreparedMarkdownPage =>
      engine.prepareMarkdownPageWithResponses(markdown, responsesJson, options),
    /** Prepares a page, fetching each `get()` URL the document reaches with `fetcher`. */
    prepareMarkdownPageWithFetcher: async (
      markdown: string,
      fetcher: JsonFetcher,
      options?: RenderOptions,
    ): Promise<PreparedMarkdownPage> =>
      engine.prepareMarkdownPageWithResponses(
        markdown,
        await collect(urls, markdown, fetcher),
        options,
      ),
    resolveDefines: (markdown: string): string =>
      engine.resolveDefines(markdown),
    resolveDefinesWithResponses: (
      markdown: string,
      responsesJson: string,
    ): string => engine.resolveDefinesWithResponses(markdown, responsesJson),
    /** Resolves definitions, fetching each `get()` URL the document reaches with `fetcher`. */
    resolveDefinesWithFetcher: async (
      markdown: string,
      fetcher: JsonFetcher,
    ): Promise<string> =>
      engine.resolveDefinesWithResponses(
        markdown,
        await collect(urls, markdown, fetcher),
      ),
    /** Lists the `get()` URLs a document reaches with the given responses, in order. */
    getUrls: urls,
    /** Checks a document before it is saved, evaluating every branch and fetching each `get()` URL with `fetcher`. */
    validateDefineForSave: async (
      markdown: string,
      fetcher: JsonFetcher,
    ): Promise<DefineValidation> =>
      JSON.parse(
        engine.validateDefineForSaveWithResponses(
          markdown,
          await collect(validationUrls, markdown, fetcher),
        ),
      ) as DefineValidation,
    ...bindSanitize(engine),
    markdownToPlainText: (markdown: string): string =>
      engine.markdownToPlainText(markdown),
    /** Whether the document reads live data with `get()`, so a stored render goes stale. */
    usesLiveData: (markdown: string): boolean => engine.usesLiveData(markdown),
    /** Returns the normalized `href` of an allowed `get()` URL, or throws a `DefineError`. */
    checkGetUrl: (value: string): string => {
      try {
        return engine.checkGetUrl(value);
      } catch (error) {
        throw new DefineError(
          error instanceof Error ? error.message : String(error),
        );
      }
    },
    injectHeadingIds: (html: string): string => engine.injectHeadingIds(html),
    prefixHashLinks: (html: string): string => engine.prefixHashLinks(html),
    extractHeadings: (html: string): HeadingItem[] =>
      JSON.parse(engine.extractHeadingsJson(html)) as HeadingItem[],
    extractFrontmatter: (markdown: string): Frontmatter =>
      JSON.parse(engine.extractFrontmatterJson(markdown)) as Frontmatter,
    importPostDocument: (text: string): ImportedPost =>
      JSON.parse(engine.importPostDocumentJson(text)) as ImportedPost,
    extractDefineBlock: (markdown: string): DefineBlock =>
      JSON.parse(engine.extractDefineBlockJson(markdown)) as DefineBlock,
  };
}
