// The small WebAssembly module: only the sanitizer, for pages that render no Markdown.
import init, * as wasm from "../wasm/mdrs_sanitize.js";
import { bindSanitize } from "./api.js";
import { loader } from "./load.js";

export type { WasmSource } from "./load.js";

export const { sanitizeHtml, sanitizeUrl, decodeHtmlEntities } =
  bindSanitize(wasm);

/** Instantiates the sanitizer module once; call it before any other export. */
export const load = loader(init);
