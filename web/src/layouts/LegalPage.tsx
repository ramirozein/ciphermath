import type { ReactNode } from 'react';

export default function LegalPage({ title, children }: { title: string; children: ReactNode }) {
    return (
        <main id="legal-document">
            <div className="bg-(--surface) pt-32 pb-12 sm:pb-16">
                <h1 className="mx-auto max-w-3xl px-6">{title}</h1>
            </div>
            <article className="legal-copy mx-auto flex max-w-3xl flex-col gap-8 px-6 py-12 text-base sm:py-16">
                {children}
            </article>
        </main>
    );
}
