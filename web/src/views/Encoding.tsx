import { useState } from 'react';
import Button from '@/components/ui/button';
import LocalTool, { CopyResult } from '@/layouts/LocalTool';
import Switcher from '@/components/ui/Switcher';
import { Failure } from '@/components/tools/ToolControls';
import TextareaField from '@/components/ui/TextareaField';
import { useToolRequest } from '@/lib/toolRequests';

const formats = ['Base64', 'Hex', 'URL'] as const;
type Format = (typeof formats)[number];

const hints: Partial<Record<Format, string>> = {
    URL: 'URL component encoding uses %20 for spaces and treats + as a literal plus sign.',
    Hex: 'Two hexadecimal digits per byte. Spaces between bytes are optional.',
};
export default function Encoding() {
    const [format, setFormat] = useState<Format>('Base64');
    const [mode, setMode] = useState<'Encode' | 'Decode'>('Encode');
    const [input, setInput] = useState('');
    const [result, setResult] = useState<string>();
    const { submitJson, busy, error, setError } = useToolRequest();
    const encoding = mode === 'Encode';
    function reset() {
        setResult(undefined);
        setError('');
    }
    async function convert() {
        reset();
        if (!input || new Blob([input]).size > 1048576) {
            setError('Use 1 byte to 1 MiB of UTF-8 text.');
            return;
        }
        if (
            !encoding &&
            ((format === 'Hex' && !/^(?:[a-f0-9]{2})*$/i.test(input.replace(/\s/g, ''))) ||
                (format === 'URL' && /%(?![0-9a-f]{2})/i.test(input)) ||
                (format === 'Base64' && /[^a-z0-9+/=\s]/i.test(input)))
        ) {
            setError('Invalid ' + format + ' input.');
            return;
        }
        const reply = await submitJson<{ result: string }>('encoding', {
            mode: mode.toLowerCase(),
            format,
            text: input,
        });
        setResult(reply?.result);
    }
    return (
        <LocalTool
            busy={busy}
            title="Base64, Hex & URL"
            description="Convert UTF-8 text to and from three common encodings."
            notice="Encoding runs in your browser. Encoding does not protect secrets."
        >
            <Switcher
                label="Format"
                options={formats}
                active={format}
                onSelect={(value) => {
                    reset();
                    setFormat(value);
                }}
            />
            <Switcher
                label="Conversion"
                options={['Encode', 'Decode'] as const}
                active={mode}
                onSelect={(value) => {
                    reset();
                    setMode(value);
                }}
            />
            <TextareaField
                label={encoding ? 'UTF-8 text' : format + ' input'}
                monospace
                rows={5}
                value={input}
                spellCheck={false}
                onChange={(e) => {
                    reset();
                    setInput(e.target.value);
                }}
                hint={hints[format]}
            />
            <Button type="button" disabled={!input} onClick={convert}>
                {mode} {format}
            </Button>
            <Failure error={error} />
            {result !== undefined && (
                <>
                    <CopyResult label={encoding ? format + ' output' : 'Decoded text'} value={result} rows={5} />
                    <Button
                        variant="secondary"
                        type="button"
                        onClick={() => {
                            setInput(result);
                            setMode(encoding ? 'Decode' : 'Encode');
                            reset();
                        }}
                    >
                        Use output as input
                    </Button>
                </>
            )}
            {format === 'Base64' && (
                <a className="link" href="/tools/base64">
                    Open Base64 file converter
                </a>
            )}
        </LocalTool>
    );
}
