use std::io::Cursor;

use crate::image::{
    CompressionOptions, Image, ImageEncoder, ImageError, ImageLimits, PixelFormat, ProcessingLimits,
};
use image_webp::{DecodingError, WebPDecoder};
use webp_rust::{ImageBuffer, LossyEncodingConfig, encode_lossy_with_config};

use crate::image::source::{
    allocate_pixels, orient, read_orientation, unsupported_feature, validate_dimensions,
};

#[derive(Clone, Copy)]
pub struct WebPCodec {
    image_limits: ImageLimits,
    limits: ProcessingLimits,
}

impl WebPCodec {
    pub fn new(image_limits: ImageLimits, limits: ProcessingLimits) -> Self {
        Self {
            image_limits,
            limits,
        }
    }

    pub(super) fn decode(&self, data: &[u8]) -> Result<Image, ImageError> {
        let exif = self.inspect_container(data)?;
        let orientation = read_orientation(exif)?;
        let mut decoder = WebPDecoder::new(Cursor::new(data)).map_err(decode_error)?;
        decoder.set_memory_limit(self.image_limits.max_decoded_bytes);
        if decoder.is_animated() {
            return Err(unsupported_feature("animated_webp"));
        }
        let (width, height) = decoder.dimensions();
        let format = if decoder.has_alpha() {
            PixelFormat::Rgba8
        } else {
            PixelFormat::Rgb8
        };
        let size = validate_dimensions(
            width,
            height,
            format.bytes_per_pixel(),
            self.image_limits,
            self.limits,
        )?;
        if decoder.output_buffer_size() != Some(size) {
            return Err(ImageError::InvalidImage);
        }
        let mut pixels = allocate_pixels(size)?;
        decoder.read_image(&mut pixels).map_err(decode_error)?;
        let image = Image::new(
            width,
            height,
            format,
            pixels,
            self.image_limits.max_decoded_bytes,
        )?;
        orient(image, orientation, self.image_limits.max_decoded_bytes)
    }

    fn inspect_container<'a>(&self, data: &'a [u8]) -> Result<Option<&'a [u8]>, ImageError> {
        if !data.starts_with(b"RIFF") || data.get(8..12) != Some(b"WEBP") {
            return Err(ImageError::InvalidImage);
        }
        let size = u32::from_le_bytes(
            data[4..8]
                .try_into()
                .map_err(|_| ImageError::InvalidImage)?,
        ) as usize;
        if size.checked_add(8) != Some(data.len()) {
            return Err(ImageError::InvalidImage);
        }
        let mut position = 12usize;
        let mut chunks = 0usize;
        let mut metadata_bytes = 0usize;
        let mut exif = None;
        let mut image_dimensions = None;
        let mut canvas_dimensions = None;
        while position < data.len() {
            let header = data
                .get(position..position + 8)
                .ok_or(ImageError::InvalidImage)?;
            let size = u32::from_le_bytes(
                header[4..8]
                    .try_into()
                    .map_err(|_| ImageError::InvalidImage)?,
            ) as usize;
            let start = position + 8;
            let end = start
                .checked_add(size)
                .ok_or(ImageError::ResourceLimitExceeded)?;
            let payload = data.get(start..end).ok_or(ImageError::InvalidImage)?;
            position = end
                .checked_add(size % 2)
                .filter(|&end| end <= data.len())
                .ok_or(ImageError::InvalidImage)?;
            chunks += 1;
            if chunks > self.image_limits.max_chunks {
                return Err(ImageError::ResourceLimitExceeded);
            }
            if !matches!(&header[..4], b"VP8 " | b"VP8L" | b"VP8X" | b"ALPH") {
                metadata_bytes = metadata_bytes
                    .checked_add(size)
                    .ok_or(ImageError::ResourceLimitExceeded)?;
                if metadata_bytes > self.image_limits.max_metadata_bytes {
                    return Err(ImageError::ResourceLimitExceeded);
                }
            }
            match &header[..4] {
                b"ICCP" => return Err(unsupported_feature("icc_profile")),
                b"ANIM" | b"ANMF" => return Err(unsupported_feature("animated_webp")),
                b"EXIF" | b"XMP " => {
                    if &header[..4] == b"EXIF" && exif.replace(payload).is_some() {
                        return Err(ImageError::InvalidImage);
                    }
                }
                b"VP8 " | b"VP8L" => {
                    if image_dimensions.is_some() {
                        return Err(ImageError::InvalidImage);
                    }
                    let (width, height) = if &header[..4] == b"VP8 " {
                        if payload.len() < 10 || payload[3..6] != [0x9d, 0x01, 0x2a] {
                            return Err(ImageError::InvalidImage);
                        }
                        (
                            u32::from(u16::from_le_bytes([payload[6], payload[7]]) & 0x3fff),
                            u32::from(u16::from_le_bytes([payload[8], payload[9]]) & 0x3fff),
                        )
                    } else {
                        if payload.len() < 5 || payload[0] != 0x2f {
                            return Err(ImageError::InvalidImage);
                        }
                        let bits = u32::from_le_bytes(
                            payload[1..5]
                                .try_into()
                                .map_err(|_| ImageError::InvalidImage)?,
                        );
                        ((bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1)
                    };
                    validate_dimensions(width, height, 4, self.image_limits, self.limits)?;
                    image_dimensions = Some((width, height));
                }
                b"VP8X" => {
                    if payload.len() != 10
                        || canvas_dimensions.is_some()
                        || image_dimensions.is_some()
                    {
                        return Err(ImageError::InvalidImage);
                    }
                    if payload[0] & 0x02 != 0 {
                        return Err(unsupported_feature("animated_webp"));
                    }
                    let width = u32::from_le_bytes([payload[4], payload[5], payload[6], 0]) + 1;
                    let height = u32::from_le_bytes([payload[7], payload[8], payload[9], 0]) + 1;
                    validate_dimensions(width, height, 4, self.image_limits, self.limits)?;
                    canvas_dimensions = Some((width, height));
                }
                _ => {}
            }
        }
        if image_dimensions.is_none()
            || canvas_dimensions.is_some_and(|canvas| Some(canvas) != image_dimensions)
        {
            return Err(ImageError::InvalidImage);
        }
        Ok(exif)
    }
}

