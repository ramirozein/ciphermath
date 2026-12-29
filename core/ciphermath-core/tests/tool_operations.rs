use base64::{Engine, engine::general_purpose::STANDARD};
use ciphermath_core::{ToolResult, execute};
use serde_json::json;

#[test]
fn encrypted_files_open_existing_version_one_files() {
    for (algorithm, fixture) in [
        (
            "AES-256-GCM",
            "Q0lQSEZJTEUBAQABAgMEBQYHCAkKCwwNDg8QERITFBUWFxgZGhtPQKtHRrrzZikFKC5fPALZAt8v2lk=",
        ),
        (
            "XChaCha20-Poly1305",
            "Q0lQSEZJTEUBAgABAgMEBQYHCAkKCwwNDg8QERITFBUWFxgZGhscHR4fICEiIyQlJicDLW8i9Emt1KrYkcIOjUcS/9siXw4=",
        ),
    ] {
        // The v1 fixtures came from OpenSSL-backed AES-GCM and libsodium, respectively.
        let content = STANDARD.decode(fixture).unwrap();
        let options = json!({
            "mode": "decrypt",
            "passphrase": " Café y nubes 漢字 🔑 ",
            "filename": "old.bin.CIPHERMATH",
        });
        let result = execute("file-encryption", &options.to_string(), content).unwrap();
        let ToolResult::File(metadata, bytes, mime) = result else {
            panic!("expected a decrypted file");
        };
        assert_eq!(
            metadata,
            json!({ "algorithm": algorithm, "filename": "old.bin" })
        );
        assert_eq!(bytes, [0, 255, 128, 7, 16]);
        assert_eq!(mime, "application/octet-stream");
    }
}
