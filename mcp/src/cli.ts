import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import * as renderer from '@mdrs/mdrs';
import { load } from '@mdrs/mdrs/language';
import { StdioServerTransport } from '@modelcontextprotocol/sdk/server/stdio.js';
import { createServer } from './server.ts';

await load(readFileSync(fileURLToPath(import.meta.resolve('@mdrs/mdrs/language/wasm'))));
await createServer(renderer).connect(new StdioServerTransport());
