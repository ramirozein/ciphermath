#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageError {
    InvalidCompressionOptions,
    InvalidDimensions,
    InvalidBufferSize,
    DimensionOverflow,
    ResourceLimitExceeded,
    UnsupportedMediaType,
    InvalidImage,
    UnsupportedFeature,
    InvalidTransparentColor,
    VerificationFailed,
    EncodingFailed,
}
