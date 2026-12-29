use super::{jpeg::JpegCodec, png::PngCodec, webp::WebPCodec};
use crate::image::{
    CompressionOptions, Image, ImageError, ImageFormat, ImageLimits, ProcessingLimits,
};

pub trait ImageEncoder: Send + Sync {
    fn encode_image(
        &self,
        image: &Image,
        options: CompressionOptions,
    ) -> Result<Vec<u8>, ImageError>;
}

pub struct SupportedImageEncoder {
    png: PngCodec,
    jpeg: JpegCodec,
    webp: WebPCodec,
}

impl SupportedImageEncoder {
    pub fn new(image_limits: ImageLimits, processing_limits: ProcessingLimits) -> Self {
        Self {
            png: PngCodec::new(image_limits, processing_limits),
            jpeg: JpegCodec::new(
                processing_limits.max_output_bytes,
                processing_limits.max_pixels,
                image_limits.max_dimension as usize,
            ),
            webp: WebPCodec::new(image_limits, processing_limits),
        }
    }
}

impl ImageEncoder for SupportedImageEncoder {
    fn encode_image(
        &self,
        image: &Image,
        options: CompressionOptions,
    ) -> Result<Vec<u8>, ImageError> {
        match options.format() {
            ImageFormat::Png => self.png.encode_image(image, options),
            ImageFormat::Jpeg => self.jpeg.encode_image(image, options),
            ImageFormat::WebP => self.webp.encode_image(image, options),
        }
    }
}
