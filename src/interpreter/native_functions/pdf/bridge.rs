//! Private, versioned boundary between two parts of the same release.
//! Borrow slices only for the duration of a call. Each side allocates and
//! drops its own Rust objects. No runtime Value or file path crosses the ABI.
#[cfg(kujo_lazy_pdf)]
use super::RenderedPdf;
use super::{AssetMap, RenderOptions};
use std::ffi::c_void;

type Reply = unsafe extern "C" fn(*mut c_void, *const u8, usize, usize, usize);
#[cfg(kujo_lazy_pdf)]
type Entry = unsafe extern "C" fn(*const u8, usize, *const u8, usize, *mut c_void, Reply);
type Sizes = Vec<(String, usize)>;
type Request = (String, RenderOptions, Sizes, Sizes);

#[cfg(kujo_pdf_image)]
fn dispatch(meta: &[u8], mut data: &[u8]) -> Result<(Vec<u8>, usize, usize), String> {
    if meta == b"dimensions" {
        let (w, h) = super::image_dimensions(data)?;
        return Ok((Vec::new(), w as usize, h as usize));
    }
    if meta.is_empty() {
        super::validate_font_data(data)?;
        return Ok((Vec::new(), 0, 0));
    }
    let (html, options, images, fonts): Request =
        serde_json::from_slice(meta).map_err(|_| "invalid pdf request")?;
    let mut unpack = |sizes: Sizes| -> Result<AssetMap, String> {
        let mut map = AssetMap::new();
        for (key, len) in sizes {
            let (bytes, rest) = data.split_at_checked(len).ok_or("invalid pdf asset length")?;
            map.insert(key, bytes.to_vec());
            data = rest;
        }
        Ok(map)
    };
    let images = unpack(images)?;
    let fonts = unpack(fonts)?;
    if !data.is_empty() {
        return Err("unexpected pdf asset bytes".into());
    }
    let result = super::render_document(html, options, images, fonts)?;
    Ok((result.bytes, result.pages, result.warning_count))
}

/// # Safety
/// The caller provides two readable buffers, a live reply context and a
/// non-unwinding callback. Neither input may alias the context.
#[cfg(kujo_pdf_image)]
#[no_mangle]
unsafe extern "C" fn kujo_pdf_v1(
    meta: *const u8,
    meta_len: usize,
    data: *const u8,
    len: usize,
    ctx: *mut c_void,
    reply: Reply,
) {
    let result = std::panic::catch_unwind(|| {
        // SAFETY: both buffers belong to the synchronous caller.
        unsafe {
            dispatch(
                std::slice::from_raw_parts(meta, meta_len),
                std::slice::from_raw_parts(data, len),
            )
        }
    })
    .unwrap_or_else(|_| Err("pdf renderer failed safely".into()));
    let (bytes, pages, warnings) = result.unwrap_or_else(|e| (e.into_bytes(), usize::MAX, 0));
    // SAFETY: the reply copies this buffer before we drop it.
    unsafe { reply(ctx, bytes.as_ptr(), bytes.len(), pages, warnings) }
}

#[cfg(kujo_lazy_pdf)]
mod host {
    use super::*;
    use std::{fs::File, io::Write, os::fd::AsRawFd, sync::OnceLock};

    use crate::interpreter::native_functions::media::Entry as ImageEntry;
    type Entries = (Entry, ImageEntry);
    static IMAGE: OnceLock<Result<Entries, String>> = OnceLock::new();

    pub(crate) fn image_entry() -> Result<ImageEntry, String> {
        IMAGE.get_or_init(load).as_ref().map(|entries| entries.1).map_err(Clone::clone)
    }

