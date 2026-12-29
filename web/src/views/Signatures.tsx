import { useMemo, useState } from 'react';
import Button from '@/components/ui/button';
import LocalTool, { CopyResult } from '@/layouts/LocalTool';
import Switcher from '@/components/ui/Switcher';
import { blankSecret, Download, Failure, FilePicker, Passphrase } from '@/components/tools/ToolControls';
import { toolInput, toolDownload, toolData, useToolRequest } from '@/lib/toolRequests';
import { passphraseError } from '@/lib/validation';
import TextareaField from '@/components/ui/TextareaField';

type Identity = { pem: string; fingerprint: string };
export default function Signatures({
    fileLimitMiB,
    minPassphraseLength,
}: {
    fileLimitMiB: number;
    minPassphraseLength: number;
}) {
    const [mode, setMode] = useState<'Keys' | 'Sign' | 'Verify'>('Keys');
    const [restore, setRestore] = useState(false);
    const [identity, setIdentity] = useState<Identity>();
    const [secret, setSecret] = useState(blankSecret);
    const [saved, setSaved] = useState<Blob>();
    const [keyFile, setKeyFile] = useState<File | null>(null);
    const [source, setSource] = useState<'Text' | 'File'>('Text');
    const [text, setText] = useState('');
    const [file, setFile] = useState<File | null>(null);
    const [pem, setPem] = useState('');
    const [signature, setSignature] = useState('');
    const [signed, setSigned] = useState<Blob>();
    const [binary, setBinary] = useState<File | null>(null);
    const [verified, setVerified] = useState<{ valid: boolean; fingerprint: string }>();
    const { submit, busy, error, setError } = useToolRequest();
    const publicKeyPem = identity?.pem;
    const publicKeyFile = useMemo(() => new Blob([publicKeyPem ?? '']), [publicKeyPem]);

    function clear() {
        setSigned(undefined);
        setVerified(undefined);
        setError('');
    }

    function load(details: Identity, backup: Blob) {
        setIdentity(details);
        setSaved(backup);
        setPem(details.pem);
        setSignature('');
        setKeyFile(null);
        setSecret(blankSecret);
    }

    async function keys() {
        clear();
        const problem = passphraseError(secret, restore ? undefined : minPassphraseLength);
        if (problem) return setError(problem);
        if (restore) {
            if (!keyFile || keyFile.size !== 149) return setError('Select a Ciphermath v1 key backup.');
            const details = await submit(
                'signatures',
                toolInput(keyFile, { mode: 'restore', passphrase: secret.passphrase }),
                toolData<Identity>,
            );
            if (details) load(details, keyFile);
        } else {
            const reply = await submit(
                'signatures',
                toolInput('', { mode: 'generate', ...secret }),
                toolDownload<Identity>,
            );
            if (reply) load(reply.metadata, reply.file);
        }
    }

    async function process() {
        clear();
        const content = source === 'Text' ? text : file;
        if (content === null) return setError('Choose a file.');
        if ((typeof content === 'string' ? new Blob([content]).size : content.size) > fileLimitMiB * 1048576)
            return setError('Input exceeds the file size limit.');
        try {
            if (mode === 'Sign') {
                if (!saved || !identity) return setError('Generate or restore a key first.');
                const problem = passphraseError(secret);
                if (problem) return setError(problem);
                const backup = Array.from(new Uint8Array(await saved.arrayBuffer()));
                const reply = await submit(
                    'signatures',
                    toolInput(content, { mode: 'sign', backup, passphrase: secret.passphrase }),
                    toolDownload<{ signature: string }>,
                );
                setSecret(blankSecret);
                if (reply) {
                    setSigned(reply.file);
                    setSignature(reply.metadata.signature);
                    setPem(identity.pem);
                }
            } else {
                if (
                    new Blob([pem]).size > 4096 ||
                    !/^(?:-----BEGIN PUBLIC KEY-----)?[A-Za-z0-9+/]{59}=(?:-----END PUBLIC KEY-----)?$/.test(
                        pem.replace(/\r?\n/g, '').trim(),
                    )
                )
                    return setError('Choose an Ed25519 public key.');
                if (binary ? binary.size !== 64 : !/^[A-Za-z0-9+/]{86}==$/.test(signature.trim()))
                    return setError('Choose a 64-byte signature or paste its Base64 representation.');
                const input = binary ? Array.from(new Uint8Array(await binary.arrayBuffer())) : signature.trim();
                const reply = await submit(
                    'signatures',
                    toolInput(content, { mode: 'verify', pem, signature: input }),
                    toolData<{ valid: boolean; fingerprint: string }>,
                );
                if (reply) setVerified(reply);
            }
        } catch {
            setError('Could not read the selected file.');
        }
    }
    return (
        <LocalTool
            title="Digital Signatures"
            description="Generate Ed25519 keys, sign exact file or UTF-8 text bytes and verify detached signatures."
            busy={busy}
            notice="Your keys, passphrase and content stay in your browser. Download your encrypted key backup before leaving."
        >
            <Switcher
                label="Signature operation"
                options={['Keys', 'Sign', 'Verify'] as const}
                active={mode}
                onSelect={(m) => {
                    if (m !== mode) {
                        clear();
                        setMode(m);
                        setKeyFile(null);
                        setBinary(null);
                        setSecret(blankSecret);
                        setFile(null);
                    }
                }}
            />
            {mode === 'Keys' ? (
                <>
                    {identity && saved ? (
                        <>
                            <CopyResult label="Public key · PEM" value={identity.pem} />
                            <p className="tool-break">SHA-256 fingerprint · {identity.fingerprint}</p>
                            <Download file={publicKeyFile} name="public.pem" label="Download public key" />
                            <Download file={saved} name="ed25519.cmkey" label="Download encrypted backup" />
                            <Button
                                type="button"
                                variant="danger-soft"
                                onClick={() => {
                                    if (window.confirm('Clear this key? You will need your backup to sign again.')) {
                                        clear();
                                        setIdentity(undefined);
                                        setSaved(undefined);
                                        setPem('');
                                        setSignature('');
                                        setSecret(blankSecret);
                                    }
                                }}
                            >
                                Clear key
                            </Button>
                        </>
                    ) : (
                        <>
                            <Switcher
                                label="Key management"
                                options={['Generate', 'Restore'] as const}
                                active={restore ? 'Restore' : 'Generate'}
                                onSelect={(choice) => {
                                    clear();
                                    setRestore(choice === 'Restore');
                                    setSecret(blankSecret);
                                    setKeyFile(null);
                                }}
                            />
                            {restore && (
                                <FilePicker
                                    label="Encrypted key backup"
                                    accept=".cmkey"
                                    change={(f) => {
                                        clear();
                                        setKeyFile(f);
                                    }}
                                />
                            )}
                            <p>
                                Your browser{' '}
                                {restore ? 'unlocks your encrypted backup' : 'generates and encrypts your private key'}{' '}
                                using this passphrase.
                            </p>
                            <Passphrase
                                secret={secret}
                                change={(s) => {
                                    clear();
                                    setSecret(s);
                                }}
                                confirm={!restore}
                                minimum={minPassphraseLength}
                            />
                            <Button type="button" disabled={restore && !keyFile} onClick={keys}>
                                {restore ? 'Restore key pair' : 'Generate encrypted key pair'}
                            </Button>
                        </>
                    )}
                </>
            ) : (
                <>
                    {mode === 'Sign' &&
                        (!saved ? (
                            <p>Generate or restore your key pair in Keys first.</p>
                        ) : (
                            <Passphrase
                                secret={secret}
                                change={(s) => {
                                    clear();
                                    setSecret(s);
                                }}
                                confirm={false}
                            />
                        ))}
                    <Switcher
                        label="Input type"
                        active={source}
                        options={['Text', 'File'] as const}
                        onSelect={(v) => {
                            if (v !== source) {
                                clear();
                                setSource(v);
                                setFile(null);
                            }
                        }}
                    />
                    {source === 'Text' ? (
                        <TextareaField
                            label="Text"
                            rows={4}
                            value={text}
                            onChange={(e) => {
                                clear();
                                setText(e.target.value);
                            }}
                        />
                    ) : (
                        <FilePicker
                            label="Original file"
                            hint={`Up to ${fileLimitMiB} MiB`}
                            change={(f) => {
                                clear();
                                setFile(f);
                            }}
                        />
                    )}
                    {mode === 'Verify' && (
                        <>
                            <TextareaField
                                label="Public key · PEM"
                                rows={3}
                                value={pem}
                                onChange={(e) => {
                                    clear();
                                    setPem(e.target.value);
                                }}
                            />
                            <FilePicker
                                label="Or load public key"
                                accept=".pem"
                                change={async (f) => {
                                    clear();
                                    setPem('');
                                    if (!f) return;
                                    if (f.size > 4096) return setError('Public key too large.');
                                    try {
                                        setPem(await f.text());
                                    } catch {
                                        setError('Could not read the public key.');
                                    }
                                }}
                            />
                            <TextareaField
                                label="Signature · Base64"
                                disabled={Boolean(binary)}
                                value={signature}
                                rows={2}
                                onChange={(e) => {
                                    clear();
                                    setSignature(e.target.value);
                                }}
                            />
                            <FilePicker
                                label="Or load binary signature"
                                accept=".sig"
                                change={(f) => {
                                    clear();
                                    setBinary(f);
                                    if (f) setSignature('');
                                }}
                            />
                        </>
                    )}
                    <Button type="button" disabled={mode === 'Sign' && !saved} onClick={() => void process()}>
                        {mode} {source.toLowerCase()}
                    </Button>
                    {signed && (
                        <>
                            <CopyResult label="Signature · Base64" value={signature} />
                            <Download file={signed} name="signature.sig" label="Download signature" />
                        </>
                    )}
                    {verified && (
                        <div role="status" className="local-tool-result tool-break">
                            <strong className={verified.valid ? '' : 'failure'}>
                                {verified.valid ? 'Valid signature' : 'Invalid signature'}
                            </strong>
                            <p>SHA-256 fingerprint · {verified.fingerprint}</p>
                            <p>
                                Verify this fingerprint with the signer. A valid signature only confirms a match with
                                the supplied public key.
                            </p>
                        </div>
                    )}
                </>
            )}
            <Failure error={error} />
        </LocalTool>
    );
}
