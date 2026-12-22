import { load } from "./lazy.js";

await load();

export {
  FILE_EXTENSION,
  isMdrsPath,
  prepareMarkdownPage,
  prepareMarkdownPageWithResponses,
  renderMarkdown,
  renderMarkdownWithResponses,
  resolveDefines,
  resolveDefinesWithResponses,
} from "./lazy.js";
