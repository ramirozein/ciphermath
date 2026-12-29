import { join, resolve } from 'node:path';
import { chromium, type Page } from 'playwright';
import { bundles, type Job, type Tool } from '../src/js/wasm/types';
import { startServer } from '../server';

const origin = 'http://127.0.0.1:31987';
const cwd = resolve(import.meta.dir, '../..');
const fileTools = new Set<Tool>(['converter', 'file-encryption', 'metadata', 'file-inspector', 'steganography']);
const textTools = new Set<Tool>(['encoding', 'jwt', 'qr', 'hash', 'base64', 'steganography']);

async function checkMobileHome(page: Page) {
    page.setDefaultTimeout(5000);
    const response = await page.goto(origin + '/');
    if (!response?.ok()) throw new Error('Home returned ' + response?.status());
    await page.waitForSelector('astro-island:not([ssr])');
    if (page.url() !== origin + '/') throw new Error('Mobile home navigated to ' + page.url());

    await page.getByRole('link', { name: 'Explore Tools', exact: true }).click();
    await page.waitForURL(origin + '/tools');
}

async function checkDirectorySearch(page: Page) {
    page.setDefaultTimeout(5000);
    const response = await page.goto(origin + '/tools');
    await page.waitForSelector('astro-island:not([ssr])');
    if (!response?.ok()) throw new Error('Tool Directory returned ' + response?.status());

    const toggle = page.getByRole('button', { name: 'Search tools', exact: true });
    await toggle.waitFor();
    const before = await page.evaluate(() => window.scrollY);
    await toggle.click();
    await page.getByRole('searchbox', { name: 'Search tools', exact: true }).and(page.locator(':focus')).waitFor();

    await page.getByRole('searchbox').fill('Ed25519');
    await page
        .waitForFunction(() => document.querySelectorAll('.tool-list li').length === 1)
        .catch(async (e) => {
            console.log(await page.locator('main').innerText());
            throw e;
        });
    const after = await page.evaluate(() => window.scrollY);
    if (after !== before) throw new Error(`Opening directory search scrolled from ${before} to ${after}`);
}

async function exercise(page: Page, tool: Tool) {
    if (fileTools.has(tool)) {
        const png = await page.evaluate(() => {
            const canvas = document.createElement('canvas');
            canvas.width = canvas.height = 100;
            return canvas.toDataURL().split(',')[1];
        });
        await page
            .locator('input[type=file]')
            .first()
            .setInputFiles({
                name: 'private-file.png',
                mimeType: 'image/png',
                buffer: Buffer.from(png, 'base64'),
            });
    }
    if (textTools.has(tool)) {
        await page
            .locator('textarea')
            .first()
            .fill(tool === 'jwt' ? 'e30.eyJleHAiOjF9.AA' : 'local sample');
    }
    for (const field of await page.locator('input[type=password]').all()) {
        await field.fill('local sample passphrase');
    }

    if (tool === 'converter') await page.getByRole('button', { name: 'Convert image', exact: true }).click();
    else await page.locator('main button.ui-button[data-variant="primary"]').first().click();

    const kind = await page.waitForFunction((key) => document.documentElement.dataset[key], tool.replaceAll('-', ''));
    const result = await kind.jsonValue();
    if (result !== 'data' && result !== 'file') throw new Error(`${tool} returned ${result}`);
}

async function checkSocialIcons(page: Page) {
    const viewport = page.viewportSize();
    await page.setViewportSize({ width: 320, height: 800 });
    await page.getByRole('button', { name: 'Share', exact: true }).click();
    const dialog = page.getByRole('dialog', { name: 'Share image' });
    for (const name of ['WhatsApp', 'Telegram', 'Facebook', 'Instagram', 'X']) {
        const icon = dialog.getByRole('link', { name, exact: true }).locator('svg use');
        await icon.waitFor();
        const visibleIcon = await icon.evaluate((element, reference) => {
            const link = element.closest('a');
            return (
                element instanceof SVGUseElement &&
                element.getAttribute('href') === reference &&
                document.getElementById(reference.slice(1)) !== null &&
                link?.textContent?.trim() === '' &&
                link.querySelectorAll('svg').length === 1 &&
                element.getBBox().width > 0
            );
        }, '#social-' + name.toLowerCase());
        if (!visibleIcon) throw new Error(`The ${name} icon did not render`);
    }
    if (await dialog.evaluate((element) => element.scrollWidth > element.clientWidth))
        throw new Error('Sharing options overflow on mobile');
    await dialog.getByRole('button', { name: 'Close sharing options' }).click();
    if (viewport) await page.setViewportSize(viewport);
}

