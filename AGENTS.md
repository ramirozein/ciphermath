# Ciphermath

- Write all project text in English, including UI copy, documentation, changelog entries, comments, tests, and command-line messages. Preserve language-specific datasets and compatibility fixtures.
- Keep domain rules, algorithms, validation and the tool catalog in core/ciphermath-core. Tools process data on the device. Never send inputs or results to the HTTP service.
- Use core/ciphermath-wasm for browser bindings and core/ciphermath-ffi for native bindings. Serve the generated site with Bun. Preserve the HTTP surface in API.md and existing file formats.
- Use Bun exclusively for the web package, scripts and lockfile. Astro generates public from web. Edit source assets in web/public. Reuse React components and keep UI feedback consistent with Rust validation.
- Use app/shared for Kotlin Multiplatform and Compose. Keep OS integrations in the corresponding platform source sets and host applications. Do not commit credentials, local.properties, generated assets, build output or installers.
- Read sibling code and the relevant local code and minimal-ui skills before changing application behavior. Keep tests focused on real operations across Rust, the browser and native boundaries.
- Run cargo test --workspace --locked, cargo fmt --all --check and cargo clippy --workspace --all-targets --locked. In web run bun install --frozen-lockfile, bun run build, bun run test, bun run types:check, bun run check and bun run test:browser. In app run ./gradlew :shared:jvmTest and the affected packaging tasks. See README.md for toolchains and deployment.
