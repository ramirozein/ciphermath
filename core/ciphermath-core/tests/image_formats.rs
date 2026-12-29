use std::io::Cursor;

use ciphermath_core::image::{
    ChromaSampling, CompressionOptions, CompressionQuality, Image, ImageDecoder, ImageEncoder,
    ImageError, ImageLimits, JpegCodec, PixelFormat, PngCodec, ProcessingLimits,
    SupportedImageDecoder, TransparentColor, WebPCodec, process_image,
};
use image_webp::ColorType;
use image_webp::WebPDecoder;
use image_webp::WebPEncoder;

fn source() -> SupportedImageDecoder {
    SupportedImageDecoder::new(ImageLimits::default(), ProcessingLimits::default())
}

fn image() -> Image {
    Image::new(
        3,
        2,
        PixelFormat::Rgb8,
        vec![
            255, 0, 0, 0, 255, 0, 0, 0, 255, 240, 240, 240, 20, 20, 20, 120, 80, 40,
        ],
        18,
    )
    .unwrap()
}

fn options(webp: bool, quality: u8) -> CompressionOptions {
    let quality = CompressionQuality::new(quality).unwrap();
    if webp {
        CompressionOptions::webp(quality)
    } else {
        CompressionOptions::jpeg(quality, ChromaSampling::Yuv444)
    }
}

fn jpeg(progressive: bool, exif: Option<Vec<u8>>) -> Vec<u8> {
    let image = image();
    let mut bytes = Vec::new();
    let mut encoder = jpeg_encoder::Encoder::new(&mut bytes, 95);
    encoder.set_progressive(progressive);
    if let Some(exif) = exif {
        let mut payload = b"Exif\0\0".to_vec();
        payload.extend(exif);
        encoder.add_app_segment(1, payload).unwrap();
    }
    encoder
        .encode(image.pixels(), 3, 2, jpeg_encoder::ColorType::Rgb)
        .unwrap();
    bytes
}

fn webp_lossless(exif: Option<Vec<u8>>) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = WebPEncoder::new(&mut bytes);
    if let Some(exif) = exif {
        encoder.set_exif_metadata(exif);
    }
    encoder
        .encode(image().pixels(), 3, 2, ColorType::Rgb8)
        .unwrap();
    bytes
}

fn orientation_exif(value: u16) -> Vec<u8> {
    let mut bytes = vec![
        b'I', b'I', 42, 0, 8, 0, 0, 0, 1, 0, 0x12, 0x01, 3, 0, 1, 0, 0, 0,
    ];
    bytes.extend(value.to_le_bytes());
    bytes.extend([0; 6]);
    bytes
}

#[test]
fn reads_big_endian_orientation_without_visiting_the_thumbnail_directory() {
    let exif = vec![
        b'M', b'M', 0, 42, 0, 0, 0, 8, 0, 1, 0x01, 0x12, 0, 3, 0, 0, 0, 1, 0, 6, 0, 0, 0, 0, 0, 26,
    ];
    let png = include_bytes!("fixtures/png/color2-8-0.png");
    let original = source().decode(png).unwrap();
    let rotated = source()
        .decode(&add_png_chunk(png, b"eXIf", &exif))
        .unwrap();
    assert_eq!(
        (rotated.width(), rotated.height()),
        (original.height(), original.width())
    );

    for input in [jpeg(false, Some(exif.clone())), webp_lossless(Some(exif))] {
        let rotated = source().decode(&input).unwrap();
        assert_eq!((rotated.width(), rotated.height()), (2, 3));
    }
}

#[test]
fn rejects_truncated_and_ambiguous_primary_orientation() {
    let exif = orientation_exif(6);
    let mut duplicate = exif[..22].to_vec();
    duplicate[8] = 2;
    duplicate.extend_from_slice(&exif[10..22]);
    duplicate.extend_from_slice(&[0; 4]);

    for exif in [exif[..25].to_vec(), duplicate] {
        let result = source().decode(&webp_lossless(Some(exif)));
        assert_eq!(result.unwrap_err(), ImageError::InvalidImage);
    }
}

#[test]
fn rejects_an_exif_directory_over_the_entry_budget() {
    let mut exif = orientation_exif(6);
    exif[8..10].copy_from_slice(&4097u16.to_le_bytes());
    assert_eq!(
        source().decode(&webp_lossless(Some(exif))).unwrap_err(),
        ImageError::ResourceLimitExceeded
    );
}

