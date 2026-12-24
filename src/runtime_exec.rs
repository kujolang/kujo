// The static launcher must never load a second C runtime into its process.
use rustix::fs::{fcntl_add_seals, memfd_create, MemfdFlags, SealFlags};
use std::{
    ffi::{CString, OsStr},
    fs::{self, File},
    io::{self, Write},
    os::unix::{
        ffi::OsStrExt,
        fs::{MetadataExt, PermissionsExt},
    },
};

#[link_section = ".kujo.runtime"]
static IMAGE: [u8; include_bytes!(env!("KUJO_RUNTIME_IMAGE")).len()] =
    *include_bytes!(env!("KUJO_RUNTIME_IMAGE"));

pub(super) fn run(_: u8) -> io::Result<u8> {
    // Resolve the installation path before exec. AT_EXECFN comes from the
    // kernel, unlike argv[0], and works when procfs isn't mounted.
    let launcher = std::env::current_exe().or_else(|error| {
        let path = OsStr::from_bytes(rustix::param::linux_execfn().to_bytes());
        if path.is_empty() {
            return Err(error);
        }
        fs::canonicalize(path)
    })?;
    let args = std::iter::once(launcher.into_os_string())
        .chain(std::env::args_os().skip(1))
        .map(|s| CString::new(s.as_bytes()))
        .collect::<Result<Vec<_>, _>>()?;
    let env = std::env::vars_os()
        .map(|(mut key, value)| {
            key.push("=");
            key.push(value);
            CString::new(key.as_bytes())
        })
        .collect::<Result<Vec<_>, _>>()?;
    let execute = |file: File| -> io::Result<u8> {
        match nix::unistd::fexecve(file, &args, &env) {
            Ok(never) => match never {},
            Err(error) => Err(error.into()),
        }
    };
    let error = match sealed_image().and_then(execute) {
        Ok(status) => return Ok(status),
        Err(error) => error,
    };
    disk_image().and_then(execute).map_err(|disk| {
        io::Error::new(disk.kind(), format!("memory image: {error}, private /tmp image: {disk}"))
    })
}

fn sealed_image() -> io::Result<File> {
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
    Ok(image)
}

fn disk_image() -> io::Result<File> {
    // No ambient TMPDIR or executable pathname at exec time. Reopen read-only
    // before dropping the writer (ETXTBSY), then unlink before execution.
    let root = fs::symlink_metadata("/")?;
    let tmp = fs::symlink_metadata("/tmp")?;
    if root.uid() != 0
        || root.mode() & 0o022 != 0
        || !tmp.is_dir()
        || tmp.uid() != 0
        || (tmp.mode() & 0o022 != 0 && tmp.mode() & 0o1000 == 0)
    {
        return Err(io::Error::new(io::ErrorKind::PermissionDenied, "untrusted /tmp"));
    }
    let dir = tempfile::Builder::new()
        .permissions(fs::Permissions::from_mode(0o700))
        .tempdir_in("/tmp")?;
    let path = dir.path().join("kujo");
    let mut writer = File::create_new(&path)?;
    writer.write_all(&IMAGE)?;
    writer.set_permissions(fs::Permissions::from_mode(0o500))?;
    let image = File::open(&path)?;
    let before = writer.metadata()?;
    let after = image.metadata()?;
    if (before.dev(), before.ino()) != (after.dev(), after.ino()) {
        return Err(io::Error::other("runtime image changed"));
    }
    drop(writer);
    fs::remove_file(path)?;
    dir.close()?;
    Ok(image)
}
