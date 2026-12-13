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
    let result = if FD_MODE {
        run_find(args, "fd")
    } else {
        match args.next().as_deref() {
            Some(command) if command == "find" => run_find(args, "kujo find"),
            Some(command) if command == "grep" => return kujo::search::cli(args, "kujo grep"),
            _ => run_runtime(),
        }
    };
    match result {
        Ok(status) => ExitCode::from(status),
        Err(error) => {
            eprintln!("Error loading Kujo runtime: {error}");
            ExitCode::from(6)
        }
    }
}

fn run_find(args: impl Iterator<Item = std::ffi::OsString>, name: &'static str) -> io::Result<u8> {
    if let Some(status) = kujo::find::try_simple_cli(args, name) {
        return Ok(status);
    }
    let entry = runtime_symbol(c"kujo_embedded_find_v1")?;
    // SAFETY: this name is exported by the bundled runtime with this C ABI.
    let entry = unsafe { std::mem::transmute::<*mut c_void, extern "C" fn(u8) -> u8>(entry) };
    Ok(entry(u8::from(FD_MODE)))
}

#[allow(dead_code)]
fn run_embedded_grep() -> io::Result<u8> {
    let entry = runtime_symbol(c"kujo_embedded_grep_v1")?;
    // SAFETY: the bundle exports the selected entry with this C ABI.
    let entry = unsafe { std::mem::transmute::<*mut c_void, extern "C" fn() -> u8>(entry) };
    Ok(entry())
}

fn run_runtime() -> io::Result<u8> {
    let entry = runtime_symbol(c"kujo_embedded_runtime_v1")?;
    // SAFETY: this name is exported by the bundled runtime with this C ABI.
    let entry = unsafe { std::mem::transmute::<*mut c_void, extern "C" fn()>(entry) };
    entry();
    Ok(0)
}

fn runtime_symbol(symbol: &CStr) -> io::Result<*mut c_void> {
    let mut executable = File::open("/proc/self/exe")?;
    let length = executable.seek(SeekFrom::End(-16))?;
    let mut trailer = [0; 16];
    executable.read_exact(&mut trailer)?;
    let payload = u64::from_le_bytes(trailer[..8].try_into().unwrap());
    if &trailer[8..] != TRAILER || payload == 0 || payload >= length {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid runtime trailer"));
    }
    executable.seek(SeekFrom::Start(length - payload))?;

    let flags = MemfdFlags::CLOEXEC | MemfdFlags::ALLOW_SEALING;
    let image = match memfd_create("kujo-runtime", flags | MemfdFlags::EXEC) {
        // Older kernels predate MFD_EXEC and reject the unknown flag.
        Err(rustix::io::Errno::INVAL) => memfd_create("kujo-runtime", flags),
        result => result,
    }?;
    let mut image = File::from(image);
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
        let entry = libc::dlsym(handle, symbol.as_ptr());
        if entry.is_null() {
            return Err(loader_error(libc::dlerror()));
        }
        Ok(entry)
    }
}

fn loader_error(message: *const c_char) -> io::Error {
    if message.is_null() {
        return io::Error::other("unknown loader error");
    }
    // SAFETY: dlerror supplies a NUL-terminated message valid until the next
    // loader error on this thread.
    io::Error::other(unsafe { CStr::from_ptr(message) }.to_string_lossy().into_owned())
}
