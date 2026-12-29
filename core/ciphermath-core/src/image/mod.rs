#![forbid(unsafe_code)]

mod compression;
mod encoder;
mod error;
mod jpeg;
mod limits;
mod options;
mod output;
mod pixels;
mod png;
mod source;
mod webp;

pub use compression::{CompressedImage, CompressionRequest, ImageCompressor, process_image};
pub use encoder::ImageEncoder;
use encoder::SupportedImageEncoder;
pub use error::ImageError;
pub use jpeg::JpegCodec;
pub use limits::{ImageLimits, MAX_UPLOAD_BYTES, ProcessingLimits};
pub use options::{
    ChromaSampling, CompressionMode, CompressionOptions, CompressionQuality, ImageFormat,
};
pub use pixels::{Image, PixelFormat, TransparentColor};
pub use png::PngCodec;
pub use source::{ImageDecoder, SupportedImageDecoder};
pub use webp::WebPCodec;
