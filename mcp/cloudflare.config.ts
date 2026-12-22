import { defineConfig } from 'cf/config';
import * as entrypoint from './src/worker.ts' with { type: 'cf-worker' };

export default defineConfig({
    accountId: '3985be7f09c2a20f84cfe6179f8a84d5',
    worker: {
        name: 'mdrs-mcp',
        entrypoint,
        compatibilityDate: '2026-12-15',
        domains: ['mcp.fkp.my.id'],
        workersDev: false,
        observability: { enabled: true }
    }
});
