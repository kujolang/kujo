//! Synthetic Linux control only. Time copying a contiguous regular file
//! through two ordinary descriptors. No traversal, filtering or search.
#![forbid(unsafe_code)]

use std::fs::{File, OpenOptions};
use std::io::{self, ErrorKind};
use std::os::unix::fs::{FileExt, MetadataExt, OpenOptionsExt};
use std::path::Path;
use std::thread;

fn transfer(file: File, mut pos: u64, end: u64, chunk: usize) -> io::Result<()> {
    let mut buf = vec![0; chunk];
    while pos < end {
        let len = (end - pos).min(chunk as u64) as usize;
        file.read_exact_at(&mut buf[..len], pos)?;
        pos += len as u64;
    }
    Ok(())
}

fn copy_ranges(path: &Path, chunk: usize) -> io::Result<u64> {
    // Linux x86-64 O_NOFOLLOW | O_NONBLOCK | O_NOCTTY. Only use on
    // the controlled, immutable single-file benchmark fixture.
    const O_NOFOLLOW: i32 = 0x20000;
    const O_NONBLOCK: i32 = 0x800;
    const O_NOCTTY: i32 = 0x100;
    let open = || {
        OpenOptions::new().read(true).custom_flags(O_NOFOLLOW | O_NONBLOCK | O_NOCTTY).open(path)
    };
    let first = open()?;
    let second = open()?;
    let a = first.metadata()?;
    let b = second.metadata()?;
    let identity = |m: &std::fs::Metadata| (m.dev(), m.ino(), m.len());
    if !a.is_file() || identity(&a) != identity(&b) {
        return Err(io::Error::new(ErrorKind::InvalidInput, "expected one stable regular file"));
    }
    let size = a.len();
    let mid = size / 2;
    thread::scope(|scope| {
        let worker = scope.spawn(move || transfer(first, 0, mid, chunk));
        transfer(second, mid, size, chunk)?;
        worker.join().expect("copy worker panicked")
    })?;
    Ok(size)
}

fn main() -> io::Result<()> {
    let mut args = std::env::args_os().skip(1);
    let path = args.next().expect("expected fixture path");
    let chunk = match args.next().as_deref().and_then(|s| s.to_str()) {
        Some("16") => 16,
        Some("64") => 64,
        Some("256") => 256,
        Some("1024") => 1024,
        _ => panic!("pass 16, 64, 256 or 1024 KiB"),
    };
    println!("{}", copy_ranges(Path::new(&path), chunk * 1024)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_ranges_and_reject_short_input() {
        let path = Path::new(file!());
        let size = path.metadata().unwrap().len();
        assert_eq!(copy_ranges(path, 17).unwrap(), size);
        let file = File::open(path).unwrap();
        assert_eq!(transfer(file, 1, size + 1, 17).unwrap_err().kind(), ErrorKind::UnexpectedEof);
    }

    #[test]
    fn rejects_directory_and_symlink() {
        assert!(copy_ranges(Path::new("."), 64).is_err());
        assert!(copy_ranges(Path::new("/proc/self/exe"), 64).is_err());
    }
}
