import init, * as wasm from "../wasm/mdrs.js";
import { bind } from "./api.js";
import type { Engine } from "./types.js";

export { FILE_EXTENSION, isMdrsPath } from "./path.js";
export { DefineError, unavailableFetcher } from "./errors.js";
export { MAX_DOCUMENT_LENGTH, RENDER_VERSION } from "./constants.js";
export type * from "./types.js";

export type WasmSource =
  | WebAssembly.Module
  | BufferSource
  | Response
  | Promise<Response>
  | URL
  | string;

const engine: Engine = wasm;

export const {
  renderMarkdown,
  renderMarkdownWithResponses,
  renderMarkdownWithFetcher,
  renderMarkdownUnsafe,
  renderMarkdownUnsafeWithResponses,
  renderMarkdownUnsafeWithFetcher,
  prepareMarkdownPage,
  prepareMarkdownPageWithResponses,
  prepareMarkdownPageWithFetcher,
  resolveDefines,
  resolveDefinesWithResponses,
  resolveDefinesWithFetcher,
  getUrls,
  validateDefineForSave,
  sanitizeHtml,
  sanitizeUrl,
  decodeHtmlEntities,
  markdownToPlainText,
  usesLiveData,
  checkGetUrl,
  injectHeadingIds,
  prefixHashLinks,
  extractHeadings,
  extractFrontmatter,
  importPostDocument,
  extractDefineBlock,
} = bind(engine);

let ready: Promise<void> | undefined;

/** Instantiates the WebAssembly module once; call it before any other export. */
export function load(input?: WasmSource): Promise<void> {
  ready ??= init(
    input === undefined ? undefined : { module_or_path: input },
  ).then(
    () => undefined,
    (error: unknown) => {
      ready = undefined;
      throw error;
    },
  );
  return ready;
}
