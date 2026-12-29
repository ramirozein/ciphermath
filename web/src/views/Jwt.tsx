import { Fragment, useState } from 'react';
import Button from '@/components/ui/button';
import LocalTool, { CopyResult } from '@/layouts/LocalTool';
import { Failure } from '@/components/tools/ToolControls';
import TextareaField from '@/components/ui/TextareaField';
import { useToolRequest } from '@/lib/toolRequests';

type Report = {
    header: Record<string, unknown>;
    claims: Record<string, unknown>;
    signature: string;
    dates: { label: string; detail: string }[];
};
export default function Jwt() {
    const [token, setToken] = useState('');
    const [result, setResult] = useState<Report>();
    const { submitJson, busy, error, setError } = useToolRequest();
    function change(value: string) {
        setToken(value);
        setResult(undefined);
        setError('');
    }
    async function inspect() {
        if (new Blob([token]).size > 65536 || !/^(?:Bearer\s+)?[\w-]+\.[\w-]+\.[\w-]*$/i.test(token.trim())) {
            setError('Enter a compact JWT with three Base64URL segments, up to 64 KiB.');
            return;
        }
        setResult(await submitJson<Report>('jwt', { token }));
    }
    return (
        <LocalTool
            busy={busy}
            title="JWT Decoder"
            description="Read a token’s header, payload and time claims."
            notice="Your browser decodes the token locally."
        >
            <TextareaField
                label="JSON Web Token"
                rows={5}
                monospace
                value={token}
                onChange={(e) => change(e.target.value)}
                autoComplete="off"
                spellCheck={false}
                autoCapitalize="none"
                placeholder="header.payload.signature"
                hint="Paste a compact JWT, with or without the Bearer prefix."
            />
            <div className="local-tool-result-actions">
                <Button type="button" disabled={!token.trim()} onClick={inspect}>
                    Decode JWT
                </Button>
                <Button type="button" variant="secondary" onClick={() => change('')}>
                    Clear
                </Button>
            </div>
            <Failure error={error} />
            {result && (
                <>
                    <section className="local-tool-result" role="status">
                        <strong>{result.signature ? 'Signature not verified' : 'No signature supplied'}</strong>
                        <p>Anyone can construct these claims. Verify the signature and issuer before trusting them.</p>
                        {result.dates.length > 0 && (
                            <>
                                <h3>Token times · UTC</h3>
                                <dl className="tool-stats">
                                    {result.dates.map(({ label, detail }) => (
                                        <Fragment key={label}>
                                            <dt>{label}</dt>
                                            <dd>{detail}</dd>
                                        </Fragment>
                                    ))}
                                </dl>
                            </>
                        )}
                    </section>
                    <CopyResult label="Header" value={JSON.stringify(result.header, null, 2)} rows={5} />
                    <CopyResult label="Payload" value={JSON.stringify(result.claims, null, 2)} rows={8} />
                    {result.signature && <CopyResult label="Signature" value={result.signature} />}
                </>
            )}
        </LocalTool>
    );
}
