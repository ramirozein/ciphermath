mod validation;

use std::io::Cursor;

use crate::image::{
    CompressionOptions, Image, ImageEncoder, ImageError, ImageLimits, PixelFormat,
    ProcessingLimits, TransparentColor,
};
use png::{BitDepth, ColorType, DecodingError};

use super::output::LimitedOutput;
use crate::image::source::{
    allocate_pixels, orient, read_orientation, unsupported_feature, validate_dimensions,
};

pub(super) const SIGNATURE: &[u8; 8] = b"\x89PNG\r\n\x1a\n";

#[derive(Clone, Copy, Default)]
pub struct PngCodec {
    image_limits: ImageLimits,
    processing_limits: ProcessingLimits,
}

impl PngCodec {
    pub fn new(image_limits: ImageLimits, processing_limits: ProcessingLimits) -> Self {
        Self {
            image_limits,
            processing_limits,
        }
    }

    pub fn decode(&self, data: &[u8]) -> Result<Image, ImageError> {
        let orientation = read_orientation(self.inspect_container(data)?)?;
        let mut decoder = png::Decoder::new(Cursor::new(data));
        decoder.set_limits(png::Limits {
            bytes: self.image_limits.max_decoded_bytes,
        });
        decoder.set_ignore_text_chunk(true);
        decoder.ignore_checksums(false);
        decoder.set_transformations(png::Transformations::EXPAND);
        let mut reader = decoder.read_info().map_err(decode_error)?;
        let (color, depth) = reader.output_color_type();
        let format = pixel_format(color, depth)?;
        let size = validate_dimensions(
            reader.info().width,
            reader.info().height,
            format.bytes_per_pixel(),
            self.image_limits,
            self.processing_limits,
        )?;
        if reader.output_buffer_size() != Some(size) {
            return Err(ImageError::InvalidImage);
        }
        let mut pixels = allocate_pixels(size)?;
        let frame = reader.next_frame(&mut pixels).map_err(decode_error)?;
        reader.finish().map_err(decode_error)?;
        if frame.buffer_size() != size {
            return Err(ImageError::InvalidImage);
        }
        let image = Image::new(
            frame.width,
            frame.height,
            format,
            pixels,
            self.image_limits.max_decoded_bytes,
        )?;
        orient(image, orientation, self.image_limits.max_decoded_bytes)
    }

    pub fn encode(&self, image: &Image) -> Result<Vec<u8>, ImageError> {
        validate_dimensions(
            image.width(),
            image.height(),
            image.pixel_format().bytes_per_pixel(),
            self.image_limits,
            self.processing_limits,
        )?;
        let mut output = LimitedOutput::new(self.processing_limits.max_output_bytes);
        let result = (|| {
            let mut encoder = png::Encoder::new(&mut output, image.width(), image.height());
            encoder.set_color(match image.pixel_format() {
                PixelFormat::Gray8 | PixelFormat::Gray16 => ColorType::Grayscale,
                PixelFormat::GrayAlpha8 | PixelFormat::GrayAlpha16 => ColorType::GrayscaleAlpha,
                PixelFormat::Rgb8 | PixelFormat::Rgb16 => ColorType::Rgb,
                PixelFormat::Rgba8 | PixelFormat::Rgba16 => ColorType::Rgba,
            });
            encoder.set_depth(if image.pixel_format().bit_depth() == 16 {
                BitDepth::Sixteen
            } else {
                BitDepth::Eight
            });
            encoder.set_compression(png::Compression::High);
            if let Some(color) = image.transparent_color() {
                let transparency = match color {
                    TransparentColor::Gray(value) => value.to_be_bytes().to_vec(),
                    TransparentColor::Rgb(values) => {
                        values.into_iter().flat_map(u16::to_be_bytes).collect()
                    }
                };
                encoder.set_trns(transparency);
            }
            let mut writer = encoder.write_header()?;
            writer.write_image_data(image.pixels())?;
            writer.finish()
        })();
        result.map_err(|_| output.encoding_error())?;
        Ok(output.into_bytes())
    }

