use super::{
    messages::{self, Protection},
    operations::ToolResult,
};
use crate::{
    ToolError,
    image::{Image, PixelFormat},
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::Deserialize;
use serde_json::json;
use zeroize::Zeroizing;

const SIGNATURE: &[u8; 8] = b"CIPHR-QR";
const PREFIX: &str = "ciphermath:qr:1:";
const TOO_LONG: ToolError = ToolError::invalid(
    "QR_TOO_LONG",
    "This message is too long for a QR code. Shorten it and try again.",
);

#[derive(Deserialize)]
#[serde(tag = "mode", rename_all = "lowercase")]
pub(crate) enum Options {
    Generate { protection: Option<Protection> },
    Read,
    Decrypt { passphrase: Zeroizing<String> },
}

pub(crate) fn transform(options: Options, content: Vec<u8>) -> Result<ToolResult, ToolError> {
    match options {
        Options::Generate { protection } => {
            if content.len() > 2953 {
                return Err(TOO_LONG);
            }
            if content.is_empty() || std::str::from_utf8(&content).is_err() {
                return Err(ToolError::invalid("QR_TEXT", "Enter UTF-8 text or a URL."));
            }
            let data = if let Some(key) = protection {
                format!(
                    "{PREFIX}{}",
                    URL_SAFE_NO_PAD.encode(key.seal(content, SIGNATURE)?)
                )
                .into_bytes()
            } else {
                content
            };
            let code = qrcode::QrCode::new(&data).map_err(|_| TOO_LONG)?;
            let width = code.width();
            let side = (width + 8) * 8;
            let mut pixels = vec![255; side * side];
            for y in 0..width {
                for x in 0..width {
                    if code[(x, y)] == qrcode::Color::Dark {
                        for row in (y + 4) * 8..(y + 5) * 8 {
                            let left = row * side + (x + 4) * 8;
                            pixels[left..left + 8].fill(0);
                        }
                    }
                }
            }
            let image = Image::new(
                side as u32,
                side as u32,
                PixelFormat::Gray8,
                pixels,
                side * side,
            )
            .map_err(|_| ToolError::FAILED)?;
            Ok(ToolResult::File(
                json!({"filename":"qr.png"}),
                messages::png(&image)?,
                "image/png",
            ))
        }
        Options::Read => {
            let image = messages::decode(&content)?
                .to_rgb8_on_white(32 * 1024 * 1024)
                .map_err(|_| ToolError::FAILED)?;
            let w = image.width() as usize;
            let h = image.height() as usize;
            let unreadable = ToolError::invalid(
                "QR_NOT_FOUND",
                "No readable QR code found. Try a sharper, tightly cropped image.",
            );
            if w < 21 || h < 21 {
                return Err(unreadable);
            }
            let mut grey = rqrr::PreparedImage::prepare_from_greyscale(w, h, |x, y| {
                let start = (y * w + x) * 3;
                let rgb = &image.pixels()[start..start + 3];
                ((77 * rgb[0] as u16 + 150 * rgb[1] as u16 + 29 * rgb[2] as u16) >> 8) as u8
            });
            let (_, text) = grey
                .detect_grids()
                .iter()
                .find_map(|grid| grid.decode().ok())
                .ok_or(unreadable)?;
            let encrypted = envelope(&text).is_some();
            Ok(ToolResult::Data(json!({"text":text,"encrypted":encrypted})))
        }
        Options::Decrypt { passphrase } => {
            let bytes = std::str::from_utf8(&content)
                .ok()
                .and_then(envelope)
                .ok_or(ToolError::invalid(
                    "QR_INVALID",
                    "Invalid encrypted QR code.",
                ))?;
            let text = messages::open(bytes, &passphrase, SIGNATURE)?;
            Ok(ToolResult::Data(json!({"text":text,"encrypted":false})))
        }
    }
}

fn envelope(text: &str) -> Option<Vec<u8>> {
    if text.len() > 2953 {
        return None;
    }
    let data = URL_SAFE_NO_PAD.decode(text.strip_prefix(PREFIX)?).ok()?;
    data.starts_with(SIGNATURE).then_some(data)
}
