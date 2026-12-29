use super::ImageError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PixelFormat {
    Gray8,
    GrayAlpha8,
    Gray16,
    GrayAlpha16,
    Rgb8,
    Rgba8,
    Rgb16,
    Rgba16,
}

impl PixelFormat {
    pub fn bytes_per_pixel(self) -> usize {
        match self {
            Self::Gray8 => 1,
            Self::GrayAlpha8 => 2,
            Self::Gray16 => 2,
            Self::GrayAlpha16 => 4,
            Self::Rgb8 => 3,
            Self::Rgba8 => 4,
            Self::Rgb16 => 6,
            Self::Rgba16 => 8,
        }
    }

    pub fn bit_depth(self) -> u8 {
        match self {
            Self::Gray8 | Self::GrayAlpha8 | Self::Rgb8 | Self::Rgba8 => 8,
            Self::Gray16 | Self::GrayAlpha16 | Self::Rgb16 | Self::Rgba16 => 16,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransparentColor {
    Gray(u16),
    Rgb([u16; 3]),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Image {
    width: u32,
    height: u32,
    pixel_format: PixelFormat,
    pixels: Vec<u8>,
    transparent_color: Option<TransparentColor>,
}

impl Image {
    pub fn new(
        width: u32,
        height: u32,
        pixel_format: PixelFormat,
        pixels: Vec<u8>,
        max_pixel_bytes: usize,
    ) -> Result<Self, ImageError> {
        if width == 0 || height == 0 {
            return Err(ImageError::InvalidDimensions);
        }

        let pixel_count = u64::from(width) * u64::from(height);
        let expected_size = usize::try_from(pixel_count)
            .ok()
            .and_then(|size| size.checked_mul(pixel_format.bytes_per_pixel()))
            .ok_or(ImageError::DimensionOverflow)?;

        if expected_size > max_pixel_bytes {
            return Err(ImageError::ResourceLimitExceeded);
        }

        if pixels.len() != expected_size {
            return Err(ImageError::InvalidBufferSize);
        }

        Ok(Self {
            width,
            height,
            pixel_format,
            pixels,
            transparent_color: None,
        })
    }

    pub fn rgba_samples(&self) -> impl Iterator<Item = [u16; 4]> + '_ {
        let is_16_bit = self.pixel_format.bit_depth() == 16;
        let scale = if is_16_bit { 1 } else { 257 };
        let transparent_rgb = self.transparent_color.map(|color| match color {
            TransparentColor::Gray(gray) => [gray * scale; 3],
            TransparentColor::Rgb(rgb) => rgb.map(|channel| channel * scale),
        });

        self.pixels
            .chunks_exact(self.pixel_format.bytes_per_pixel())
            .map(move |pixel| {
                let mut samples = [0u16; 4];
                if is_16_bit {
                    for (target, &bytes) in samples.iter_mut().zip(pixel.as_chunks::<2>().0) {
                        *target = u16::from_be_bytes(bytes);
                    }
                } else {
                    for (target, &value) in samples.iter_mut().zip(pixel) {
                        *target = u16::from(value) * 257;
                    }
                }
                let mut rgba = match self.pixel_format {
                    PixelFormat::Gray8 | PixelFormat::Gray16 => {
                        [samples[0], samples[0], samples[0], 65535]
                    }
                    PixelFormat::GrayAlpha8 | PixelFormat::GrayAlpha16 => {
                        [samples[0], samples[0], samples[0], samples[1]]
                    }
                    PixelFormat::Rgb8 | PixelFormat::Rgb16 => {
                        [samples[0], samples[1], samples[2], 65535]
                    }
                    PixelFormat::Rgba8 | PixelFormat::Rgba16 => samples,
                };
                if transparent_rgb.is_some_and(|key| rgba[..3] == key) {
                    rgba[3] = 0;
                }
                rgba
            })
    }

    pub fn to_rgba8(&self, max_bytes: usize) -> Result<Self, ImageError> {
        self.convert_to_8_bit(false, max_bytes)
    }

    pub fn to_rgb8_on_white(&self, max_bytes: usize) -> Result<Self, ImageError> {
        self.convert_to_8_bit(true, max_bytes)
    }

    fn convert_to_8_bit(
        &self,
        white_background: bool,
        max_bytes: usize,
    ) -> Result<Self, ImageError> {
        let format = if white_background {
            PixelFormat::Rgb8
        } else {
            PixelFormat::Rgba8
        };
        let size = (self.width as usize)
            .checked_mul(self.height as usize)
            .and_then(|pixels| pixels.checked_mul(format.bytes_per_pixel()))
            .filter(|&bytes| bytes <= max_bytes)
            .ok_or(ImageError::ResourceLimitExceeded)?;
        let mut pixels = Vec::new();
        pixels
            .try_reserve_exact(size)
            .map_err(|_| ImageError::ResourceLimitExceeded)?;
        for rgba in self.rgba_samples() {
            let rgba = rgba.map(|sample| ((u32::from(sample) + 128) / 257) as u8);
            if white_background {
                let alpha = u32::from(rgba[3]);
                for &color in &rgba[..3] {
                    pixels
                        .push(((u32::from(color) * alpha + 255 * (255 - alpha) + 127) / 255) as u8);
                }
            } else {
                pixels.extend_from_slice(&rgba);
            }
        }
        Self::new(self.width, self.height, format, pixels, max_bytes)
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn pixel_format(&self) -> PixelFormat {
        self.pixel_format
    }

    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    pub fn transparent_color(&self) -> Option<TransparentColor> {
        self.transparent_color
    }

    pub fn with_transparent_color(mut self, color: TransparentColor) -> Result<Self, ImageError> {
        let maximum = if self.pixel_format.bit_depth() == 8 {
            255
        } else {
            65535
        };
        let valid = match (self.pixel_format, color) {
            (PixelFormat::Gray8 | PixelFormat::Gray16, TransparentColor::Gray(value)) => {
                value <= maximum
            }
            (PixelFormat::Rgb8 | PixelFormat::Rgb16, TransparentColor::Rgb(values)) => {
                values.iter().all(|&value| value <= maximum)
            }
            _ => false,
        };
        if !valid {
            return Err(ImageError::InvalidTransparentColor);
        }
        self.transparent_color = Some(color);
        Ok(self)
    }
}
