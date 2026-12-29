use super::{
    messages::{self, Protection},
    operations::ToolResult,
};
use crate::{
    ToolError,
    image::{Image, ImageLimits, PixelFormat, ProcessingLimits},
};
use serde::Deserialize;
use serde_json::json;
use zeroize::Zeroizing;

const SIGNATURE: &[u8; 8] = b"CIPHSTEG";
const MISSING: ToolError = ToolError::invalid(
    "MESSAGE_NOT_FOUND",
    "No intact Ciphermath message was found in this PNG.",
);
const MAX_MESSAGE: usize = 8192;
const HEADER_SIZE: usize = 4 + messages::OVERHEAD;

#[derive(Deserialize)]
#[serde(tag = "mode", rename_all = "lowercase")]
pub(crate) enum Options {
    Capacity {
        width: u32,
        height: u32,
    },
    Hide {
        message: Zeroizing<String>,
        protection: Protection,
    },
    Extract {
        passphrase: Zeroizing<String>,
    },
}

pub(crate) fn transform(options: Options, content: Vec<u8>) -> Result<ToolResult, ToolError> {
    let decode = || {
        messages::decode(&content)?
            .to_rgba8(32 * 1024 * 1024)
            .map_err(|_| ToolError::FAILED)
    };
    match options {
        Options::Capacity { width, height } => {
            if !content.is_empty() {
                return Err(ToolError::INVALID_OPTIONS);
            }
            Ok(ToolResult::Data(
                json!({"capacity":capacity(width,height)?}),
            ))
        }
        Options::Hide {
            message,
            protection,
        } => {
            let image = decode()?;
            let capacity = capacity(image.width(), image.height())?;
            if message.is_empty() || message.len() > capacity {
                return Err(ToolError::invalid(
                    "MESSAGE_SIZE",
                    "Enter a message that fits this image.",
                ));
            }
            let data = protection.seal(message.as_bytes().to_vec(), SIGNATURE)?;
            let mut pixels = image.pixels().to_vec();
            let bytes = (data.len() as u32)
                .to_be_bytes()
                .into_iter()
                .chain(data.iter().copied());
            for (i, byte) in bytes.enumerate() {
                for bit in 0..8 {
                    let n = i * 8 + bit;
                    let pixel = &mut pixels[n / 3 * 4 + n % 3];
                    *pixel = (*pixel & 0xfe) | ((byte >> (7 - bit)) & 1);
                }
            }
            let output = Image::new(
                image.width(),
                image.height(),
                PixelFormat::Rgba8,
                pixels,
                32 * 1024 * 1024,
            )
            .map_err(|_| ToolError::FAILED)?;
            let png = messages::png(&output)?;
            if extract(&messages::decode(&png)?)? != data {
                return Err(ToolError::FAILED);
            }
            Ok(ToolResult::File(
                json!({"filename":"hidden.png","capacity":capacity}),
                png,
                "image/png",
            ))
        }
        Options::Extract { passphrase } => {
            if !content.starts_with(b"\x89PNG\r\n\x1a\n") {
                return Err(MISSING);
            }
            let text = messages::open(extract(&decode()?)?, &passphrase, SIGNATURE)?;
            Ok(ToolResult::Data(json!({"text":text})))
        }
    }
}

fn capacity(width: u32, height: u32) -> Result<usize, ToolError> {
    let pixels = u64::from(width) * u64::from(height);
    if pixels == 0
        || pixels > ProcessingLimits::default().max_pixels as u64
        || width.max(height) > ImageLimits::default().max_dimension
    {
        return Err(ToolError::INVALID_OPTIONS);
    }
    Ok((pixels as usize * 3 / 8)
        .saturating_sub(HEADER_SIZE)
        .min(MAX_MESSAGE))
}

fn extract(image: &Image) -> Result<Vec<u8>, ToolError> {
    let mut bits = image
        .pixels()
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|p| &p[..3]);
    let mut byte = || {
        (0..8).try_fold(0u8, |v, _| {
            bits.next().map(|b| (v << 1) | (b & 1)).ok_or(MISSING)
        })
    };
    let len = u32::from_be_bytes([byte()?, byte()?, byte()?, byte()?]) as usize;
    if !(messages::OVERHEAD..=MAX_MESSAGE + messages::OVERHEAD).contains(&len) {
        return Err(MISSING);
    }
    let data = (0..len).map(|_| byte()).collect::<Result<Vec<_>, _>>()?;
    if !data.starts_with(SIGNATURE) {
        return Err(MISSING);
    }
    Ok(data)
}
