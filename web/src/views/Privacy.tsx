import LegalPage from '../layouts/LegalPage';

export default function Privacy() {
    return (
        <LegalPage title="Privacy Notice">
            <p>
                <strong>Draft.</strong> The responsible party’s public details, the privacy request channel and the
                hosting provider’s log retention are pending confirmation.
            </p>
            <p>
                Ciphermath exists to help people protect their information. It collects and uses as little information
                as practical to run the tools, keep the service available and diagnose technical problems.
            </p>
            <section>
                <h2>Tool inputs and results</h2>
                <p>
                    Your browser or native app processes the files, text and options you use with Ciphermath. The site
                    downloads the code needed to run the tools. If you share an image through your device, the app you
                    select receives the resulting file. Ciphermath does not upload it.
                </p>
            </section>
            <section>
                <h2>Telemetry and fair use</h2>
                <p>
                    Telemetry is information collected about how software operates or is used. Ciphermath limits its use
                    to operating the service. Technical logs can include the request method, route, response status and
                    duration. The site is designed without advertising trackers or behavioral analytics.
                </p>
            </section>
            <section>
                <h2>Updates</h2>
                <p>Changes to this notice will be published here.</p>
            </section>
        </LegalPage>
    );
}
