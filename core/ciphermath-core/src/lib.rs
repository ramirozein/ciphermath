#![forbid(unsafe_code)]
pub mod catalog;
mod operations;
#[cfg(all(feature = "utilities", feature = "media"))]
pub mod settings;
pub use operations::ToolResult;
#[cfg(feature = "utilities")]
pub use operations::hexadecimal;

#[cfg(feature = "utilities")]
mod base64_files;
#[cfg(feature = "media")]
mod conversion;
#[cfg(feature = "development")]
mod cron;
#[cfg(feature = "utilities")]
mod encoding;
#[cfg(feature = "privacy")]
mod encrypted_files;
#[cfg(feature = "documents")]
mod file_inspector;
#[cfg(feature = "utilities")]
mod hashes;
#[cfg(feature = "utilities")]
mod identifiers;
#[cfg(feature = "media")]
pub mod image;
#[cfg(feature = "utilities")]
mod jwt;
#[cfg(feature = "media")]
mod messages;
#[cfg(feature = "documents")]
mod metadata;
#[cfg(any(feature = "privacy", feature = "signatures"))]
mod passphrase;
#[cfg(feature = "privacy")]
mod passwords;
#[cfg(feature = "media")]
mod qr;
#[cfg(feature = "development")]
mod regex;
#[cfg(feature = "signatures")]
mod signatures;
#[cfg(feature = "media")]
mod steganography;
#[cfg(feature = "strength")]
mod strength;

#[cfg(feature = "utilities")]
pub use base64_files::MAX_DECODE_INPUT_BYTES as MAX_BASE64_DECODE_INPUT_BYTES;
#[cfg(feature = "privacy")]
pub use encrypted_files::{
    ALGORITHMS as ENCRYPTION_ALGORITHMS, Algorithm as EncryptionAlgorithm, MAX_ENCRYPTED_BYTES,
};
#[cfg(feature = "utilities")]
pub use hashes::{ALGORITHMS as HASH_ALGORITHMS, Algorithm as HashAlgorithm};
#[cfg(feature = "privacy")]
pub use passwords::{
    DEFAULT_LENGTH as PASSWORD_DEFAULT_LENGTH, GROUPS as PASSWORD_GROUPS, Group as PasswordGroup,
    MAX_LENGTH as PASSWORD_MAX_LENGTH, MIN_LENGTH as PASSWORD_MIN_LENGTH,
};

pub const FILE_LIMIT_MIB: usize = 25;
pub const MAX_CONTENT_BYTES: usize = FILE_LIMIT_MIB * 1024 * 1024;
pub const MIN_PASSPHRASE_LENGTH: usize = 15;
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct ToolError {
    pub code: &'static str,
    pub message: &'static str,
}
impl ToolError {
    pub const FAILED: Self =
        Self::invalid("TOOL_PROCESSING_FAILED", "Could not process this input.");
    pub const TIMEOUT: Self =
        Self::invalid("TOOL_PROCESSING_TIMEOUT", "Tool processing timed out.");
    pub const TOO_LARGE: Self = Self::invalid(
        "UPLOAD_TOO_LARGE",
        "The input exceeds the configured size limit.",
    );
    pub const INVALID_OPTIONS: Self = Self::invalid(
        "TOOL_INVALID_OPTIONS",
        "The submitted options are missing, invalid or unsupported.",
    );
    const fn invalid(code: &'static str, message: &'static str) -> Self {
        Self { code, message }
    }
}

fn parse<T: serde::de::DeserializeOwned>(options: &str) -> Result<T, ToolError> {
    serde_json::from_str(options).map_err(|_| ToolError::INVALID_OPTIONS)
}

pub fn execute(tool: &str, options: &str, content: Vec<u8>) -> Result<ToolResult, ToolError> {
    if tool == "directory" && content.is_empty() && options.len() <= 2048 {
        return Ok(ToolResult::Data(serde_json::json!(catalog::directory(
            parse(options).unwrap_or_default()
        ))));
    }
    let limit = match tool {
        #[cfg(feature = "media")]
        "image-info" | "converter" | "qr" | "steganography" => image::MAX_UPLOAD_BYTES,
        #[cfg(feature = "utilities")]
        "base64" => base64_files::MAX_DECODE_INPUT_BYTES,
        #[cfg(feature = "privacy")]
        "file-encryption" => encrypted_files::MAX_ENCRYPTED_BYTES,
        "metadata" | "file-inspector" | "hash" | "signatures" => MAX_CONTENT_BYTES,
        _ => 0,
    };
    let option_limit = match tool {
        "encoding" | "regex" => 6 * 1024 * 1024 + 1024,
        "jwt" => 128 * 1024,
        _ => 16 * 1024,
    };
    if content.len() > limit || options.len() > option_limit {
        return Err(ToolError::TOO_LARGE);
    }
    match tool {
        #[cfg(feature = "media")]
        "image-info" => {
            let image = messages::decode(&content)?;
            Ok(ToolResult::Data(
                serde_json::json!({"width":image.width(),"height":image.height()}),
            ))
        }
        #[cfg(feature = "media")]
        "converter" => conversion::convert(parse(options)?, content),
        #[cfg(feature = "media")]
        "qr" => qr::transform(parse(options)?, content),
        #[cfg(feature = "media")]
        "steganography" => steganography::transform(parse(options)?, content),
        #[cfg(feature = "documents")]
        "metadata" => metadata::transform(parse(options)?, content),
        #[cfg(feature = "documents")]
        "file-inspector" => file_inspector::inspect(parse(options)?, content).map(ToolResult::Data),
        #[cfg(feature = "utilities")]
        "base64" => {
            let (info, bytes, mime) = base64_files::convert(parse(options)?, content)?;
            Ok(ToolResult::File(serde_json::json!(info), bytes, mime))
        }
        #[cfg(feature = "utilities")]
        "hash" => Ok(ToolResult::Data(serde_json::json!(hashes::calculate(
            parse(options)?,
            content
        )?))),
        #[cfg(feature = "utilities")]
        "encoding" => encoding::convert(parse(options)?).map(ToolResult::Data),
        #[cfg(feature = "utilities")]
        "identifiers" => identifiers::generate(parse(options)?).map(ToolResult::Data),
        #[cfg(feature = "utilities")]
        "jwt" => jwt::decode(parse(options)?).map(ToolResult::Data),
        #[cfg(feature = "privacy")]
        "file-encryption" => {
            let (info, bytes) = encrypted_files::transform(parse(options)?, content)?;
            Ok(ToolResult::File(
                serde_json::json!(info),
                bytes,
                "application/octet-stream",
            ))
        }
        #[cfg(feature = "privacy")]
        "password-generator" => Ok(ToolResult::Data(
            serde_json::json!({"password":passwords::generate(parse(options)?)?}),
        )),
        #[cfg(feature = "development")]
        "cron" => cron::preview(parse(options)?).map(ToolResult::Data),
        #[cfg(feature = "development")]
        "regex" => regex::evaluate(parse(options)?).map(ToolResult::Data),
        #[cfg(feature = "signatures")]
        "signatures" => signatures::transform(parse(options)?, content),
        #[cfg(feature = "strength")]
        "password-strength" => strength::analyze(parse(options)?).map(ToolResult::Data),
        _ => Err(ToolError::INVALID_OPTIONS),
    }
}
