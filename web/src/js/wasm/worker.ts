import { bundles, type Job, type Result } from './types';

type Bindings = {
    initSync(input: { module: ArrayBuffer }): void;
    execute(operation: string, options: string, bytes: Uint8Array): [string, Uint8Array<ArrayBuffer>?, string?];
};
const bindings = import.meta.glob<Bindings>('./generated/*.js', { eager: true });

function execute({ tool, options, content, module }: Job): Result {
    const binding = bindings[`./generated/${bundles[tool]}.js`];
    binding.initSync({ module });
    const bytes = new Uint8Array(content);
    try {
        const [json, file, mime] = binding.execute(tool, JSON.stringify(options), bytes);
        const data: unknown = JSON.parse(json);
        if (file && mime) return { kind: 'file', metadata: data, content: file.buffer, mime };
        return { kind: 'data', data };
    } catch (cause) {
        if (typeof cause === 'string') {
            const error = JSON.parse(cause) as { code: string; message: string };
            return { kind: 'error', code: error.code, message: error.message };
        }
        return {
            kind: 'error',
            code: 'PROCESSING_FAILED',
            message: 'Could not process this input within the browser limits.',
        };
    } finally {
        bytes.fill(0);
    }
}

self.onmessage = (event: MessageEvent<Job>) => {
    const result = execute(event.data);
    self.postMessage(result, { transfer: result.kind === 'file' ? [result.content] : [] });
};
