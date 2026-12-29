use ciphermath_core::image::{
    ChromaSampling, CompressionMode, CompressionOptions, CompressionQuality, CompressionRequest,
    Image, ImageCompressor, ImageDecoder, ImageEncoder, ImageError, ImageFormat, ImageLimits,
    PixelFormat, ProcessingLimits, process_image,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct TestCodec {
    fail_decode: bool,
    fail_encode: bool,
    corrupt_output: bool,
    encode_called: AtomicBool,
    decode_called: AtomicBool,
    options: Mutex<Option<CompressionOptions>>,
}

impl ImageDecoder for TestCodec {
    fn decode(&self, _: &[u8]) -> Result<Image, ImageError> {
        self.decode_called.store(true, Ordering::Relaxed);
        if self.fail_decode {
            return Err(ImageError::InvalidImage);
        }
        Image::new(1, 1, PixelFormat::Rgb8, vec![10, 20, 30], 3)
    }

    fn decode_output(&self, bytes: &[u8]) -> Result<Image, ImageError> {
        if self.corrupt_output {
            Image::new(1, 1, PixelFormat::Rgb8, vec![0; 3], 3)
        } else {
            self.decode(bytes)
        }
    }
}

impl ImageEncoder for TestCodec {
    fn encode_image(&self, _: &Image, options: CompressionOptions) -> Result<Vec<u8>, ImageError> {
        *self.options.lock().unwrap() = Some(options);
        self.encode_called.store(true, Ordering::Relaxed);
        if self.fail_encode {
            return Err(ImageError::EncodingFailed);
        }
        Ok(b"a larger clean encoded image".to_vec())
    }
}

fn process(codec: &TestCodec) -> Result<Vec<u8>, ImageError> {
    process_image(
        b"original",
        codec,
        codec,
        CompressionOptions::Png,
        ImageLimits::default(),
        ProcessingLimits::default(),
    )
}

#[test]
fn does_not_encode_invalid_input() {
    let codec = TestCodec {
        fail_decode: true,
        ..Default::default()
    };
    assert_eq!(process(&codec), Err(ImageError::InvalidImage));
    assert!(!codec.encode_called.load(Ordering::Relaxed));
}

#[test]
fn propagates_encoding_failure() {
    let codec = TestCodec {
        fail_encode: true,
        ..Default::default()
    };
    assert_eq!(process(&codec), Err(ImageError::EncodingFailed));
}

#[test]
fn rejects_lossless_output_with_changed_pixels() {
    let codec = TestCodec {
        corrupt_output: true,
        ..Default::default()
    };
    assert_eq!(process(&codec), Err(ImageError::VerificationFailed));
}

#[test]
fn rejects_output_above_limit() {
    let codec = TestCodec::default();
    assert_eq!(
        process_image(
            b"original",
            &codec,
            &codec,
            CompressionOptions::Png,
            ImageLimits::default(),
            ProcessingLimits {
                max_output_bytes: 1,
                ..Default::default()
            }
        ),
        Err(ImageError::ResourceLimitExceeded)
    );
}

fn request(mode: CompressionMode, format: &str) -> CompressionRequest {
    CompressionRequest {
        file: b"original".to_vec(),
        mode,
        format: ImageFormat::from_name(format),
        quality: None,
        sampling: None,
    }
}

fn compressor(
    codec: &Arc<TestCodec>,
    image_limits: ImageLimits,
    processing_limits: ProcessingLimits,
) -> ImageCompressor {
    ImageCompressor::with_codecs(
        codec.clone(),
        codec.clone(),
        image_limits,
        processing_limits,
    )
}

#[test]
fn compressor_applies_defaults_and_accepts_jpg_alias() {
    for (mode, format, expected_options, expected_format) in [
        (
            CompressionMode::Lossless,
            "png",
            CompressionOptions::Png,
            ImageFormat::Png,
        ),
        (
            CompressionMode::Lossless,
            "webp",
            CompressionOptions::WebPLossless,
            ImageFormat::WebP,
        ),
        (
            CompressionMode::Lossy,
            "jpeg",
            CompressionOptions::jpeg(CompressionQuality::DEFAULT_JPEG, ChromaSampling::Yuv444),
            ImageFormat::Jpeg,
        ),
        (
            CompressionMode::Lossy,
            "jpg",
            CompressionOptions::jpeg(CompressionQuality::DEFAULT_JPEG, ChromaSampling::Yuv444),
            ImageFormat::Jpeg,
        ),
        (
            CompressionMode::Lossy,
            "webp",
            CompressionOptions::webp(CompressionQuality::DEFAULT_WEBP),
            ImageFormat::WebP,
        ),
    ] {
        let codec = Arc::new(TestCodec::default());
        let output = compressor(&codec, ImageLimits::default(), ProcessingLimits::default())
            .compress(request(mode, format))
            .unwrap();
        assert_eq!(output.format, expected_format);
        assert_eq!(output.bytes, b"a larger clean encoded image");
        assert_eq!(*codec.options.lock().unwrap(), Some(expected_options));
    }
}

#[test]
fn compressor_rejects_invalid_combinations_before_decoding() {
    let mut missing_format = request(CompressionMode::Lossless, "png");
    missing_format.format = None;
    let mut lossless_quality = request(CompressionMode::Lossless, "png");
    lossless_quality.quality = Some("90".into());
    let mut webp_sampling = request(CompressionMode::Lossy, "webp");
    webp_sampling.sampling = Some("420".into());
    let mut requests = vec![
        missing_format,
        lossless_quality,
        webp_sampling,
        request(CompressionMode::Lossless, "jpeg"),
        request(CompressionMode::Lossy, "png"),
        request(CompressionMode::Lossy, "JPEG"),
    ];
    for quality in ["", "0", "101", "-1", "+80", " 80", "80.0", "256"] {
        let mut input = request(CompressionMode::Lossy, "jpeg");
        input.quality = Some(quality.into());
        requests.push(input);
    }
    for input in requests {
        let codec = Arc::new(TestCodec::default());
        assert_eq!(
            compressor(&codec, ImageLimits::default(), ProcessingLimits::default()).compress(input),
            Err(ImageError::InvalidCompressionOptions)
        );
        assert!(!codec.decode_called.load(Ordering::Relaxed));
    }
}

#[test]
fn compressor_passes_explicit_quality_and_sampling_to_encoder() {
    let codec = Arc::new(TestCodec::default());
    let compressor = compressor(&codec, ImageLimits::default(), ProcessingLimits::default());
    for quality in [1, 100] {
        let mut input = request(CompressionMode::Lossy, "jpeg");
        input.quality = Some(quality.to_string());
        input.sampling = Some("420".into());
        compressor.compress(input).unwrap();
        assert_eq!(
            *codec.options.lock().unwrap(),
            Some(CompressionOptions::jpeg(
                CompressionQuality::new(quality).unwrap(),
                ChromaSampling::Yuv420
            ))
        );
    }
}

#[test]
fn compressor_checks_input_before_decoding_and_pixel_limits_before_encoding() {
    let codec = Arc::new(TestCodec::default());
    let small_input = ImageLimits {
        max_input_bytes: 1,
        ..Default::default()
    };
    assert_eq!(
        compressor(&codec, small_input, ProcessingLimits::default())
            .compress(request(CompressionMode::Lossless, "png")),
        Err(ImageError::ResourceLimitExceeded)
    );
    assert!(!codec.decode_called.load(Ordering::Relaxed));
    let mut empty = request(CompressionMode::Lossless, "png");
    empty.file.clear();
    assert_eq!(
        compressor(&codec, ImageLimits::default(), ProcessingLimits::default()).compress(empty),
        Err(ImageError::InvalidImage)
    );
    assert!(!codec.decode_called.load(Ordering::Relaxed));
    let small_pixels = ProcessingLimits {
        max_pixels: 0,
        ..Default::default()
    };
    assert_eq!(
        compressor(&codec, ImageLimits::default(), small_pixels)
            .compress(request(CompressionMode::Lossless, "png")),
        Err(ImageError::ResourceLimitExceeded)
    );
    assert!(codec.decode_called.load(Ordering::Relaxed));
    assert!(!codec.encode_called.load(Ordering::Relaxed));
}
