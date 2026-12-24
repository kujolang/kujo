// Rattle and Blood both export two mutable slices as pointer/length pairs.
unsafe extern "C" {
    fn restore_pixels(p: *mut usize, n: usize, scratch: *mut usize, m: usize) -> usize;
}

fn restore(pixels: &mut [usize], scratch: &mut [usize]) {
    // SAFETY: distinct live mutable slices, and usize is u64 on this target.
    let count = unsafe {
        restore_pixels(pixels.as_mut_ptr(), pixels.len(), scratch.as_mut_ptr(), scratch.len())
    };
    assert_eq!(count, pixels.len());
}
