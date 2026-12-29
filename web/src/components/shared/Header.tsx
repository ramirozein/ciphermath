import { useEffect, useState } from 'react';
import Wordmark from '@/components/ui/Wordmark';
import { useSite } from '@/lib/siteContext';
import CategoryDropdown from './CategoryDropdown';
import NavigationDrawer from './NavigationDrawer';

export type HeaderLink = { href: string; label: string };

export default function Header({ links = [], className = '' }: { links?: HeaderLink[]; className?: string }) {
    const { props, component } = useSite();
    const [scrolled, setScrolled] = useState(false);
    const [isMobile, setIsMobile] = useState(false);
    const showDirectoryLink = isMobile && component !== 'Directory' && component !== 'Home';
    const navigation = (
        <>
            {component !== 'Home' && <a href={props.homeUrl}>Home</a>}
            {component !== 'Directory' && !showDirectoryLink && <a href={props.directoryUrl}>All Tools</a>}
            {component !== 'Downloads' && <a href="/downloads">Downloads</a>}
            {links.map(({ href, label }) => (
                <a key={href} href={href}>
                    {label}
                </a>
            ))}
            <CategoryDropdown key={component} />
        </>
    );

    useEffect(() => {
        function updateHeader() {
            setScrolled(window.scrollY > 52);
        }

        updateHeader();
        window.addEventListener('scroll', updateHeader, { passive: true });
        return () => window.removeEventListener('scroll', updateHeader);
    }, []);

    useEffect(() => {
        const viewport = window.matchMedia('(max-width: 880px)');
        const updateNavigation = () => setIsMobile(viewport.matches);

        updateNavigation();
        viewport.addEventListener('change', updateNavigation);
        return () => viewport.removeEventListener('change', updateNavigation);
    }, []);

    return (
        <header className={scrolled ? `${className} scrolled`.trim() : className}>
            <Wordmark />
            {!isMobile && <nav aria-label="Main">{navigation}</nav>}
            <div className="utilities">
                {showDirectoryLink && (
                    <a className="inline-flex min-h-11 items-center px-2" href={props.directoryUrl}>
                        All Tools
                    </a>
                )}
                {isMobile && <NavigationDrawer key={component}>{navigation}</NavigationDrawer>}
            </div>
        </header>
    );
}
