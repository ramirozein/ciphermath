import { useEffect, useState } from 'react';
import { Monitor, Smartphone, Download } from 'lucide-react';

type Installer = { platform: string; arch: string; filename: string; size: number; sha512: string };
type Release = { version: string; date: string; files: Installer[] };
const platforms = [
    ['Windows', 'Open the MSI installer and follow the setup steps.'],
    ['macOS', 'Open the disk image and drag Ciphermath into Applications.'],
    ['Linux', 'Open the DEB or RPM package with your package manager.'],
    ['Android', 'Open the signed APK and allow installation from your browser when prompted.'],
    ['iOS', ''],
];

export default function Downloads() {
    const [release, setRelease] = useState<Release>();
    const [failed, setFailed] = useState(false);
    useEffect(() => {
        const controller = new AbortController();
        fetch('/releases/manifest.json', { cache: 'no-cache', signal: controller.signal })
            .then(async (response) => {
                if (response.status === 404) return;
                if (!response.ok) throw new Error();
                const data: Release = await response.json();
                if (
                    !/^\d+\.\d+\.\d+$/.test(data.version) ||
                    !data.files.every(
                        (f) =>
                            /^ciphermath-[\w.-]+\.(msi|deb|rpm|dmg|apk)$/.test(f.filename) &&
                            /^[a-f0-9]{128}$/.test(f.sha512),
                    )
                )
                    throw new Error();
                setRelease(data);
            })
            .catch(() => {
                if (!controller.signal.aborted) setFailed(true);
            });
        return () => controller.abort();
    }, []);
    return (
        <main className="mx-auto max-w-4xl px-6 pt-32 pb-24">
            <p className="label text-(--accent)">Ciphermath apps</p>
            <h1 className="mt-4 text-5xl font-semibold tracking-tight">Downloads</h1>
            <p className="mt-5 max-w-xl text-lg text-(--muted)">
                Use all 16 tools offline. Your files stay on your device.
            </p>
            {failed && <p role="alert">Couldn’t check for downloads. Reload to try again.</p>}
            <ul className="mt-12 divide-y divide-(--divider) border-y border-(--divider)">
                {platforms.map(([platform, instructions], i) => {
                    const files =
                        platform === 'iOS' ? [] : (release?.files.filter((f) => f.platform === platform) ?? []);
                    const Icon = i < 3 ? Monitor : Smartphone;
                    return (
                        <li key={platform} className="py-7">
                            <div className="flex items-center gap-4">
                                <Icon aria-hidden="true" className="text-(--accent)" />
                                <h2 className="grow text-xl font-semibold">{platform}</h2>
                                {!files.length && (
                                    <span className="text-sm text-(--muted)">
                                        {failed && i < 4 ? 'Unavailable' : 'Coming soon'}
                                    </span>
                                )}
                            </div>
                            {!!files.length && <p className="my-4">{instructions}</p>}
                            {files.map((f) => (
                                <div key={f.filename} className="my-5">
                                    <a
                                        className="inline-flex items-center gap-2 font-semibold text-(--accent) underline"
                                        href={'/releases/' + release?.version + '/' + f.filename}
                                        download
                                    >
                                        <Download size={18} />
                                        Download {f.filename.split('.').pop()?.toUpperCase()} · {f.arch}
                                    </a>
                                    <p className="my-2 text-sm">
                                        Version {release?.version} · {release?.date} · {(f.size / 1048576).toFixed(1)}{' '}
                                        MiB
                                    </p>
                                    <details>
                                        <summary className="cursor-pointer">Verify download</summary>
                                        <dl className="mt-2 font-mono text-sm break-all">
                                            <dt>SHA-512</dt>
                                            <dd>{f.sha512}</dd>
                                        </dl>
                                    </details>
                                </div>
                            ))}
                        </li>
                    );
                })}
            </ul>
            <p className="mt-8">
                You can also{' '}
                <a className="link" href="/tools">
                    use Ciphermath in your browser
                </a>
                .
            </p>
        </main>
    );
}
