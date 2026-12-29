use crate::MAX_CONTENT_BYTES;
use base64::{
    Engine, alphabet,
    engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig, general_purpose::STANDARD},
};
use serde::{Deserialize, Serialize};

use crate::ToolError;

use super::operations::file_name;

const MAX_ENCODED_BYTES: usize = MAX_CONTENT_BYTES.div_ceil(3) * 4;
pub const MAX_DECODE_INPUT_BYTES: usize = MAX_ENCODED_BYTES + 2 * MAX_ENCODED_BYTES.div_ceil(76);
const MAX_PREVIEW_BYTES: usize = 64 * 1024;
const DECODER: GeneralPurpose = GeneralPurpose::new(
    &alphabet::STANDARD,
    GeneralPurposeConfig::new()
        .with_decode_padding_mode(DecodePaddingMode::RequireNone)
        .with_decode_allow_trailing_bits(true),
);

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Mode {
    Encode,
    Decode,
}

#[derive(Deserialize)]
pub(crate) struct Options {
    mode: Mode,
    filename: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct Metadata {
    filename: String,
    text: Option<String>,
}

pub(crate) fn convert(
    options: Options,
    mut content: Vec<u8>,
) -> Result<(Metadata, Vec<u8>, &'static str), ToolError> {
    let name = options
        .filename
        .as_deref()
        .map(file_name)
        .unwrap_or_default();
    match options.mode {
        Mode::Encode => {
            if content.len() > MAX_CONTENT_BYTES {
                return Err(ToolError::TOO_LARGE);
            }
            let encoded = STANDARD.encode(content);
            let text = (encoded.len() <= MAX_PREVIEW_BYTES).then(|| encoded.clone());
            let stem = if name.is_empty() { "encoded" } else { name };
            let filename = format!("{stem}.base64");
            Ok((
                Metadata { filename, text },
                encoded.into_bytes(),
                "text/plain; charset=utf-8",
            ))
        }
        Mode::Decode => {
            if options.filename.is_some() && content.starts_with(b"\xef\xbb\xbf") {
                content.drain(..3);
            }
            content.retain(|byte| !matches!(byte, b' ' | b'\t' | b'\n' | b'\r' | 0x0c));
            if content.len().is_multiple_of(4) && content.last() == Some(&b'=') {
                content.pop();
                if content.last() == Some(&b'=') {
                    content.pop();
                }
            }
            if content.len() > MAX_ENCODED_BYTES {
                return Err(ToolError::TOO_LARGE);
            }
            let decoded = DECODER.decode(content).map_err(|_| {
                ToolError::invalid(
                    "BASE64_INVALID_INPUT",
                    "Enter valid Base64 using the standard alphabet.",
                )
            })?;
            if decoded.len() > MAX_CONTENT_BYTES {
                return Err(ToolError::TOO_LARGE);
            }
            let text = (decoded.len() <= MAX_PREVIEW_BYTES)
                .then(|| std::str::from_utf8(&decoded).ok().map(str::to_owned))
                .flatten();
            let stem = name
                .rsplit_once('.')
                .filter(|(_, suffix)| {
                    suffix.eq_ignore_ascii_case("base64") || suffix.eq_ignore_ascii_case("b64")
                })
                .map(|(stem, _)| file_name(stem))
                .filter(|stem| !stem.is_empty());
            let filename = stem
                .unwrap_or(if text.is_some() {
                    "decoded.txt"
                } else {
                    "decoded.bin"
                })
                .to_owned();
            Ok((
                Metadata { filename, text },
                decoded,
                "application/octet-stream",
            ))
        }
    }
}
