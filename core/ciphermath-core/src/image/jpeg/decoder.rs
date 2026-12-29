use crate::image::source::{
    allocate_pixels, orient, read_orientation, unsupported_feature, validate_dimensions,
};
use crate::image::{Image, ImageError, ImageLimits, PixelFormat, ProcessingLimits};
use zune_core::bytestream::ZCursor;
use zune_core::colorspace::ColorSpace;
use zune_core::options::DecoderOptions;
use zune_jpeg::JpegDecoder;
use zune_jpeg::errors::DecodeErrors;

pub(in crate::image) fn decode(
    data: &[u8],
    image_limits: ImageLimits,
    limits: ProcessingLimits,
) -> Result<Image, ImageError> {
    let exif = inspect_jpeg(data, image_limits, limits)?;
    let orientation = read_orientation(exif)?;
    let options = DecoderOptions::new_safe()
        .set_use_unsafe(false)
        .set_strict_mode(true)
        .set_max_width(image_limits.max_dimension as usize)
        .set_max_height(image_limits.max_dimension as usize)
        .jpeg_set_max_scans(100)
        .jpeg_set_out_colorspace(ColorSpace::RGB);
    let mut decoder = JpegDecoder::new_with_options(ZCursor::new(data), options);
    decoder.decode_headers().map_err(jpeg_error)?;
    if !matches!(
        decoder.input_colorspace(),
        Some(ColorSpace::RGB | ColorSpace::YCbCr | ColorSpace::Luma)
    ) {
        return Err(unsupported_feature("jpeg_color_space"));
    }
    let info = decoder.info().ok_or(ImageError::InvalidImage)?;
    let (width, height) = (u32::from(info.width), u32::from(info.height));
    let size = validate_dimensions(width, height, 3, image_limits, limits)?;
    if decoder.output_buffer_size() != Some(size) {
        return Err(ImageError::InvalidImage);
    }
    let mut pixels = allocate_pixels(size)?;
    decoder.decode_into(&mut pixels).map_err(jpeg_error)?;
    let image = Image::new(
        width,
        height,
        PixelFormat::Rgb8,
        pixels,
        image_limits.max_decoded_bytes,
    )?;
    orient(image, orientation, image_limits.max_decoded_bytes)
}

fn inspect_jpeg(
    data: &[u8],
    image_limits: ImageLimits,
    limits: ProcessingLimits,
) -> Result<Option<&[u8]>, ImageError> {
    let mut position = 2;
    let mut entropy = false;
    let mut chunks = 0usize;
    let mut scans = 0usize;
    let mut metadata_bytes = 0usize;
    let mut exif = None;
    while position < data.len() {
        if data[position] != 0xff {
            if !entropy {
                return Err(ImageError::InvalidImage);
            }
            position += 1;
            continue;
        }
        while data.get(position) == Some(&0xff) {
            position += 1;
        }
        let marker = *data.get(position).ok_or(ImageError::InvalidImage)?;
        position += 1;
        if entropy && (marker == 0 || (0xd0..=0xd7).contains(&marker)) {
            continue;
        }
        if marker == 0xd9 {
            return if position == data.len() {
                Ok(exif)
            } else {
                Err(ImageError::InvalidImage)
            };
        }
        entropy = false;
        if marker == 0x01 {
            continue;
        }
        if marker == 0 || (0xd0..=0xd8).contains(&marker) {
            return Err(ImageError::InvalidImage);
        }
        chunks += 1;
        if chunks > image_limits.max_chunks {
            return Err(ImageError::ResourceLimitExceeded);
        }
        let length = data
            .get(position..position + 2)
            .ok_or(ImageError::InvalidImage)?;
        let length = usize::from(u16::from_be_bytes([length[0], length[1]]));
        if length < 2 {
            return Err(ImageError::InvalidImage);
        }
        let payload = data
            .get(position + 2..position + length)
            .ok_or(ImageError::InvalidImage)?;
        position += length;
        if (0xe0..=0xef).contains(&marker) || marker == 0xfe {
            metadata_bytes = metadata_bytes
                .checked_add(payload.len())
                .ok_or(ImageError::ResourceLimitExceeded)?;
            if metadata_bytes > image_limits.max_metadata_bytes {
                return Err(ImageError::ResourceLimitExceeded);
            }
            if marker == 0xe2 && payload.starts_with(b"ICC_PROFILE\0") {
                return Err(unsupported_feature("icc_profile"));
            }
            if marker == 0xe1
                && payload.starts_with(b"Exif\0\0")
                && exif.replace(&payload[6..]).is_some()
            {
                return Err(ImageError::InvalidImage);
            }
        }
        if (0xc0..=0xcf).contains(&marker) && !matches!(marker, 0xc4 | 0xc8 | 0xcc) {
            if !matches!(marker, 0xc0 | 0xc2) {
                return Err(unsupported_feature("jpeg_encoding_mode"));
            }
            if payload.len() < 6 {
                return Err(ImageError::InvalidImage);
            }
            if payload[0] != 8 || !matches!(payload[5], 1 | 3) {
                return Err(unsupported_feature("jpeg_bit_depth_or_components"));
            }
            let height = u32::from(u16::from_be_bytes([payload[1], payload[2]]));
            let width = u32::from(u16::from_be_bytes([payload[3], payload[4]]));
            validate_dimensions(width, height, 3, image_limits, limits)?;
        }
        if marker == 0xda {
            scans += 1;
            if scans > 100 {
                return Err(ImageError::ResourceLimitExceeded);
            }
            entropy = true;
        }
    }
    Err(ImageError::InvalidImage)
}
fn jpeg_error(error: DecodeErrors) -> ImageError {
    match error {
        DecodeErrors::LargeDimensions(_) => ImageError::ResourceLimitExceeded,
        DecodeErrors::Unsupported(_) => unsupported_feature("jpeg_decoder_feature"),
        _ => ImageError::InvalidImage,
    }
}
