import * as renderer from '@mdrs/core';
import { StdioServerTransport } from '@modelcontextprotocol/sdk/server/stdio.js';
import { createServer } from './server.ts';

await createServer(renderer).connect(new StdioServerTransport());
