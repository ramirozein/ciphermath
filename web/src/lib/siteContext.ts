import { createContext, useContext } from 'react';
import type { SharedPageProps } from '@/types/sharedPage';

export const SiteContext = createContext<{ component: string; props: SharedPageProps } | null>(null);

export function useSite() {
    const site = useContext(SiteContext);
    if (!site) throw new Error('Missing site context');
    return site;
}
