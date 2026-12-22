/** The file extension used by MDRS documents, without the leading dot. */
export declare const FILE_EXTENSION: "mdrs";

/** Returns `true` when `path` ends in the `.mdrs` extension (case-insensitive). */
export declare function isMdrsPath(path: string): boolean;

export interface RenderOptions {
  internalOrigins?: string[];
  /** `pelers` (the default) draws Mermaid diagrams to inline SVG; `placeholder` leaves them for a browser-side renderer. */
  diagrams?: "pelers" | "placeholder";
}

export interface HeadingItem {
  id: string;
  text: string;
  level: number;
}

export interface PreparedMarkdownPage {
  html: string;
  headings: HeadingItem[];
}

export declare function renderMarkdown(
  markdown: string,
  options?: RenderOptions,
): string;

/** Returns the JSON for a `get()` URL, or rejects with a message shown in the document. */
export type JsonFetcher = (url: string) => Promise<unknown>;

/**
 * Maps each `get()` URL (as an absolute `href`) to `{ data }` or `{ error }`,
 * serialized as JSON. A URL without an entry fails with an error marker.
 */
export type Responses = Record<string, { data?: unknown; error?: string }>;

/** Lists the `get()` URLs a document reaches with the given responses, in order. */
export declare function getUrls(
  markdown: string,
  responsesJson: string,
): string[];

/** Renders Markdown, fetching each `get()` URL the document reaches with `fetcher`. */
export declare function renderMarkdownWithFetcher(
  markdown: string,
  fetcher: JsonFetcher,
  options?: RenderOptions,
): Promise<string>;

/** Prepares a page, fetching each `get()` URL the document reaches with `fetcher`. */
export declare function prepareMarkdownPageWithFetcher(
  markdown: string,
  fetcher: JsonFetcher,
  options?: RenderOptions,
): Promise<PreparedMarkdownPage>;

/** Resolves definitions, fetching each `get()` URL the document reaches with `fetcher`. */
export declare function resolveDefinesWithFetcher(
  markdown: string,
  fetcher: JsonFetcher,
): Promise<string>;

export declare function renderMarkdownWithResponses(
  markdown: string,
  responsesJson: string,
  options?: RenderOptions,
): string;

export declare function prepareMarkdownPage(
  markdown: string,
  options?: RenderOptions,
): PreparedMarkdownPage;

export declare function prepareMarkdownPageWithResponses(
  markdown: string,
  responsesJson: string,
  options?: RenderOptions,
): PreparedMarkdownPage;

export declare function resolveDefines(markdown: string): string;

export declare function resolveDefinesWithResponses(
  markdown: string,
  responsesJson: string,
): string;
