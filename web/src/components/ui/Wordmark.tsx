import { useSite } from '@/lib/siteContext';

export default function Wordmark() {
    const { homeUrl } = useSite().props;

    return (
        <a
            className="inline-flex min-h-11 items-center gap-2 text-[clamp(14px,1.15vw,18px)] leading-none font-[720] tracking-[0.16em] uppercase focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-(--ui-focus) forced-colors:focus-visible:outline-[Highlight]"
            href={homeUrl}
            aria-label="Ciphermath home"
        >
            <svg width="36" height="28" viewBox="0 7 60 46" fill="none" strokeWidth="3.5" aria-hidden="true">
                <circle cx="30" cy="30" r="17" stroke="currentColor" />
                <ellipse
                    cx="30"
                    cy="30"
                    rx="30"
                    ry="6"
                    transform="rotate(-34 30 30)"
                    stroke="var(--orbit, var(--accent))"
                />
            </svg>
            Ciphermath
        </a>
    );
}
