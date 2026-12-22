import { bindings, defineConfig } from 'cf/config';
import * as entrypoint from './src/worker.ts' with { type: 'cf-worker' };

export default defineConfig({
    accountId: '3985be7f09c2a20f84cfe6179f8a84d5',
    worker: {
        name: 'mdrs-mcp',
        entrypoint,
        compatibilityDate: '2026-12-15',
        env: {
            CLIENT_LIMITER: bindings.rateLimit({ namespace: '2001', simple: { limit: 20, period: 60 } }),
            GLOBAL_LIMITER: bindings.rateLimit({ namespace: '2002', simple: { limit: 30, period: 60 } })
        },
        domains: ['mcp.fkp.my.id'],
        workersDev: false,
        observability: { enabled: true }
    }
});
