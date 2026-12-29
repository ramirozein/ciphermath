export default function Transparency({ privacyUrl }: { privacyUrl: string }) {
    return (
        <section id="transparency" className="reveal">
            <h2>Transparency</h2>
            <p>
                We don’t use ad trackers or behavioral analytics. Our server may log page requests, status codes and
                response times.
            </p>
            <a href={privacyUrl} className="mt-5 inline-block font-medium underline underline-offset-4">
                Read the privacy notice
            </a>
        </section>
    );
}
