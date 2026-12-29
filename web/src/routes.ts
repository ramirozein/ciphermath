import site from './generated/site.json';

export const routes = [
    {
        path: '/',
        name: 'Ciphermath · Image Converter & Online File Tools',
        component: 'Home',
        description: 'Convert and compress JPG, PNG and WebP images. Explore QR, metadata, file and developer tools.',
        props: { categories: site.directory.categories },
    },
    {
        path: '/tools',
        name: 'Tool Directory',
        component: 'Directory',
        description: 'Browse Ciphermath tools to convert images, remove metadata, protect files and transform text.',
        props: site.directory,
    },
    {
        path: '/downloads',
        name: 'Downloads',
        component: 'Downloads',
        description: 'Download Ciphermath for desktop and mobile. Process files on your device, even offline.',
    },
    { path: '/terms', name: 'Terms of Use', component: 'Terms', description: 'Read the terms of use for Ciphermath.' },
    {
        path: '/privacy',
        name: 'Privacy Notice',
        component: 'Privacy',
        description: 'Read how Ciphermath handles your data.',
    },
    {
        path: '/contact',
        name: 'Contact',
        component: 'Contact',
        description: 'Report a bug or security vulnerability, or learn how to contribute to Ciphermath.',
        props: { contactEmail: process.env.CONTACT_EMAIL },
    },
    { path: '/404', name: 'Page Not Found', component: 'NotFound', description: 'Page not found.' },
    ...site.pages,
];
export const indexable = routes.filter(({ path }) => !['/privacy', '/404'].includes(path));
export const shared = {
    appVersion: site.appVersion,
    homeUrl: '/',
    directoryUrl: '/tools',
    termsUrl: '/terms',
    privacyUrl: '/privacy',
    contactUrl: '/contact',
    converterUrl: '/converter',
};
