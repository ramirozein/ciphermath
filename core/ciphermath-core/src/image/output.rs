use crate::image::ImageError;
use std::io;
use std::io::Write;

pub(super) struct LimitedOutput {
    bytes: Vec<u8>,
    maximum: usize,
    limit_exceeded: bool,
}

impl LimitedOutput {
    pub fn new(maximum: usize) -> Self {
        Self {
            bytes: Vec::new(),
            maximum,
            limit_exceeded: false,
        }
    }

    pub fn encoding_error(&self) -> ImageError {
        if self.limit_exceeded {
            ImageError::ResourceLimitExceeded
        } else {
            ImageError::EncodingFailed
        }
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
}

impl Write for LimitedOutput {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        let length = self
            .bytes
            .len()
            .checked_add(data.len())
            .filter(|&length| length <= self.maximum);
        let Some(length) = length else {
            self.limit_exceeded = true;
            return Err(io::Error::other("Encoded image exceeds the output limit"));
        };
        if length > self.bytes.capacity() {
            let capacity = length
                .max(self.bytes.capacity().saturating_mul(2))
                .min(self.maximum);
            if self
                .bytes
                .try_reserve_exact(capacity - self.bytes.len())
                .is_err()
            {
                self.limit_exceeded = true;
                return Err(io::Error::other("Encoded image allocation failed"));
            }
        }
        self.bytes.extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl jpeg_encoder::JfifWrite for LimitedOutput {
    fn write_all(&mut self, bytes: &[u8]) -> Result<(), jpeg_encoder::EncodingError> {
        Write::write_all(self, bytes)
            .map_err(|error| jpeg_encoder::EncodingError::Write(error.to_string()))
    }
}
