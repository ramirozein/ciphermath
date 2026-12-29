import Button from '@/components/ui/button';
import { cancelTool } from '@/js/wasm/client';
import '../styles/local-tool.css';
import { useState, type ReactNode } from 'react';
import TextareaField from '@/components/ui/TextareaField';

export default function LocalTool({
    title,
    description,
    busy = false,
    notice = 'Processing runs in your browser.',
    children,
}: {
    title: string;
    description: string;
    busy?: boolean;
    notice?: string;
    children: ReactNode;
}) {
    return (
        <main className="local-tool" id="tool">
            <div className="local-tool-intro">
                <h1>{title}</h1>
                <p>{description}</p>
            </div>
            <div className="local-tool-panel">
                <fieldset className="local-tool-fields" disabled={busy}>
                    <legend className="sr-only">{title} controls</legend>
                    {children}
                </fieldset>
                {busy && (
                    <Button className="mt-3 w-full" variant="secondary" type="button" onClick={cancelTool}>
                        Cancel
                    </Button>
                )}
                <p className="local-tool-privacy">{notice}</p>
            </div>
        </main>
    );
}

export function CopyResult({
    label,
    value,
    rows = 2,
    wrap = true,
}: {
    label: string;
    value: string;
    rows?: number;
    wrap?: boolean;
}) {
    const [message, setMessage] = useState('');

    async function copy() {
        try {
            await navigator.clipboard.writeText(value);
            setMessage(`${label} copied.`);
        } catch {
            setMessage('Clipboard unavailable. Select and copy the result manually.');
        }
    }

    return (
        <div className="local-tool-result">
            <TextareaField
                label={label}
                monospace
                rows={rows}
                wrap={wrap ? 'soft' : 'off'}
                readOnly
                spellCheck={false}
                value={value}
            />
            <div className="local-tool-result-actions">
                <Button type="button" variant="secondary" onClick={() => void copy()}>
                    Copy {label.toLowerCase()}
                </Button>
                <span role="status">{message}</span>
            </div>
        </div>
    );
}
