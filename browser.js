import { load } from "./lazy.js";

await load();

export {
  FILE_EXTENSION,
  getUrls,
  isMdrsPath,
  prepareMarkdownPage,
  prepareMarkdownPageWithFetcher,
  prepareMarkdownPageWithResponses,
  renderMarkdown,
  renderMarkdownWithFetcher,
  renderMarkdownWithResponses,
  resolveDefines,
  resolveDefinesWithFetcher,
  resolveDefinesWithResponses,
} from "./lazy.js";
