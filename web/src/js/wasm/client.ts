import { bundles, type Input, type Job, type Result, type Tool } from './types';

let active: AbortController | undefined;
export function cancelTool() {
    active?.abort();
}

const unavailable =
    'Local processing is unavailable. Check your browser and reload this page. Your input stayed on this device.';

export async function runTool(tool: Tool, input: Input, controller: AbortController): Promise<Result> {
    if (active) throw new Error('Another operation is running.');
    active = controller;
    const { signal } = controller;
    let worker: Worker | undefined;
    let deadline: number | undefined;
    try {
        const assets = import.meta.glob<string>('./generated/*.wasm', {
            eager: true,
            query: '?url',
            import: 'default',
        });
        const asset = assets[`./generated/${bundles[tool]}_bg.wasm`];
        if (!asset || !globalThis.WebAssembly || !globalThis.Worker) throw new Error(unavailable);
        const response = await fetch(asset, {
            signal,
            mode: 'same-origin',
            credentials: 'omit',
            redirect: 'error',
            referrerPolicy: 'no-referrer',
        });
        if (!response.ok) throw new Error(unavailable);
        const module = await response.arrayBuffer();
        const file = input.content;
        const content = file instanceof Blob ? await file.arrayBuffer() : new TextEncoder().encode(file ?? '').buffer;
        signal.throwIfAborted();
        const job: Job = { tool, module, content, options: input.options };
        return await new Promise<Result>((resolve, reject) => {
            const stop = () => reject(new Error('Operation cancelled.'));
            signal.addEventListener('abort', stop, { once: true });
            worker = new Worker(new URL('./worker.ts', import.meta.url), { type: 'module' });
            worker.onmessage = (event: MessageEvent<Result>) => resolve(event.data);
            worker.onerror = worker.onmessageerror = () => reject(new Error(unavailable));
            deadline = window.setTimeout(
                () => reject(new Error('Tool processing timed out.')),
                tool === 'regex' ? 2000 : 15000,
            );
            worker.postMessage(job, [module, content]);
        });
    } finally {
        window.clearTimeout(deadline);
        worker?.terminate();
        active = undefined;
    }
}
