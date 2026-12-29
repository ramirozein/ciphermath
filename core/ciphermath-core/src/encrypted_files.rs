use crate::MAX_CONTENT_BYTES;
use crate::passphrase::{validate_new_passphrase, validate_passphrase};
use aes_gcm::{
    Aes256Gcm,
    aead::{AeadInOut, KeyInit},
};
use chacha20poly1305::{Tag, XChaCha20Poly1305};
use pbkdf2::pbkdf2_hmac;
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use zeroize::Zeroizing;

use crate::ToolError;

use super::operations::file_name;

const SIGNATURE: &[u8; 8] = b"CIPHFILE";
const VERSION: u8 = 1;
const SALT_START: usize = SIGNATURE.len() + 2;
const NONCE_START: usize = SALT_START + 16;
const TAG_BYTES: usize = 16;
const AES_NONCE_BYTES: usize = 12;
pub(super) const AES_OVERHEAD: usize = NONCE_START + AES_NONCE_BYTES + TAG_BYTES;
const XCHACHA_NONCE_BYTES: usize = 24;
const SUFFIX: &str = "ciphermath";
const ENCRYPTED_NAME: &str = "encrypted.ciphermath";

pub const MAX_ENCRYPTED_BYTES: usize =
    MAX_CONTENT_BYTES + NONCE_START + XCHACHA_NONCE_BYTES + TAG_BYTES;

#[derive(Clone, Copy, Deserialize, Serialize)]
pub enum Algorithm {
    #[serde(rename = "AES-256-GCM")]
    Aes256Gcm = 1,
    #[serde(rename = "XChaCha20-Poly1305")]
    XChaCha20Poly1305 = 2,
}

pub const ALGORITHMS: [Algorithm; 2] = [Algorithm::Aes256Gcm, Algorithm::XChaCha20Poly1305];

impl Algorithm {
    fn header_length(self) -> usize {
        NONCE_START
            + match self {
                Self::Aes256Gcm => AES_NONCE_BYTES,
                Self::XChaCha20Poly1305 => XCHACHA_NONCE_BYTES,
            }
    }
}

#[derive(Deserialize)]
#[serde(tag = "mode", rename_all = "lowercase")]
pub(crate) enum Options {
    Encrypt {
        algorithm: Algorithm,
        passphrase: Zeroizing<String>,
        confirmation: Zeroizing<String>,
    },
    Decrypt {
        passphrase: Zeroizing<String>,
        filename: Option<String>,
    },
}

#[derive(Serialize)]
pub(crate) struct Metadata {
    algorithm: Algorithm,
    filename: String,
}

pub(crate) fn transform(
    options: Options,
    content: Vec<u8>,
) -> Result<(Metadata, Vec<u8>), ToolError> {
    match options {
        Options::Encrypt {
            algorithm,
            passphrase,
            confirmation,
        } => {
            validate_new_passphrase(&passphrase, &confirmation)?;
            drop(confirmation);
            let encrypted = encrypt(content, algorithm, &passphrase, SIGNATURE)?;
            Ok((
                Metadata {
                    algorithm,
                    filename: ENCRYPTED_NAME.to_owned(),
                },
                encrypted,
            ))
        }
        Options::Decrypt {
            passphrase,
            filename,
        } => {
            validate_passphrase(&passphrase)?;
            let (algorithm, decrypted) = decrypt(content, &passphrase, SIGNATURE)?;
            let name = filename.as_deref().map(file_name).unwrap_or_default();
            let stem = name
                .rsplit_once('.')
                .filter(|(_, suffix)| suffix.eq_ignore_ascii_case(SUFFIX))
                .filter(|_| !name.eq_ignore_ascii_case(ENCRYPTED_NAME))
                .map(|(stem, _)| file_name(stem))
                .filter(|stem| !stem.is_empty());
            let filename = stem.unwrap_or("decrypted-file").to_owned();
            Ok((
                Metadata {
                    algorithm,
                    filename,
                },
                decrypted,
            ))
        }
    }
}

