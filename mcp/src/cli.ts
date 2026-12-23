import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import * as renderer from '@mdrs/core';
import { load } from '@mdrs/core/language';
import { StdioServerTransport } from '@modelcontextprotocol/sdk/server/stdio.js';
import { createServer } from './server.ts';

await load(readFileSync(fileURLToPath(import.meta.resolve('@mdrs/core/language/wasm'))));
await createServer(renderer).connect(new StdioServerTransport());
