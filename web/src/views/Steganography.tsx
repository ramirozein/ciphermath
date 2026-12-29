import Button from '@/components/ui/button';
import { passphraseError } from '@/lib/validation';
import { useRef, useState } from 'react';
import LocalTool, { CopyResult } from '@/layouts/LocalTool';
import Switcher from '@/components/ui/Switcher';
import {
    blankSecret,
    Download,
    Failure,
    FilePicker,
    imageHint,
    images,
    Passphrase,
    type ImageLimits,
} from '@/components/tools/ToolControls';
import { toolDownload, toolInput, toolData, useToolRequest } from '@/lib/toolRequests';
import TextareaField from '@/components/ui/TextareaField';

export default function Steganography(limits: ImageLimits) {
    const [mode, setMode] = useState<'Hide' | 'Extract'>('Hide');
    const [file, setFile] = useState<File | null>(null);
    const [capacity, setCapacity] = useState<number>();
    const [message, setMessage] = useState('');
    const [secret, setSecret] = useState(blankSecret);
    const [output, setOutput] = useState<Blob | string>();
    const { submit, busy, error, setError } = useToolRequest();
    const hiding = mode === 'Hide';
    const bytes = new TextEncoder().encode(message).length;
    function reset() {
        setOutput(undefined);
        setError('');
    }
    const selection = useRef(0);
    async function choose(image: File | null) {
        const id = ++selection.current;
        reset();
        setFile(null);
        setCapacity(undefined);
        if (!image) return;
        if (
            !image.size ||
            image.size > limits.maxBytes ||
            (hiding ? !images.split(',').includes(image.type) : image.type !== 'image/png')
        )
            return setError(imageHint(limits));
        const size = await submit('image-info', toolInput(image, {}), toolData<{ width: number; height: number }>);
        if (!size || selection.current !== id) return;
        const { width, height } = size;
        if (!width || !height || width * height > limits.maxPixels || Math.max(width, height) > limits.maxDimension)
            return setError(imageHint(limits));
        setFile(image);
        if (hiding) {
            const reply = await submit(
                'steganography',
                toolInput('', { mode: 'capacity', width, height }),
                toolData<{ capacity: number }>,
            );
            if (reply && id === selection.current) setCapacity(reply.capacity);
        }
    }
    async function run() {
        if (!file) return;
        reset();
        const problem = passphraseError(secret, hiding ? limits.minPassphraseLength : undefined);
        if (problem) return setError(problem);
        if (hiding) {
            const result = await submit(
                'steganography',
                toolInput(file, { mode: 'hide', message, protection: secret }),
                toolDownload,
            );
            if (result) setOutput(result.file);
        } else {
            const result = await submit(
                'steganography',
                toolInput(file, { mode: 'extract', passphrase: secret.passphrase }),
                toolData<{ text: string }>,
            );
            if (result) setOutput(result.text);
        }
    }
    return (
        <LocalTool
            title="Image Steganography"
            description="Hide an encrypted message in an image or recover it from a Ciphermath PNG."
            busy={busy}
            notice="Your image, message and passphrase stay in your browser."
        >
            <Switcher
                label="Operation"
                options={['Hide', 'Extract'] as const}
                active={mode}
                onSelect={(m) => {
                    if (m !== mode) {
                        reset();
                        selection.current++;
                        setMode(m);
                        setSecret(blankSecret);
                        setFile(null);
                        setCapacity(undefined);
                    }
                }}
            />
            <FilePicker
                key={mode}
                label={hiding ? 'Cover image' : 'Ciphermath PNG'}
                accept={hiding ? images : 'image/png'}
                hint={hiding ? imageHint(limits) : 'Choose the original PNG without resizing or recompression.'}
                change={choose}
            />
            {hiding && (
                <TextareaField
                    label="Secret message"
                    rows={4}
                    value={message}
                    onChange={(e) => {
                        reset();
                        setMessage(e.target.value);
                    }}
                    hint={`${bytes} bytes${capacity === undefined ? '' : ` of ${capacity} available`}`}
                />
            )}
            <Passphrase
                minimum={limits.minPassphraseLength}
                secret={secret}
                confirm={hiding}
                change={(s) => {
                    reset();
                    setSecret(s);
                }}
            />
            <Button
                type="button"
                disabled={
                    !file || !secret.passphrase || (hiding && (capacity === undefined || !message || bytes > capacity))
                }
                onClick={() => void run()}
            >
                {mode} message
            </Button>
            <Failure error={error} />
            {typeof output === 'string' ? (
                <CopyResult label="Recovered message" value={output} />
            ) : (
                output && (
                    <>
                        <p>Keep this PNG unchanged. Resizing or lossy compression can destroy the message.</p>
                        <Download file={output} preview name="hidden.png" label="Download PNG" />
                    </>
                )
            )}
        </LocalTool>
    );
}