impl ImageEncoder for WebPCodec {
    fn encode_image(
        &self,
        image: &Image,
        options: CompressionOptions,
    ) -> Result<Vec<u8>, ImageError> {
        let quality = match options {
            CompressionOptions::WebP { quality } => Some(quality),
            CompressionOptions::WebPLossless => None,
            _ => return Err(ImageError::InvalidCompressionOptions),
        };
        validate_dimensions(
            image.width(),
            image.height(),
            4,
            self.image_limits,
            self.limits,
        )?;
        if image.pixel_format() != PixelFormat::Rgba8 {
            return Err(ImageError::UnsupportedFeature);
        }
        let Some(quality) = quality else {
            let mut output = super::output::LimitedOutput::new(self.limits.max_output_bytes);
            image_webp::WebPEncoder::new(&mut output)
                .encode(
                    image.pixels(),
                    image.width(),
                    image.height(),
                    image_webp::ColorType::Rgba8,
                )
                .map_err(|_| output.encoding_error())?;
            return Ok(output.into_bytes());
        };

        if image.width() > 16_383 || image.height() > 16_383 {
            return Err(ImageError::ResourceLimitExceeded);
        }
        let mut rgba = allocate_pixels(image.pixels().len())?;
        rgba.copy_from_slice(image.pixels());
        let input = ImageBuffer {
            width: image.width() as usize,
            height: image.height() as usize,
            rgba,
        };
        let config = LossyEncodingConfig {
            quality: f32::from(quality.get()),
            method: 4,
            alpha_quality: 100,
            no_alpha: false,
            ..Default::default()
        };
        let output = encode_lossy_with_config(&input, &config, None)
            .map_err(|_| ImageError::EncodingFailed)?;
        if output.is_empty() || output.len() > self.limits.max_output_bytes {
            return Err(ImageError::ResourceLimitExceeded);
        }
        Ok(output)
    }
}

fn decode_error(error: DecodingError) -> ImageError {
    match error {
        DecodingError::MemoryLimitExceeded | DecodingError::ImageTooLarge => {
            ImageError::ResourceLimitExceeded
        }
        DecodingError::UnsupportedFeature(_) => unsupported_feature("webp_decoder_feature"),
        _ => ImageError::InvalidImage,
    }
}
