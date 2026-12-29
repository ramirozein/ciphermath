import { SiteContext } from '@/lib/siteContext';
import type { ComponentType } from 'react';
import { expect, it } from 'bun:test';
import { createElement } from 'react';
import { renderToString } from 'react-dom/server';
import ImageActions from '../src/components/tools/ImageActions';
import CiphermathLayout from '../src/layouts/CiphermathLayout';
import Contact from '../src/views/Contact';
import Converter from '../src/views/Converter';
import Directory from '../src/views/Directory';
import Home from '../src/views/Home';
import NotFound from '../src/views/NotFound';
import Privacy from '../src/views/Privacy';
import Terms from '../src/views/Terms';

const pages = { Contact, Converter, Directory, Home, NotFound, Privacy, Terms };

async function renderPage(component: keyof typeof pages, props: Record<string, unknown> = {}) {
    const shared = {
        appVersion: '1.2.3',
        homeUrl: '/home',
        directoryUrl: '/tools',
        converterUrl: '/tools/convert',
        privacyUrl: '/legal/privacy',
        termsUrl: '/legal/terms',
        contactUrl: '/contact',
        ...props,
    };
    const Page = pages[component] as ComponentType<typeof shared> & { layout?: () => object };
    const children = createElement(Page, shared);
    return renderToString(
        createElement(
            SiteContext.Provider,
            { value: { component, props: shared } },
            createElement(CiphermathLayout, { children, ...Page.layout?.() }),
        ),
    );
}

it.each([
    ['NotFound', 'Page not found'],
    ['Privacy', 'Privacy Notice'],
    ['Terms', 'Terms of Use'],
] as const)('%s renders with one header and footer', async (component, heading) => {
    const body = await renderPage(component);
    expect(body).toContain(`>${heading}</h1>`);
    expect(body.match(/<header\b/g)).toHaveLength(1);
    expect(body.match(/<footer\b/g)).toHaveLength(1);
});

it('renders the home navigation and shared footer links', async () => {
    const body = await renderPage('Home');
    const navigation = body.match(/<nav aria-label="Main">([\s\S]*?)<\/nav>/)?.[1];
    expect(navigation).toContain('href="#philosophy">About</a>');
    expect(body).toContain('href="#philosophy" aria-label="About Ciphermath"');
    for (const id of ['philosophy', 'transparency', 'stack']) {
        expect(body).toContain(`<section id="${id}"`);
    }
    const main = body.match(/<main>[\s\S]*?<\/main>/)?.[0];
    expect(main).toContain('href="/legal/privacy"');
    expect(main).toContain('href="/tools">Explore Tools</a>');
    expect(main).not.toContain('href="/tools/convert"');
    expect(body).toContain('href="/home" aria-label="Ciphermath home"');
    const footer = body.match(/<footer\b[\s\S]*?<\/footer>/)?.[0];
    expect(footer?.replaceAll('<!-- -->', '')).toContain('Version 1.2.3');
    expect(footer).toContain('href="/tools">All Tools</a>');
    expect(footer).toContain('href="/tools/convert">Image Converter</a>');
    expect(footer).toContain('href="/legal/terms">Terms of Use</a>');
    expect(footer).toContain('href="/legal/privacy">Privacy Notice</a>');
    expect(footer).toContain('href="/contact">Contact</a>');
    expect(footer).toContain('href="https://www.ramirozein.me">Ramiro Zein</a>');
});

it('offers an email contact for reports and volunteer participation', async () => {
    const contact = await renderPage('Contact', { contactEmail: 'security@example.org' });
    expect(contact).toContain('>Contact</h1>');
    expect(contact).toContain('href="mailto:security@example.org"');
    expect(contact).toContain('>Report a bug</h2>');
    expect(contact).toContain('>Report a security vulnerability</h2>');
    expect(contact).toContain('>Get involved</h2>');

    const terms = await renderPage('Terms');
    expect(terms).not.toContain('>Report a vulnerability</h2>');
});

it.each([undefined, 'contact@example.org?bcc=other@example.org'])(
    'keeps the contact page usable without a valid project address',
    async (contactEmail) => {
        const contact = await renderPage('Contact', { contactEmail });
        expect(contact).toContain('Contact information is unavailable for this deployment.');
        expect(contact).not.toContain('mailto:');
    },
);