pub(super) fn encrypt(
    mut content: Vec<u8>,
    algorithm: Algorithm,
    passphrase: &str,
    signature: &[u8; 8],
) -> Result<Vec<u8>, ToolError> {
    let original_length = content.len();
    if original_length > MAX_CONTENT_BYTES {
        return Err(ToolError::TOO_LARGE);
    }

    let header_length = algorithm.header_length();
    content
        .try_reserve_exact(header_length + TAG_BYTES)
        .map_err(|_| ToolError::FAILED)?;
    content.resize(original_length + header_length + TAG_BYTES, 0);
    content.copy_within(..original_length, header_length);
    let (header, payload) = content.split_at_mut(header_length);
    header[..SIGNATURE.len()].copy_from_slice(signature);
    header[SIGNATURE.len()] = VERSION;
    header[SIGNATURE.len() + 1] = algorithm as u8;
    getrandom::fill(&mut header[SALT_START..]).map_err(|_| ToolError::FAILED)?;

    let key = derive_key(passphrase, header);
    let nonce = &header[NONCE_START..];
    let (data, tag_output) = payload.split_at_mut(original_length);
    let tag = match algorithm {
        Algorithm::Aes256Gcm => Aes256Gcm::new((&*key).into()).encrypt_inout_detached(
            nonce.try_into().map_err(|_| ToolError::FAILED)?,
            header,
            data.into(),
        ),
        Algorithm::XChaCha20Poly1305 => XChaCha20Poly1305::new((&*key).into())
            .encrypt_inout_detached(
                nonce.try_into().map_err(|_| ToolError::FAILED)?,
                header,
                data.into(),
            ),
    }
    .map_err(|_| ToolError::FAILED)?;
    tag_output.copy_from_slice(&tag);
    Ok(content)
}

pub(super) fn decrypt(
    mut content: Vec<u8>,
    passphrase: &str,
    signature: &[u8; 8],
) -> Result<(Algorithm, Vec<u8>), ToolError> {
    if content.len() < SALT_START || !content.starts_with(signature) {
        return Err(ToolError::invalid(
            "FILE_INVALID_SIGNATURE",
            "Choose a valid Ciphermath encrypted file.",
        ));
    }
    if content[SIGNATURE.len()] != VERSION {
        return Err(ToolError::invalid(
            "FILE_UNSUPPORTED_VERSION",
            "This Ciphermath file version is unsupported.",
        ));
    }
    let algorithm = match content[SIGNATURE.len() + 1] {
        1 => Algorithm::Aes256Gcm,
        2 => Algorithm::XChaCha20Poly1305,
        _ => {
            return Err(ToolError::invalid(
                "FILE_UNSUPPORTED_ALGORITHM",
                "This Ciphermath file uses an unsupported algorithm.",
            ));
        }
    };
    let header_length = algorithm.header_length();
    let data_length =
        content
            .len()
            .checked_sub(header_length + TAG_BYTES)
            .ok_or(ToolError::invalid(
                "FILE_TRUNCATED",
                "This Ciphermath file is incomplete.",
            ))?;
    if data_length > MAX_CONTENT_BYTES {
        return Err(ToolError::TOO_LARGE);
    }

    let (header, data) = content.split_at_mut(header_length);
    let (data, tag) = data.split_at_mut(data_length);
    let tag: &Tag = (&*tag).try_into().map_err(|_| ToolError::FAILED)?;
    let nonce = &header[NONCE_START..];
    let key = derive_key(passphrase, header);
    match algorithm {
        Algorithm::Aes256Gcm => Aes256Gcm::new((&*key).into()).decrypt_inout_detached(
            nonce.try_into().map_err(|_| ToolError::FAILED)?,
            header,
            data.into(),
            tag,
        ),
        Algorithm::XChaCha20Poly1305 => XChaCha20Poly1305::new((&*key).into())
            .decrypt_inout_detached(
                nonce.try_into().map_err(|_| ToolError::FAILED)?,
                header,
                data.into(),
                tag,
            ),
    }
    .map_err(|_| {
        ToolError::invalid(
            "FILE_AUTHENTICATION_FAILED",
            "The passphrase is incorrect or the file has been altered.",
        )
    })?;

    content.copy_within(header_length..header_length + data_length, 0);
    content.truncate(data_length);
    Ok((algorithm, content))
}

fn derive_key(passphrase: &str, header: &[u8]) -> Zeroizing<[u8; 32]> {
    let mut key = Zeroizing::new([0; 32]);
    pbkdf2_hmac::<Sha256>(
        passphrase.as_bytes(),
        &header[SALT_START..NONCE_START],
        600_000,
        key.as_mut(),
    );
    key
}
