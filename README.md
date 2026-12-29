# Ciphermath

Ciphermath is a free collection of tools for images, files, and text. Convert a photo, inspect a document, generate a password, or verify a signature. Every operation runs on the device. Inputs and results stay there.

## Stack

| Layer | Technology |
| --- | --- |
| Core | Rust |
| Browser | WebAssembly, Astro, React, Bun |
| Native apps | Kotlin Multiplatform, Compose |

## Architecture

The same Rust core powers the website and the native apps. The site is a static build served by Bun. There is no application backend.

![Ciphermath architecture: the Bun site server delivers the browser client, native apps and the browser use their bindings, and both bindings call the shared Rust core.](docs/architecture.svg)

## License and contributions

Ciphermath is released under the [MIT License](LICENSE). Read the [contribution policy](CONTRIBUTING.md) before submitting a pull request.
