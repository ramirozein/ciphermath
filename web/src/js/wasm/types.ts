export const bundles = {
    directory: 'utilities',
    hash: 'utilities',
    base64: 'utilities',
    encoding: 'utilities',
    jwt: 'utilities',
    identifiers: 'utilities',
    converter: 'media',
    'image-info': 'media',
    qr: 'media',
    steganography: 'media',
    metadata: 'documents',
    'file-inspector': 'documents',
    'file-encryption': 'privacy',
    'password-generator': 'privacy',
    'password-strength': 'strength',
    signatures: 'signatures',
    cron: 'development',
    regex: 'development',
} as const;

export type Tool = keyof typeof bundles;
export type Input = { options: object; content?: Blob | string };
export type Job = { tool: Tool; options: object; content: ArrayBuffer; module: ArrayBuffer };
export type Result =
    | { kind: 'data'; data: unknown }
    | { kind: 'file'; metadata: unknown; content: ArrayBuffer; mime: string }
    | { kind: 'error'; code: string; message: string };
