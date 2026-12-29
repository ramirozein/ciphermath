import { Share, X } from 'lucide-react';
import { useId, useMemo, useRef, useState } from 'react';
import Button, { ButtonLink } from '@/components/ui/button';

const destinations = [
    ['WhatsApp', 'https://web.whatsapp.com/', 'whatsapp'],
    ['Telegram', 'https://web.telegram.org/', 'telegram'],
    ['Facebook', 'https://www.facebook.com/', 'facebook'],
    ['Instagram', 'https://www.instagram.com/', 'instagram'],
    ['X', 'https://x.com/compose/post', 'x'],
];

interface Props {
    file: Blob;
    name: string;
    url: string;
    label: string;
}

export default function ImageActions({ file, name, url, label }: Props) {
    const dialog = useRef<HTMLDialogElement>(null);
    const titleId = useId();
    const [message, setMessage] = useState('');
    const [pending, setPending] = useState(false);
    const image = useMemo(() => new File([file], name, { type: file.type }), [file, name]);
    const canShare = typeof navigator !== 'undefined' && !!navigator.share && navigator.canShare?.({ files: [image] });
    const canCopy = file.type === 'image/png' && typeof ClipboardItem !== 'undefined' && !!navigator.clipboard?.write;

    async function share() {
        setPending(true);
        setMessage('');
        try {
            await navigator.share({ files: [image] });
            dialog.current?.close();
        } catch (error) {
            if (!(error instanceof DOMException && error.name === 'AbortError')) {
                setMessage('Couldn’t share this image. Download it and attach it in your app.');
            }
        } finally {
            setPending(false);
        }
    }

    async function copy() {
        setPending(true);
        setMessage('');
        try {
            await navigator.clipboard.write([new ClipboardItem({ 'image/png': file })]);
            setMessage('Image copied. Paste it into a chat or post.');
        } catch {
            setMessage('Couldn’t copy the image. Download it and attach it in your app.');
        } finally {
            setPending(false);
        }
    }

    return (
        <div className="flex flex-wrap gap-3">
            <ButtonLink className="grow" href={url} download={name}>
                {label}
            </ButtonLink>
            <Button
                variant="outline"
                className="grow"
                aria-haspopup="dialog"
                onClick={() => {
                    setMessage('');
                    dialog.current?.showModal();
                }}
            >
                <Share size={20} aria-hidden="true" />
                Share
            </Button>
            <dialog
                ref={dialog}
                aria-labelledby={titleId}
                className="image-share"
                onClick={(event) => {
                    if (event.target === event.currentTarget) dialog.current?.close();
                }}
            >
                <div className="grid grid-cols-1 gap-5 p-5 sm:p-7">
                    <div className="flex items-center gap-3">
                        <img
                            src={url}
                            alt=""
                            width="56"
                            height="56"
                            className="size-14 rounded-lg bg-(--surface) object-contain"
                        />
                        <div className="min-w-0 flex-1">
                            <h2 id={titleId} className="text-xl!">
                                Share image
                            </h2>
                            <p className="mt-1 truncate text-sm text-(--muted)">{name}</p>
                        </div>
                        <button
                            className="close"
                            type="button"
                            aria-label="Close sharing options"
                            onClick={() => dialog.current?.close()}
                        >
                            <X size={22} aria-hidden="true" />
                        </button>
                    </div>
                    {canShare && (
                        <Button disabled={pending} onClick={() => void share()}>
                            Choose an app
                        </Button>
                    )}
                    <div>
                        <p className="text-sm text-(--muted)">
                            {canCopy
                                ? 'Copy or download the image. Open a site below and paste or attach it there.'
                                : 'Download the image. Open a site below and attach the file there.'}
                        </p>
                        <div className="mt-3 flex flex-wrap gap-2">
                            {canCopy && (
                                <Button
                                    className="grow"
                                    variant="secondary"
                                    disabled={pending}
                                    onClick={() => void copy()}
                                >
                                    Copy image
                                </Button>
                            )}
                            <ButtonLink className="grow" variant="outline" href={url} download={name}>
                                Download
                            </ButtonLink>
                        </div>
                        <p role="status" className="mt-3 text-sm empty:hidden">
                            {message}
                        </p>
                    </div>
                    <ul
                        aria-label="Open in a new tab"
                        className="flex flex-wrap justify-center gap-1 border-t border-(--divider) pt-2 sm:gap-2"
                    >
                        {destinations.map(([app, href, icon]) => (
                            <li key={app}>
                                <ButtonLink
                                    variant="ghost"
                                    href={href}
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    aria-label={app}
                                    className="size-11 [--button-padding-x:0px]"
                                >
                                    <svg
                                        viewBox="0 0 16 16"
                                        className="size-5 shrink-0"
                                        aria-hidden="true"
                                        focusable="false"
                                    >
                                        <use href={'#social-' + icon} />
                                    </svg>
                                </ButtonLink>
                            </li>
                        ))}
                    </ul>
                </div>
            </dialog>
        </div>
    );
}
