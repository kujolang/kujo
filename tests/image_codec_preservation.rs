#![cfg(feature = "runtime-image")]
#![forbid(unsafe_code)]

use image::{DynamicImage, ImageBuffer, ImageFormat, Rgb, Rgba};
use std::io::Cursor;

fn round_trip(image: &DynamicImage, format: ImageFormat) -> DynamicImage {
    let mut buffer = Cursor::new(Vec::new());
    image.write_to(&mut buffer, format).unwrap();
    image::load_from_memory_with_format(buffer.get_ref(), format).unwrap()
}

#[test]
fn exr_preserves_linear_float_channels_across_tile_boundaries() {
    let original = ImageBuffer::from_fn(137, 79, |x, y| {
        Rgba([x as f32 / 32.0, y as f32 / 64.0, -0.5, (x % 5) as f32 / 4.0])
    });
    let input = DynamicImage::ImageRgba32F(original.clone());
    assert_eq!(round_trip(&input, ImageFormat::OpenExr).into_rgba32f(), original);
}

#[test]
fn png_and_jpeg_remain_available_to_the_pdf_pipeline() {
    let input = DynamicImage::ImageRgb8(ImageBuffer::from_pixel(17, 9, Rgb([24, 80, 160])));
    assert_eq!(round_trip(&input, ImageFormat::Png).into_rgb8(), input.to_rgb8());
    let jpeg = round_trip(&input, ImageFormat::Jpeg).into_rgb8();
    assert_eq!(jpeg.dimensions(), (17, 9));
    for (a, b) in jpeg.as_raw().iter().zip(input.as_bytes()) {
        assert!(a.abs_diff(*b) <= 3);
    }
}
