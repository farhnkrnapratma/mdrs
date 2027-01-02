// FROZEN. Records what the retired `@mdrs/language-server` package returns for a corpus. It
// built `tests/fixtures/language.json`, now a regression snapshot (`src/language/tests.rs`);
// that package is not the reference.
//
// bun scripts/gen-language-fixtures.ts <oracle-module> <cases.json> [documents...]
//
// <oracle-module> is `@mdrs/language-server` or a path to its source; <cases.json> is an array
// of documents; each further argument is a document file.

import { readFileSync, writeFileSync } from 'node:fs';

type Position = { line: number; character: number };

const [oraclePath, casesPath, ...files] = process.argv.slice(2);
if (!oraclePath || !casesPath) {
    console.error('usage: bun scripts/gen-language-fixtures.ts <oracle-module> <cases.json> [documents...]');
    process.exit(1);
}
const oracle = await import(oraclePath);
const texts: string[] = [
    ...(JSON.parse(readFileSync(casesPath, 'utf8')) as string[]),
    ...files.map((file: string) => readFileSync(file, 'utf8'))
];

const isWord = (char: string | undefined) => char !== undefined && /[\w-]/.test(char);

// Line ends, word edges and the second unit of each word: where completions trigger and hovers land.
// `oracle_tests.rs` derives the same positions; `at` is keyed by their index.
function positions(lines: string[]): Position[] {
    const result: Position[] = [];
    lines.forEach((text, line) => {
        for (let character = 0; character <= text.length; character++) {
            const before = text[character - 1];
            const at = text[character];
            const edge = character === 0 || character === text.length || isWord(before) !== isWord(at);
            const second = isWord(before) && !isWord(text[character - 2]) && isWord(at);
            if (edge || second) result.push({ line, character });
        }
    });
    return result;
}

const empty = (value: unknown) => value === null || (Array.isArray(value) && value.length === 0);
// Results repeat a lot (the directive list after every `:::`), so each one is stored once.
const values: unknown[] = [];
const ids = new Map<string, number>();
const intern = (value: unknown) => {
    const key = JSON.stringify(value);
    let id = ids.get(key);
    if (id === undefined) {
        id = values.length;
        ids.set(key, id);
        values.push(value);
    }
    return id;
};
const uri = 'file:///doc.mdrs';

type Item = { textEdit: { range: unknown; newText: string } };
// Every item of one list replaces the same range, so it is stored once and the items are interned without it.
function completion(items: Item[]) {
    if (!items.length) return null;
    const range = items[0].textEdit.range;
    if (items.some(item => JSON.stringify(item.textEdit.range) !== JSON.stringify(range))) throw new Error('mixed ranges');
    return { range, items: items.map(item => intern({ ...item, textEdit: { newText: item.textEdit.newText } })) };
}

const documents = texts.map(text => {
    const analysis = oracle.analyze(text);
    const points = positions(analysis.lines);
    const at: Record<string, Record<string, number>> = {};
    points.forEach((position, index) => {
        const results: Record<string, unknown> = {
            complete: completion(oracle.complete(analysis, position)),
            hover: oracle.hover(analysis, position),
            definition: oracle.definition(analysis, uri, position),
            references: oracle.references(analysis, uri, position, true),
            highlights: oracle.documentHighlights(analysis, position)
        };
        const kept = Object.fromEntries(
            Object.entries(results)
                .filter(([, value]) => !empty(value))
                .map(([name, value]) => [name, intern(value)])
        );
        if (Object.keys(kept).length) at[index] = kept;
    });
    return {
        text,
        analysis,
        symbols: oracle.documentSymbols(analysis),
        folding: oracle.foldingRanges(analysis),
        at
    };
});

const problems = ['https://example.com', 'http://example.com', 'https://u:p@example.com', 'nope', '/relative'].map(url => [
    url,
    oracle.getUrlProblem(url) ?? null
]);
const paths = ['.a', '.', 'a', '.a.b[0]["k"]', '.a[', '.a-b.$c', '.[0]', '..a'].map(path => [path, oracle.getPathProblem(path) ?? null]);

writeFileSync(
    'tests/fixtures/language.json',
    `${JSON.stringify({ directives: oracle.DIRECTIVES, urls: problems, paths, values, documents })}\n`
);
console.log(`${documents.length} documents, ${values.length} distinct results`);