    fn inspect_container<'a>(&self, data: &'a [u8]) -> Result<Option<&'a [u8]>, ImageError> {
        if data.len() > self.image_limits.max_input_bytes {
            return Err(ImageError::ResourceLimitExceeded);
        }
        if !data.starts_with(SIGNATURE) {
            return Err(ImageError::UnsupportedMediaType);
        }
        if data.get(8..16) != Some(b"\0\0\0\rIHDR") {
            return Err(ImageError::InvalidImage);
        }
        let header = data.get(16..29).ok_or(ImageError::InvalidImage)?;
        let width = u32::from_be_bytes(
            header[..4]
                .try_into()
                .map_err(|_| ImageError::InvalidImage)?,
        );
        let height = u32::from_be_bytes(
            header[4..8]
                .try_into()
                .map_err(|_| ImageError::InvalidImage)?,
        );
        validate_dimensions(width, height, 1, self.image_limits, self.processing_limits)?;
        let mut image_data =
            validation::ImageDataValidator::new(header, self.image_limits.max_decoded_bytes)?;
        let mut position = 8usize;
        let mut chunks = 0usize;
        let mut metadata_bytes = 0usize;
        let mut exif = None;
        let mut ended = false;
        while position < data.len() {
            let header = data
                .get(position..position + 8)
                .ok_or(ImageError::InvalidImage)?;
            let length = u32::from_be_bytes(
                header[..4]
                    .try_into()
                    .map_err(|_| ImageError::InvalidImage)?,
            ) as usize;
            if length > 0x7fff_ffff {
                return Err(ImageError::InvalidImage);
            }
            let end = position
                .checked_add(12)
                .and_then(|start| start.checked_add(length))
                .ok_or(ImageError::InvalidImage)?;
            let chunk = data.get(position..end).ok_or(ImageError::InvalidImage)?;
            let kind = &header[4..8];
            let payload = &chunk[8..8 + length];
            let checksum = u32::from_be_bytes(
                chunk[8 + length..]
                    .try_into()
                    .map_err(|_| ImageError::InvalidImage)?,
            );
            if crc32fast::hash(&chunk[4..8 + length]) != checksum {
                return Err(ImageError::InvalidImage);
            }
            chunks += 1;
            if chunks > self.image_limits.max_chunks {
                return Err(ImageError::ResourceLimitExceeded);
            }
            if !matches!(kind, b"IHDR" | b"IDAT" | b"IEND") {
                metadata_bytes = metadata_bytes
                    .checked_add(length)
                    .ok_or(ImageError::ResourceLimitExceeded)?;
                if metadata_bytes > self.image_limits.max_metadata_bytes {
                    return Err(ImageError::ResourceLimitExceeded);
                }
            }
            match kind {
                b"IDAT" => image_data.validate(payload)?,
                b"acTL" | b"fcTL" | b"fdAT" => return Err(unsupported_feature("animated_png")),
                b"iCCP" => return Err(unsupported_feature("icc_profile")),
                b"cICP" | b"mDCV" | b"cLLI" => {
                    return Err(unsupported_feature("png_color_metadata"));
                }
                b"eXIf" => {
                    if exif.replace(payload).is_some() {
                        return Err(ImageError::InvalidImage);
                    }
                }
                b"sRGB" if payload.len() != 1 || payload[0] > 3 => {
                    return Err(ImageError::InvalidImage);
                }
                b"gAMA" if payload != 45_455u32.to_be_bytes() => {
                    return Err(unsupported_feature("non_srgb_png"));
                }
                b"cHRM" => {
                    let srgb: Vec<u8> = [
                        31_270u32, 32_900, 64_000, 33_000, 30_000, 60_000, 15_000, 6_000,
                    ]
                    .into_iter()
                    .flat_map(u32::to_be_bytes)
                    .collect();
                    if payload != srgb {
                        return Err(unsupported_feature("non_srgb_png"));
                    }
                }
                b"IEND" => {
                    if !payload.is_empty() || end != data.len() {
                        return Err(ImageError::InvalidImage);
                    }
                    ended = true;
                }
                _ => {}
            }
            position = end;
        }
        if !ended {
            return Err(ImageError::InvalidImage);
        }
        image_data.finish()?;
        Ok(exif)
    }
}

impl ImageEncoder for PngCodec {
    fn encode_image(
        &self,
        image: &Image,
        options: CompressionOptions,
    ) -> Result<Vec<u8>, ImageError> {
        if options != CompressionOptions::Png {
            return Err(ImageError::InvalidCompressionOptions);
        }
        self.encode(image)
    }
}

fn pixel_format(color: ColorType, depth: BitDepth) -> Result<PixelFormat, ImageError> {
    match (color, depth) {
        (ColorType::Grayscale, BitDepth::Eight) => Ok(PixelFormat::Gray8),
        (ColorType::GrayscaleAlpha, BitDepth::Eight) => Ok(PixelFormat::GrayAlpha8),
        (ColorType::Rgb, BitDepth::Eight) => Ok(PixelFormat::Rgb8),
        (ColorType::Rgba, BitDepth::Eight) => Ok(PixelFormat::Rgba8),
        (ColorType::Grayscale, BitDepth::Sixteen) => Ok(PixelFormat::Gray16),
        (ColorType::GrayscaleAlpha, BitDepth::Sixteen) => Ok(PixelFormat::GrayAlpha16),
        (ColorType::Rgb, BitDepth::Sixteen) => Ok(PixelFormat::Rgb16),
        (ColorType::Rgba, BitDepth::Sixteen) => Ok(PixelFormat::Rgba16),
        _ => Err(ImageError::UnsupportedFeature),
    }
}

fn decode_error(error: DecodingError) -> ImageError {
    match error {
        DecodingError::LimitsExceeded => ImageError::ResourceLimitExceeded,
        _ => ImageError::InvalidImage,
    }
}
