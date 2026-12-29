import Wordmark from '@/components/ui/Wordmark';
import { useSite } from '@/lib/siteContext';

export default function Footer() {
    const { appVersion, directoryUrl, converterUrl, termsUrl, privacyUrl, contactUrl } = useSite().props;

    return (
        <footer>
            <div className="footer-summary">
                <Wordmark />
                <p className="text-sm text-(--muted)">Your files stay on your device.</p>
                <p className="text-sm text-(--muted)">Version {appVersion}</p>
            </div>
            <nav className="footer-links" aria-labelledby="footer-tools">
                <h2 className="label" id="footer-tools">
                    Tools
                </h2>
                <ul>
                    <li>
                        <a className="link" href="/downloads">
                            Downloads
                        </a>
                    </li>
                    <li>
                        <a className="link" href={directoryUrl}>
                            All Tools
                        </a>
                    </li>
                    <li>
                        <a className="link" href={converterUrl}>
                            Image Converter
                        </a>
                    </li>
                </ul>
            </nav>
            <nav className="footer-links" aria-labelledby="footer-legal">
                <h2 className="label" id="footer-legal">
                    Legal and Contact
                </h2>
                <ul>
                    <li>
                        <a className="link" href={termsUrl}>
                            Terms of Use
                        </a>
                    </li>
                    <li>
                        <a className="link" href={privacyUrl}>
                            Privacy Notice
                        </a>
                    </li>
                    <li>
                        <a className="link" href={contactUrl}>
                            Contact
                        </a>
                    </li>
                </ul>
            </nav>
            <nav className="footer-links" aria-labelledby="footer-references">
                <h2 className="label" id="footer-references">
                    References
                </h2>
                <ul>
                    <li>
                        <a className="link" href="https://github.com/ramirozein/ciphermath">
                            GitHub
                        </a>
                    </li>
                    <li>
                        <a className="link" href="https://kyber.ciphermath.org">
                            Kyber
                        </a>
                    </li>
                    <li>
                        <a className="link" href="https://www.ramirozein.me">
                            Ramiro Zein
                        </a>
                    </li>
                </ul>
            </nav>
        </footer>
    );
}
