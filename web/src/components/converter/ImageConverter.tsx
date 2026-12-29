import { useRef, useState, type DragEvent } from 'react';
import Button from '@/components/ui/button';
import { formatNames, formats, imageMimeTypes, type Format } from '@/lib/imageFormats';
import { useObjectUrlCleanup } from '@/lib/useObjectUrlCleanup';
import { toolInput, toolDownload, toolData, useToolRequest } from '@/lib/toolRequests';
import Switcher from '@/components/ui/Switcher';
import ConversionPanel, { type Result, type Source } from './ConversionPanel';
import ImagePicker from './ImagePicker';

export interface Limits {
    defaultQuality: Record<'jpeg' | 'webp', number>;
    defaultOutput: Record<string, Format>;
    maxBytes: number;
    maxDimension: number;
    maxPixels: number;
}

export default function ImageConverter(limits: Limits) {
    const picker = useRef<HTMLInputElement>(null);
    const selectButton = useRef<HTMLButtonElement>(null);
    const [dragging, setDragging] = useState(false);
    const [source, setSource] = useState<Source>();
    const [format, setFormat] = useState<Format>('webp');
    const [quality, setQuality] = useState(limits.defaultQuality.webp);
    const [lossless, setLossless] = useState(false);
    const [result, setResult] = useState<Result>();
    const { busy, error, setError, submit } = useToolRequest();
    const lossy = format === 'jpeg' || (format === 'webp' && !lossless);

    useObjectUrlCleanup(source?.url);
    useObjectUrlCleanup(result?.url);

    function selectFormat(value: Format) {
        setError('');
        setFormat(value);
        if (value !== 'png') setQuality(limits.defaultQuality[value]);
    }

    async function choose(files: FileList) {
        if (busy || !files.length) return;
        if (files.length !== 1) {
            setError('Choose one image at a time.');
            return;
        }
        setError('');

        try {
            const file = files[0];
            if (!file.size) return setError('This file is empty. Choose a different image.');
            if (file.size > limits.maxBytes)
                return setError(`Choose an image up to ${limits.maxBytes / 1_000_000} MB.`);
            if (!imageMimeTypes.includes(file.type)) return setError('Choose a JPG, PNG or WebP image.');
            const size = await submit('image-info', toolInput(file, {}), toolData<{ width: number; height: number }>);
            if (!size) return;
            if (
                Math.max(size.width, size.height) > limits.maxDimension ||
                size.width * size.height > limits.maxPixels
            ) {
                return setError('Image dimensions exceed the supported limits.');
            }
            setSource({ file, url: URL.createObjectURL(file), ...size });
            setResult(undefined);
            const requested = new URLSearchParams(window.location.hash.slice(1)).get('format');
            selectFormat(formats.find((item) => item === requested) ?? limits.defaultOutput[file.type]);
            setLossless(false);
        } catch (cause) {
            setError(cause instanceof Error ? cause.message : 'Unable to read this file.');
        }
    }

    function reset() {
        setSource(undefined);
        setResult(undefined);
        setError('');
        requestAnimationFrame(() => selectButton.current?.focus());
    }

    async function convert() {
        if (!source || busy) return;
        setError('');
        const result = await submit(
            'converter',
            toolInput(source.file, { format, lossy, quality: lossy ? String(quality) : undefined }),
            toolDownload,
        );
        if (result) setResult({ url: URL.createObjectURL(result.file), file: result.file });
    }

    function dragOver(event: DragEvent) {
        event.preventDefault();
        if (event.dataTransfer.types.includes('Files') && !busy) setDragging(true);
    }

    return (
        <div
            id="converter"
            className="converter-workspace local-tool relative"
            onDragOver={dragOver}
            onDragLeave={(event) => {
                if (!event.currentTarget.contains(event.relatedTarget as Node | null)) setDragging(false);
            }}
            onDrop={(event) => {
                event.preventDefault();
                setDragging(false);
                void choose(event.dataTransfer.files);
            }}
        >
            {dragging && (
                <div className="pointer-events-none absolute inset-0 z-10 grid place-items-center rounded-xl border-2 border-dashed border-(--ui-focus) bg-white/95 p-6 text-center text-xl font-medium">
                    Drop your image here
                </div>
            )}
            <input
                hidden
                ref={picker}
                type="file"
                accept={imageMimeTypes.join(',')}
                onChange={(event) => {
                    if (event.target.files) void choose(event.target.files);
                    event.target.value = '';
                }}
            />
            {!source ? (
                <ImagePicker
                    maxBytes={limits.maxBytes}
                    maxPixels={limits.maxPixels}
                    busy={busy}
                    buttonRef={selectButton}
                    openPicker={() => picker.current?.click()}
                />
            ) : (
                <ConversionPanel
                    source={source}
                    result={result}
                    format={format}
                    busy={busy}
                    reset={reset}
                    edit={() => {
                        setError('');
                        setResult(undefined);
                    }}
                >
                    <fieldset className="mt-6 min-w-0" disabled={busy}>
                        <legend className="label mb-3">Output format</legend>
                        <Switcher
                            label="Output format"
                            options={formats}
                            active={format}
                            onSelect={selectFormat}
                            render={(value) => formatNames[value]}
                        />
                        {format === 'webp' && (
                            <label className="flex min-h-11 gap-3 items-center mt-2 secondary">
                                <input
                                    type="checkbox"
                                    checked={lossless}
                                    onChange={(event) => setLossless(event.target.checked)}
                                />
                                Lossless WebP
                            </label>
                        )}
                        {lossy && (
                            <label className="flex min-h-11 gap-4 items-center mt-2">
                                Quality
                                <input
                                    type="range"
                                    className="flex-1 min-w-0"
                                    value={quality}
                                    min={1}
                                    max={100}
                                    onChange={(event) => setQuality(event.target.valueAsNumber)}
                                />
                                <span className="tabular-nums w-10">{quality}%</span>
                            </label>
                        )}
                        {format === 'jpeg' && <p className="secondary mt-3">Transparent areas will appear white.</p>}
                        <p className="secondary my-5">Your image is processed on this device.</p>
                        <Button className="w-full" type="button" onClick={() => void convert()}>
                            {busy ? 'Processing…' : 'Convert image'}
                        </Button>
                    </fieldset>
                </ConversionPanel>
            )}
            {error && (
                <p className="failure col-span-full" role="alert">
                    {error}
                </p>
            )}
        </div>
    );
}
