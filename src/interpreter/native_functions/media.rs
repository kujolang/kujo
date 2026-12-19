//! Private ABI for the paired Linux CLI and its embedded media library.
//! Keep native pixels, precision, color profiles and allocations in the library.
use std::ffi::c_void;

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) enum Op {
    Open,
    Save,
    Release,
    Pixel(u32, u32),
    Set(u32, u32, [u8; 4]),
    Resize(u32, u32, bool),
    Crop(u32, u32, u32, u32),
    Rotate(u16),
    Flip(bool),
    Gray,
    Blur(f32),
    Brighten(i32),
    Contrast(f32),
}

#[repr(C)]
#[derive(Default)]
pub(crate) struct Response {
    handle: *mut c_void,
    width: u32,
    height: u32,
    pixel: [u8; 4],
}

type ErrorSink = unsafe extern "C" fn(*mut c_void, *const u8, usize);
#[cfg(kujo_lazy_pdf)]
pub(crate) type Entry =
    unsafe extern "C" fn(*mut c_void, Op, *const u8, usize, *mut c_void, ErrorSink) -> Response;

#[cfg(kujo_pdf_image)]
impl Response {
    fn owned(image: image::DynamicImage) -> Self {
        Self {
            width: image.width(),
            height: image.height(),
            handle: Box::into_raw(Box::new(image)).cast(),
            ..Self::default()
        }
    }
}

/// # Safety
/// Except for Open, handle belongs to this library and is exclusively held
/// during the call. Release consumes it once. The path and error slot live
/// until return and the callback must not unwind.
#[cfg(kujo_pdf_image)]
#[no_mangle]
unsafe extern "C" fn kujo_image_v1(
    handle: *mut c_void,
    op: Op,
    path: *const u8,
    len: usize,
    ctx: *mut c_void,
    fail: ErrorSink,
) -> Response {
    use image::{DynamicImage, GenericImage, GenericImageView, Rgba};
    let result = std::panic::catch_unwind(|| -> Result<Response, String> {
        // SAFETY: the caller borrows a valid UTF-8 path for this call.
        let path = std::str::from_utf8(unsafe { std::slice::from_raw_parts(path, len) })
            .map_err(|_| "invalid image path")?;
        if matches!(op, Op::Open) {
            return image::open(path).map(Response::owned).map_err(|e| e.to_string());
        }
        let ptr = handle.cast::<DynamicImage>();
        if ptr.is_null() {
            return Err("missing image handle".into());
        }
        if matches!(op, Op::Release) {
            // SAFETY: the unique host owner is being dropped.
            drop(unsafe { Box::from_raw(ptr) });
            return Ok(Response::default());
        }
        // SAFETY: host serializes accesses with the image mutex. No reference escapes.
        let img = unsafe { &mut *ptr };
        let next = match op {
            Op::Save => {
                img.save(path).map_err(|e| e.to_string())?;
                return Ok(Response::default());
            }
            Op::Pixel(x, y) => {
                return Ok(Response { pixel: img.get_pixel(x, y).0, ..Response::default() })
            }
            Op::Set(x, y, pixel) => {
                img.put_pixel(x, y, Rgba(pixel));
                return Ok(Response::default());
            }
            Op::Resize(w, h, true) => img.resize(w, h, image::imageops::FilterType::Lanczos3),
            Op::Resize(w, h, false) => {
                img.resize_exact(w, h, image::imageops::FilterType::Lanczos3)
            }
            Op::Crop(x, y, w, h) => img.crop_imm(x, y, w, h),
            Op::Rotate(90) => img.rotate90(),
            Op::Rotate(180) => img.rotate180(),
            Op::Rotate(270) => img.rotate270(),
            Op::Flip(true) => img.fliph(),
            Op::Flip(false) => img.flipv(),
            Op::Gray => img.grayscale(),
            Op::Blur(s) => img.blur(s),
            Op::Brighten(n) => img.brighten(n),
            Op::Contrast(c) => img.adjust_contrast(c),
            _ => return Err("invalid image operation".into()),
        };
        Ok(Response::owned(next))
    })
    .unwrap_or_else(|_| Err("image operation failed safely".into()));
    result.unwrap_or_else(|message| {
        // SAFETY: caller copies the message synchronously.
        unsafe { fail(ctx, message.as_ptr(), message.len()) };
        Response::default()
    })
}

