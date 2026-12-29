import LegalPage from '../layouts/LegalPage';

interface Props {
    privacyUrl: string;
}

export default function Terms({ privacyUrl }: Props) {
    return (
        <LegalPage title="Terms of Use">
            <p>
                These terms apply when you use Ciphermath, an independent, non-commercial project that provides tools
                for working with files, text and security-related tasks.
            </p>
            <section>
                <h2>Free access and voluntary donations</h2>
                <p>
                    Ciphermath is free to use. Donations are voluntary and help cover operating costs. Donating leaves
                    access, priority and usage limits the same as for any other public user.
                </p>
            </section>
            <section>
                <h2>Use of the tools</h2>
                <p>
                    Use only files and data that you have the right to process. Respect other people’s privacy and
                    rights. Your content remains yours or its owner’s.
                </p>
                <p>
                    Use the service lawfully. Respect fair-use limits, and avoid automated or other activity that
                    disrupts the service or prevents others from using it.
                </p>
            </section>
            <section>
                <h2>Availability and results</h2>
                <p>
                    Processing runs in your browser. File size and processing limits depend on the tool. Keep your
                    original files and verify the results before relying on them. The service is provided as available,
                    subject to applicable law.
                </p>
            </section>
            <section>
                <h2>Privacy and changes to these terms</h2>
                <p>
                    See the{' '}
                    <a className="link" href={privacyUrl}>
                        Privacy Notice
                    </a>{' '}
                    for how Ciphermath handles data. Updates to the terms will be published on this page.
                </p>
            </section>
        </LegalPage>
    );
}