    fn load() -> Result<Entries, String> {
        use rustix::fs::{fcntl_add_seals, memfd_create, MemfdFlags, SealFlags};
        let error = |_| "pdf renderer image unavailable".to_string();
        let flags = MemfdFlags::CLOEXEC | MemfdFlags::ALLOW_SEALING;
        let fd = match memfd_create("kujo-pdf", flags | MemfdFlags::EXEC) {
            Err(rustix::io::Errno::INVAL) => memfd_create("kujo-pdf", flags),
            result => result,
        }
        .map_err(error)?;
        let mut file = File::from(fd);
        file.write_all(include_bytes!(env!("KUJO_PDF_IMAGE")))
            .map_err(|_| "pdf image write failed")?;
        fcntl_add_seals(
            &file,
            SealFlags::WRITE | SealFlags::GROW | SealFlags::SHRINK | SealFlags::SEAL,
        )
        .map_err(error)?;
        let path = std::ffi::CString::new(format!("/proc/self/fd/{}", file.as_raw_fd())).unwrap();
        // SAFETY: only the sealed, build-time embedded library is opened.
        // Keep the descriptor and handle for process lifetime so the loader
        // cannot reuse the name for a later image and callbacks remain valid.
        unsafe {
            let handle = libc::dlopen(path.as_ptr(), libc::RTLD_LOCAL | libc::RTLD_NOW);
            if handle.is_null() {
                return Err("pdf renderer could not be loaded".into());
            }
            let entry = libc::dlsym(handle, c"kujo_pdf_v1".as_ptr());
            let image = libc::dlsym(handle, c"kujo_image_v1".as_ptr());
            if entry.is_null() || image.is_null() {
                libc::dlclose(handle);
                return Err("pdf renderer entry missing".into());
            }
            std::mem::forget(file);
            Ok((
                std::mem::transmute::<*mut c_void, Entry>(entry),
                std::mem::transmute::<*mut c_void, ImageEntry>(image),
            ))
        }
    }

    type Output = (Vec<u8>, usize, usize);

    unsafe extern "C" fn receive(
        ctx: *mut c_void,
        ptr: *const u8,
        len: usize,
        pages: usize,
        warnings: usize,
    ) {
        // SAFETY: the image invokes this synchronously, once, with a live
        // byte slice and the exclusive output slot passed by invoke.
        unsafe {
            *ctx.cast::<Output>() =
                (std::slice::from_raw_parts(ptr, len).to_vec(), pages, warnings);
        }
    }

    fn invoke(meta: &[u8], bytes: &[u8]) -> Result<Output, String> {
        let entry = IMAGE.get_or_init(load).as_ref().map_err(Clone::clone)?.0;
        let mut output: Output = (Vec::new(), usize::MAX, 0);
        // SAFETY: the buffers and output remain live and disjoint until return.
        unsafe {
            entry(
                meta.as_ptr(),
                meta.len(),
                bytes.as_ptr(),
                bytes.len(),
                (&mut output as *mut Output).cast(),
                receive,
            );
        }
        if output.1 == usize::MAX {
            return Err(String::from_utf8_lossy(&output.0).into_owned());
        }
        Ok(output)
    }

    pub(in super::super) fn dimensions(bytes: &[u8]) -> Result<(u32, u32), String> {
        let (_, w, h) = invoke(b"dimensions", bytes)?;
        Ok((w as u32, h as u32))
    }

    pub(in super::super) fn validate_font_data(bytes: &[u8]) -> Result<(), String> {
        invoke(&[], bytes).map(|_| ())
    }

    pub(in super::super) fn render_document(
        html: String,
        options: RenderOptions,
        images: AssetMap,
        fonts: AssetMap,
    ) -> Result<RenderedPdf, String> {
        let mut bytes = Vec::new();
        let mut pack = |assets: AssetMap| -> Sizes {
            assets
                .into_iter()
                .map(|(key, value)| {
                    bytes.extend_from_slice(&value);
                    (key, value.len())
                })
                .collect()
        };
        let request: Request = (html, options, pack(images), pack(fonts));
        let meta = serde_json::to_vec(&request).map_err(|_| "invalid pdf request")?;
        let (bytes, pages, warning_count) = invoke(&meta, &bytes)?;
        Ok(RenderedPdf {
            bytes,
            pages,
            warning_count,
            width_mm: request.1.page_width_mm,
            height_mm: request.1.page_height_mm,
            warning_codes: vec!["renderer_warning".into(); warning_count],
        })
    }
}
#[cfg(kujo_lazy_pdf)]
pub(crate) use host::image_entry;
#[cfg(kujo_lazy_pdf)]
pub(super) use host::{dimensions, render_document, validate_font_data};
