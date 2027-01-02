import * as native from "../index.native.js";
import { bind } from "./api.js";
import type { Engine } from "./types.js";

export { FILE_EXTENSION, isMdrsPath } from "./path.js";
export { DefineError, unavailableFetcher } from "./errors.js";
export { MAX_DOCUMENT_LENGTH, RENDER_VERSION } from "./constants.js";
export type * from "./types.js";

const engine: Engine = native;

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
