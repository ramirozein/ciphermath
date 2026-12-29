import { expect, it } from 'bun:test';
import { indexable, routes } from '../src/routes';
import { GET as sitemap } from '../src/pages/sitemap.xml';
import { GET as robots } from '../src/pages/robots.txt';

const context = { site: new URL('https://ciphermath.test/') } as Parameters<typeof sitemap>[0];
it('publishes every tool and downloads in the sitemap without indexing private or error pages', async () => {
    const xml = await (await sitemap(context)).text();
    for (const page of indexable) expect(xml).toContain('<loc>https://ciphermath.test' + page.path + '</loc>');
    expect(indexable).toHaveLength(21);
    expect(routes).toHaveLength(23);
    for (const page of ['/home', '/privacy', '/404']) expect(xml).not.toContain(page);
    expect(await (await robots(context)).text()).toContain('Sitemap: https://ciphermath.test/sitemap.xml');
});
