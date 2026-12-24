// The generated Blood function accepts two pointers to { data, length }.
#[repr(C)]
struct Buffer {
    data: *mut usize,
    len: usize,
}

unsafe extern "C" {
    fn dog_sort(pixels: *mut Buffer, scratch: *mut Buffer) -> u64;
}

#[no_mangle]
extern "C" fn __blood_trap_bounds(_: *const u8, _: u64, _: u64) -> ! {
    std::process::abort()
}

#[no_mangle]
extern "C" fn __blood_trap_integer_overflow(_: *const u8) -> ! {
    std::process::abort()
}

fn restore(pixels: &mut [usize], scratch: &mut [usize]) {
    let mut p = Buffer { data: pixels.as_mut_ptr(), len: pixels.len() };
    let mut s = Buffer { data: scratch.as_mut_ptr(), len: scratch.len() };
    // SAFETY: separate mutable borrows, native 64-bit cells, live through the call.
    let count = unsafe { dog_sort(&mut p, &mut s) };
    assert_eq!(count, pixels.len() as u64);
}