async function checkPages(page: Page, publishedPaths: Set<string>) {
    page.setDefaultTimeout(10000);
    const unexpected: string[] = [];
    page.on('pageerror', (error) => console.error(error.message));
    page.on('console', (message) => {
        if (message.type() === 'error') console.error(message.text());
    });
    let path = '';
    await page.route('**/*', (route) => {
        const req = route.request();
        const url = new URL(req.url());
        const allowed =
            url.pathname === path ||
            /^\/(?:_astro|images)\/[\w.-]+$/.test(url.pathname);
        if (req.method() === 'GET' && url.origin === origin && !url.search && allowed) return route.continue();
        unexpected.push(req.method() + ' ' + req.resourceType());
        return route.abort();
    });
    await page.addInitScript(() => {
        window.Worker = class extends Worker {
            override postMessage(job: Job, options: Transferable[] | StructuredSerializeOptions = {}) {
                this.addEventListener(
                    'message',
                    (event) => {
                        document.documentElement.dataset[job.tool.replaceAll('-', '')] = event.data.kind;
                    },
                    { once: true },
                );
                super.postMessage(job, Array.isArray(options) ? { transfer: options } : options);
            }
        };
    });

    const tools = (Object.keys(bundles) as Tool[]).filter((tool) => tool !== 'image-info' && tool !== 'directory');
    if (publishedPaths.size !== tools.length) throw new Error('The catalog size differs from the number of tool pages');
    for (const tool of tools) {
        path = tool === 'converter' ? '/converter' : '/tools/' + tool;
        if (!publishedPaths.has(path)) throw new Error('Missing catalog link for ' + path);
        console.log(path);
        const response = await page.goto(origin + path);
        if (!response?.ok()) throw new Error('Page error ' + response?.status());
        const access = page.getByRole('button', { name: /API key|administrator access/i });
        if (await access.count()) throw new Error('Unexpected administrator access on ' + path);
        await page.waitForSelector('astro-island:not([ssr])');
        await exercise(page, tool);
        if (tool === 'converter' || tool === 'qr') await checkSocialIcons(page);
    }
    if (unexpected.length) throw new Error('Unexpected requests ' + unexpected.join(','));
    console.log(`All ${tools.length} tool pages processed locally.`);
}

async function checkDownloads(page: Page) {
    const manifest = '**/releases/manifest.json';
    const real = Bun.file(join(cwd, 'releases/manifest.json'));
    const fixture = {
        version: '2.0.0',
        date: '2026-01-01',
        files: [
            {
                platform: 'Linux',
                arch: 'x64',
                filename: 'ciphermath-2.0.0-linux-x64.deb',
                size: 1024,
                sha512: 'a'.repeat(128),
            },
        ],
    };
    const releases = [fixture];
    if (await real.exists()) releases.push(await real.json());
    await page.route(manifest, (route) => route.fulfill({ json: fixture }));
    for (const release of releases) {
        await page.goto(origin + '/downloads');
        await page.waitForSelector('a[download]');
        for (const file of release.files) {
            const link = page.locator('a[download][href="/releases/' + release.version + '/' + file.filename + '"]');
            await link.waitFor();
            const row = link.locator('..');
            await row.locator('summary').click();
            await row.getByText(file.sha512, { exact: true }).waitFor();
        }
        if (release === fixture) await page.unroute(manifest);
    }
    await page.setViewportSize({ width: 375, height: 800 });
    if (await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth))
        throw Error('Mobile downloads overflow');
    if (process.env.SCREENSHOT) await page.screenshot({ path: process.env.SCREENSHOT, fullPage: true });

    await page.route(manifest, (route) => route.fulfill({ status: 404 }));
    await page.goto(origin + '/downloads');
    await page.waitForSelector('astro-island:not([ssr])');
    if (await page.locator('a[download]').count()) throw Error('Missing releases must not show links');
    await page.getByText('iOS', { exact: true }).locator('..').getByText('Coming soon').waitFor();
}

const server = await startServer({ FRONTEND_HOST: '127.0.0.1', PORT: '31987' });
try {
    const {
        directory: { tools },
    } = (await Bun.file(join(cwd, 'web/src/generated/site.json')).json()) as {
        directory: { tools: { page: { href: string } | null }[] };
    };
    const publishedPaths = new Set(tools.flatMap(({ page }) => (page ? [page.href] : [])));
    const browser = await chromium.launch({ channel: 'chromium' });
    try {
        const mobileHome = await browser.newPage({ viewport: { width: 390, height: 844 }, serviceWorkers: 'block' });
        await checkMobileHome(mobileHome);
        await mobileHome.close();
        const directory = await browser.newPage({ reducedMotion: 'reduce', serviceWorkers: 'block' });
        await checkDirectorySearch(directory);
        await checkDownloads(directory);
        await directory.close();
        await checkPages(await browser.newPage({ serviceWorkers: 'block' }), publishedPaths);
    } finally {
        await browser.close();
    }
} finally {
    server.stop(true);
}
