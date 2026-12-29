use super::ImageError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFormat {
    Png,
    Jpeg,
    WebP,
}

impl ImageFormat {
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "png" => Some(Self::Png),
            "jpeg" | "jpg" => Some(Self::Jpeg),
            "webp" => Some(Self::WebP),
            _ => None,
        }
    }

    pub fn mime_type(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::WebP => "image/webp",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompressionMode {
    Lossless,
    Lossy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChromaSampling {
    Yuv444,
    Yuv420,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompressionQuality(u8);

impl CompressionQuality {
    pub const DEFAULT_JPEG: Self = Self(90);
    pub const DEFAULT_WEBP: Self = Self(80);

    pub fn new(value: u8) -> Result<Self, ImageError> {
        if !(1..=100).contains(&value) {
            return Err(ImageError::InvalidCompressionOptions);
        }
        Ok(Self(value))
    }

    pub const fn get(self) -> u8 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompressionOptions {
    Png,
    WebPLossless,
    Jpeg {
        quality: CompressionQuality,
        chroma_sampling: ChromaSampling,
    },
    WebP {
        quality: CompressionQuality,
    },
}

impl CompressionOptions {
    pub const fn jpeg(quality: CompressionQuality, chroma_sampling: ChromaSampling) -> Self {
        Self::Jpeg {
            quality,
            chroma_sampling,
        }
    }

    pub const fn webp(quality: CompressionQuality) -> Self {
        Self::WebP { quality }
    }

    pub const fn format(self) -> ImageFormat {
        match self {
            Self::Jpeg { .. } => ImageFormat::Jpeg,
            Self::WebP { .. } | Self::WebPLossless => ImageFormat::WebP,
            Self::Png => ImageFormat::Png,
        }
    }
}
