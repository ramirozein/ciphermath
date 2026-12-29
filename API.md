# Ciphermath HTTP surface

Ciphermath has no public tool API. The browser and native apps run the Rust tools locally. Tool inputs and results stay on the device.

The Bun site server publishes the generated pages, WebAssembly bundles, and these routes:

| Method | Endpoint | Response |
| --- | --- | --- |
| `GET` | `/up` | Application health check. |
| `GET` | `/releases/manifest.json` | Current installer manifest, when a release is mounted. |
| `GET` | `/releases/<version>/…` | Versioned installers and SHA-256 or SHA-512 checksums. |

These routes also accept `HEAD`. Former catalog and processing endpoints, including `GET /api/tools`, `POST /api/tools/*`, `POST /image/compress` and `POST /image/compress-lossy`, return `404`.
