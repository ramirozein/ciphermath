use std::sync::Arc;

use super::{
    ChromaSampling, CompressionMode, CompressionOptions, CompressionQuality, ImageDecoder,
    ImageEncoder, ImageError, ImageFormat, ImageLimits, ProcessingLimits, SupportedImageDecoder,
    SupportedImageEncoder,
};

/// Input to image compression, independent of HTTP and multipart extraction.
#[derive(Debug)]
pub struct CompressionRequest {
    pub file: Vec<u8>,
    pub mode: CompressionMode,
    pub format: Option<ImageFormat>,
    pub quality: Option<String>,
    pub sampling: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct CompressedImage {
    pub bytes: Vec<u8>,
    pub format: ImageFormat,
}

pub struct ImageCompressor {
    decoder: Arc<dyn ImageDecoder>,
    encoder: Arc<dyn ImageEncoder>,
    image_limits: ImageLimits,
    processing_limits: ProcessingLimits,
}

impl ImageCompressor {
    pub fn new(image_limits: ImageLimits, processing_limits: ProcessingLimits) -> Self {
        Self::with_codecs(
            Arc::new(SupportedImageDecoder::new(image_limits, processing_limits)),
            Arc::new(SupportedImageEncoder::new(image_limits, processing_limits)),
            image_limits,
            processing_limits,
        )
    }

    pub fn with_codecs(
        decoder: Arc<dyn ImageDecoder>,
        encoder: Arc<dyn ImageEncoder>,
        image_limits: ImageLimits,
        processing_limits: ProcessingLimits,
    ) -> Self {
        Self {
            decoder,
            encoder,
            image_limits,
            processing_limits,
        }
    }

    pub fn compress(&self, request: CompressionRequest) -> Result<CompressedImage, ImageError> {
        let options = request.options()?;
        if request.file.is_empty() {
            return Err(ImageError::InvalidImage);
        }
        if request.file.len() > self.image_limits.max_input_bytes {
            return Err(ImageError::ResourceLimitExceeded);
        }
        let bytes = process_image(
            &request.file,
            self.decoder.as_ref(),
            self.encoder.as_ref(),
            options,
            self.image_limits,
            self.processing_limits,
        )?;
        Ok(CompressedImage {
            bytes,
            format: options.format(),
        })
    }
}

impl CompressionRequest {
    fn options(&self) -> Result<CompressionOptions, ImageError> {
        use ImageError::InvalidCompressionOptions;

        let format = self.format.ok_or(InvalidCompressionOptions)?;
        match (self.mode, format) {
            (CompressionMode::Lossless, _) if self.quality.is_some() || self.sampling.is_some() => {
                Err(InvalidCompressionOptions)
            }
            (CompressionMode::Lossless, ImageFormat::Png) => Ok(CompressionOptions::Png),
            (CompressionMode::Lossless, ImageFormat::WebP) => Ok(CompressionOptions::WebPLossless),
            (CompressionMode::Lossy, ImageFormat::Jpeg) => {
                let sampling = match self.sampling.as_deref() {
                    None | Some("444") => ChromaSampling::Yuv444,
                    Some("420") => ChromaSampling::Yuv420,
                    _ => return Err(InvalidCompressionOptions),
                };
                Ok(CompressionOptions::jpeg(
                    self.quality_or(CompressionQuality::DEFAULT_JPEG)?,
                    sampling,
                ))
            }
            (CompressionMode::Lossy, ImageFormat::WebP) if self.sampling.is_none() => Ok(
                CompressionOptions::webp(self.quality_or(CompressionQuality::DEFAULT_WEBP)?),
            ),
            _ => Err(InvalidCompressionOptions),
        }
    }

    fn quality_or(&self, default: CompressionQuality) -> Result<CompressionQuality, ImageError> {
        let Some(value) = &self.quality else {
            return Ok(default);
        };
        if !value.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(ImageError::InvalidCompressionOptions);
        }
        let quality = value
            .parse()
            .map_err(|_| ImageError::InvalidCompressionOptions)?;
        CompressionQuality::new(quality)
    }
}

pub fn process_image(
    data: &[u8],
    decoder: &dyn ImageDecoder,
    encoder: &dyn ImageEncoder,
    options: CompressionOptions,
    image_limits: ImageLimits,
    processing_limits: ProcessingLimits,
) -> Result<Vec<u8>, ImageError> {
    let image = decoder.decode(data)?;
    let pixel_count = u64::from(image.width()) * u64::from(image.height());
    if pixel_count > processing_limits.max_pixels as u64 {
        return Err(ImageError::ResourceLimitExceeded);
    }
    let normalized = match options.format() {
        ImageFormat::Png => image,
        ImageFormat::Jpeg => image.to_rgb8_on_white(image_limits.max_decoded_bytes)?,
        ImageFormat::WebP => image.to_rgba8(image_limits.max_decoded_bytes)?,
    };
    let encoded = encoder.encode_image(&normalized, options)?;
    if encoded.is_empty() || encoded.len() > processing_limits.max_output_bytes {
        return Err(ImageError::ResourceLimitExceeded);
    }
    let verified = decoder
        .decode_output(&encoded)
        .map_err(|_| ImageError::VerificationFailed)?;
    if normalized.width() != verified.width() || normalized.height() != verified.height() {
        return Err(ImageError::VerificationFailed);
    }
    if matches!(
        options,
        CompressionOptions::Png | CompressionOptions::WebPLossless
    ) && !normalized.rgba_samples().eq(verified.rgba_samples())
    {
        return Err(ImageError::VerificationFailed);
    }
    Ok(encoded)
}