fn encoders(limits: ImageLimits, lossy: ProcessingLimits) -> (JpegCodec, WebPCodec) {
    (
        JpegCodec::new(
            lossy.max_output_bytes,
            lossy.max_pixels,
            limits.max_dimension as usize,
        ),
        WebPCodec::new(limits, lossy),
    )
}

#[test]
fn converts_all_input_formats_to_both_lossy_outputs() {
    let limits = ProcessingLimits::default();
    let (jpeg_encoder, webp_encoder) = encoders(ImageLimits::default(), limits);
    let inputs = [
        PngCodec::default().encode(&image()).unwrap(),
        jpeg(false, None),
        jpeg(true, None),
        webp_lossless(None),
        webp_encoder
            .encode_image(&image().to_rgba8(24).unwrap(), options(true, 80))
            .unwrap(),
    ];
    for input in inputs {
        for webp in [false, true] {
            let encoder: &dyn ImageEncoder = if webp { &webp_encoder } else { &jpeg_encoder };
            let output = process_image(
                &input,
                &source(),
                encoder,
                options(webp, 80),
                ImageLimits::default(),
                limits,
            )
            .unwrap();
            let decoded = source().decode(&output).unwrap();
            assert_eq!((decoded.width(), decoded.height()), (3, 2));
        }
    }
}

#[test]
fn applies_all_exif_rotations_and_reflections_to_jpeg_and_webp() {
    let mappings: [&[usize]; 8] = [
        &[0, 1, 2, 3, 4, 5],
        &[2, 1, 0, 5, 4, 3],
        &[5, 4, 3, 2, 1, 0],
        &[3, 4, 5, 0, 1, 2],
        &[0, 3, 1, 4, 2, 5],
        &[3, 0, 4, 1, 5, 2],
        &[5, 2, 4, 1, 3, 0],
        &[2, 5, 1, 4, 0, 3],
    ];
    for is_webp in [false, true] {
        let encode = |exif| {
            if is_webp {
                webp_lossless(exif)
            } else {
                jpeg(false, exif)
            }
        };
        let original = source().decode(&encode(None)).unwrap();
        for orientation in 1..=8u16 {
            let decoded = source()
                .decode(&encode(Some(orientation_exif(orientation))))
                .unwrap();
            let dimensions = if orientation >= 5 { (2, 3) } else { (3, 2) };
            assert_eq!((decoded.width(), decoded.height()), dimensions);
            let expected: Vec<u8> = mappings[usize::from(orientation - 1)]
                .iter()
                .flat_map(|&index| original.pixels()[index * 3..index * 3 + 3].iter().copied())
                .collect();
            assert_eq!(
                decoded.pixels(),
                expected,
                "orientation {orientation}, webp {is_webp}"
            );
        }
    }
}

#[test]
fn strips_exif_and_other_metadata_from_outputs() {
    let limits = ProcessingLimits::default();
    let (jpeg_encoder, webp_encoder) = encoders(ImageLimits::default(), limits);
    for input in [
        jpeg(false, Some(orientation_exif(6))),
        webp_lossless(Some(orientation_exif(6))),
    ] {
        for webp in [false, true] {
            let encoder: &dyn ImageEncoder = if webp { &webp_encoder } else { &jpeg_encoder };
            let output = process_image(
                &input,
                &source(),
                encoder,
                options(webp, 80),
                ImageLimits::default(),
                limits,
            )
            .unwrap();
            assert_eq!(source().decode(&output).unwrap().width(), 2);
            assert!(matches!(
                exif::Reader::new().read_from_container(&mut Cursor::new(&output)),
                Err(exif::Error::NotFound(_))
            ));
            if webp {
                let mut decoder = WebPDecoder::new(Cursor::new(&output)).unwrap();
                assert!(decoder.icc_profile().unwrap().is_none());
                assert!(decoder.xmp_metadata().unwrap().is_none());
            }
        }
    }
}

#[test]
fn rejects_invalid_exif_and_orientation_in_both_containers() {
    for exif in [vec![1, 2, 3], orientation_exif(0), orientation_exif(9)] {
        for input in [jpeg(false, Some(exif.clone())), webp_lossless(Some(exif))] {
            assert_eq!(source().decode(&input), Err(ImageError::InvalidImage));
        }
    }
}