#[cfg(kujo_lazy_pdf)]
mod host {
    use super::*;
    use std::ptr::NonNull;

    pub struct Image {
        entry: Entry,
        ptr: NonNull<c_void>,
        width: u32,
        height: u32,
    }

    // SAFETY: the underlying DynamicImage is Send. A single Image owns it
    // and the VM shares it only behind its existing mutex.
    unsafe impl Send for Image {}

    unsafe extern "C" fn fail(ctx: *mut c_void, bytes: *const u8, len: usize) {
        // SAFETY: invoke supplies an exclusive slot and the library borrows
        // the diagnostic bytes until this callback returns.
        unsafe {
            *ctx.cast::<Option<String>>() =
                Some(String::from_utf8_lossy(std::slice::from_raw_parts(bytes, len)).into_owned());
        }
    }

    fn invoke(entry: Entry, image: *mut c_void, op: Op, path: &str) -> Result<Response, String> {
        let mut error: Option<String> = None;
        // SAFETY: private calls supply either Open and null, or a live handle
        // from this entry point. No pointer into the host is retained.
        let response = unsafe {
            entry(
                image,
                op,
                path.as_ptr(),
                path.len(),
                (&mut error as *mut Option<String>).cast(),
                fail,
            )
        };
        error.map_or(Ok(response), Err)
    }

    impl Drop for Image {
        fn drop(&mut self) {
            let _ = invoke(self.entry, self.ptr.as_ptr(), Op::Release, "");
        }
    }

    impl Image {
        fn owned(entry: Entry, r: Response) -> Result<Self, String> {
            Ok(Self {
                entry,
                ptr: NonNull::new(r.handle).ok_or("missing image result")?,
                width: r.width,
                height: r.height,
            })
        }
        pub fn open(path: &str) -> Result<Self, String> {
            let entry = super::super::pdf::image_entry()?;
            Self::owned(entry, invoke(entry, std::ptr::null_mut(), Op::Open, path)?)
        }
        pub fn width(&self) -> u32 {
            self.width
        }
        pub fn height(&self) -> u32 {
            self.height
        }
        pub fn save(&self, path: &str) -> Result<(), String> {
            invoke(self.entry, self.ptr.as_ptr(), Op::Save, path).map(|_| ())
        }
        fn apply(&self, op: Op) -> Response {
            invoke(self.entry, self.ptr.as_ptr(), op, "").expect("image operation failed")
        }
        fn transform(&self, op: Op) -> Self {
            Self::owned(self.entry, self.apply(op)).expect("image transform failed")
        }
        pub fn get_pixel(&self, x: u32, y: u32) -> image::Rgba<u8> {
            image::Rgba(self.apply(Op::Pixel(x, y)).pixel)
        }
        pub fn put_pixel(&mut self, x: u32, y: u32, p: image::Rgba<u8>) {
            self.apply(Op::Set(x, y, p.0));
        }
        pub fn resize(&self, w: u32, h: u32, _: image::imageops::FilterType) -> Self {
            self.transform(Op::Resize(w, h, true))
        }
        pub fn resize_exact(&self, w: u32, h: u32, _: image::imageops::FilterType) -> Self {
            self.transform(Op::Resize(w, h, false))
        }
        pub fn crop_imm(&self, x: u32, y: u32, w: u32, h: u32) -> Self {
            self.transform(Op::Crop(x, y, w, h))
        }
        pub fn rotate90(&self) -> Self {
            self.transform(Op::Rotate(90))
        }
        pub fn rotate180(&self) -> Self {
            self.transform(Op::Rotate(180))
        }
        pub fn rotate270(&self) -> Self {
            self.transform(Op::Rotate(270))
        }
        pub fn fliph(&self) -> Self {
            self.transform(Op::Flip(true))
        }
        pub fn flipv(&self) -> Self {
            self.transform(Op::Flip(false))
        }
        pub fn grayscale(&self) -> Self {
            self.transform(Op::Gray)
        }
        pub fn blur(&self, n: f32) -> Self {
            self.transform(Op::Blur(n))
        }
        pub fn brighten(&self, n: i32) -> Self {
            self.transform(Op::Brighten(n))
        }
        pub fn adjust_contrast(&self, n: f32) -> Self {
            self.transform(Op::Contrast(n))
        }
    }
}
#[cfg(kujo_lazy_pdf)]
pub use host::Image;
