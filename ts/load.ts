export type WasmSource =
  | WebAssembly.Module
  | BufferSource
  | Response
  | Promise<Response>
  | URL
  | string;

type Init = (input?: { module_or_path: WasmSource }) => Promise<unknown>;

/** Wraps a wasm-bindgen `init` so the module is instantiated once, and retried after a failure. */
export function loader(init: Init): (input?: WasmSource) => Promise<void> {
  let ready: Promise<void> | undefined;
  return (input) => {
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
  };
}