#[test]
fn preserves_alpha_in_webp_and_accepts_transparency_for_jpeg() {
    let limits = ProcessingLimits::default();
    let (jpeg, webp) = encoders(ImageLimits::default(), limits);
    let images = [
        Image::new(
            2,
            1,
            PixelFormat::Rgba8,
            vec![255, 0, 0, 0, 0, 255, 0, 123],
            8,
        )
        .unwrap(),
        Image::new(2, 1, PixelFormat::GrayAlpha8, vec![50, 0, 200, 123], 4).unwrap(),
        Image::new(2, 1, PixelFormat::Gray8, vec![50, 200], 2)
            .unwrap()
            .with_transparent_color(TransparentColor::Gray(50))
            .unwrap(),
        Image::new(2, 1, PixelFormat::Rgb8, vec![50, 50, 50, 200, 200, 200], 6)
            .unwrap()
            .with_transparent_color(TransparentColor::Rgb([50; 3]))
            .unwrap(),
    ];
    for (index, image) in images.into_iter().enumerate() {
        let input = PngCodec::default().encode(&image).unwrap();
        let output = process_image(
            &input,
            &source(),
            &webp,
            options(true, 80),
            ImageLimits::default(),
            limits,
        )
        .unwrap();
        let decoded = source().decode(&output).unwrap();
        assert_eq!(decoded.pixel_format(), PixelFormat::Rgba8);
        let alpha: Vec<u8> = decoded
            .pixels()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|pixel| pixel[3])
            .collect();
        assert_eq!(
            alpha,
            if index < 2 {
                vec![0, 123]
            } else {
                vec![0, 255]
            }
        );
        let output = process_image(
            &input,
            &source(),
            &jpeg,
            options(false, 80),
            ImageLimits::default(),
            limits,
        )
        .unwrap();
        assert_eq!(
            source().decode(&output).unwrap().pixel_format(),
            PixelFormat::Rgb8
        );
    }
}

#[test]
fn supports_opaque_grayscale_and_quality_boundaries() {
    let (jpeg, webp) = encoders(ImageLimits::default(), ProcessingLimits::default());
    for format in [PixelFormat::Gray8, PixelFormat::GrayAlpha8] {
        let pixels = if format == PixelFormat::Gray8 {
            vec![10, 200]
        } else {
            vec![10, 255, 200, 255]
        };
        let image = Image::new(2, 1, format, pixels, 4).unwrap();
        for quality in [1, 80, 100] {
            for is_webp in [false, true] {
                let encoder: &dyn ImageEncoder = if is_webp { &webp } else { &jpeg };
                let input = PngCodec::default().encode(&image).unwrap();
                let bytes = process_image(
                    &input,
                    &source(),
                    encoder,
                    options(is_webp, quality),
                    ImageLimits::default(),
                    ProcessingLimits::default(),
                )
                .unwrap();
                assert_eq!(source().decode(&bytes).unwrap().width(), 2);
                if is_webp {
                    assert!(WebPDecoder::new(Cursor::new(&bytes)).unwrap().is_lossy());
                }
            }
        }
    }
}

#[test]
fn enforces_image_resource_limits() {
    for bytes in [jpeg(false, None), jpeg(true, None), webp_lossless(None)] {
        for image_limits in [
            ImageLimits {
                max_input_bytes: 1,
                ..Default::default()
            },
            ImageLimits {
                max_dimension: 2,
                ..Default::default()
            },
            ImageLimits {
                max_decoded_bytes: 3,
                ..Default::default()
            },
            ImageLimits {
                max_chunks: 0,
                ..Default::default()
            },
        ] {
            let decoder = SupportedImageDecoder::new(image_limits, ProcessingLimits::default());
            assert_eq!(
                decoder.decode(&bytes),
                Err(ImageError::ResourceLimitExceeded)
            );
        }
        let decoder = SupportedImageDecoder::new(
            ImageLimits::default(),
            ProcessingLimits {
                max_pixels: 5,
                ..Default::default()
            },
        );
        assert_eq!(
            decoder.decode(&bytes),
            Err(ImageError::ResourceLimitExceeded)
        );
    }
    let decoder = SupportedImageDecoder::new(
        ImageLimits {
            max_metadata_bytes: 1,
            ..Default::default()
        },
        ProcessingLimits::default(),
    );
    for bytes in [
        jpeg(false, Some(orientation_exif(1))),
        webp_lossless(Some(orientation_exif(1))),
    ] {
        assert_eq!(
            decoder.decode(&bytes),
            Err(ImageError::ResourceLimitExceeded)
        );
    }
    let (jpeg, webp) = encoders(
        ImageLimits::default(),
        ProcessingLimits {
            max_output_bytes: 1,
            ..Default::default()
        },
    );
    assert_eq!(
        jpeg.encode_image(&image(), options(false, 80)),
        Err(ImageError::ResourceLimitExceeded)
    );
    assert_eq!(
        webp.encode_image(&image().to_rgba8(24).unwrap(), options(true, 80)),
        Err(ImageError::ResourceLimitExceeded)
    );
}

