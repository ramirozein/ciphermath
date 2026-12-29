import { useEffect, useState } from 'react';
import ImageActions from './ImageActions';
import { ButtonLink } from '@/components/ui/button';

export type Secret = { passphrase: string; confirmation: string };
export const blankSecret = { passphrase: '', confirmation: '' };
export function Passphrase({
    secret,
    change,
    confirm,
    minimum = 15,
}: {
    secret: Secret;
    change: (value: Secret) => void;
    confirm: boolean;
    minimum?: number;
}) {
    return (
        <>
            {(confirm ? (['passphrase', 'confirmation'] as const) : (['passphrase'] as const)).map((key) => (
                <label key={key} className="local-tool-field">
                    {key === 'passphrase' ? 'Passphrase' : 'Confirm passphrase'}
                    <input
                        type="password"
                        autoComplete="off"
                        value={secret[key]}
                        onChange={(e) => change({ ...secret, [key]: e.target.value })}
                    />
                    {confirm && key === 'passphrase' && (
                        <small>Use at least {minimum} characters. Keep this passphrase to decrypt your data.</small>
                    )}
                </label>
            ))}
        </>
    );
}

export function FilePicker({
    label,
    accept,
    change,
    hint,
}: {
    label: string;
    accept?: string;
    change: (file: File | null) => void;
    hint?: string;
}) {
    return (
        <label className="local-tool-field">
            {label}
            <input type="file" accept={accept} onChange={(e) => change(e.target.files?.[0] ?? null)} />
            {hint && <small>{hint}</small>}
        </label>
    );
}

export function Failure({ error }: { error: string }) {
    return error ? (
        <p role="alert" className="failure">
            {error}
        </p>
    ) : null;
}

export function Download({
    file,
    name,
    label,
    preview = false,
    shareImage = false,
}: {
    file: Blob;
    name: string;
    label: string;
    preview?: boolean;
    shareImage?: boolean;
}) {
    const [download, setDownload] = useState<{ file: Blob; url: string }>();
    useEffect(() => {
        const url = URL.createObjectURL(file);
        setDownload({ file, url });
        return () => URL.revokeObjectURL(url);
    }, [file]);

    if (download?.file !== file) return null;
    const { url } = download;

    return (
        <div className="local-tool-result">
            {preview && (
                <img
                    className="tool-preview"
                    src={url}
                    alt="Generated PNG preview"
                    onLoad={
                        shareImage
                            ? (event) => event.currentTarget.parentElement?.scrollIntoView({ block: 'nearest' })
                            : undefined
                    }
                />
            )}
            {shareImage ? (
                <ImageActions key={url} file={file} name={name} url={url} label={label} />
            ) : (
                <ButtonLink download={name} href={url}>
                    {label}
                </ButtonLink>
            )}
        </div>
    );
}

export const images = 'image/jpeg,image/png,image/webp';
export type ImageLimits = { maxBytes: number; maxDimension: number; maxPixels: number; minPassphraseLength: number };
export function imageHint({ maxBytes, maxPixels }: ImageLimits) {
    return `JPEG, PNG or WebP · Up to ${maxBytes / 1e6} MB and ${maxPixels / 1e6} megapixels.`;
}
