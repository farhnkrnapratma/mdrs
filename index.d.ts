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
