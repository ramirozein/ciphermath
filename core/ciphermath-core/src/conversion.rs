use crate::{ToolError, ToolResult, image::*};
use serde::Deserialize;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Options {
    format: String,
    lossy: bool,
    quality: Option<String>,
    sampling: Option<String>,
}
pub(crate) fn convert(options: Options, file: Vec<u8>) -> Result<ToolResult, ToolError> {
    let request = CompressionRequest {
        file,
        mode: if options.lossy {
            CompressionMode::Lossy
        } else {
            CompressionMode::Lossless
        },
        format: ImageFormat::from_name(&options.format),
        quality: options.quality,
        sampling: options.sampling,
    };
    let result = ImageCompressor::new(ImageLimits::default(), ProcessingLimits::default())
        .compress(request)?;
    Ok(ToolResult::File(
        serde_json::Value::Null,
        result.bytes,
        result.format.mime_type(),
    ))
}
impl From<ImageError> for ToolError {
    fn from(error: ImageError) -> Self {
        match error {
            ImageError::InvalidCompressionOptions => Self::invalid(
                "IMAGE_INVALID_COMPRESSION_OPTIONS",
                "The requested image processing options are invalid or unsupported.",
            ),
            ImageError::InvalidDimensions => Self::invalid(
                "IMAGE_INVALID_DIMENSIONS",
                "Image width and height must be greater than zero.",
            ),
            ImageError::InvalidBufferSize => Self::invalid(
                "IMAGE_INVALID_BUFFER_SIZE",
                "The pixel buffer size does not match the image dimensions and pixel format.",
            ),
            ImageError::DimensionOverflow => Self::invalid(
                "IMAGE_DIMENSION_OVERFLOW",
                "The image dimensions and pixel format exceed the supported buffer size.",
            ),
            ImageError::ResourceLimitExceeded => Self::invalid(
                "IMAGE_RESOURCE_LIMIT_EXCEEDED",
                "The image exceeds the configured processing limits.",
            ),
            ImageError::UnsupportedMediaType => Self::invalid(
                "IMAGE_UNSUPPORTED_MEDIA_TYPE",
                "The provided image format is not supported.",
            ),
            ImageError::InvalidImage | ImageError::InvalidTransparentColor => Self::invalid(
                "IMAGE_INVALID_IMAGE",
                "The image is malformed, truncated, or has an invalid checksum.",
            ),
            ImageError::UnsupportedFeature => Self::invalid(
                "IMAGE_UNSUPPORTED_FEATURE",
                "The image uses an unsupported feature.",
            ),
            ImageError::VerificationFailed => Self::invalid(
                "IMAGE_VERIFICATION_FAILED",
                "The image could not be processed.",
            ),
            ImageError::EncodingFailed => {
                Self::invalid("IMAGE_ENCODING_FAILED", "The image could not be processed.")
            }
        }
    }
}
