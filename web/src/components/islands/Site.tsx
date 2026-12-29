import type { ComponentType, ComponentProps } from 'react';
import { SiteContext } from '@/lib/siteContext';
import type { SharedPageProps } from '@/types/sharedPage';
import CiphermathLayout from '../../layouts/CiphermathLayout';

type Page = ComponentType<SharedPageProps> & {
    layout?: () => Omit<ComponentProps<typeof CiphermathLayout>, 'children'>;
};
const pages = import.meta.glob<Page>('../../views/*.tsx', { eager: true, import: 'default' });

export default function Site({ component, props }: { component: string; props: SharedPageProps }) {
    const Page = pages['../../views/' + component + '.tsx'];
    if (!Page) throw new Error('Unknown page ' + component);
    return (
        <SiteContext.Provider value={{ component, props }}>
            <CiphermathLayout {...Page.layout?.()}>
                <Page {...props} />
            </CiphermathLayout>
        </SiteContext.Provider>
    );
}
