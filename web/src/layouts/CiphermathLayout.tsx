import type { ReactNode } from 'react';
import Footer from '@/components/shared/Footer';
import Header, { type HeaderLink } from '@/components/shared/Header';
import BareLayout from './BareLayout';

export default function CiphermathLayout({
    children,
    headerLinks,
    headerClassName,
}: {
    children: ReactNode;
    headerLinks?: HeaderLink[];
    headerClassName?: string;
}) {
    return (
        <BareLayout>
            <Header className={headerClassName} links={headerLinks} />
            {children}
            <Footer />
        </BareLayout>
    );
}
