export interface RenderOptions {
  internalOrigins?: readonly string[];
  /** `pelers` (the default) draws Mermaid diagrams to inline SVG; `placeholder` leaves them for a browser-side renderer. */
  diagrams?: "pelers" | "placeholder";
}

export interface HeadingItem {
  id: string;
  /**
   * The heading's content with entities decoded. It keeps `code`, `kbd`, `em`, `strong`,
   * `sub` and `sup` tags and is not safe HTML: escape or sanitize it before inserting it as HTML.
   */
  text: string;
  level: number;
}

export interface PreparedMarkdownPage {
  html: string;
  headings: HeadingItem[];
}

/** Returns the JSON for a `get()` URL, or rejects with a message shown in the document. */
export type JsonFetcher = (url: string) => Promise<unknown>;

/**
 * Maps each `get()` URL (as an absolute `href`) to `{ data }` or `{ error }`,
 * serialized as JSON. A URL without an entry fails with an error marker.
 */
export type Responses = Record<string, { data?: unknown; error?: string }>;

/** One problem found by `validateDefineForSave` or `extractDefineBlock`. */
export interface DefineErrorInfo {
  message: string;
  /** The `:::define` entry the problem belongs to, when there is one. */
  key?: string;
}

export interface DefineValidation {
  ok: boolean;
  errors: DefineErrorInfo[];
}

export interface DefineBlock {
  /** The entries between `:::define` and `:::`, or `null` when there is no block. */
  raw: string | null;
  /** The document after the block. */
  body: string;
  /** Placement problems: an empty block or a second block. */
  errors: DefineErrorInfo[];
}

export interface Frontmatter {
  /** The parsed mapping, or `null` when there is no frontmatter or it is invalid. */
  data: Record<string, unknown> | null;
  /** The Markdown after the frontmatter; the whole document when there is none or it is invalid. */
  body: string;
  /** Why the frontmatter could not be used, when it is present but invalid. */
  error?: string;
}

export interface ImportedPost {
  title?: string;
  excerpt?: string;
  tags?: string[];
  body: string;
  ignored: string[];
  error?: string;
}

/** The functions the native addon and the WebAssembly module both export. */
export interface Engine {
  renderMarkdown(markdown: string, options?: RenderOptions): string;
  renderMarkdownWithResponses(
    markdown: string,
    responsesJson: string,
    options?: RenderOptions,
  ): string;
  renderMarkdownUnsafe(markdown: string, options?: RenderOptions): string;
  renderMarkdownUnsafeWithResponses(
    markdown: string,
    responsesJson: string,
    options?: RenderOptions,
  ): string;
  prepareMarkdownPage(
    markdown: string,
    options?: RenderOptions,
  ): PreparedMarkdownPage;
  prepareMarkdownPageWithResponses(
    markdown: string,
    responsesJson: string,
    options?: RenderOptions,
  ): PreparedMarkdownPage;
  resolveDefines(markdown: string): string;
  resolveDefinesWithResponses(markdown: string, responsesJson: string): string;
  getUrls(markdown: string, responsesJson: string): string[];
  getValidationUrls(markdown: string, responsesJson: string): string[];
  validateDefineForSaveWithResponses(
    markdown: string,
    responsesJson: string,
  ): string;
  sanitizeHtml(html: string): string;
  sanitizeUrl(href: string): string | null | undefined;
  decodeHtmlEntities(text: string): string;
  markdownToPlainText(markdown: string): string;
  usesLiveData(markdown: string): boolean;
  checkGetUrl(value: string): string;
  injectHeadingIds(html: string): string;
  prefixHashLinks(html: string): string;
  extractHeadingsJson(html: string): string;
  extractFrontmatterJson(markdown: string): string;
  importPostDocumentJson(text: string): string;
  extractDefineBlockJson(markdown: string): string;
}
