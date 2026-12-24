//! One unconfigured fixed string and an explicit regular file. Anything
//! requiring decoding, binary handling or streaming stays on the full CLI.
use rustix::fs::{fcntl_getfl, fstat, makedev, FileType, OFlags};
use std::{
    ffi::OsString,
    fs::File,
    io::{self, Read, Write},
    process::ExitCode,
};

pub(super) fn discard(out: &io::Stdout) -> bool {
    fstat(out).is_ok_and(|s| {
        FileType::from_raw_mode(s.st_mode) == FileType::CharacterDevice
            && s.st_rdev == makedev(1, 3)
    }) && fcntl_getfl(out).is_ok_and(|f| f.intersects(OFlags::WRONLY | OFlags::RDWR))
}

#[doc(hidden)]
pub fn try_literal_file(mut args: impl Iterator<Item = OsString>) -> Option<ExitCode> {
    if args.next()? != "-F" {
        return None;
    }
    let query = args.next()?;
    let path = args.next()?;
    let needle = query.to_str()?.as_bytes();
    if args.next().is_some()
        || needle.is_empty()
        || needle.len() > 128
        || needle.starts_with(b"-")
        || needle.contains(&b'\n')
        || path.as_encoded_bytes().starts_with(b"-")
        || std::env::var_os("RIPGREP_CONFIG_PATH").is_some()
        || std::env::var_os("RIPGREP_THREADS").is_some()
    {
        return None;
    }

    let stdout = io::stdout();
    let quiet = discard(&stdout);
    if !quiet && FileType::from_raw_mode(fstat(&stdout).ok()?.st_mode) != FileType::RegularFile {
        return None;
    }
    let meta = std::fs::metadata(&path).ok()?;
    if !meta.is_file() || meta.len() == 0 || (!quiet && meta.len() > 65536) {
        return None;
    }
    let file = File::open(&path).ok()?;
    let limit = if quiet { 4096 } else { 65536 };
    let size = meta.len().min(limit) as usize;
    let mut data = Vec::with_capacity(size + 1);
    file.take(size as u64 + 1).read_to_end(&mut data).ok()?;
    if data.starts_with(&[0xef, 0xbb, 0xbf])
        || data.starts_with(&[0xff, 0xfe])
        || data.starts_with(&[0xfe, 0xff])
        || memchr::memchr(0, &data).is_some()
    {
        return None;
    }
    let finder = memchr::memmem::Finder::new(needle);
    if quiet {
        // A complete matching line settles the status even in a longer file.
        let end = memchr::memrchr(b'\n', &data)?;
        return finder.find(&data[..end]).map(|_| ExitCode::SUCCESS);
    }
    if data.len() != size || !data.ends_with(b"\n") {
        return None;
    }
    let mut selected = Vec::new();
    let mut remaining = data.as_slice();
    while let Some(hit) = finder.find(remaining) {
        let start = memchr::memrchr(b'\n', &remaining[..hit]).map_or(0, |i| i + 1);
        let end = hit + memchr::memchr(b'\n', &remaining[hit..])? + 1;
        selected.extend_from_slice(&remaining[start..end]);
        remaining = &remaining[end..];
    }
    if selected.is_empty() {
        return Some(ExitCode::from(1));
    }
    let mut out = stdout.lock();
    Some(match out.write_all(&selected).and_then(|()| out.flush()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("rg: {error}");
            ExitCode::from(2)
        }
    })
}
