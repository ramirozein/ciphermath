import { X } from 'lucide-react';
import { useEffect, useRef, type ReactNode } from 'react';
import { cancelTool } from '@/js/wasm/client';
import Button from '@/components/ui/button';
import ImageActions from '@/components/tools/ImageActions';
import { formatNames, type Format } from '@/lib/imageFormats';

export type Source = { file: File; url: string; width: number; height: number };
export type Result = { url: string; file: Blob };

function fileSize(bytes: number) {
    if (bytes < 1000) return `${bytes} B`;
    return bytes < 1_000_000 ? `${(bytes / 1000).toFixed(1)} KB` : `${(bytes / 1_000_000).toFixed(2)} MB`;
}

function sizeChange(before: number, after: number) {
    const percent = Math.round(Math.abs(after / before - 1) * 100);
    return percent ? `${percent}% ${after < before ? 'smaller' : 'larger'}` : 'Similar size';
}

export default function ConversionPanel({
    source,
    result,
    format,
    busy,
    reset,
    edit,
    children,
}: {
    source: Source;
    result?: Result;
    format: Format;
    busy: boolean;
    reset: () => void;
    edit: () => void;
    children: ReactNode;
}) {
    const heading = useRef<HTMLHeadingElement>(null);
    const previewUrl = result?.url ?? source.url;
    const outputName = `${source.file.name.replace(/\.[^.]+$/, '') || 'image'}.${format}`;
    useEffect(() => {
        heading.current?.focus();
    }, [previewUrl]);

    return (
        <>
            <figure className="min-w-0">
                <img
                    className="w-full h-[clamp(140px,25svh,260px)] min-[960px]:h-80 rounded-xl object-contain bg-(--surface)"
                    src={previewUrl}
                    alt={result ? 'Converted image' : 'Original image'}
                />
                <figcaption className="mt-3 flex items-center gap-3">
                    <div className="min-w-0 grow">
                        <p className="truncate font-medium">{result ? outputName : source.file.name}</p>
                        <p className="secondary">
                            {source.width} × {source.height} px · {fileSize((result ?? source).file.size)}
                        </p>
                    </div>
                    <button type="button" className="close" aria-label="Remove image" disabled={busy} onClick={reset}>
                        <X size={22} aria-hidden="true" />
                    </button>
                </figcaption>
            </figure>
            <div className="local-tool-intro">
                <h1 className="focus:outline-none" ref={heading} tabIndex={-1}>
                    {result ? 'Image ready' : 'Convert image'}
                </h1>
                {result ? (
                    <div className="mt-5 grid gap-5">
                        <dl role="status" className="grid grid-cols-[1fr_auto] gap-y-2 tabular-nums">
                            <dt>Original</dt>
                            <dd className="text-end">{fileSize(source.file.size)}</dd>
                            <dt>{formatNames[format]}</dt>
                            <dd className="text-end font-medium">{fileSize(result.file.size)}</dd>
                            <dt className="border-t border-(--divider) pt-3">Size change</dt>
                            <dd className="border-t border-(--divider) pt-3 text-end font-medium">
                                {sizeChange(source.file.size, result.file.size)}
                            </dd>
                        </dl>
                        <ImageActions file={result.file} url={result.url} name={outputName} label="Download image" />
                        <div className="flex flex-wrap justify-between gap-x-2 [--button-padding-x:4px]">
                            <Button variant="ghost" onClick={edit}>
                                Adjust settings
                            </Button>
                            <Button variant="ghost" onClick={reset}>
                                Convert another
                            </Button>
                        </div>
                    </div>
                ) : (
                    children
                )}
                {busy && (
                    <Button className="mt-3 w-full" variant="secondary" onClick={cancelTool}>
                        Cancel
                    </Button>
                )}
            </div>
        </>
    );
}
