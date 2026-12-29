use super::{
    operations::{ToolResult, trim_text},
    passphrase::validate_new_passphrase,
};
use crate::ToolError;
use base64::{Engine, engine::general_purpose::STANDARD};
use ring::{
    aead, pbkdf2,
    signature::{self, Ed25519KeyPair, KeyPair},
};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::num::NonZeroU32;
use zeroize::Zeroizing;

// Keep the Web Crypto v1 envelope and its DER-encoded SPKI and PKCS#8 keys.
const MARKER: &[u8] = b"CM-ED25519-V1";
const SPKI: &[u8] = b"\x30\x2a\x30\x05\x06\x03\x2b\x65\x70\x03\x21\x00";
const PKCS8: &[u8] = b"\x30\x2e\x02\x01\x00\x30\x05\x06\x03\x2b\x65\x70\x04\x22\x04\x20";
const IV: usize = MARKER.len() + 16;
const PUBLIC: usize = IV + 12;
const HEADER: usize = PUBLIC + 44;
const INVALID_KEY: ToolError = ToolError::invalid(
    "INVALID_BACKUP",
    "Check the encrypted key backup and passphrase.",
);
const INVALID_VERIFY: ToolError = ToolError::invalid(
    "INVALID_VERIFICATION",
    "Provide an Ed25519 public key and a 64-byte signature.",
);

#[derive(Deserialize)]
#[serde(untagged)]
pub(crate) enum Detached {
    Text(String),
    Binary(Vec<u8>),
}

#[derive(Deserialize)]
#[serde(tag = "mode", rename_all = "lowercase", deny_unknown_fields)]
pub(crate) enum Options {
    Generate {
        passphrase: Zeroizing<String>,
        confirmation: Zeroizing<String>,
    },
    Restore {
        passphrase: Zeroizing<String>,
    },
    Sign {
        backup: Vec<u8>,
        passphrase: Zeroizing<String>,
    },
    Verify {
        pem: String,
        signature: Detached,
    },
}

fn identity(spki: &[u8]) -> Value {
    json!({
        "pem": format!("-----BEGIN PUBLIC KEY-----\n{}\n-----END PUBLIC KEY-----", STANDARD.encode(spki)),
        "fingerprint": fingerprint(spki)
    })
}

fn fingerprint(spki: &[u8]) -> String {
    super::operations::hexadecimal(&Sha256::digest(spki))
}

fn wrapping_key(
    header: &[u8],
    passphrase: &str,
) -> Result<(aead::LessSafeKey, aead::Nonce), ToolError> {
    let mut key = Zeroizing::new([0; 32]);
    pbkdf2::derive(
        pbkdf2::PBKDF2_HMAC_SHA256,
        NonZeroU32::new(600_000).unwrap(),
        &header[MARKER.len()..IV],
        passphrase.as_bytes(),
        key.as_mut(),
    );
    let aes =
        aead::UnboundKey::new(&aead::AES_256_GCM, key.as_ref()).map_err(|_| ToolError::FAILED)?;
    let nonce = aead::Nonce::try_assume_unique_for_key(&header[IV..PUBLIC])
        .map_err(|_| ToolError::FAILED)?;
    Ok((aead::LessSafeKey::new(aes), nonce))
}

