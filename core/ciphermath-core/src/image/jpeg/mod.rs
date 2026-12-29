mod decoder;
use super::output::LimitedOutput;
pub(super) use decoder::decode;

use crate::image::{
    ChromaSampling, CompressionOptions, Image, ImageEncoder, ImageError, PixelFormat,
};
use jpeg_encoder::{ChromaSubsamplingMethod, ColorType, Encoder, SamplingFactor};

#[derive(Debug, Clone, Copy)]
pub struct JpegCodec {
    max_output_bytes: usize,
    max_pixels: usize,
    max_dimension: usize,
}

impl JpegCodec {
    pub fn new(max_output_bytes: usize, max_pixels: usize, max_dimension: usize) -> Self {
        Self {
            max_output_bytes,
            max_pixels,
            max_dimension,
        }
    }
}

impl ImageEncoder for JpegCodec {
    fn encode_image(
        &self,
        image: &Image,
        options: CompressionOptions,
    ) -> Result<Vec<u8>, ImageError> {
        let CompressionOptions::Jpeg {
            quality,
            chroma_sampling,
        } = options
        else {
            return Err(ImageError::InvalidCompressionOptions);
        };
        if image.width() as usize > self.max_dimension
            || image.height() as usize > self.max_dimension
        {
            return Err(ImageError::ResourceLimitExceeded);
        }
        if image.pixel_format() != PixelFormat::Rgb8 || image.transparent_color().is_some() {
            return Err(ImageError::UnsupportedFeature);
        }
        if u64::from(image.width()) * u64::from(image.height()) > self.max_pixels as u64 {
            return Err(ImageError::ResourceLimitExceeded);
        }
        let mut output = LimitedOutput::new(self.max_output_bytes);
        let mut encoder = Encoder::new(&mut output, quality.get());
        encoder.set_sampling_factor(match chroma_sampling {
            ChromaSampling::Yuv444 => SamplingFactor::F_1_1,
            ChromaSampling::Yuv420 => SamplingFactor::F_2_2,
        });
        encoder.set_chroma_subsampling_method(ChromaSubsamplingMethod::Average);
        encoder
            .encode(
                image.pixels(),
                u16::try_from(image.width()).map_err(|_| ImageError::ResourceLimitExceeded)?,
                u16::try_from(image.height()).map_err(|_| ImageError::ResourceLimitExceeded)?,
                ColorType::Rgb,
            )
            .map_err(|_| output.encoding_error())?;
        Ok(output.into_bytes())
    }
}
