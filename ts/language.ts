// The editor analysis of MDRS documents, as the small `mdrs_language` WebAssembly module.
// It has the API of the retired `@mdrs/language-server` package: call `load()` once, then
// use the functions synchronously. `DIRECTIVES` is filled by `load()`.
import init, * as wasm from "../wasm/mdrs_language.js";
import { loader } from "./load.js";

export type { WasmSource } from "./load.js";

export interface Position {
  line: number;
  character: number;
}

export interface Range {
  start: Position;
  end: Position;
}

export interface Location {
  uri: string;
  range: Range;
}

export interface Diagnostic {
  range: Range;
  message: string;
  /** 1 error, 2 warning, 3 information, 4 hint. */
  severity: 1 | 2 | 3 | 4;
  source: "mdrs";
}

export interface MarkupContent {
  kind: "markdown";
  value: string;
}

export interface CompletionItem {
  label: string;
  kind?: number;
  detail?: string;
  documentation?: string | MarkupContent;
  filterText?: string;
  sortText?: string;
  preselect?: boolean;
  insertTextFormat?: number;
  textEdit?: { range: Range; newText: string };
}

export interface Hover {
  contents: MarkupContent;
  range?: Range;
}

export interface DocumentSymbol {
  name: string;
  detail?: string;
  kind: number;
  range: Range;
  selectionRange: Range;
  children?: DocumentSymbol[];
}

export interface FoldingRange {
  startLine: number;
  endLine: number;
  kind?: "region";
}

export interface AttributeSpec {
  name: string;
  required: boolean;
  description: string;
}

export type DirectiveKind =
  | "container"
  | "tabGroup"
  | "tab"
  | "embed"
  | "math"
  | "references"
  | "define"
  | "conditional"
  | "verbatim";

export interface DirectiveSpec {
  name: string;
  kind: DirectiveKind;
  summary: string;
  attributes: AttributeSpec[];
  snippet: string;
  docs: string;
}

export interface AttributeNode {
  name: string;
  value: string;
  nameRange: Range;
  valueRange: Range;
}

export interface DirectiveNode {
  name: string;
  spec?: DirectiveSpec;
  line: number;
  colons: number;
  nameRange: Range;
  attributes: AttributeNode[];
  closeLine?: number;
  children: DirectiveNode[];
}

export interface DefineEntry {
  name: string;
  keyRange: Range;
  valueText: string;
  valueRange: Range;
}

export interface Analysis {
  lines: string[];
  frontmatter?: { start: number; end: number };
  define?: { openLine: number; closeLine?: number; entries: DefineEntry[] };
  directives: DirectiveNode[];
  conditionals: { lines: number[]; closeLine?: number }[];
  headings: { level: number; text: string; line: number; range: Range }[];
  fences: { start: number; end: number }[];
  variableRefs: { name: string; range: Range }[];
  diagnostics: Diagnostic[];
}

export const MAX_DEPTH = 16;
export const MAX_INLINE_DEPTH = 8;

/** Every directive, in completion order; empty until `load()` resolves. */
export const DIRECTIVES: DirectiveSpec[] = [];

const instantiate = loader(init);

/** Instantiates the language module once; call it before any other export. */
export async function load(input?: Parameters<typeof instantiate>[0]) {
  await instantiate(input);
  if (DIRECTIVES.length === 0)
    DIRECTIVES.push(...(JSON.parse(wasm.directives()) as DirectiveSpec[]));
}

// The analysis is not handed back to WebAssembly: each call analyzes the joined lines again,
// which gives the same analysis because `analyze` splits at line breaks.
const source = (analysis: Analysis) => analysis.lines.join("\n");

export const analyze = (text: string): Analysis =>
  JSON.parse(wasm.analyze(text));

export const complete = (
  analysis: Analysis,
  position: Position,
): CompletionItem[] =>
  JSON.parse(
    wasm.complete(source(analysis), position.line, position.character),
  );

export const hover = (analysis: Analysis, position: Position): Hover | null =>
  JSON.parse(wasm.hover(source(analysis), position.line, position.character));

export const documentSymbols = (analysis: Analysis): DocumentSymbol[] =>
  JSON.parse(wasm.documentSymbols(source(analysis)));

export const foldingRanges = (analysis: Analysis): FoldingRange[] =>
  JSON.parse(wasm.foldingRanges(source(analysis)));

export const definition = (
  analysis: Analysis,
  uri: string,
  position: Position,
): Location | null =>
  JSON.parse(
    wasm.definition(source(analysis), uri, position.line, position.character),
  );

export const references = (
  analysis: Analysis,
  uri: string,
  position: Position,
  includeDeclaration: boolean,
): Location[] =>
  JSON.parse(
    wasm.references(
      source(analysis),
      uri,
      position.line,
      position.character,
      includeDeclaration,
    ),
  );

export const documentHighlights = (
  analysis: Analysis,
  position: Position,
): Range[] =>
  JSON.parse(
    wasm.documentHighlights(
      source(analysis),
      position.line,
      position.character,
    ),
  );

export const directiveSpec = (name: string): DirectiveSpec | undefined => {
  const lower = name.toLowerCase();
  return DIRECTIVES.find((spec) => spec.name === lower);
};

export const getUrlProblem = (value: string): string | undefined =>
  wasm.urlProblem(value) ?? undefined;

export const getPathProblem = (value: string): string | undefined =>
  wasm.pathProblem(value) ?? undefined;
