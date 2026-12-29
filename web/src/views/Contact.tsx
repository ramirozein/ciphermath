import LegalPage from '../layouts/LegalPage';

export default function Contact({ contactEmail }: { contactEmail?: string }) {
    const email = contactEmail?.trim();
    if (!email || !/^[\w.+-]+@[a-z0-9-]+(?:\.[a-z0-9-]+)+$/i.test(email)) {
        return (
            <LegalPage title="Contact">
                <p>Contact information is unavailable for this deployment.</p>
            </LegalPage>
        );
    }

    return (
        <LegalPage title="Contact">
            <p>
                Email{' '}
                <a className="text-(--accent) underline" href={`mailto:${email}`}>
                    {email}
                </a>{' '}
                to report an issue or get involved with Ciphermath.
            </p>
            <section>
                <h2>Report a bug</h2>
                <p>
                    Tell us which tool you were using, your browser or app version, what you expected to happen, and
                    what happened instead.
                </p>
            </section>
            <section>
                <h2>Report a security vulnerability</h2>
                <p>
                    Send vulnerability reports privately by email. Describe the issue and its potential impact, and
                    remove any credentials or personal data from your report. Give us time to investigate before sharing
                    details publicly.
                </p>
            </section>
            <section>
                <h2>Get involved</h2>
                <p>
                    Ciphermath is a not-for-profit initiative, and everyone is welcome to contribute. Participation is
                    voluntary and currently unpaid. Email us with a short note about how you’d like to help.
                </p>
            </section>
        </LegalPage>
    );
}
