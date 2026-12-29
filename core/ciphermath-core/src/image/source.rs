use crate::image::{Image, ImageError, ImageLimits, ProcessingLimits};

use super::jpeg;
use super::png::{PngCodec, SIGNATURE};
use super::webp::WebPCodec;

pub trait ImageDecoder: Send + Sync {
    /// Decode a source image within the upload limit.
    fn decode(&self, data: &[u8]) -> Result<Image, ImageError>;
    /// Decode an encoded result within the output limit rather than the upload limit.
    fn decode_output(&self, data: &[u8]) -> Result<Image, ImageError>;
}

#[derive(Clone, Copy)]
pub struct SupportedImageDecoder {
    image_limits: ImageLimits,
    limits: ProcessingLimits,
}

impl SupportedImageDecoder {
    pub fn new(image_limits: ImageLimits, limits: ProcessingLimits) -> Self {
        Self {
            image_limits,
            limits,
        }
    }
}

impl ImageDecoder for SupportedImageDecoder {
    fn decode(&self, data: &[u8]) -> Result<Image, ImageError> {
        if data.len() > self.image_limits.max_input_bytes {
            return Err(ImageError::ResourceLimitExceeded);
        }
        if data.starts_with(SIGNATURE) {
            PngCodec::new(self.image_limits, self.limits).decode(data)
        } else if data.starts_with(&[0xff, 0xd8]) {
            jpeg::decode(data, self.image_limits, self.limits)
        } else if data.starts_with(b"RIFF") && data.get(8..12) == Some(b"WEBP") {
            WebPCodec::new(self.image_limits, self.limits).decode(data)
        } else {
            Err(ImageError::UnsupportedMediaType)
        }
    }

    fn decode_output(&self, data: &[u8]) -> Result<Image, ImageError> {
        let limits = ImageLimits {
            max_input_bytes: self.limits.max_output_bytes,
            ..self.image_limits
        };
        Self::new(limits, self.limits).decode(data)
    }
}

pub(super) fn validate_dimensions(
    width: u32,
    height: u32,
    channels: usize,
    image_limits: ImageLimits,
    limits: ProcessingLimits,
) -> Result<usize, ImageError> {
    if width == 0 || height == 0 {
        return Err(ImageError::InvalidDimensions);
    }
    let pixels = (width as usize)
        .checked_mul(height as usize)
        .ok_or(ImageError::DimensionOverflow)?;
    let bytes = pixels
        .checked_mul(channels)
        .ok_or(ImageError::DimensionOverflow)?;
    if width > image_limits.max_dimension
        || height > image_limits.max_dimension
        || pixels > limits.max_pixels
        || bytes > image_limits.max_decoded_bytes
    {
        return Err(ImageError::ResourceLimitExceeded);
    }
    Ok(bytes)
}

pub(super) fn allocate_pixels(size: usize) -> Result<Vec<u8>, ImageError> {
    let mut pixels = Vec::new();
    pixels
        .try_reserve_exact(size)
        .map_err(|_| ImageError::ResourceLimitExceeded)?;
    pixels.resize(size, 0);
    Ok(pixels)
}

pub(super) fn read_orientation(data: Option<&[u8]>) -> Result<u32, ImageError> {
    let Some(data) = data else {
        return Ok(1);
    };
    let data = data.strip_prefix(b"Exif\0\0").unwrap_or(data);
    let invalid = ImageError::InvalidImage;
    let header = data.first_chunk::<8>().ok_or(invalid)?;
    let little_endian = match &header[..4] {
        b"II\x2a\x00" => true,
        b"MM\x00\x2a" => false,
        _ => return Err(invalid),
    };
    let read_short = if little_endian {
        u16::from_le_bytes
    } else {
        u16::from_be_bytes
    };
    let read_long = if little_endian {
        u32::from_le_bytes
    } else {
        u32::from_be_bytes
    };
    let offset = read_long([header[4], header[5], header[6], header[7]]) as usize;
    if offset == 0 {
        return Ok(1);
    }
    let directory = data.get(offset..).filter(|_| offset >= 8).ok_or(invalid)?;
    let count = usize::from(read_short(*directory.first_chunk().ok_or(invalid)?));
    if count > 4096 {
        return Err(ImageError::ResourceLimitExceeded);
    }
    let directory_end = 2 + count * 12;
    let directory = directory.get(..directory_end + 4).ok_or(invalid)?;

    // Orientation belongs to IFD0. Following its other offsets can amplify parser work.
    let mut orientation = None;
    for entry in directory[2..directory_end].as_chunks::<12>().0 {
        if read_short([entry[0], entry[1]]) != 0x0112 {
            continue;
        }
        let field_type = read_short([entry[2], entry[3]]);
        let count = read_long([entry[4], entry[5], entry[6], entry[7]]);
        let value = read_short([entry[8], entry[9]]);
        if field_type != 3 || count != 1 || !(1..=8).contains(&value) || orientation.is_some() {
            return Err(invalid);
        }
        orientation = Some(u32::from(value));
    }
    Ok(orientation.unwrap_or(1))
}

pub(super) fn orient(
    image: Image,
    orientation: u32,
    max_bytes: usize,
) -> Result<Image, ImageError> {
    if orientation == 1 {
        return Ok(image);
    }
    let (width, height) = (image.width() as usize, image.height() as usize);
    let (new_width, new_height) = if orientation >= 5 {
        (height, width)
    } else {
        (width, height)
    };
    let channels = image.pixel_format().bytes_per_pixel();
    let mut output = allocate_pixels(image.pixels().len())?;
    for y in 0..height {
        for x in 0..width {
            let (dx, dy) = match orientation {
                2 => (width - 1 - x, y),
                3 => (width - 1 - x, height - 1 - y),
                4 => (x, height - 1 - y),
                5 => (y, x),
                6 => (height - 1 - y, x),
                7 => (height - 1 - y, width - 1 - x),
                8 => (y, width - 1 - x),
                _ => return Err(ImageError::InvalidImage),
            };
            let source = (y * width + x) * channels;
            let target = (dy * new_width + dx) * channels;
            output[target..target + channels]
                .copy_from_slice(&image.pixels()[source..source + channels]);
        }
    }
    Image::new(
        new_width as u32,
        new_height as u32,
        image.pixel_format(),
        output,
        max_bytes,
    )
}

pub(super) fn unsupported_feature(feature: &'static str) -> ImageError {
    tracing::warn!(feature, "Unsupported image feature");
    ImageError::UnsupportedFeature
}
