import { ChevronDown } from 'lucide-react';
import type { ReactNode } from 'react';

export default function Hero({ id, children }: { id: string; children: ReactNode }) {
    return (
        <section className="hero" id={id}>
            <picture className="absolute inset-0 -z-2">
                <source media="(max-aspect-ratio: 3/4)" srcSet="/images/earth-portrait.webp" />
                <img className="earth" src="/images/earth-landscape.webp" alt="" fetchPriority="high" />
            </picture>
            {children}
        </section>
    );
}

export function ScrollCue({ href, label }: { href: string; label: string }) {
    return (
        <a className="scroll-cue" href={href} aria-label={label}>
            <ChevronDown size={26} aria-hidden="true" />
        </a>
    );
}
