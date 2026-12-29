use super::encrypted_files::{self, Algorithm};
use crate::{
    ToolError,
    image::{Image, ImageDecoder, ImageLimits, PngCodec, ProcessingLimits, SupportedImageDecoder},
};
use serde::Deserialize;
use zeroize::Zeroizing;

pub(super) const OVERHEAD: usize = encrypted_files::AES_OVERHEAD;

#[derive(Deserialize)]
pub(super) struct Protection {
    passphrase: Zeroizing<String>,
    confirmation: Zeroizing<String>,
}

impl Protection {
    pub(super) fn seal(self, data: Vec<u8>, signature: &[u8; 8]) -> Result<Vec<u8>, ToolError> {
        crate::passphrase::validate_new_passphrase(&self.passphrase, &self.confirmation)?;
        encrypted_files::encrypt(data, Algorithm::Aes256Gcm, &self.passphrase, signature)
    }
}

pub(super) fn open(
    data: Vec<u8>,
    passphrase: &str,
    signature: &[u8; 8],
) -> Result<String, ToolError> {
    crate::passphrase::validate_passphrase(passphrase)?;
    let invalid = ToolError::invalid(
        "INVALID_MESSAGE",
        "Invalid encrypted message or unsupported version.",
    );
    if data.len() < OVERHEAD || !data.starts_with(signature) || data[8..10] != [1, 1] {
        return Err(invalid);
    }
    let (_, bytes) = encrypted_files::decrypt(data, passphrase, signature).map_err(|_| {
        ToolError::invalid(
            "MESSAGE_AUTHENTICATION_FAILED",
            "Incorrect passphrase or altered message.",
        )
    })?;
    String::from_utf8(bytes).map_err(|_| invalid)
}

pub(super) fn decode(data: &[u8]) -> Result<Image, ToolError> {
    SupportedImageDecoder::new(ImageLimits::default(), ProcessingLimits::default())
        .decode(data)
        .map_err(|_| {
            ToolError::invalid(
                "INVALID_IMAGE",
                "Choose a supported JPEG, PNG or WebP within the image limits.",
            )
        })
}

pub(super) fn png(image: &Image) -> Result<Vec<u8>, ToolError> {
    PngCodec::default().encode(image).map_err(|_| {
        ToolError::invalid(
            "PNG_TOO_LARGE",
            "Could not encode this image within the PNG size limit.",
        )
    })
}