#[test]
fn validates_webp_bitstream_dimensions_before_decoding_an_extended_container() {
    let webp = WebPCodec::new(ImageLimits::default(), ProcessingLimits::default());
    let mut bytes = webp
        .encode_image(&image().to_rgba8(24).unwrap(), options(true, 80))
        .unwrap();
    let vp8 = bytes.windows(4).position(|bytes| bytes == b"VP8 ").unwrap() + 8;
    bytes[vp8 + 6..vp8 + 10].copy_from_slice(&[0xff, 0x3f, 0xff, 0x3f]);
    let mut extended = b"RIFF\0\0\0\0WEBPVP8X\x0a\0\0\0\0\0\0\0\x02\0\0\x01\0\0".to_vec();
    extended.extend_from_slice(&bytes[12..]);
    let length = (extended.len() - 8) as u32;
    extended[4..8].copy_from_slice(&length.to_le_bytes());
    assert_eq!(
        source().decode(&extended),
        Err(ImageError::ResourceLimitExceeded)
    );
}

#[test]
fn rejects_unsupported_color_and_animation_features() {
    let image16 = Image::new(1, 1, PixelFormat::Rgb16, vec![0; 6], 6).unwrap();
    assert_eq!(
        source()
            .decode(&PngCodec::default().encode(&image16).unwrap())
            .unwrap(),
        image16
    );
    let mut cmyk = Vec::new();
    jpeg_encoder::Encoder::new(&mut cmyk, 90)
        .encode(&[0, 100, 0, 0], 1, 1, jpeg_encoder::ColorType::Cmyk)
        .unwrap();
    assert_eq!(source().decode(&cmyk), Err(ImageError::UnsupportedFeature));
    let mut icc_jpeg = Vec::new();
    let mut encoder = jpeg_encoder::Encoder::new(&mut icc_jpeg, 90);
    encoder
        .add_app_segment(2, b"ICC_PROFILE\0\x01\x01profile".to_vec())
        .unwrap();
    encoder
        .encode(&[0; 3], 1, 1, jpeg_encoder::ColorType::Rgb)
        .unwrap();
    assert_eq!(
        source().decode(&icc_jpeg),
        Err(ImageError::UnsupportedFeature)
    );
    let mut icc_webp = Vec::new();
    let mut encoder = WebPEncoder::new(&mut icc_webp);
    encoder.set_icc_profile(vec![1, 2, 3]);
    encoder
        .encode(image().pixels(), 3, 2, ColorType::Rgb8)
        .unwrap();
    assert_eq!(
        source().decode(&icc_webp),
        Err(ImageError::UnsupportedFeature)
    );
    let mut animated = webp_lossless(Some(orientation_exif(1)));
    animated[20] |= 2;
    assert_eq!(
        source().decode(&animated),
        Err(ImageError::UnsupportedFeature)
    );
}

fn convert_to(input: &[u8], options: CompressionOptions) -> Vec<u8> {
    let limits = ProcessingLimits::default();
    let (jpeg, webp) = encoders(ImageLimits::default(), limits);
    let png = PngCodec::default();
    let encoder: &dyn ImageEncoder = match options {
        CompressionOptions::Png => &png,
        CompressionOptions::Jpeg { .. } => &jpeg,
        _ => &webp,
    };
    process_image(
        input,
        &source(),
        encoder,
        options,
        ImageLimits::default(),
        limits,
    )
    .unwrap()
}

