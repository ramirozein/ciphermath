import Button, { ButtonLink } from '@/components/ui/button';
import Select from '@/components/ui/select';
import { passphraseError } from '@/lib/validation';
import { useState } from 'react';
import { toolDownload, toolInput, useToolRequest } from '@/lib/toolRequests';
import { useObjectUrlCleanup } from '@/lib/useObjectUrlCleanup';
import LocalTool from '../layouts/LocalTool';
import Switcher from '../components/ui/Switcher';
const modes = ['Encrypt', 'Decrypt'] as const;
type Props = { fileLimitMiB: number; maxEncryptedBytes: number; algorithms: string[]; minPassphraseLength: number };
type FileMetadata = { filename: string; algorithm: string };

export default function FileEncryption({ fileLimitMiB, maxEncryptedBytes, algorithms, minPassphraseLength }: Props) {
    const [mode, setMode] = useState<(typeof modes)[number]>('Encrypt');
    const [algorithm, setAlgorithm] = useState(algorithms[0]);
    const [file, setFile] = useState<File | null>(null);
    const [passphrase, setPassphrase] = useState('');
    const [confirmation, setConfirmation] = useState('');
    const [result, setResult] = useState<(FileMetadata & { url: string }) | null>(null);
    const { busy, error, setError, submit } = useToolRequest();
    const encrypting = mode === 'Encrypt';

    useObjectUrlCleanup(result?.url);

    function clearResult() {
        setResult(null);
        setError('');
    }

    async function process() {
        clearResult();
        if (!file) {
            setError('Choose a file first.');
            return;
        }
        if (file.size > (encrypting ? fileLimitMiB * 1048576 : maxEncryptedBytes))
            return setError('File exceeds the size limit.');
        const problem = passphraseError({ passphrase, confirmation }, encrypting ? minPassphraseLength : undefined);
        if (problem) return setError(problem);
        const options = encrypting
            ? { mode: 'encrypt', algorithm, passphrase, confirmation }
            : { mode: 'decrypt', passphrase, filename: file.name };
        const response = await submit('file-encryption', toolInput(file, options), toolDownload<FileMetadata>);
        if (response) {
            setResult({ ...response.metadata, url: URL.createObjectURL(response.file) });
            setPassphrase('');
            setConfirmation('');
        }
    }

    return (
        <LocalTool
            title="File Encryption"
            description="Protect a file with a passphrase or recover a file encrypted with Ciphermath. New encrypted downloads use a generic filename."
            busy={busy}
            notice="Your file and passphrase stay in your browser."
        >
            <Switcher
                label="File operation"
                options={modes}
                active={mode}
                onSelect={(value) => {
                    if (value === mode) return;
                    setMode(value);
                    setFile(null);
                    setPassphrase('');
                    setConfirmation('');
                    clearResult();
                }}
            />
            {encrypting ? (
                <Select
                    label="Encryption algorithm"
                    value={algorithm}
                    onChange={(event) => {
                        setAlgorithm(event.target.value);
                        clearResult();
                    }}
                >
                    {algorithms.map((option) => (
                        <option key={option} value={option}>
                            {option === 'AES-256-GCM' ? `${option} (recommended)` : option}
                        </option>
                    ))}
                </Select>
            ) : (
                <p className="secondary">Ciphermath reads the algorithm from the encrypted file.</p>
            )}
            <label className="local-tool-field">
                {encrypting ? 'File to encrypt' : 'Ciphermath file to decrypt'}
                <input
                    key={mode}
                    type="file"
                    aria-describedby="encryption-file-limit"
                    onChange={(event) => {
                        setFile(event.target.files?.[0] ?? null);
                        clearResult();
                    }}
                />
                <small id="encryption-file-limit">Up to {fileLimitMiB} MiB of original content.</small>
            </label>
            <label className="local-tool-field">
                Passphrase
                <input
                    type="password"
                    autoComplete="off"
                    value={passphrase}
                    aria-describedby={encrypting ? 'passphrase-length' : undefined}
                    onChange={(event) => {
                        setPassphrase(event.target.value);
                        clearResult();
                    }}
                />
                {encrypting && (
                    <small id="passphrase-length">
                        Use at least {minPassphraseLength} characters. Keep the passphrase to decrypt this file.
                    </small>
                )}
            </label>
            {encrypting && (
                <label className="local-tool-field">
                    Confirm passphrase
                    <input
                        type="password"
                        autoComplete="off"
                        value={confirmation}
                        onChange={(event) => {
                            setConfirmation(event.target.value);
                            clearResult();
                        }}
                    />
                </label>
            )}
            <Button type="button" onClick={() => void process()}>
                {busy ? (encrypting ? 'Encrypting…' : 'Decrypting…') : `${mode} file`}
            </Button>
            {error && (
                <p className="failure" role="alert">
                    {error}
                </p>
            )}
            {result && (
                <div className="local-tool-result">
                    <p role="status">
                        {encrypting ? 'Encrypted' : 'Decrypted'} with {result.algorithm}.
                    </p>
                    <ButtonLink href={result.url} download={result.filename}>
                        Download {encrypting ? 'encrypted' : 'decrypted'} file
                    </ButtonLink>
                </div>
            )}
        </LocalTool>
    );
}
