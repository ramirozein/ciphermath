use ciphermath_core::image::{Image, PixelFormat, TransparentColor};

#[test]
fn rounds_sixteen_bit_samples_before_webp_encoding() {
    let image = Image::new(
        2,
        1,
        PixelFormat::Rgba16,
        [128u16, 129, 32768, 65535, 65534, 0, 257, 32896]
            .into_iter()
            .flat_map(u16::to_be_bytes)
            .collect(),
        16,
    )
    .unwrap();
    assert_eq!(
        image.to_rgba8(8).unwrap().pixels(),
        &[0, 1, 128, 255, 255, 0, 1, 128]
    );
}

#[test]
fn composites_partial_transparency_on_white_without_discarding_alpha() {
    let image = Image::new(
        3,
        1,
        PixelFormat::Rgba8,
        vec![100, 0, 200, 0, 0, 0, 0, 128, 100, 50, 200, 255],
        12,
    )
    .unwrap();
    assert_eq!(
        image.to_rgb8_on_white(9).unwrap().pixels(),
        &[255, 255, 255, 127, 127, 127, 100, 50, 200]
    );
}

#[test]
fn transparency_keys_match_all_channels_at_the_original_bit_depth() {
    let gray = Image::new(2, 1, PixelFormat::Gray8, vec![127, 128], 2)
        .unwrap()
        .with_transparent_color(TransparentColor::Gray(127))
        .unwrap();
    let rgb = Image::new(
        2,
        1,
        PixelFormat::Rgb16,
        [128u16, 512, 65535, 128, 513, 65535]
            .into_iter()
            .flat_map(u16::to_be_bytes)
            .collect(),
        12,
    )
    .unwrap()
    .with_transparent_color(TransparentColor::Rgb([128, 512, 65535]))
    .unwrap();

    for image in [gray, rgb] {
        let alpha: Vec<_> = image.rgba_samples().map(|pixel| pixel[3]).collect();
        assert_eq!(alpha, [0, u16::MAX]);
    }
}
