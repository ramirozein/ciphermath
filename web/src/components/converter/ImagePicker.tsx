import type { Ref } from 'react';
import Button from '@/components/ui/button';
import { ImageUp } from 'lucide-react';
import { cancelTool } from '@/js/wasm/client';

export default function ImagePicker({
    maxBytes,
    maxPixels,
    busy,
    buttonRef,
    openPicker,
}: {
    maxBytes: number;
    maxPixels: number;
    busy: boolean;
    buttonRef: Ref<HTMLButtonElement>;
    openPicker: () => void;
}) {
    return (
        <>
            <div className="local-tool-intro">
                <h1>Image Converter</h1>
                <p>Convert and compress JPG, PNG and WebP images right in your browser.</p>
                <p className="text-sm">
                    Up to {maxBytes / 1_000_000} MB · {maxPixels / 1_000_000} megapixels
                </p>
            </div>
            <div className="grid justify-items-center gap-4 rounded-2xl border border-dashed border-(--ui-border) bg-(--ui-control-surface) px-5 py-7 sm:py-12">
                <ImageUp size={64} strokeWidth={1.5} className="text-(--ui-accent-text)" aria-hidden="true" />
                <Button className="mt-2 w-[min(100%,15rem)]" ref={buttonRef} disabled={busy} onClick={openPicker}>
                    {busy ? 'Opening…' : 'Select image'}
                </Button>
                {busy ? (
                    <Button variant="secondary" onClick={cancelTool}>
                        Cancel
                    </Button>
                ) : (
                    <p className="text-sm text-(--muted) pointer-coarse:hidden">or drag and drop an image here</p>
                )}
            </div>
        </>
    );
}
