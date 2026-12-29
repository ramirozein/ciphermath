import { mkdir } from 'node:fs/promises';
import { homedir } from 'node:os';
import { resolve } from 'node:path';
import { bundles } from '../../web/src/js/wasm/types';

const cwd = resolve(import.meta.dir, '../..');
const output = resolve(cwd, 'web/src/js/wasm/generated');
await mkdir(output, { recursive: true });
const env = {
    ...process.env,
    CC_wasm32_unknown_unknown: process.env.CC_wasm32_unknown_unknown ?? Bun.which('clang') ?? 'clang-18',
    AR_wasm32_unknown_unknown: process.env.AR_wasm32_unknown_unknown ?? Bun.which('llvm-ar') ?? 'llvm-ar-18',
};
const rustc = Bun.spawn(['rustc', '--print', 'sysroot'], { cwd, stderr: 'inherit' });
const sysroot = (await new Response(rustc.stdout).text()).trim();
if ((await rustc.exited) || !sysroot) throw new Error('Failed to locate the Rust toolchain');

const remapPaths = [
    `${homedir()}=/build/home`,
    `${cwd}=/build/ciphermath`,
    `${resolve(cwd, process.env.CARGO_HOME || resolve(homedir(), '.cargo'))}=/build/cargo`,
    `${sysroot}=/build/rust`,
];
const flags = process.env.CARGO_ENCODED_RUSTFLAGS?.split('\x1f') ?? (process.env.RUSTFLAGS ?? '').split(/\s+/);
const wasmEnv = {
    ...env,
    CARGO_ENCODED_RUSTFLAGS: [
        ...flags.filter(Boolean),
        '-C',
        'link-arg=--max-memory=268435456',
        ...remapPaths.map((mapping) => `--remap-path-prefix=${mapping}`),
    ].join('\x1f'),
};
async function run(...cmd: string[]) {
    const exit = await Bun.spawn(cmd, { cwd, env: wasmEnv, stdout: 'inherit', stderr: 'inherit' }).exited;
    if (exit) process.exit(exit);
}

await mkdir(resolve(cwd, 'web/src/generated'), { recursive: true });
const site = Bun.spawn(
    [
        'cargo',
        'run',
        '--quiet',
        '--locked',
        '-p',
        'ciphermath-core',
        '--bin',
        'site',
        '--no-default-features',
        '--features',
        'media,utilities',
    ],
    { cwd, env, stderr: 'inherit' },
);
const json = await new Response(site.stdout).text();
if (await site.exited) throw new Error('Failed to generate tool settings');
await Bun.write(resolve(cwd, 'web/src/generated/site.json'), json);
for (const bundle of new Set(Object.values(bundles))) {
    await run(
        'cargo',
        'build',
        '--locked',
        '-p',
        'ciphermath-wasm',
        '--target',
        'wasm32-unknown-unknown',
        '--profile',
        'wasm',
        '--features',
        bundle,
    );
    await run(
        'wasm-bindgen',
        '--omit-default-module-path',
        '--target',
        'web',
        '--out-dir',
        output,
        '--out-name',
        bundle,
        'target/wasm32-unknown-unknown/wasm/ciphermath_wasm.wasm',
    );
}
