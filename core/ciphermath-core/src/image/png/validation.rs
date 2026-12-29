use crate::image::ImageError;
use flate2::{Decompress, FlushDecompress, Status};

pub(super) struct ImageDataValidator {
    decompressor: Decompress,
    expected_bytes: u64,
    finished: bool,
}

impl ImageDataValidator {
    pub fn new(header: &[u8], max_decoded_bytes: usize) -> Result<Self, ImageError> {
        let expected_bytes = filtered_size(header)?;
        if expected_bytes > max_decoded_bytes as u64 {
            return Err(ImageError::ResourceLimitExceeded);
        }
        Ok(Self {
            decompressor: Decompress::new(true),
            expected_bytes,
            finished: false,
        })
    }

    pub fn validate(&mut self, mut compressed: &[u8]) -> Result<(), ImageError> {
        let mut buffer = [0; 8192];
        while !self.finished {
            let consumed_before = self.decompressor.total_in();
            let produced_before = self.decompressor.total_out();
            let capacity =
                (self.expected_bytes - produced_before + 1).min(buffer.len() as u64) as usize;
            let status = self
                .decompressor
                .decompress(compressed, &mut buffer[..capacity], FlushDecompress::None)
                .map_err(|_| ImageError::InvalidImage)?;
            if self.decompressor.total_out() > self.expected_bytes {
                return Err(ImageError::InvalidImage);
            }
            let consumed = (self.decompressor.total_in() - consumed_before) as usize;
            compressed = &compressed[consumed..];
            if status == Status::StreamEnd {
                self.finished = true;
                break;
            }
            if consumed == 0 && self.decompressor.total_out() == produced_before {
                break;
            }
        }
        if !compressed.is_empty() {
            return Err(ImageError::InvalidImage);
        }
        Ok(())
    }

    pub fn finish(self) -> Result<(), ImageError> {
        if !self.finished || self.decompressor.total_out() != self.expected_bytes {
            return Err(ImageError::InvalidImage);
        }
        Ok(())
    }
}

fn filtered_size(header: &[u8]) -> Result<u64, ImageError> {
    let width = u64::from(u32::from_be_bytes(
        header[..4]
            .try_into()
            .map_err(|_| ImageError::InvalidImage)?,
    ));
    let height = u64::from(u32::from_be_bytes(
        header[4..8]
            .try_into()
            .map_err(|_| ImageError::InvalidImage)?,
    ));
    let depth = u64::from(header[8]);
    let channels = match (header[9], depth) {
        (0, 1 | 2 | 4 | 8 | 16) => 1,
        (2, 8 | 16) => 3,
        (3, 1 | 2 | 4 | 8) => 1,
        (4, 8 | 16) => 2,
        (6, 8 | 16) => 4,
        _ => return Err(ImageError::InvalidImage),
    };
    let scanline_bytes = |columns: u64| (columns * channels * depth).div_ceil(8) + 1;
    if header[12] == 0 {
        return Ok(scanline_bytes(width) * height);
    }
    if header[12] != 1 {
        return Err(ImageError::InvalidImage);
    }
    let mut size = 0;
    for (start_x, start_y, step_x, step_y) in [
        (0, 0, 8, 8),
        (4, 0, 8, 8),
        (0, 4, 4, 8),
        (2, 0, 4, 4),
        (0, 2, 2, 4),
        (1, 0, 2, 2),
        (0, 1, 1, 2),
    ] {
        let columns = width.saturating_sub(start_x).div_ceil(step_x);
        let rows = height.saturating_sub(start_y).div_ceil(step_y);
        if columns > 0 && rows > 0 {
            size += scanline_bytes(columns) * rows;
        }
    }
    Ok(size)
}
