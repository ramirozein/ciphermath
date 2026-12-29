import { defineConfig } from 'astro/config';
import react from '@astrojs/react';
import tailwind from '@tailwindcss/vite';
import { fileURLToPath } from 'node:url';

import sirv from 'sirv';

const releases = fileURLToPath(new URL('../releases', import.meta.url));
export default defineConfig({
    site: process.env.APP_URL || 'https://ciphermath.org',
    output: 'static',
    markdown: { syntaxHighlight: false },
    outDir: '../public',
    trailingSlash: 'never',
    build: { format: 'file', inlineStylesheets: 'never' },
    integrations: [react()],
    redirects: { '/home': '/' },
    server: { port: Number(process.env.PORT || 5173) },
    security: {
        csp: {
            styleDirective: { resources: [{ resource: "'unsafe-inline'", kind: 'attribute' }] },
            directives: [
                "default-src 'self'",
                "worker-src 'self'",
                "img-src 'self' blob: data:",
                "connect-src 'self'",
                "object-src 'none'",
                "base-uri 'none'",
                "form-action 'self'",
            ],
        },
    },
    vite: {
        plugins: [
            tailwind(),
            {
                name: 'ciphermath-local-releases',
                configureServer({ middlewares }) {
                    middlewares.use('/releases', sirv(releases, { dev: true }));
                },
                configurePreviewServer({ middlewares }) {
                    middlewares.use('/releases', sirv(releases, { dev: true }));
                },
            },
        ],
        resolve: { alias: { '@': fileURLToPath(new URL('./src', import.meta.url)) } },
        worker: { format: 'es' },
    },
});