fn png_chunk(kind: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    let mut chunk = (payload.len() as u32).to_be_bytes().to_vec();
    chunk.extend_from_slice(kind);
    chunk.extend_from_slice(payload);
    chunk.extend_from_slice(&crc32fast::hash(&chunk[4..]).to_be_bytes());
    chunk
}

fn add_png_chunk(data: &[u8], kind: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    let mut bytes = data[..33].to_vec();
    bytes.extend(png_chunk(kind, payload));
    bytes.extend_from_slice(&data[33..]);
    bytes
}

#[test]
fn reads_every_png_color_depth_with_and_without_adam7_and_converts_to_all_formats() {
    let variants: &[(u8, &[u8])] = &[
        (0, &[1, 2, 4, 8, 16]),
        (2, &[8, 16]),
        (3, &[1, 2, 4, 8]),
        (4, &[8, 16]),
        (6, &[8, 16]),
    ];
    for &(color, depths) in variants {
        for &depth in depths {
            let fixture = |interlaced| {
                std::fs::read(format!(
                    "{}/tests/fixtures/png/color{color}-{depth}-{interlaced}.png",
                    env!("CARGO_MANIFEST_DIR")
                ))
                .unwrap()
            };
            let original = source().decode(&fixture(0)).unwrap();
            let interlaced = source().decode(&fixture(1)).unwrap();
            assert_eq!(original, interlaced, "color {color}, depth {depth}");
            assert_eq!((original.width(), original.height()), (8, 8));
            assert_eq!(original.pixel_format().bit_depth(), depth.max(8));
            let first_pixel = original.rgba_samples().next().unwrap();
            if color == 3 {
                assert_eq!(first_pixel, [0, 65535, 20560, 0]);
            }
            if color == 6 {
                assert_eq!(first_pixel, [0, 0, 65535, 0]);
            }
            for options in [
                CompressionOptions::Png,
                CompressionOptions::WebPLossless,
                options(true, 80),
                options(false, 90),
            ] {
                let output = convert_to(&fixture(1), options);
                let decoded = source().decode(&output).unwrap();
                if options == CompressionOptions::Png {
                    assert!(original.rgba_samples().eq(decoded.rgba_samples()));
                    assert_eq!(decoded.pixel_format().bit_depth(), depth.max(8));
                }
                if options == CompressionOptions::WebPLossless {
                    assert!(
                        original
                            .to_rgba8(256)
                            .unwrap()
                            .rgba_samples()
                            .eq(decoded.rgba_samples())
                    );
                    assert!(!WebPDecoder::new(Cursor::new(output)).unwrap().is_lossy());
                }
            }
        }
    }
}

#[test]
fn applies_all_png_orientations_and_strips_metadata_for_all_outputs() {
    let original = image();
    let mappings: [&[usize]; 8] = [
        &[0, 1, 2, 3, 4, 5],
        &[2, 1, 0, 5, 4, 3],
        &[5, 4, 3, 2, 1, 0],
        &[3, 4, 5, 0, 1, 2],
        &[0, 3, 1, 4, 2, 5],
        &[3, 0, 4, 1, 5, 2],
        &[5, 2, 4, 1, 3, 0],
        &[2, 5, 1, 4, 0, 3],
    ];
    let png = PngCodec::default().encode(&original).unwrap();
    for orientation in 1..=8 {
        let input = add_png_chunk(&png, b"eXIf", &orientation_exif(orientation));
        let input = add_png_chunk(&input, b"tEXt", b"Location\0private-location");
        let input = add_png_chunk(&input, b"ruSt", b"private-location");
        let decoded = source().decode(&input).unwrap();
        let expected: Vec<u8> = mappings[orientation as usize - 1]
            .iter()
            .flat_map(|&index| original.pixels()[index * 3..index * 3 + 3].iter().copied())
            .collect();
        assert_eq!(decoded.pixels(), expected);
        for options in [
            CompressionOptions::Png,
            CompressionOptions::WebPLossless,
            options(true, 80),
            options(false, 90),
        ] {
            let output = convert_to(&input, options);
            assert!(!output.windows(16).any(|bytes| bytes == b"private-location"));
            assert!(matches!(
                exif::Reader::new().read_from_container(&mut Cursor::new(&output)),
                Err(exif::Error::NotFound(_))
            ));
            let decoded_output = source().decode(&output).unwrap();
            assert_eq!(
                (decoded_output.width(), decoded_output.height()),
                (decoded.width(), decoded.height())
            );
            if options == CompressionOptions::Png {
                let mut position = 8;
                while position < output.len() {
                    let length =
                        u32::from_be_bytes(output[position..position + 4].try_into().unwrap())
                            as usize;
                    assert!(matches!(
                        &output[position + 4..position + 8],
                        b"IHDR" | b"IDAT" | b"IEND"
                    ));
                    position += length + 12;
                }
            }
        }
    }
}

