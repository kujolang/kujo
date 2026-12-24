// Matched native baseline. Keep the same packing, input stream and timing
// boundaries as radix.kujo. The VM's dynamic values have a different layout.
use std::{fs, time::Instant};

fn main() {
    const N: usize = 1_000_000;
    let image = fs::read("cat.gray").unwrap();
    assert_eq!(image.len(), N);
    let original: Vec<usize> =
        image.iter().enumerate().map(|(i, &value)| value as usize * N + i).collect();
    let mut pixels = original.clone();
    let mut scratch: Vec<usize> = (0..N).collect();
    let mut seed = 42_u64;
    for _ in 0..=108 {
        for i in (1..N).rev() {
            seed = (seed * 48271) % 2147483647;
            pixels.swap(i, seed as usize % (i + 1));
        }

        let start = Instant::now();
        let mut cols = [0usize; 1000];
        let mut rows = [0usize; 1000];
        for &v in &pixels {
            cols[v % 1000] += 1;
            rows[(v / 1000) % 1000] += 1;
        }
        let (mut a, mut b) = (0, 0);
        for i in 0..1000 {
            let (c, r) = (cols[i], rows[i]);
            cols[i] = a;
            rows[i] = b;
            a += c;
            b += r;
        }
        for &v in &pixels {
            let x = v % 1000;
            scratch[cols[x]] = v;
            cols[x] += 1;
        }
        for &v in &scratch {
            let y = (v / 1000) % 1000;
            pixels[rows[y]] = v;
            rows[y] += 1;
        }
        let elapsed = start.elapsed();
        assert_eq!(pixels, original);
        println!("{:.6}", elapsed.as_secs_f64() * 1000.0);
    }
}
