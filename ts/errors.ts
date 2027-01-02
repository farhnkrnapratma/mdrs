import type { JsonFetcher } from "./types.js";

/** A `:::define` problem; `key` names the entry it belongs to, when there is one. */
export class DefineError extends Error {
  key?: string;

  constructor(message: string, key?: string) {
    super(message);
    this.name = "DefineError";
    this.key = key;
  }
}

/** A fetcher that rejects every `get()` call, for contexts without network access. */
export function unavailableFetcher(): JsonFetcher {
  return async () => {
    throw new DefineError("Network access is unavailable in this context.");
  };
}
