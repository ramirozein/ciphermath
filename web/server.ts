import { realpath } from 'node:fs/promises';
import { isIP } from 'node:net';
import { extname, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

const publicDirectory = fileURLToPath(new URL('../public', import.meta.url));
const releaseDirectory = fileURLToPath(new URL('../releases', import.meta.url));
const publicPath = /^\/(?:[\w-][\w.-]*\/)*[\w-][\w.-]*$/;
const versionedRelease =
    /^\/releases\/\d+\.\d+\.\d+\/(?:ciphermath-[\w.-]+\.(?:apk|deb|dmg|msi|rpm)|manifest\.json|SHA(?:256|512)SUMS)$/;
const immutableCache = 'public, max-age=31536000, immutable';

async function publishedFile(root: string, path: string) {
    const filename = resolve(root, path);
    if (!filename.startsWith(root + sep) || (await realpath(filename).catch(() => undefined)) !== filename) return;
    const file = Bun.file(filename);
    if (await file.exists()) return file;
}

function serveFile(request: Request, file: Bun.BunFile, headers: Headers, status = 200) {
    const { size } = file;
    headers.set('Content-Type', file.type);
    headers.set('Content-Length', String(size));
    if (status === 200) headers.set('Accept-Ranges', 'bytes');
    if (request.method === 'HEAD') return new Response(null, { status, headers });
    if (status !== 200) return new Response(file, { status, headers });

    const range = /^bytes=(\d*)-(\d*)$/.exec(request.headers.get('Range') ?? '');
    if (range && (range[1] || range[2]) && !request.headers.has('If-Range')) {
        const start = range[1] ? Number(range[1]) : Math.max(0, size - Number(range[2]));
        const end = range[1] && range[2] ? Math.min(Number(range[2]), size - 1) : size - 1;
        if (start >= size || end < start) {
            headers.delete('Content-Length');
            headers.set('Content-Range', `bytes */${size}`);
            return new Response(null, { status: 416, headers });
        }
        headers.set('Content-Length', String(end - start + 1));
        headers.set('Content-Range', `bytes ${start}-${end}/${size}`);
        return new Response(file.slice(start, end + 1), { status: 206, headers });
    }
    return new Response(file, { headers });
}

function ipAddress(value: string | undefined) {
    const ip = value?.replace(/^::ffff:/i, '');
    if (!ip || ip.includes('%') || !isIP(ip) || ip === '0.0.0.0' || ip === '::') return;
    return isIP(ip) === 6 ? new URL(`http://[${ip}]/`).hostname.slice(1, -1) : ip;
}

export async function startServer(env = process.env) {
    const port = env.PORT ?? '5173';
    if (!/^\d{1,5}$/.test(port) || Number(port) < 1 || Number(port) > 65535) {
        throw new Error('PORT must be an integer between 1 and 65535.');
    }
    const trustedProxy = ipAddress(env.TRUSTED_PROXY_IP);
    if (env.TRUSTED_PROXY_IP && !trustedProxy) throw new Error('TRUSTED_PROXY_IP must be an IP address.');
    const publicRoot = await realpath(publicDirectory);
    const releases = resolve(env.RELEASES_DIR || releaseDirectory);
    const releasesRoot = await realpath(releases).catch(() => releases);

    return Bun.serve({
        hostname: env.FRONTEND_HOST || '0.0.0.0',
        port: Number(port),
        development: false,
        maxRequestBodySize: 1024 * 1024,
        async fetch(request, server) {
            const { pathname, search } = new URL(request.url);
            const peer = ipAddress(server.requestIP(request)?.address);
            const fromProxy = !!trustedProxy && peer === trustedProxy;
            const headers = new Headers({
                'Cache-Control': 'no-cache',
                'Referrer-Policy': 'no-referrer',
                'X-Content-Type-Options': 'nosniff',
                'X-Frame-Options': 'DENY',
            });
            if (fromProxy && request.headers.get('X-Forwarded-Proto') === 'https') {
                headers.set('Strict-Transport-Security', 'max-age=31536000');
            }
            const read = request.method === 'GET' || request.method === 'HEAD';
            if (pathname === '/up') {
                if (!read) {
                    headers.set('Allow', 'GET, HEAD');
                    return new Response(null, { status: 405, headers });
                }
                headers.set('Content-Type', 'text/html; charset=utf-8');
                return new Response(request.method === 'HEAD' ? null : '<!doctype html><title>Application up</title>', {
                    headers,
                });
            }
            if (!read) return new Response(null, { status: 404, headers });
            if (pathname === '/home') {
                headers.set('Location', '/' + search);
                return new Response(null, { status: 308, headers });
            }
            if (pathname.startsWith('/releases/')) {
                const versioned = versionedRelease.test(pathname);
                if (versioned || pathname === '/releases/manifest.json') {
                    const file = await publishedFile(releasesRoot, pathname.slice('/releases/'.length));
                    if (file) {
                        if (versioned) headers.set('Cache-Control', immutableCache);
                        return serveFile(request, file, headers);
                    }
                }
                return new Response(null, { status: 404, headers });
            }

            const name = pathname === '/' ? 'index.html' : pathname.slice(1);
            if (pathname === '/' || publicPath.test(pathname)) {
                const page = extname(name) ? undefined : await publishedFile(publicRoot, name + '.html');
                const file = page ?? (await publishedFile(publicRoot, name));
                if (file) {
                    if (file.type.startsWith('text/html')) headers.set('Cache-Control', 'no-cache, no-transform');
                    else if (pathname.startsWith('/_astro/')) headers.set('Cache-Control', immutableCache);
                    else if (pathname.startsWith('/images/')) headers.set('Cache-Control', 'public, max-age=86400');
                    if (pathname.startsWith('/_astro/worker-')) {
                        headers.set(
                            'Content-Security-Policy',
                            "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; connect-src 'none'",
                        );
                    }
                    return serveFile(request, file, headers);
                }
            }
            const notFound = await publishedFile(publicRoot, '404.html');
            return notFound ? serveFile(request, notFound, headers, 404) : new Response(null, { status: 404, headers });
        },
    });
}

if (import.meta.main) {
    const server = await startServer();
    console.log(`Ciphermath listening on port ${server.port}`);
}
