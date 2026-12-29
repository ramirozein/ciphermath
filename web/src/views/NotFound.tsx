interface Props {
    homeUrl: string;
}

export default function NotFound({ homeUrl }: Props) {
    return (
        <main
            id="not-found"
            className="grid min-h-[calc(100svh-110px)] place-items-center px-6 pt-28 pb-16 text-center"
        >
            <div className="flex w-full max-w-xl flex-col gap-5">
                <p className="label text-(--accent)">404</p>
                <h1>Page not found</h1>
                <p className="text-lg text-(--muted)">The page may have moved or the address may be incorrect.</p>
                <div className="actions max-w-fit pt-3">
                    <a className="action" href={homeUrl}>
                        Back to Home
                    </a>
                </div>
            </div>
        </main>
    );
}
