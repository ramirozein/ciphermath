import { useState } from 'react';
import LocalTool, { CopyResult } from '../layouts/LocalTool';
import Switcher from '../components/ui/Switcher';
import Button from '@/components/ui/button';
import Select from '@/components/ui/select';
import { toolInput, toolData, useToolRequest } from '@/lib/toolRequests';
import TextareaField from '@/components/ui/TextareaField';

const modes = ['Generate', 'Verify'] as const;
const sources = ['Text', 'File'] as const;
type Props = { fileLimitMiB: number; algorithms: string[] };
type HashResult = { digest: string; match?: boolean };

export default function Hash({ fileLimitMiB, algorithms }: Props) {
    const [mode, setMode] = useState<(typeof modes)[number]>('Generate');
    const [source, setSource] = useState<(typeof sources)[number]>('Text');
    const [algorithm, setAlgorithm] = useState(algorithms[0]);
    const [text, setText] = useState('');
    const [file, setFile] = useState<File | null>(null);
    const [expected, setExpected] = useState('');
    const [result, setResult] = useState<HashResult | null>(null);
    const { busy, error, setError, submit } = useToolRequest();

    function clearResult() {
        setResult(null);
        setError('');
    }

    async function calculate() {
        clearResult();
        const input = source === 'Text' ? text : file;
        if (input === null) {
            setError('Choose a file to hash.');
            return;
        }

        if ((typeof input === 'string' ? new Blob([input]).size : input.size) > fileLimitMiB * 1048576)
            return setError('Input exceeds the file size limit.');
        if (
            mode === 'Verify' &&
            (!/^[0-9a-f]+$/i.test(expected.trim()) || expected.trim().length !== Number(algorithm.slice(4)) / 4)
        )
            return setError('Enter a hexadecimal hash for the selected algorithm.');
        const options = { mode: mode.toLowerCase(), algorithm, expected: mode === 'Verify' ? expected : undefined };
        const response = await submit('hash', toolInput(input, options), toolData<HashResult>);
        if (response) setResult(response);
    }

    return (
        <LocalTool
            title="Hash Generator"
            description="Generate a SHA-2 hash for text or a file, or check it against a hash you already have."
            busy={busy}
        >
            <Switcher
                label="Hash operation"
                options={modes}
                active={mode}
                onSelect={(value) => {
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
            <Select
                label="Hash algorithm"
                value={algorithm}
                onChange={(event) => {
                    setAlgorithm(event.target.value);
                    clearResult();
                }}
            >
                {algorithms.map((option) => (
                    <option key={option}>{option}</option>
                ))}
            </Select>
            {source === 'Text' ? (
                <TextareaField
                    label="Text to hash"
                    rows={4}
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
                    File to hash
                    <input
                        type="file"
                        aria-describedby="hash-file-limit"
                        onChange={(event) => {
                            setFile(event.target.files?.[0] ?? null);
                            clearResult();
                        }}
                    />
                    <small id="hash-file-limit">Up to {fileLimitMiB} MiB.</small>
                </label>
            )}
            {mode === 'Verify' && (
                <label className="local-tool-field">
                    Expected hash
                    <input
                        type="text"
                        value={expected}
                        autoComplete="off"
                        spellCheck={false}
                        onChange={(event) => {
                            setExpected(event.target.value);
                            clearResult();
                        }}
                    />
                </label>
            )}
            <Button type="button" onClick={() => void calculate()}>
                {busy ? 'Calculating…' : `${mode} hash`}
            </Button>
            {error && (
                <p className="failure" role="alert">
                    {error}
                </p>
            )}
            {result && <CopyResult key={result.digest} label="Computed hash" value={result.digest} />}
            <div role="status" className={result?.match === undefined ? 'sr-only' : undefined}>
                {result?.match === true && 'The hashes match.'}
                {result?.match === false && 'The hashes do not match.'}
                {result && result.match === undefined && 'Hash calculated.'}
            </div>
            <p className="secondary">Hashes are one-way. Verification compares the hash calculated from your input.</p>
        </LocalTool>
    );
}
