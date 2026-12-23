#![forbid(unsafe_code)]

use image::{DynamicImage, ImageBuffer, ImageFormat, Rgba};
use std::{hint::black_box, io::Cursor, time::Instant};
fn main() {
    for format in [ImageFormat::OpenExr, ImageFormat::Png, ImageFormat::Jpeg] {
        let f = DynamicImage::ImageRgba32F(ImageBuffer::from_fn(512, 384, |x, y| {
            Rgba([x as f32 / 512., y as f32 / 384., (x * y % 256) as f32 / 256., 1.])
        }));
        let image =
            if format == ImageFormat::OpenExr { f } else { DynamicImage::ImageRgb8(f.into_rgb8()) };
        let mut bytes = Cursor::new(vec![]);
        image.write_to(&mut bytes, format).unwrap();
        let start = Instant::now();
        for _ in 0..10 {
            let mut out = Cursor::new(vec![]);
            image.write_to(&mut out, format).unwrap();
            black_box(out);
        }
        let enc = start.elapsed();
        let start = Instant::now();
        for _ in 0..10 {
            black_box(image::load_from_memory_with_format(bytes.get_ref(), format).unwrap());
        }
        println!(
            "{format:?} {} {} {}",
            enc.as_micros(),
            start.elapsed().as_micros(),
            bytes.get_ref().len()
        );
    }
}
