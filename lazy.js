import init, * as wasm from "./wasm/mdrs.js";
import { withFetcher } from "./fetcher.js";

export { FILE_EXTENSION, isMdrsPath } from "./path.js";
export const {
  prepareMarkdownPageWithFetcher,
  renderMarkdownWithFetcher,
  resolveDefinesWithFetcher,
} = withFetcher(wasm);
export {
  getUrls,
  prepareMarkdownPage,
  prepareMarkdownPageWithResponses,
  renderMarkdown,
  renderMarkdownWithResponses,
  resolveDefines,
  resolveDefinesWithResponses,
} from "./wasm/mdrs.js";

let ready;

export function load(input) {
  ready ??= init(
    input === undefined ? undefined : { module_or_path: input },
  ).then(
    () => undefined,
    (error) => {
      ready = undefined;
      throw error;
    },
  );
  return ready;
}
