export { FILE_EXTENSION, isMdrsPath } from "./path.js";

import * as native from "./index.native.js";
import { withFetcher } from "./fetcher.js";

export const {
  prepareMarkdownPageWithFetcher,
  renderMarkdownWithFetcher,
  resolveDefinesWithFetcher,
} = withFetcher(native);

export {
  getUrls,
  prepareMarkdownPage,
  prepareMarkdownPageWithResponses,
  renderMarkdown,
  renderMarkdownWithResponses,
  resolveDefines,
  resolveDefinesWithResponses,
} from "./index.native.js";
