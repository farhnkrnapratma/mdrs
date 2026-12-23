import type { PreparedMarkdownPage } from '@mdrs/core';
import { analyze, DIRECTIVES, directiveSpec } from '@mdrs/core/language';
import { McpServer } from '@modelcontextprotocol/sdk/server/mcp.js';
import { z } from 'zod';
import syntax from '../../skills/mdrs/references/syntax.md' with { type: 'text' };
import pkg from '../package.json' with { type: 'json' };

const MAX_INPUT = 500_000;

export interface Renderer {
    prepareMarkdownPage(markdown: string): PreparedMarkdownPage;
    prepareMarkdownPageWithResponses(markdown: string, responsesJson: string): PreparedMarkdownPage;
}
const SEVERITY = ['', 'error', 'warning', 'information', 'hint'];

export const SECTIONS = new Map(
    syntax
        .split(/^(?=## )/m)
        .slice(1)
        .map(section => [section.slice(3, section.indexOf('\n')).trim().toLowerCase(), section.trim()])
);

const text = (value: string, isError = false) => ({
    content: [{ type: 'text' as const, text: value }],
    ...(isError ? { isError: true } : {})
});

export function checkDocument(markdown: string) {
    return analyze(markdown).diagnostics.map(diagnostic => ({
        line: diagnostic.range.start.line + 1,
        column: diagnostic.range.start.character + 1,
        severity: SEVERITY[diagnostic.severity ?? 1],
        message: diagnostic.message
    }));
}

export function createServer(renderer: Renderer) {
    // `@mdrs/core/language` is WebAssembly: without load() its functions throw and DIRECTIVES stays empty.
    if (DIRECTIVES.length === 0) throw new Error('Call load() from @mdrs/core/language before createServer()');
    const server = new McpServer(
        { name: 'mdrs', version: pkg.version },
        {
            instructions:
                'Tools for MDRS (Markdown Rich Syntax). Run check on every MDRS document you write and fix what it reports. Use syntax for the reference of a construct and directive for one directive.'
        }
    );

    server.registerTool(
        'check',
        {
            title: 'Check MDRS',
            description:
                'Report syntax problems in an MDRS document: unclosed or unknown directives, missing attributes, invalid frontmatter, :::define and ${…} errors. Returns one line per problem, or "No problems".',
            inputSchema: { markdown: z.string().max(MAX_INPUT).describe('The MDRS document') },
            annotations: { readOnlyHint: true, openWorldHint: false }
        },
        ({ markdown }) => {
            const problems = checkDocument(markdown);
            return {
                ...text(
                    problems.length
                        ? problems.map(p => `${p.line}:${p.column} ${p.severity}: ${p.message}`).join('\n')
                        : 'No problems'
                ),
                structuredContent: { problems }
            };
        }
    );

    server.registerTool(
        'render',
        {
            title: 'Render MDRS',
            description:
                'Render an MDRS document to sanitized HTML with @mdrs/core (the Rust renderer) and list its headings. get() URLs are never fetched: pass their results in `responses`, or they render as errors.',
            inputSchema: {
                markdown: z.string().max(MAX_INPUT).describe('The MDRS document'),
                responses: z
                    .record(z.string(), z.union([z.object({ data: z.unknown() }), z.object({ error: z.string() })]))
                    .optional()
                    .describe('get() results by URL: { "data": value } or { "error": "message" }')
            },
            annotations: { readOnlyHint: true, openWorldHint: false }
        },
        ({ markdown, responses }) => {
            try {
                const page = responses
                    ? renderer.prepareMarkdownPageWithResponses(markdown, JSON.stringify(responses))
                    : renderer.prepareMarkdownPage(markdown);
                return {
                    ...text(page.html),
                    structuredContent: { html: page.html, headings: page.headings }
                };
            } catch (error) {
                return text(`Render failed: ${error instanceof Error ? error.message : String(error)}`, true);
            }
        }
    );

    server.registerTool(
        'syntax',
        {
            title: 'MDRS syntax',
            description: `Return the MDRS syntax reference for one topic, or the list of topics. Topics: ${[...SECTIONS.keys()].join(', ')}.`,
            inputSchema: { topic: z.string().max(100).optional().describe('A topic name; omit for the list') },
            annotations: { readOnlyHint: true, openWorldHint: false }
        },
        ({ topic }) => {
            if (!topic) return text([...SECTIONS.keys()].join('\n'));
            const key = topic.trim().toLowerCase();
            const section = SECTIONS.get(key) ?? [...SECTIONS].find(([name]) => name.includes(key))?.[1];
            return section
                ? text(section)
                : text(`Unknown topic '${topic}'. Topics: ${[...SECTIONS.keys()].join(', ')}.`, true);
        }
    );

    server.registerTool(
        'directive',
        {
            title: 'MDRS directive',
            description: 'Describe one MDRS directive (attributes, snippet, docs), or list every directive.',
            inputSchema: { name: z.string().max(40).optional().describe('Directive name without colons, such as callout') },
            annotations: { readOnlyHint: true, openWorldHint: false }
        },
        ({ name }) => {
            if (!name) return text(DIRECTIVES.map(d => `${d.name}: ${d.summary}`).join('\n'));
            const spec = directiveSpec(name.replace(/^:+/, '').trim().toLowerCase());
            if (!spec) return text(`Unknown directive '${name}'.`, true);
            const attributes = spec.attributes.length
                ? spec.attributes.map(a => `- ${a.name}${a.required ? ' (required)' : ''}: ${a.description}`).join('\n')
                : '- none';
            return text(`:::${spec.name} (${spec.kind})\n${spec.summary}\n\nAttributes:\n${attributes}\n\nSnippet:\n${spec.snippet}\n\n${spec.docs}`);
        }
    );

    server.registerResource(
        'syntax',
        'mdrs://syntax',
        { title: 'MDRS syntax reference', mimeType: 'text/markdown' },
        uri => ({ contents: [{ uri: uri.href, mimeType: 'text/markdown', text: syntax }] })
    );

    return server;
}
