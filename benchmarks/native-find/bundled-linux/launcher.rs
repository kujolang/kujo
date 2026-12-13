// Linux startup experiment. Included as a bin target in an isolated checkout.
use std::{
    ffi::{c_char, c_void, CStr, CString},
    fs::File,
    io::{self, Read, Seek, SeekFrom},
    process::ExitCode,
};

use rustix::fs::{fcntl_add_seals, memfd_create, MemfdFlags, SealFlags};

const TRAILER: &[u8; 8] = b"KUJODSO1";

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    match args.next().as_deref() {
        Some(command) if command == "find" => return kujo::find::cli(args, "kujo find"),
        Some(command) if command == "grep" => return kujo::search::cli(args, "kujo grep"),
        _ => {}
    }
    match run_embedded() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error loading Kujo runtime: {error}");
            ExitCode::from(6)
        }
    }
}

fn run_embedded() -> io::Result<()> {
    let mut executable = File::open("/proc/self/exe")?;
    let length = executable.seek(SeekFrom::End(-16))?;
    let mut trailer = [0; 16];
    executable.read_exact(&mut trailer)?;
    let payload = u64::from_le_bytes(trailer[..8].try_into().unwrap());
    if &trailer[8..] != TRAILER || payload == 0 || payload >= length {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid runtime trailer"));
    }
    executable.seek(SeekFrom::Start(length - payload))?;

    let mut image =
        File::from(memfd_create("kujo-runtime", MemfdFlags::CLOEXEC | MemfdFlags::ALLOW_SEALING)?);
    if io::copy(&mut executable.take(payload), &mut image)? != payload {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    fcntl_add_seals(
        &image,
        SealFlags::SEAL | SealFlags::GROW | SealFlags::SHRINK | SealFlags::WRITE,
    )?;

    use std::os::fd::AsRawFd;
    let path = CString::new(format!("/proc/self/fd/{}", image.as_raw_fd())).unwrap();
    // SAFETY: the path identifies our sealed descriptor. The experimental
    // packager appends a runtime built with the entry symbol and signature below.
    // Keep the dlopen reference for the process lifetime because the runtime may
    // register callbacks and spawn threads.
    unsafe {
        let handle = libc::dlopen(path.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL);
        if handle.is_null() {
            return Err(loader_error(libc::dlerror()));
        }
        let entry = libc::dlsym(handle, c"kujo_embedded_runtime_v1".as_ptr());
        if entry.is_null() {
            return Err(loader_error(libc::dlerror()));
        }
        let entry = std::mem::transmute::<*mut c_void, extern "C" fn()>(entry);
        entry();
    }
    Ok(())
}

fn loader_error(message: *const c_char) -> io::Error {
    if message.is_null() {
        return io::Error::other("unknown loader error");
    }
    // SAFETY: dlerror supplies a NUL-terminated message valid until the next
    // loader error on this thread.
    io::Error::other(unsafe { CStr::from_ptr(message) }.to_string_lossy().into_owned())
}
