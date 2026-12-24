// Diagnostic binaries only. Count requested layout bytes, including the
// full replacement size on growth. System still owns every allocation.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
static BYTES: AtomicU64 = AtomicU64::new(0);
static REQUESTS: AtomicU64 = AtomicU64::new(0);
struct Count;
fn request(size: usize) {
    BYTES.fetch_add(size as u64, Relaxed);
    REQUESTS.fetch_add(1, Relaxed);
}
// SAFETY: all pointers and layouts are forwarded unchanged to System.
// The counters neither allocate nor modify the returned memory.
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        request(layout.size());
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        request(size);
        unsafe { System.realloc(ptr, layout, size) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        request(layout.size());
        unsafe { System.alloc_zeroed(layout) }
    }
}
#[global_allocator]
static METER: Count = Count;

fn report() {
    eprintln!("alloc {} {}", REQUESTS.load(Relaxed), BYTES.load(Relaxed));
}