it.each(['Home', 'Directory'] as const)('shows category links in the %s header', async (component) => {
    const body = await renderPage(component, {
        tools: [],
        categories: ['Images', 'Security', 'Development'],
        counts: {},
        query: '',
        directoryUrl: '/catalog',
    });
    const header = body.match(/<header\b[\s\S]*?<\/header>/)?.[0];
    expect(header).not.toContain('Image Converter');
    expect(header).toContain('Categories');
    expect(header).toContain('aria-expanded="false"');
    for (const category of ['Images', 'Security', 'Development']) {
        expect(header).toContain(`href="/catalog?category=${category}"`);
    }
});

it('renders the directory search and its section link', async () => {
    const body = await renderPage('Directory', { tools: [], categories: [], counts: {}, query: '' });
    expect(body).toContain('<header class="directory-header"');
    expect(body).toContain('href="#tools">All Tools</a>');
    expect(body).toContain('aria-label="Search tools"');
    expect(body).toContain('>No matching tools</h2>');
});

it('renders the directory filters as labeled native controls when a query is present', async () => {
    const body = await renderPage('Directory', {
        tools: [],
        categories: [],
        counts: {},
        query: 'image',
        availability: 'available',
    });
    const search = body.match(/<label for="([^"]+)"[^>]*>Search tools<\/label>/)?.[1];
    const availability = body.match(/<label for="([^"]+)"[^>]*>Tool availability<\/label>/)?.[1];
    expect(search).toBeDefined();
    expect(availability).toBeDefined();
    expect(body).toMatch(new RegExp(`<input [^>]*id="${search}" type="search"[^>]*value="image"`));
    expect(body).toContain(`<select id="${availability}"`);
    expect(body).toContain('<option value="available" selected="">Available</option>');
});

it('renders the image picker and converter section links', async () => {
    const body = await renderPage('Converter', {
        defaultQuality: { jpeg: 80, webp: 80 },
        maxDimension: 4096,
        maxBytes: 10_000_000,
        maxPixels: 12_000_000,
    });
    expect(body).toContain('href="#faq">FAQ</a>');
    expect(body).toContain('id="faq"');
    expect(body).toContain('>Select image</button>');
});

it('links available tools and keeps upcoming tools out of the tab order', async () => {
    const body = await renderPage('Directory', {
        tools: [
            {
                name: 'Image Converter',
                description: 'Convert a photo.',
                category: 'Images',
                icon: 'image',
                page: { href: '/tools/convert' },
            },
            {
                name: 'Format Converter',
                description: 'Convert a file.',
                category: 'Development',
                icon: 'format',
                page: null,
            },
        ],
        categories: ['Images', 'Development'],
        counts: { 'All tools': 2, Images: 1, Development: 1 },
        query: '',
    });
    const list = body.match(/<ul class="tool-list">([\s\S]*?)<\/ul>/)?.[1];
    expect(list?.match(/<a\b/g)).toHaveLength(1);
    expect(list).toContain('aria-label="Open Image Converter"');
    expect(list).toContain('href="/tools/convert"');
    expect(list).toContain('Format Converter');
    expect(list).toContain('Coming soon');
});

it('keeps the image local when offering web sharing options', () => {
    const body = renderToString(
        createElement(ImageActions, {
            file: new Blob(['private content'], { type: 'image/png' }),
            name: 'private.png',
            url: 'blob:https://ciphermath.test/result',
            label: 'Download PNG',
        }),
    );
    expect(body).toContain('download="private.png"');
    expect(body).toContain('aria-haspopup="dialog"');
    const links = [...body.matchAll(/<a href="(https:[^"]+)" target="_blank" rel="noopener noreferrer"/g)];
    expect(links.map(([, href]) => href)).toEqual([
        'https://web.whatsapp.com/',
        'https://web.telegram.org/',
        'https://www.facebook.com/',
        'https://www.instagram.com/',
        'https://x.com/compose/post',
    ]);
    expect(body).not.toContain('private content');
});
