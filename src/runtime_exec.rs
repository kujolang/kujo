// The Linux package starts native tools in a static PIE. Enter the embedded
// dynamically linked CLI via exec, never loading two C runtimes together.
use rustix::fs::{fcntl_add_seals, memfd_create, MemfdFlags, SealFlags};
use std::{
    fs::File,
    io::{self, Write},
    os::{fd::AsRawFd, unix::process::CommandExt},
    process::Command,
};

#[link_section = ".kujo.runtime"]
static IMAGE: [u8; include_bytes!(env!("KUJO_RUNTIME_IMAGE")).len()] =
    *include_bytes!(env!("KUJO_RUNTIME_IMAGE"));

pub(super) fn run(_: u8) -> io::Result<u8> {
    let launcher = std::env::current_exe()?;
    let flags = MemfdFlags::CLOEXEC | MemfdFlags::ALLOW_SEALING;
    let fd = match memfd_create("kujo-runtime", flags | MemfdFlags::EXEC) {
        Err(rustix::io::Errno::INVAL) => memfd_create("kujo-runtime", flags),
        result => result,
    }?;
    let mut image = File::from(fd);
    image.write_all(&IMAGE)?;
    fcntl_add_seals(
        &image,
        SealFlags::SEAL | SealFlags::GROW | SealFlags::SHRINK | SealFlags::WRITE,
    )?;
    Err(Command::new(format!("/proc/self/fd/{}", image.as_raw_fd()))
        .arg0(launcher)
        .args(std::env::args_os().skip(1))
        .exec())
}
