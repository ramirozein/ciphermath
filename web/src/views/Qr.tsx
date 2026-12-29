import Button from '@/components/ui/button';
import { passphraseError } from '@/lib/validation';
import { useState } from 'react';
import Camera from '@/components/qr/Camera';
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

export default function Qr(limits: ImageLimits) {
    const [mode, setMode] = useState<'Generate' | 'Read'>('Generate');
    const [camera, setCamera] = useState(false);
    const [file, setFile] = useState<File | null>(null);
    const [text, setText] = useState('');
    const [encrypt, setEncrypt] = useState(false);
    const [secret, setSecret] = useState(blankSecret);
    const [output, setOutput] = useState<Blob>();
    const [result, setResult] = useState<{ text: string; encrypted: boolean }>();
    const { submit, busy, error, setError } = useToolRequest();
    const generating = mode === 'Generate';
    function reset() {
        setError('');
        setOutput(undefined);
        setResult(undefined);
    }
    async function generate() {
        reset();
        if (!text || new Blob([text]).size > 2953)
            return setError('Enter up to 2,953 bytes of text. Encryption reduces QR capacity.');
        const problem = encrypt && passphraseError(secret, limits.minPassphraseLength);
        if (problem) return setError(problem);
        const reply = await submit(
            'qr',
            toolInput(text, { mode: 'generate', protection: encrypt ? secret : null }),
            toolDownload,
        );
        if (reply) setOutput(reply.file);
    }
    async function read(image?: File) {
        if (!image && !secret.passphrase.trim()) return setError('Enter a passphrase.');
        if (image && (!image.size || image.size > limits.maxBytes || !images.split(',').includes(image.type))) {
            setError(imageHint(limits));
            return;
        }
        const body = image
            ? toolInput(image, { mode: 'read' })
            : toolInput(result?.text ?? '', { mode: 'decrypt', passphrase: secret.passphrase });
        const reply = await submit('qr', body, toolData<{ text: string; encrypted: boolean }>);
        if (reply) {
            setSecret(blankSecret);
            setResult(reply);
        }
    }
    return (
        <LocalTool
            title="QR Generator & Reader"
            description="Create and share a QR code, or scan one from an image or camera."
            busy={busy}
            notice="Your input, passphrase and camera frames are processed in your browser."
        >
            <Switcher
                label="QR operation"
                options={['Generate', 'Read'] as const}
                active={mode}
                onSelect={(m) => {
                    if (m !== mode) {
                        reset();
                        setCamera(false);
                        setMode(m);
                        setFile(null);
                        setSecret(blankSecret);
                    }
                }}
            />
            {generating ? (
                <>
                    <TextareaField
                        label="Text or URL"
                        rows={4}
                        value={text}
                        onChange={(e) => {
                            reset();
                            setText(e.target.value);
                        }}
                    />
                    <label className="tool-check">
                        <input
                            type="checkbox"
                            checked={encrypt}
                            onChange={(e) => {
                                reset();
                                setEncrypt(e.target.checked);
                                setSecret(blankSecret);
                            }}
                        />
                        Encrypt with a passphrase
                    </label>
                    {encrypt && (
                        <Passphrase
                            minimum={limits.minPassphraseLength}
                            secret={secret}
                            confirm
                            change={(s) => {
                                reset();
                                setSecret(s);
                            }}
                        />
                    )}
                    <Button type="button" disabled={!text} onClick={() => void generate()}>
                        Generate QR code
                    </Button>
                    {output && <Download preview shareImage file={output} name="qr.png" label="Download PNG" />}
                </>
            ) : (
                <>
                    {!camera && (
                        <>
                            <FilePicker
                                label="QR image"
                                accept={images}
                                hint={imageHint(limits)}
                                change={(f) => {
                                    reset();
                                    setFile(f);
                                    setSecret(blankSecret);
                                }}
                            />
                            <Button type="button" disabled={!file} onClick={() => file && void read(file)}>
                                Read image
                            </Button>
                        </>
                    )}
                    <Button
                        type="button"
                        variant="secondary"
                        onClick={() => {
                            reset();
                            setFile(null);
                            setCamera((open) => !open);
                            setSecret(blankSecret);
                        }}
                    >
                        {camera ? 'Close camera' : 'Use camera'}
                    </Button>
                    {camera && (
                        <Camera
                            fail={setError}
                            capture={(f) => {
                                setCamera(false);
                                void read(f);
                            }}
                        />
                    )}
                    {result?.encrypted ? (
                        <>
                            <p>Encrypted Ciphermath QR detected.</p>
                            <Passphrase
                                minimum={limits.minPassphraseLength}
                                secret={secret}
                                change={setSecret}
                                confirm={false}
                            />
                            <Button type="button" onClick={() => void read()}>
                                Decrypt message
                            </Button>
                        </>
                    ) : (
                        result && <CopyResult label="Decoded text" value={result.text} />
                    )}
                </>
            )}
            <Failure error={error} />
        </LocalTool>
    );
}
