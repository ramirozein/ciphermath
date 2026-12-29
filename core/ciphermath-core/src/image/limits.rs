#[derive(Debug, Clone, Copy)]
pub struct ImageLimits {
    pub max_input_bytes: usize,
    pub max_decoded_bytes: usize,
    pub max_dimension: u32,
    pub max_chunks: usize,
    pub max_metadata_bytes: usize,
}

pub const MAX_UPLOAD_BYTES: usize = 10_000_000;

impl Default for ImageLimits {
    fn default() -> Self {
        Self {
            max_input_bytes: MAX_UPLOAD_BYTES,
            max_decoded_bytes: 32 * 1024 * 1024,
            max_dimension: 16_384,
            max_chunks: 4096,
            max_metadata_bytes: 1_000_000,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ProcessingLimits {
    pub max_pixels: usize,
    pub max_output_bytes: usize,
}

impl Default for ProcessingLimits {
    fn default() -> Self {
        Self {
            max_pixels: 4_000_000,
            max_output_bytes: 10_000_000,
        }
    }
}
