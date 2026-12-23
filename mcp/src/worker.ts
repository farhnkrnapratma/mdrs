import { load, prepareMarkdownPage, prepareMarkdownPageWithResponses } from '@mdrs/core/lazy';
import { load as loadLanguage } from '@mdrs/core/language';
import wasm from '../node_modules/@mdrs/core/wasm/mdrs_bg.wasm';
import languageWasm from '../node_modules/@mdrs/core/wasm/mdrs_language_bg.wasm';
import { WebStandardStreamableHTTPServerTransport } from '@modelcontextprotocol/sdk/server/webStandardStreamableHttp.js';
import { createServer } from './server.ts';

const PATH = '/mdrs';
const CORS = {
    'Access-Control-Allow-Origin': '*',
    'Access-Control-Allow-Methods': 'GET, POST, DELETE, OPTIONS',
    'Access-Control-Allow-Headers': 'Content-Type, Accept, Mcp-Session-Id, Mcp-Protocol-Version, Last-Event-ID',
    'Access-Control-Expose-Headers': 'Mcp-Session-Id'
};

function withCors(response: Response): Response {
    const headers = new Headers(response.headers);
    for (const [key, value] of Object.entries(CORS)) headers.set(key, value);
    return new Response(response.body, { status: response.status, statusText: response.statusText, headers });
}

interface Env {
    CLIENT_LIMITER: RateLimit;
    GLOBAL_LIMITER: RateLimit;
}

export default {
    async fetch(request: Request, env: Env): Promise<Response> {
        const { pathname } = new URL(request.url);
        if (pathname !== PATH && pathname !== `${PATH}/`) return new Response('Not found', { status: 404 });
        if (request.method === 'OPTIONS') return new Response(null, { status: 204, headers: CORS });
        const client = request.headers.get('CF-Connecting-IP') ?? 'unknown';
        const [perClient, overall] = await Promise.all([
            env.CLIENT_LIMITER.limit({ key: client }),
            env.GLOBAL_LIMITER.limit({ key: 'all' })
        ]);
        if (!perClient.success || !overall.success) {
            return new Response('Too many requests', { status: 429, headers: { ...CORS, 'Retry-After': '60' } });
        }
        await Promise.all([load(wasm), loadLanguage(languageWasm)]);
        const server = createServer({ prepareMarkdownPage, prepareMarkdownPageWithResponses });
        const transport = new WebStandardStreamableHTTPServerTransport({
            sessionIdGenerator: undefined,
            enableJsonResponse: true
        });
        await server.connect(transport);
        return withCors(await transport.handleRequest(request));
    }
};
