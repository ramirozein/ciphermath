import { useState } from 'react';
import Button, { ButtonLink } from '@/components/ui/button';
import { toolDownload, toolInput, useToolRequest } from '@/lib/toolRequests';
import { useObjectUrlCleanup } from '@/lib/useObjectUrlCleanup';
import LocalTool, { CopyResult } from '../layouts/LocalTool';
import Switcher from '../components/ui/Switcher';
import TextareaField from '@/components/ui/TextareaField';

const sources = ['Text', 'File'] as const;
const modes = ['Encode', 'Decode'] as const;
type Props = { fileLimitMiB: number; maxDecodeBytes: number };
type Base64Metadata = { filename: string; text: string | null };

export default function Base64({ fileLimitMiB, maxDecodeBytes }: Props) {
    const [mode, setMode] = useState<(typeof modes)[number]>('Encode');
    const [source, setSource] = useState<(typeof sources)[number]>('Text');
    const [text, setText] = useState('');
    const [file, setFile] = useState<File | null>(null);
    const [result, setResult] = useState<(Base64Metadata & { url: string }) | null>(null);
    const { busy, error, setError, submit } = useToolRequest();
    const encoding = mode === 'Encode';
    useObjectUrlCleanup(result?.url);

    function clearResult() {
        setResult(null);
        setError('');
    }

    async function convert() {
        clearResult();
        const input = source === 'Text' ? text : file;
        if (input === null) {
            setError('Choose a file to convert.');
            return;
        }

        if (
            (typeof input === 'string' ? new Blob([input]).size : input.size) >
            (encoding ? fileLimitMiB * 1048576 : maxDecodeBytes)
        )
            return setError('Input exceeds the size limit.');
        if (!encoding && typeof input === 'string' && /[^a-z0-9+/=\s]/i.test(input))
            return setError('Enter valid Base64 text.');
        const options = { mode: mode.toLowerCase(), filename: typeof input === 'string' ? undefined : input.name };
        const response = await submit('base64', toolInput(input, options), toolDownload<Base64Metadata>);
        if (response) setResult({ ...response.metadata, url: URL.createObjectURL(response.file) });
    }

    return (
        <LocalTool
            title="Base64 Converter"
            description="Encode UTF-8 text or a file as Base64, or decode Base64 back to text or a file."
            busy={busy}
        >
            <Switcher
                label="Base64 operation"
                options={modes}
                active={mode}
                onSelect={(value) => {
                    if (value === mode) return;
                    setMode(value);
                    clearResult();
                }}
            />
            <Switcher
                label="Input type"
                options={sources}
                active={source}
                onSelect={(value) => {
                    if (value === source) return;
                    setSource(value);
                    setFile(null);
                    clearResult();
                }}
            />
            {source === 'Text' ? (
                <TextareaField
                    label={encoding ? 'Text to encode' : 'Base64 to decode'}
                    rows={5}
                    value={text}
                    spellCheck={false}
                    autoComplete="off"
                    onChange={(event) => {
                        setText(event.target.value);
                        clearResult();
                    }}
                />
            ) : (
                <label className="local-tool-field">
                    {encoding ? 'File to encode' : 'Base64 file to decode'}
                    <input
                        type="file"
                        aria-describedby="base64-file-limit"
                        onChange={(event) => {
                            setFile(event.target.files?.[0] ?? null);
                            clearResult();
                        }}
                    />
                    <small id="base64-file-limit">Up to {fileLimitMiB} MiB of original content.</small>
                </label>
            )}
            <Button type="button" onClick={() => void convert()}>
                {busy ? 'Converting…' : encoding ? 'Encode to Base64' : 'Decode Base64'}
            </Button>
            {error && (
                <p className="failure" role="alert">
                    {error}
                </p>
            )}
            {result && (
                <>
                    {result.text !== null && (
                        <CopyResult
                            key={result.text}
                            label={encoding ? 'Base64 result' : 'Decoded text'}
                            value={result.text}
                        />
                    )}
                    <p role="status" className={result.text !== null ? 'sr-only' : 'secondary'}>
                        Conversion complete.
                    </p>
                    <ButtonLink href={result.url} variant="secondary" download={result.filename}>
                        Download {encoding ? 'Base64' : 'decoded file'}
                    </ButtonLink>
                </>
            )}
        </LocalTool>
    );
}
