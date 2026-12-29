use super::operations::hexadecimal;
use crate::ToolError;
use base64::{
    Engine,
    engine::general_purpose::{STANDARD, STANDARD_NO_PAD},
};
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};
use serde::Deserialize;
use serde_json::{Value, json};

const COMPONENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'!')
    .remove(b'~')
    .remove(b'*')
    .remove(b'\'')
    .remove(b'(')
    .remove(b')');
const INVALID: ToolError = ToolError::invalid(
    "INVALID_ENCODING",
    "Check the encoding and make sure the decoded bytes are UTF-8 text.",
);

#[derive(Deserialize)]
enum Format {
    Base64,
    Hex,
    #[serde(rename = "URL")]
    Url,
}
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Mode {
    Encode,
    Decode,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Input {
    format: Format,
    mode: Mode,
    text: String,
}

pub(crate) fn convert(Input { format, mode, text }: Input) -> Result<Value, ToolError> {
    if text.is_empty() || text.len() > 1_048_576 {
        return Err(ToolError::invalid(
            "TEXT_SIZE",
            "Use 1 byte to 1 MiB of UTF-8 text.",
        ));
    }
    let result = match (mode, format) {
        (Mode::Encode, Format::Base64) => STANDARD.encode(text),
        (Mode::Encode, Format::Url) => utf8_percent_encode(&text, COMPONENT).to_string(),
        (Mode::Encode, Format::Hex) => hexadecimal(text.as_bytes()),
        (Mode::Decode, Format::Url) => {
            if text.match_indices('%').any(|(at, _)| {
                !text
                    .as_bytes()
                    .get(at + 1..at + 3)
                    .is_some_and(|pair| pair.iter().all(u8::is_ascii_hexdigit))
            }) {
                return Err(INVALID);
            }
            percent_decode_str(&text)
                .decode_utf8()
                .map_err(|_| INVALID)?
                .into_owned()
        }
        (Mode::Decode, format) => {
            let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
            let bytes = if matches!(format, Format::Hex) {
                if !compact.len().is_multiple_of(2)
                    || !compact.bytes().all(|b| b.is_ascii_hexdigit())
                {
                    return Err(INVALID);
                }
                (0..compact.len())
                    .step_by(2)
                    .map(|at| u8::from_str_radix(&compact[at..at + 2], 16).map_err(|_| INVALID))
                    .collect::<Result<Vec<_>, _>>()?
            } else {
                let engine = if compact.ends_with('=') {
                    STANDARD
                } else {
                    STANDARD_NO_PAD
                };
                engine.decode(compact).map_err(|_| INVALID)?
            };
            String::from_utf8(bytes).map_err(|_| INVALID)?
        }
    };
    Ok(json!({"result":result}))
}
