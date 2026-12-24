// Loaded only on the language CLI path. The build embeds the image in
// the ordinary executable so it can be moved or installed as one file.
use rustix::fs::{fcntl_add_seals, memfd_create, MemfdFlags, SealFlags};
use std::{
    ffi::{c_void, CStr, CString},
    fs::File,
    io::{self, Write},
    os::{
        fd::AsRawFd,
        unix::{ffi::OsStrExt, fs::MetadataExt},
    },
    path::Path,
};

#[link_section = ".kujo.runtime"]
static IMAGE: [u8; include_bytes!(env!("KUJO_RUNTIME_IMAGE")).len()] =
    *include_bytes!(env!("KUJO_RUNTIME_IMAGE"));

pub(super) fn run(command: u8) -> io::Result<u8> {
    let entry = match load_from_memory() {
        Ok(entry) => entry,
        Err(error)
            if matches!(error.kind(), io::ErrorKind::Unsupported | io::ErrorKind::NotFound) =>
        {
            load_from_disk()?
        }
        Err(error) => return Err(error),
    };
    // SAFETY: the image is compiled with this entry point and neither
    // unwinding nor Rust-owned data cross the C ABI.
    let entry = unsafe { std::mem::transmute::<*mut c_void, extern "C" fn(u8) -> u8>(entry) };
    Ok(entry(command))
}

fn write_image(image: &mut File) -> io::Result<()> {
    // SAFETY: sysconf only reads the process page size for this option.
    let page_size = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
    let Ok(page_size) = usize::try_from(page_size) else {
        return image.write_all(&IMAGE);
    };
    if page_size == 0 {
        return image.write_all(&IMAGE);
    }

    let start = IMAGE.as_ptr() as usize;
    let mut written = 0;
    let mut discarded = start.next_multiple_of(page_size);
    for bytes in IMAGE.chunks(1024 * 1024) {
        image.write_all(bytes)?;
        written += bytes.len();
        let end = (start + written) / page_size * page_size;
        if end > discarded {
            // SAFETY: the range contains only whole, already-copied pages
            // inside the read-only embedded image. The bytes remain backed
            // by the executable if this advisory call is ignored.
            unsafe {
                libc::madvise(
                    IMAGE.as_ptr().add(discarded - start).cast_mut().cast(),
                    end - discarded,
                    libc::MADV_DONTNEED,
                );
            }
            discarded = end;
        }
    }
    Ok(())
}

fn load_from_memory() -> io::Result<*mut c_void> {
    let flags = MemfdFlags::CLOEXEC | MemfdFlags::ALLOW_SEALING;
    let image = match memfd_create("kujo-runtime", flags | MemfdFlags::EXEC) {
        Err(rustix::io::Errno::INVAL) => memfd_create("kujo-runtime", flags),
        result => result,
    }
    .map_err(|error| match error {
        rustix::io::Errno::NOSYS => io::Error::new(io::ErrorKind::Unsupported, error),
        _ => error.into(),
    })?;
    let mut image = File::from(image);
    write_image(&mut image)?;
    fcntl_add_seals(
        &image,
        SealFlags::SEAL | SealFlags::GROW | SealFlags::SHRINK | SealFlags::WRITE,
    )?;
    load_descriptor(&image)
}

fn load_descriptor(image: &File) -> io::Result<*mut c_void> {
    let path = format!("/proc/self/fd/{}", image.as_raw_fd());
    if !Path::new(&path).try_exists()? {
        return Err(io::Error::from(io::ErrorKind::NotFound));
    }
    load_symbol(&CString::new(path).expect("descriptor path contains no NUL"))
}

fn load_from_disk() -> io::Result<*mut c_void> {
    if Path::new("/proc/self/fd").is_dir() {
        // The file is unlinked as soon as it is created. The loader
        // opens the same inode through the descriptor.
        let mut image = tempfile::tempfile()?;
        write_image(&mut image)?;
        return load_descriptor(&image);
    }

    // Without procfs, the loader must reopen a pathname. Only a trusted
    // parent can protect the temporary directory from renames.
    let root = std::fs::symlink_metadata("/")?;
    let temporary = std::fs::symlink_metadata("/tmp")?;
    if root.uid() != 0
        || root.mode() & 0o022 != 0
        || !temporary.is_dir()
        || temporary.uid() != 0
        || (temporary.mode() & 0o022 != 0 && temporary.mode() & 0o1000 == 0)
    {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "loading the runtime without procfs needs a trusted /tmp",
        ));
    }
    let directory = tempfile::tempdir_in("/tmp")?;
    let path = directory.path().join("runtime.so");
    let mut image = std::fs::OpenOptions::new().create_new(true).write(true).open(&path)?;
    write_image(&mut image)?;
    drop(image);
    let path = CString::new(path.as_os_str().as_bytes())?;
    // dlopen retains the mapping. Drop the file and directory before
    // entering the runtime, which can exit without running our destructors.
    load_symbol(&path)
}

fn load_symbol(path: &CStr) -> io::Result<*mut c_void> {
    // SAFETY: Both callers pass their own embedded runtime image, through
    // a sealed descriptor or a file in a private temporary directory.
    // Keep the handle alive because the runtime can start background work.
    unsafe {
        let handle = libc::dlopen(path.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL);
        if handle.is_null() {
            return Err(loader_error());
        }
        let entry = libc::dlsym(handle, c"kujo_runtime_cli_v2".as_ptr());
        if entry.is_null() {
            return Err(loader_error());
        }
        Ok(entry)
    }
}

unsafe fn loader_error() -> io::Error {
    // SAFETY: dlerror's result is valid until the next loader call on this thread.
    let message = unsafe { libc::dlerror() };
    if message.is_null() {
        return io::Error::other("unknown dynamic loader error");
    }
    io::Error::other(unsafe { CStr::from_ptr(message) }.to_string_lossy().into_owned())
}
