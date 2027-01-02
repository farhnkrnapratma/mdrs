import { load } from "./lazy.js";

await load();

export {
  DefineError,
  FILE_EXTENSION,
  MAX_DOCUMENT_LENGTH,
  RENDER_VERSION,
  checkGetUrl,
  decodeHtmlEntities,
  extractDefineBlock,
  extractFrontmatter,
  extractHeadings,
  getUrls,
  importPostDocument,
  injectHeadingIds,
  isMdrsPath,
  markdownToPlainText,
  prefixHashLinks,
  prepareMarkdownPage,
  prepareMarkdownPageWithFetcher,
  prepareMarkdownPageWithResponses,
  renderMarkdown,
  renderMarkdownUnsafe,
  renderMarkdownUnsafeWithFetcher,
  renderMarkdownUnsafeWithResponses,
  renderMarkdownWithFetcher,
  renderMarkdownWithResponses,
  resolveDefines,
  resolveDefinesWithFetcher,
  resolveDefinesWithResponses,
  sanitizeHtml,
  sanitizeUrl,
  unavailableFetcher,
  usesLiveData,
  validateDefineForSave,
} from "./lazy.js";
export type * from "./types.js";