pub(crate) fn generate(passphrase: &str) -> Result<ToolResult, ToolError> {
    let mut seed = Zeroizing::new([0; 32]);
    getrandom::fill(seed.as_mut()).map_err(|_| ToolError::FAILED)?;
    let pair = Ed25519KeyPair::from_seed_unchecked(seed.as_ref()).map_err(|_| ToolError::FAILED)?;
    let mut backup = vec![0; PUBLIC];
    backup[..MARKER.len()].copy_from_slice(MARKER);
    getrandom::fill(&mut backup[MARKER.len()..]).map_err(|_| ToolError::FAILED)?;
    backup.extend_from_slice(SPKI);
    backup.extend_from_slice(pair.public_key().as_ref());
    let metadata = identity(&backup[PUBLIC..]);
    let (key, nonce) = wrapping_key(&backup, passphrase)?;
    let mut private = Zeroizing::new([0; 48]);
    private[..PKCS8.len()].copy_from_slice(PKCS8);
    private[PKCS8.len()..].copy_from_slice(seed.as_ref());
    let tag = key
        .seal_in_place_separate_tag(nonce, aead::Aad::from(&backup), private.as_mut())
        .map_err(|_| ToolError::FAILED)?;
    backup.extend_from_slice(private.as_ref());
    backup.extend_from_slice(tag.as_ref());
    Ok(ToolResult::File(
        metadata,
        backup,
        "application/octet-stream",
    ))
}

fn unlock(backup: &[u8], passphrase: &str) -> Result<Ed25519KeyPair, ToolError> {
    if backup.len() != HEADER + 48 + 16
        || !backup.starts_with(MARKER)
        || !backup[PUBLIC..].starts_with(SPKI)
        || trim_text(passphrase).is_empty()
    {
        return Err(INVALID_KEY);
    }
    let (header, encrypted) = backup.split_at(HEADER);
    let (key, nonce) = wrapping_key(header, passphrase)?;
    let mut payload = Zeroizing::new(encrypted.to_vec());
    let private = key
        .open_in_place(nonce, aead::Aad::from(header), &mut payload)
        .map_err(|_| INVALID_KEY)?;
    let seed = private.strip_prefix(PKCS8).ok_or(INVALID_KEY)?;
    Ed25519KeyPair::from_seed_and_public_key(seed, &header[PUBLIC + SPKI.len()..])
        .map_err(|_| INVALID_KEY)
}

pub(crate) fn decode(text: &str) -> Result<Vec<u8>, ToolError> {
    STANDARD
        .decode(text.split_whitespace().collect::<String>())
        .map_err(|_| INVALID_VERIFY)
}

pub(crate) fn transform(options: Options, content: Vec<u8>) -> Result<ToolResult, ToolError> {
    match options {
        Options::Generate {
            passphrase,
            confirmation,
        } => {
            if !content.is_empty() {
                return Err(ToolError::INVALID_OPTIONS);
            }
            validate_new_passphrase(&passphrase, &confirmation)?;
            generate(&passphrase)
        }
        Options::Restore { passphrase } => {
            unlock(&content, &passphrase)?;
            Ok(ToolResult::Data(identity(&content[PUBLIC..HEADER])))
        }
        Options::Sign { backup, passphrase } => {
            let pair = unlock(&backup, &passphrase)?;
            let signed = pair.sign(&content);
            Ok(ToolResult::File(
                json!({"signature":STANDARD.encode(signed.as_ref())}),
                signed.as_ref().to_vec(),
                "application/octet-stream",
            ))
        }
        Options::Verify { pem, signature } => {
            if pem.len() > 4096 {
                return Err(INVALID_VERIFY);
            }
            let text = pem.trim();
            let spki = decode(
                text.strip_prefix("-----BEGIN PUBLIC KEY-----")
                    .and_then(|t| t.strip_suffix("-----END PUBLIC KEY-----"))
                    .unwrap_or(text),
            )?;
            let raw = spki
                .strip_prefix(SPKI)
                .filter(|s| s.len() == 32)
                .ok_or(INVALID_VERIFY)?;
            let bytes = match signature {
                Detached::Text(s) => decode(&s)?,
                Detached::Binary(b) => b,
            };
            if bytes.len() != 64 {
                return Err(INVALID_VERIFY);
            }
            let valid = signature::UnparsedPublicKey::new(&signature::ED25519, raw)
                .verify(&content, &bytes)
                .is_ok();
            Ok(ToolResult::Data(
                json!({"valid":valid,"fingerprint":fingerprint(&spki)}),
            ))
        }
    }
}
