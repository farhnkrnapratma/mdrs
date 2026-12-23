import { describe, expect, test } from 'bun:test';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import * as renderer from '@mdrs/core';
import { load } from '@mdrs/core/language';
import { Client } from '@modelcontextprotocol/sdk/client/index.js';
import { InMemoryTransport } from '@modelcontextprotocol/sdk/inMemory.js';
import { createServer, type Renderer, SECTIONS } from './server.ts';

await load(readFileSync(fileURLToPath(import.meta.resolve('@mdrs/core/language/wasm'))));

async function connect(using: Renderer = renderer) {
    const [clientSide, serverSide] = InMemoryTransport.createLinkedPair();
    const client = new Client({ name: 'test', version: '0.0.0' });
    await Promise.all([createServer(using).connect(serverSide), client.connect(clientSide)]);
    return client;
}

const callWith = async (using: Renderer, name: string, args: Record<string, unknown> = {}) => {
    const result = (await (await connect(using)).callTool({ name, arguments: args })) as {
        content: { text: string }[];
        isError?: boolean;
        structuredContent?: Record<string, unknown>;
    };
    return { ...result, text: result.content[0].text };
};
const call = (name: string, args: Record<string, unknown> = {}) => callWith(renderer, name, args);

describe('@mdrs/mcp', () => {
    test('lists the tools and the syntax resource', async () => {
        const client = await connect();
        expect((await client.listTools()).tools.map(tool => tool.name).sort()).toEqual([
            'check',
            'directive',
            'render',
            'syntax'
        ]);
        const resource = await client.readResource({ uri: 'mdrs://syntax' });
        expect(String(resource.contents[0].text)).toStartWith('# MDRS syntax reference');
    });

    test('check reports problems with positions and passes valid documents', async () => {
        const broken = await call('check', { markdown: 'Intro\n:::note\nNever closed.\n' });
        expect(broken.text).toMatch(/^2:1 error: :::note is never closed/);
        expect(broken.structuredContent?.problems).toHaveLength(1);
        expect((await call('check', { markdown: ':::tip\nFine.\n:::\n' })).text).toBe('No problems');
    });

    test('render returns HTML and headings, and reports failures', async () => {
        const page = await call('render', { markdown: '## Title\n\n:::note\nHi\n:::' });
        expect(page.text).toContain('mdrs-alert--note');
        expect(page.structuredContent?.headings).toEqual([{ id: 'mdrs-title', text: 'Title', level: 2 }]);
        const missing = await call('render', { markdown: ':::define\na: 1\n:::\n${missing}' });
        expect(missing.text).toContain('[define error]');
        const source = ":::define\nname: get('https://data.example/site.json', '.name')\n:::\nHi ${name}";
        const responses = { 'https://data.example/site.json': { data: { name: 'Ada' } } };
        expect((await call('render', { markdown: source, responses })).text).toContain('Hi Ada');
        const boom = () => {
            throw new Error('boom');
        };
        const broken = { prepareMarkdownPage: boom, prepareMarkdownPageWithResponses: boom };
        const failed = await callWith(broken, 'render', { markdown: 'x' });
        expect(failed.isError).toBe(true);
        expect(failed.text).toBe('Render failed: boom');
    });

    test('syntax lists topics, returns sections and rejects unknown topics', async () => {
        expect(SECTIONS.size).toBeGreaterThan(15);
        expect((await call('syntax')).text).toContain('callouts');
        expect((await call('syntax', { topic: 'Callouts' })).text).toStartWith('## Callouts');
        expect((await call('syntax', { topic: 'live' })).text).toStartWith('## Live data');
        expect((await call('syntax', { topic: 'nope' })).isError).toBe(true);
    });

    test('directive describes one directive or lists them all', async () => {
        expect((await call('directive')).text).toContain('callout:');
        const callout = await call('directive', { name: ':::callout' });
        expect(callout.text).toContain('title (required)');
        expect((await call('directive', { name: 'nope' })).isError).toBe(true);
    });
});
