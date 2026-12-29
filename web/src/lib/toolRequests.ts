import { useEffect, useRef, useState } from 'react';
import { runTool } from '@/js/wasm/client';
import type { Input, Result, Tool } from '@/js/wasm/types';

export function toolInput(content: string | Blob, options: object): Input {
    return { options, content };
}

export function toolDownload<T>(result: Result) {
    if (result.kind !== 'file') throw new Error('Unexpected tool result.');
    return { metadata: result.metadata as T, file: new Blob([result.content], { type: result.mime }) };
}

export function toolData<T>(result: Result) {
    if (result.kind !== 'data') throw new Error('Unexpected tool result.');
    return result.data as T;
}

export function useToolRequest() {
    const pending = useRef<AbortController | null>(null);
    const [busy, setBusy] = useState(false);
    const [error, setError] = useState('');
    useEffect(
        () => () => {
            pending.current?.abort();
            pending.current = null;
        },
        [],
    );

    async function submit<T>(tool: Tool, input: Input, read: (result: Result) => T) {
        if (pending.current) return;
        const controller = new AbortController();
        pending.current = controller;
        setError('');
        setBusy(true);
        try {
            const result = await runTool(tool, input, controller);
            if (controller.signal.aborted) return;
            if (result.kind === 'error') setError(result.message);
            else return read(result);
        } catch (cause) {
            if (!pending.current) return;
            if (controller.signal.aborted) setError('Operation cancelled.');
            else if (cause instanceof Error && cause.message === 'Tool processing timed out.') setError(cause.message);
            else if (!navigator.onLine)
                setError('You’re offline. Reconnect and try again. Your input stayed on this device.');
            else
                setError(
                    'Local processing failed. Check your browser and try again. Your input stayed on this device.',
                );
        } finally {
            if (pending.current) setBusy(false);
            pending.current = null;
        }
    }

    function submitJson<T>(tool: Tool, options: object) {
        return submit(tool, { options }, toolData<T>);
    }

    return { busy, error, setError, submit, submitJson };
}