#[test]
fn rejects_invalid_png_checksums_trailing_data_and_metadata_limits() {
    let png = PngCodec::default().encode(&image()).unwrap();
    let mut bad_checksum = png.clone();
    bad_checksum[29] ^= 1;
    let mut trailing = png.clone();
    trailing.push(0);
    for input in [
        bad_checksum,
        trailing,
        png[..png.len() - 1].to_vec(),
        add_png_chunk(&png, b"eXIf", &[1, 2, 3]),
    ] {
        assert_eq!(source().decode(&input), Err(ImageError::InvalidImage));
    }
    for limits in [
        ImageLimits {
            max_chunks: 2,
            ..Default::default()
        },
        ImageLimits {
            max_metadata_bytes: 2,
            ..Default::default()
        },
    ] {
        let decoder = SupportedImageDecoder::new(limits, ProcessingLimits::default());
        assert_eq!(
            decoder.decode(&add_png_chunk(&png, b"tEXt", b"key\0value")),
            Err(ImageError::ResourceLimitExceeded)
        );
    }
    let tiny_output = PngCodec::new(
        ImageLimits::default(),
        ProcessingLimits {
            max_output_bytes: 1,
            ..Default::default()
        },
    );
    assert_eq!(
        tiny_output.encode(&image()),
        Err(ImageError::ResourceLimitExceeded)
    );
    let tiny_webp = WebPCodec::new(
        ImageLimits::default(),
        ProcessingLimits {
            max_output_bytes: 1,
            ..Default::default()
        },
    );
    assert_eq!(
        tiny_webp.encode_image(
            &image().to_rgba8(24).unwrap(),
            CompressionOptions::WebPLossless
        ),
        Err(ImageError::ResourceLimitExceeded)
    );
}

#[test]
fn rejects_png_animation_profiles_and_non_srgb_color_information() {
    let png = PngCodec::default().encode(&image()).unwrap();
    for (kind, payload) in [
        (b"acTL", &[0; 8][..]),
        (b"iCCP", b"profile\0\0"),
        (b"gAMA", &[0, 1, 0x86, 0xa0]),
        (b"cHRM", &[0; 32]),
    ] {
        assert_eq!(
            source().decode(&add_png_chunk(&png, kind, payload)),
            Err(ImageError::UnsupportedFeature)
        );
    }
    let srgb = add_png_chunk(&png, b"sRGB", &[0]);
    let srgb = add_png_chunk(&srgb, b"gAMA", &45_455u32.to_be_bytes());
    assert_eq!(source().decode(&srgb).unwrap(), image());
}

#[test]
fn checks_output_against_output_limit_instead_of_upload_limit() {
    let input = PngCodec::default().encode(&image()).unwrap();
    let limits = ImageLimits {
        max_input_bytes: input.len(),
        ..Default::default()
    };
    let processing = ProcessingLimits::default();
    let decoder = SupportedImageDecoder::new(limits, processing);
    let (jpeg, _) = encoders(limits, processing);
    let output = process_image(
        &input,
        &decoder,
        &jpeg,
        options(false, 90),
        limits,
        processing,
    )
    .unwrap();
    assert!(output.len() > input.len());
    assert!(decoder.decode(&output).is_err());
    assert!(decoder.decode_output(&output).is_ok());
}

#[test]
fn rejects_forged_png_dimensions_before_decode() {
    let input = PngCodec::default().encode(&image()).unwrap();
    let mut header = input[16..29].to_vec();
    header[..4].copy_from_slice(&16_384u32.to_be_bytes());
    header[4..8].copy_from_slice(&16_384u32.to_be_bytes());
    let mut forged = input[..8].to_vec();
    forged.extend(png_chunk(b"IHDR", &header));
    forged.extend_from_slice(&input[33..]);
    assert_eq!(
        source().decode(&forged),
        Err(ImageError::ResourceLimitExceeded)
    );
}

