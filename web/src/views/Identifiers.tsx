import { useMemo, useState } from 'react';
import Button from '@/components/ui/button';
import LocalTool, { CopyResult } from '@/layouts/LocalTool';
import Switcher from '@/components/ui/Switcher';
import { Failure, Download } from '@/components/tools/ToolControls';
import { useToolRequest } from '@/lib/toolRequests';

const kinds = ['UUID v4', 'ULID'] as const;
type Kind = (typeof kinds)[number];
export default function Identifiers() {
    const [kind, setKind] = useState<Kind>('UUID v4');
    const [count, setCount] = useState('1');
    const [result, setResult] = useState<string[]>([]);
    const { submitJson, busy, error, setError } = useToolRequest();
    function clear() {
        setResult([]);
        setError('');
    }
    async function generate() {
        clear();
        const quantity = Number(count);
        if (!Number.isInteger(quantity) || quantity < 1 || quantity > 1000) {
            setError('Choose a whole number between 1 and 1,000.');
            return;
        }
        const reply = await submitJson<{ identifiers: string[] }>('identifiers', {
            kind: kind === 'ULID' ? 'ulid' : 'uuid',
            count: quantity,
        });
        if (reply) setResult(reply.identifiers);
    }
    const output = result.join('\n');
    const download = useMemo(() => new Blob([output + '\n'], { type: 'text/plain' }), [output]);
    return (
        <LocalTool
            busy={busy}
            title="UUID & ULID Generator"
            description="Generate one identifier or a batch, ready to copy or download."
            notice="Your browser generates the identifiers locally."
        >
            <Switcher
                label="Identifier type"
                options={kinds}
                active={kind}
                onSelect={(value) => {
                    clear();
                    setKind(value);
                }}
            />
            <p>
                {kind === 'UUID v4'
                    ? 'Random 128-bit identifiers in the standard hyphenated format.'
                    : '26-character identifiers sorted by generation time. ULIDs include the creation timestamp.'}
            </p>
            <label className="local-tool-field">
                Quantity
                <input
                    type="number"
                    min={1}
                    max={1000}
                    step={1}
                    value={count}
                    onChange={(e) => {
                        clear();
                        setCount(e.target.value);
                    }}
                />
                <small>Generate 1 to 1,000 identifiers at once.</small>
            </label>
            <Button type="button" onClick={generate}>
                Generate {kind}
            </Button>
            <Failure error={error} />
            {result.length > 0 && (
                <>
                    <CopyResult
                        key={result[0]}
                        wrap={false}
                        label={result.length === 1 ? 'Identifier' : 'Identifiers'}
                        value={output}
                        rows={Math.min(result.length + 1, 12)}
                    />
                    <Download file={download} name={kind === 'ULID' ? 'ulids.txt' : 'uuids.txt'} label="Download TXT" />
                </>
            )}
        </LocalTool>
    );
}
