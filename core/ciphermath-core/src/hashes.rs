use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256, Sha384, Sha512};

use crate::ToolError;

use super::operations::hexadecimal;
use super::operations::trim_text;

#[derive(Deserialize, Serialize)]
pub enum Algorithm {
    #[serde(rename = "SHA-256")]
    Sha256,
    #[serde(rename = "SHA-384")]
    Sha384,
    #[serde(rename = "SHA-512")]
    Sha512,
}

pub const ALGORITHMS: [Algorithm; 3] = [Algorithm::Sha256, Algorithm::Sha384, Algorithm::Sha512];

#[derive(Deserialize)]
#[serde(tag = "mode", rename_all = "lowercase")]
pub(crate) enum Options {
    Generate {
        algorithm: Algorithm,
    },
    Verify {
        algorithm: Algorithm,
        expected: String,
    },
}

#[derive(Serialize)]
pub(crate) struct Hash {
    digest: String,
    #[serde(rename = "match", skip_serializing_if = "Option::is_none")]
    matches: Option<bool>,
}

pub(crate) fn calculate(options: Options, content: Vec<u8>) -> Result<Hash, ToolError> {
    let (algorithm, expected) = match options {
        Options::Generate { algorithm } => (algorithm, None),
        Options::Verify {
            algorithm,
            expected,
        } => (algorithm, Some(expected)),
    };
    let expected = expected.as_deref().map(trim_text);
    if let Some(expected) = expected {
        let length = match algorithm {
            Algorithm::Sha256 => 64,
            Algorithm::Sha384 => 96,
            Algorithm::Sha512 => 128,
        };
        if expected.len() != length || !expected.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(ToolError::invalid(
                "HASH_INVALID_REFERENCE",
                "Enter a valid hexadecimal hash for the selected algorithm.",
            ));
        }
    }
    let digest = match algorithm {
        Algorithm::Sha256 => hexadecimal(&Sha256::digest(content)),
        Algorithm::Sha384 => hexadecimal(&Sha384::digest(content)),
        Algorithm::Sha512 => hexadecimal(&Sha512::digest(content)),
    };
    let matches = expected.map(|expected| expected.eq_ignore_ascii_case(&digest));
    Ok(Hash { digest, matches })
}