#[test]
fn rejects_excess_inflated_pixels_and_skips_compressed_text() {
    let excessive = include_bytes!("fixtures/png/excess-image-data.png");
    assert!(source().decode(excessive).is_err());
    let input = include_bytes!("fixtures/png/compressed-text.png");
    let output = convert_to(input, CompressionOptions::Png);
    assert_eq!(source().decode(&output).unwrap().pixels(), [0, 0, 0]);
    assert!(!output.windows(4).any(|bytes| bytes == b"zTXt"));
}

#[test]
fn rejects_every_truncated_prefix_of_supported_formats() {
    for input in [
        PngCodec::default().encode(&image()).unwrap(),
        jpeg(false, None),
        jpeg(true, None),
        webp_lossless(None),
        convert_to(&webp_lossless(None), options(true, 80)),
    ] {
        for length in 0..input.len() {
            assert!(
                source().decode(&input[..length]).is_err(),
                "accepted {length}/{} bytes",
                input.len()
            );
        }
    }
}

#[test]
fn validates_fragmented_idat_checksums_and_end_of_zlib_stream() {
    let input = PngCodec::default().encode(&image()).unwrap();
    let mut compressed = Vec::new();
    let mut position = 8;
    while position < input.len() {
        let length = u32::from_be_bytes(input[position..position + 4].try_into().unwrap()) as usize;
        if &input[position + 4..position + 8] == b"IDAT" {
            compressed.extend_from_slice(&input[position + 8..position + 8 + length]);
        }
        position += length + 12;
    }
    let make_png = |data: &[u8], split: bool| {
        let mut bytes = input[..33].to_vec();
        for fragment in data.chunks(if split { 1 } else { data.len() }) {
            bytes.extend(png_chunk(b"IDAT", fragment));
        }
        bytes.extend(png_chunk(b"IEND", &[]));
        bytes
    };
    assert_eq!(
        source().decode(&make_png(&compressed, true)).unwrap(),
        image()
    );
    let mut wrong_checksum = compressed.clone();
    *wrong_checksum.last_mut().unwrap() ^= 1;
    let mut trailing = compressed.clone();
    trailing.push(0);
    for data in [
        wrong_checksum,
        trailing,
        compressed[..compressed.len() - 1].to_vec(),
    ] {
        assert_eq!(
            source().decode(&make_png(&data, false)),
            Err(ImageError::InvalidImage)
        );
    }
}

#[test]
fn compressor_produces_every_requested_format() {
    use ciphermath_core::image::{
        CompressionMode, CompressionRequest, ImageCompressor, ImageFormat,
    };

    let compressor = ImageCompressor::new(ImageLimits::default(), ProcessingLimits::default());
    let original = image();
    let file = PngCodec::default().encode(&original).unwrap();
    for (mode, format, expected_format) in [
        (CompressionMode::Lossless, "png", ImageFormat::Png),
        (CompressionMode::Lossless, "webp", ImageFormat::WebP),
        (CompressionMode::Lossy, "jpeg", ImageFormat::Jpeg),
        (CompressionMode::Lossy, "webp", ImageFormat::WebP),
    ] {
        let result = compressor
            .compress(CompressionRequest {
                file: file.clone(),
                mode,
                format: ImageFormat::from_name(format),
                quality: None,
                sampling: None,
            })
            .unwrap();
        assert_eq!(result.format, expected_format);
        let decoded = source().decode_output(&result.bytes).unwrap();
        assert_eq!(
            (decoded.width(), decoded.height()),
            (original.width(), original.height())
        );
        match expected_format {
            ImageFormat::Png => assert!(result.bytes.starts_with(b"\x89PNG\r\n\x1a\n")),
            ImageFormat::Jpeg => assert!(result.bytes.starts_with(&[0xff, 0xd8])),
            ImageFormat::WebP => {
                assert!(result.bytes.starts_with(b"RIFF"));
                assert_eq!(&result.bytes[8..12], b"WEBP");
            }
        }
        if mode == CompressionMode::Lossless {
            assert!(decoded.rgba_samples().eq(original.rgba_samples()));
        }
    }
}
