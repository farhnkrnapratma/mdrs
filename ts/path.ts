/** The file extension used by MDRS documents, without the leading dot. */
export const FILE_EXTENSION = "mdrs";

/** Returns `true` when `path` ends in the `.mdrs` extension (case-insensitive). */
export function isMdrsPath(path: string): boolean {
  const name = String(path).split(/[\\/]/).pop() ?? "";
  const dot = name.lastIndexOf(".");
  return dot > 0 && name.slice(dot + 1).toLowerCase() === FILE_EXTENSION;
}
