import { chromium, firefox, webkit } from 'playwright';
import { readdir } from 'node:fs/promises';
import { resolve } from 'node:path';
import { bundles, type Tool } from '../src/js/wasm/types';

const root = resolve(import.meta.dir, '../../public/_astro');
const files = await readdir(root);
const worker = files.find((f) => /^worker-.*\.js$/.test(f));
if (!worker) throw new Error('Run bun run build first.');
const assets = Object.fromEntries(
    [...new Set(Object.values(bundles))].map((name) => {
        const path = files.find((f) => f.startsWith(name + '_bg.') && f.endsWith('.wasm'));
        if (!path) throw new Error('Missing ' + name);
        return [name, path];
    }),
);
const server = Bun.serve({
    hostname: '127.0.0.1',
    port: 0,
    fetch(req) {
        const path = new URL(req.url).pathname.slice(1);
        if (!path)
            return new Response('<!doctype html><link rel="icon" href="data:,"><title>Offline tools</title>', {
                headers: { 'content-type': 'text/html' },
            });
        if (path !== worker && !Object.values(assets).includes(path)) return new Response(null, { status: 404 });
        return new Response(Bun.file(root + '/' + path), {
            headers: {
                'content-security-policy':
                    "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; connect-src 'none'",
            },
        });
    },
});
try {
    for (const engine of [chromium, firefox, webkit]) {
        if (process.env.BROWSER && process.env.BROWSER !== engine.name()) continue;
        const browser = await engine.launch(engine === chromium ? { channel: 'chromium' } : {});
        try {
            const page = await browser.newPage();
            page.on('console', (m) => console.log(m.text()));
            await page.goto(server.url.href);
            await page.evaluate(
                async ({ assets, worker, bundles }) => {
                    const jobs = new Map<string, { worker: Worker; module: ArrayBuffer }>();
                    await Promise.all(
                        Object.entries(assets).map(async ([key, path]) => {
                            const module = await (await fetch(path)).arrayBuffer();
                            const instance = new Worker(worker, { type: 'module' });
                            await new Promise<void>((resolve, reject) => {
                                instance.onerror = (e) => reject(new Error(key + ' ' + e.message));
                                instance.onmessage = () => resolve();
                                instance.postMessage({
                                    tool: (Object.keys(bundles) as Tool[]).find((t) => bundles[t] === key),
                                    options: {},
                                    module,
                                    content: new ArrayBuffer(0),
                                });
                            });
                            jobs.set(key, { worker: instance, module });
                        }),
                    );
                    Object.assign(window, { jobs });
                },
                { assets, worker, bundles },
            );
            const requests: string[] = [];
            page.context().on('request', (r) => requests.push(r.method() + ' ' + r.resourceType()));
            await page.context().setOffline(true);
            await page.evaluate(async (bundles) => {
                const { jobs } = window as unknown as { jobs: Map<string, { worker: Worker; module: ArrayBuffer }> };
                const done = new Set<Tool>();
                function check(ok: unknown, title: string) {
                    if (!ok) throw new Error(title);
                }
                async function run(tool: Tool, options: object, bytes: string | ArrayBuffer = '') {
                    const { worker, module } = jobs.get(bundles[tool])!;
                    const content = typeof bytes === 'string' ? new TextEncoder().encode(bytes).buffer : bytes;
                    const start = performance.now();
                    const result = await new Promise<any>((resolve, reject) => {
                        const timer = setTimeout(() => reject(new Error(tool + ' timed out')), 15000);
                        worker.onmessage = (e) => {
                            clearTimeout(timer);
                            resolve(e.data);
                        };
                        worker.onerror = () => reject(new Error(tool + ' worker failed'));
                        worker.postMessage({ tool, options, content, module });
                    });
                    if (result.kind === 'error') throw new Error(tool + ': ' + result.code);
                    console.log(tool, Math.round(performance.now() - start) + 'ms');
                    done.add(tool);
                    return result.kind === 'file' ? result : result.data;
                }
                check((await run('directory', { category: 'Security', q: 'Ed25519' })).tools.length === 1, 'catalog');
                const passphrase = 'Local sample only 123!';
                const protection = { passphrase, confirmation: passphrase };
                const text = 'hello 世界';
                const bytes = new TextEncoder().encode(text).buffer;
                const read = (b: ArrayBuffer) => new TextDecoder().decode(b);
                for (const format of ['Base64', 'URL', 'Hex']) {
                    const encoded = await run('encoding', { mode: 'encode', format, text });
                    check(
                        (await run('encoding', { mode: 'decode', format, text: encoded.result })).result === text,
                        'encoding',
                    );
                }
                for (const algorithm of ['SHA-256', 'SHA-384', 'SHA-512']) {
                    const digest = await crypto.subtle.digest(algorithm, bytes);
                    const expected = Array.from(new Uint8Array(digest), (x) => x.toString(16).padStart(2, '0')).join(
                        '',
                    );
                    check((await run('hash', { mode: 'generate', algorithm }, text)).digest === expected, 'hash');
                    check((await run('hash', { mode: 'verify', algorithm, expected }, text)).match, 'hash verify');
                }
                const encoded = await run('base64', { mode: 'encode' }, text);
                check(read((await run('base64', { mode: 'decode' }, encoded.content)).content) === text, 'base64');
                check((await run('jwt', { token: 'e30.eyJleHAiOjF9.AA' })).verified === false, 'jwt');
                for (const kind of ['uuid', 'ulid'])
                    check(
                        new Set((await run('identifiers', { kind, count: 10 })).identifiers).size === 10,
                        'identifiers',
                    );
                check((await run('cron', { expression: '@daily', zone: 'UTC' })).runs.length === 10, 'cron');
                check(
                    (await run('regex', { pattern: 'a', flags: 'g', subject: '😀a' })).matches[0].start === 2,
                    'regex',
                );
                check(
                    (await run('password-generator', { length: 24, groups: ['Numbers', 'Uppercase'] })).password
                        .length === 24,
                    'password',
                );
                check(
                    (await run('password-strength', { password: passphrase })).length === passphrase.length,
                    'strength',
                );
                for (const algorithm of ['AES-256-GCM', 'XChaCha20-Poly1305']) {
                    const file = await run('file-encryption', { mode: 'encrypt', algorithm, ...protection }, text);
                    check(
                        read((await run('file-encryption', { mode: 'decrypt', passphrase }, file.content)).content) ===
                            text,
                        'decrypt',
                    );
                }
                const backup = await run('signatures', { mode: 'generate', ...protection });
                const identity = await run('signatures', { mode: 'restore', passphrase }, backup.content);
                const signed = await run(
                    'signatures',
                    { mode: 'sign', backup: Array.from(new Uint8Array(backup.content)), passphrase },
                    text,
                );
                check(
                    (
                        await run(
                            'signatures',
                            { mode: 'verify', pem: identity.pem, signature: signed.metadata.signature },
                            text,
                        )
                    ).valid,
                    'verify',
                );
                const cover = await run('qr', { mode: 'generate', protection: null }, text);
                check((await run('qr', { mode: 'read' }, cover.content)).text === text, 'read QR');
                const qr = await run('qr', { mode: 'generate', protection }, text);
                const secret = await run('qr', { mode: 'read' }, qr.content);
                check((await run('qr', { mode: 'decrypt', passphrase }, secret.text)).text === text, 'protected QR');
                const size = await run('image-info', {}, cover.content);
                check((await run('steganography', { mode: 'capacity', ...size })).capacity > 20, 'capacity');
                const hidden = await run('steganography', { mode: 'hide', message: text, protection }, cover.content);
                check(
                    (await run('steganography', { mode: 'extract', passphrase }, hidden.content)).text === text,
                    'steganography',
                );
                for (const [format, lossy] of [
                    ['png', false],
                    ['webp', false],
                    ['webp', true],
                    ['jpeg', true],
                ]) {
                    const image = await run('converter', { format, lossy }, cover.content);
                    check(
                        image.mime === 'image/' + format &&
                            (await run('image-info', {}, image.content)).width === size.width,
                        'converter',
                    );
                }
                check(
                    (
                        await run(
                            'file-inspector',
                            { mode: 'inspect', filename: 'cover.png', mime: 'image/png' },
                            cover.content,
                        )
                    ).extension === 'png',
                    'inspector',
                );
                const png = new Uint8Array(cover.content);
                const annotated = await new Blob([
                    png.slice(0, 33),
                    new Uint8Array([
                        0, 0, 0, 12, 116, 69, 88, 116, 65, 117, 116, 104, 111, 114, 0, 65, 108, 105, 99, 101, 30, 116,
                        166, 191,
                    ]),
                    png.slice(33),
                ]).arrayBuffer();
                check((await run('metadata', { mode: 'inspect' }, annotated)).fields.length === 1, 'metadata');
                check(
                    (await run('metadata', { mode: 'remove', all: true }, annotated)).metadata.remaining.length === 0,
                    'remove metadata',
                );
                check(done.size === Object.keys(bundles).length, 'missing tools');
            }, bundles);
            if (requests.length) throw new Error('Unexpected requests ' + requests.join(','));
            console.log(engine.name(), '16 tools passed offline without requests');
        } finally {
            await browser.close();
        }
    }
} finally {
    await server.stop(true);
}
