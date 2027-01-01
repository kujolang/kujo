#[cfg(not(target_family = "wasm"))]
use cap_fs_ext::OpenOptionsSyncExt;
use std::fs::{File, Metadata};
use std::io;
use std::path::{Component, Path, PathBuf};

/// Open an ambient input without blocking on special files, then validate the opened handle.
#[cfg(not(target_family = "wasm"))]
pub(crate) fn open_regular_file(path: &Path) -> io::Result<(File, Metadata)> {
    let mut options = cap_std::fs::OpenOptions::new();
    options.read(true).nonblock(true);
    let file = cap_std::fs::File::open_ambient_with(path, &options, cap_std::ambient_authority())?;
    let file = file.into_std();
    let metadata = file.metadata()?;
    if !metadata.is_file() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "Input must be a regular file"));
    }
    Ok((file, metadata))
}

/// The standard library has no filesystem here and reports it as unsupported.
#[cfg(target_family = "wasm")]
pub(crate) fn open_regular_file(path: &Path) -> io::Result<(File, Metadata)> {
    let file = File::open(path)?;
    let metadata = file.metadata()?;
    Ok((file, metadata))
}

/// Open and validate a regular input, returning only the size needed by readers.
pub(crate) fn open_regular_file_with_len(path: &Path) -> io::Result<(File, u64)> {
    #[cfg(target_os = "linux")]
    {
        let (file, stat) = open_regular_at(rustix::fs::CWD, path, false)?;
        Ok((file, u64::try_from(stat.st_size).unwrap_or(0)))
    }
    #[cfg(not(target_os = "linux"))]
    {
        open_regular_file(path).map(|(file, metadata)| (file, metadata.len()))
    }
}

/// Validate the opened descriptor even when a directory entry advertised
/// a regular file. Callers walking without link following reject a swapped link.
#[cfg(target_os = "linux")]
pub(crate) fn open_regular_at(
    directory: impl std::os::fd::AsFd,
    name: impl rustix::path::Arg,
    nofollow: bool,
) -> io::Result<(File, rustix::fs::Stat)> {
    use rustix::fs::{fstat, openat, FileType, Mode, OFlags};
    let mut flags = OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NONBLOCK | OFlags::NOCTTY;
    if nofollow {
        flags |= OFlags::NOFOLLOW;
    }
    let fd = openat(directory, name, flags, Mode::empty())?;
    let stat = fstat(&fd)?;
    if FileType::from_raw_mode(stat.st_mode) != FileType::RegularFile {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "Input must be a regular file"));
    }
    Ok((File::from(fd), stat))
}

/// Open a no-follow leaf. Streaming searches can trade a length hint for
/// kernel validation during open. Other readers still need descriptor metadata.
#[cfg(target_os = "linux")]
pub(crate) fn open_search_leaf(
    parent: std::os::fd::BorrowedFd<'_>,
    name: &std::ffi::CStr,
    try_regular: &mut bool,
) -> io::Result<(File, u64)> {
    #[cfg(target_arch = "x86_64")]
    if *try_regular {
        // Linux uapi/linux/openat2.h. This flag exceeds the 32-bit OFlags
        // range. Older kernels reject unknown openat2 bits with EINVAL.
        const OPENAT2_REGULAR: u64 = 1 << 32;
        let mut how = lisy::open::OpenHow::new_read();
        how.fd = Some(parent);
        how.how.flags |= OPENAT2_REGULAR
            | (libc::O_NOFOLLOW | libc::O_NOCTTY | libc::O_NONBLOCK | libc::O_CLOEXEC) as u64;
        match how.open_raw(name) {
            Ok(fd) => return Ok((fd.into(), 0)),
            Err(err)
                if matches!(
                    err.raw_os_error(),
                    Some(libc::EINVAL | libc::ENOSYS | libc::EPERM)
                ) =>
            {
                *try_regular = false;
            }
            // Preserve the existing errors for missing or replaced leaves.
            Err(_) => {}
        }
    }
    #[cfg(not(target_arch = "x86_64"))]
    let _ = try_regular;
    let (file, stat) = open_regular_at(parent, name, true)?;
    Ok((file, u64::try_from(stat.st_size).unwrap_or(0)))
}

/// Stage a complete generated file without following an existing final symlink.
#[cfg(not(target_family = "wasm"))]
pub(crate) fn write_generated_file(path: &Path, bytes: &[u8]) -> io::Result<()> {
    use cap_fs_ext::{FollowSymlinks, OpenOptionsFollowExt};
    use std::io::{ErrorKind, Write};

    let mut options = cap_std::fs::OpenOptions::new();
    options.write(true).follow(FollowSymlinks::No).nonblock(true);
    let existing =
        match cap_std::fs::File::open_ambient_with(path, &options, cap_std::ambient_authority()) {
            Ok(file) => {
                let file = file.into_std();
                let metadata = file.metadata()?;
                if !metadata.is_file() {
                    return Err(io::Error::new(
                        ErrorKind::InvalidInput,
                        "output must be a regular file",
                    ));
                }
                Some((same_file::Handle::from_file(file)?, metadata.permissions()))
            }
            Err(error) if error.kind() == ErrorKind::NotFound => None,
            Err(error) => return Err(error),
        };

    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut builder = tempfile::Builder::new();
    builder.prefix(".kujo-output-");
    #[cfg(unix)]
    if existing.is_none() {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(std::fs::Permissions::from_mode(0o666));
    }
    let mut staged = builder.tempfile_in(parent)?;
    staged.write_all(bytes)?;
    if let Some((existing, permissions)) = existing {
        staged.as_file().set_permissions(permissions)?;
        staged.as_file().sync_all()?;
        if !std::fs::symlink_metadata(path)?.is_file()
            || same_file::Handle::from_path(path)? != existing
        {
            return Err(io::Error::other("output changed during publication"));
        }
        drop(existing);
        staged.persist(path).map_err(|error| error.error)?;
    } else {
        staged.as_file().sync_all()?;
        staged.persist_noclobber(path).map_err(|error| error.error)?;
    }
    Ok(())
}

#[cfg(target_family = "wasm")]
pub(crate) fn write_generated_file(path: &Path, bytes: &[u8]) -> io::Result<()> {
    std::fs::write(path, bytes)
}

fn unsafe_path_message(context: &str, raw_path: &str, reason: &str) -> String {
    format!("Unsafe {} '{}': {}", context, raw_path, reason)
}

pub fn is_windows_drive_prefixed(component: &str) -> bool {
    let bytes = component.as_bytes();
    bytes.len() >= 2 && bytes[1] == b':' && bytes[0].is_ascii_alphabetic()
}

pub fn sanitize_relative_path(raw_path: &str, context: &str) -> Result<PathBuf, String> {
    if raw_path.is_empty() {
        return Err(format!("Unsafe {}: empty path is not allowed", context));
    }

    if raw_path.contains('\0') {
        return Err(unsafe_path_message(context, raw_path, "null byte is not allowed"));
    }

    let normalized = raw_path.replace('\\', "/");
    if normalized.starts_with('/') {
        return Err(unsafe_path_message(context, raw_path, "absolute path is not allowed"));
    }

    let mut sanitized = PathBuf::new();

    for component in Path::new(&normalized).components() {
        match component {
            Component::Prefix(_) => {
                return Err(unsafe_path_message(
                    context,
                    raw_path,
                    "drive-prefixed path is not allowed",
                ));
            }
            Component::RootDir => {
                return Err(unsafe_path_message(context, raw_path, "absolute path is not allowed"));
            }
            Component::ParentDir => {
                return Err(unsafe_path_message(
                    context,
                    raw_path,
                    "parent directory traversal component is not allowed",
                ));
            }
            Component::CurDir => {}
            Component::Normal(segment) => {
                let segment_text = segment.to_string_lossy();
                if is_windows_drive_prefixed(&segment_text) {
                    return Err(unsafe_path_message(
                        context,
                        raw_path,
                        "drive-prefixed path is not allowed",
                    ));
                }
                sanitized.push(segment);
            }
        }
    }

    if sanitized.as_os_str().is_empty() {
        return Err(unsafe_path_message(context, raw_path, "empty normalized path is not allowed"));
    }

    Ok(sanitized)
}

pub fn join_within_root(
    root: &Path,
    relative_path: &Path,
    context: &str,
) -> Result<PathBuf, String> {
    if relative_path.is_absolute() {
        return Err(unsafe_path_message(
            context,
            &relative_path.to_string_lossy(),
            "absolute path is not allowed",
        ));
    }

    for component in relative_path.components() {
        match component {
            Component::Prefix(_) => {
                return Err(unsafe_path_message(
                    context,
                    &relative_path.to_string_lossy(),
                    "drive-prefixed path is not allowed",
                ));
            }
            Component::RootDir => {
                return Err(unsafe_path_message(
                    context,
                    &relative_path.to_string_lossy(),
                    "absolute path is not allowed",
                ));
            }
            Component::ParentDir => {
                return Err(unsafe_path_message(
                    context,
                    &relative_path.to_string_lossy(),
                    "parent directory traversal component is not allowed",
                ));
            }
            Component::CurDir => {}
            Component::Normal(segment) => {
                let segment_text = segment.to_string_lossy();
                if is_windows_drive_prefixed(&segment_text) {
                    return Err(unsafe_path_message(
                        context,
                        &relative_path.to_string_lossy(),
                        "drive-prefixed path is not allowed",
                    ));
                }
            }
        }
    }

    let joined_path = root.join(relative_path);
    if !joined_path.starts_with(root) {
        return Err(format!(
            "Unsafe {} '{}': path escapes root directory '{}'",
            context,
            joined_path.display(),
            root.display()
        ));
    }

    Ok(joined_path)
}

pub fn canonicalize_root(root: &Path, context: &str) -> Result<PathBuf, String> {
    std::fs::canonicalize(root)
        .map_err(|error| format!("Failed to resolve {} '{}': {}", context, root.display(), error))
}

pub fn ensure_path_within_root(
    path: &Path,
    canonical_root: &Path,
    context: &str,
) -> Result<(), String> {
    if !path.starts_with(canonical_root) {
        return Err(format!(
            "Unsafe {} '{}': path escapes root directory '{}'",
            context,
            path.display(),
            canonical_root.display()
        ));
    }

    Ok(())
}

pub fn ensure_canonical_path_within_root(
    path: &Path,
    canonical_root: &Path,
    context: &str,
) -> Result<(), String> {
    let canonical_path = std::fs::canonicalize(path).map_err(|error| {
        format!("Failed to resolve {} '{}': {}", context, path.display(), error)
    })?;
    ensure_path_within_root(&canonical_path, canonical_root, context)
}

pub fn reject_symlink_target_path(path: &Path, context: &str) -> Result<(), String> {
    if let Ok(metadata) = std::fs::symlink_metadata(path) {
        if metadata.file_type().is_symlink() {
            return Err(format!(
                "Unsafe {} '{}': symbolic links are not allowed",
                context,
                path.display()
            ));
        }
    }

    Ok(())
}

#[cfg(test)]
pub(crate) fn reject_url_encoded_parent_traversal(
    raw_path: &str,
    context: &str,
) -> Result<(), String> {
    let Some(decoded_path) = decode_percent_encoded(raw_path) else {
        return Ok(());
    };

    let trimmed = decoded_path.trim_start_matches('/');
    if trimmed.is_empty() {
        return Ok(());
    }

    if sanitize_relative_path(trimmed, context).is_err() {
        return Err(unsafe_path_message(context, raw_path, "URL-encoded traversal is not allowed"));
    }

    Ok(())
}

#[cfg(test)]
fn decode_percent_encoded(raw_path: &str) -> Option<String> {
    let bytes = raw_path.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;

    while index < bytes.len() {
        if b'%' == bytes[index] {
            if index + 2 >= bytes.len() {
                return None;
            }

            let hi = decode_hex_nibble(bytes[index + 1])?;
            let lo = decode_hex_nibble(bytes[index + 2])?;
            decoded.push((hi << 4) | lo);
            index += 3;
            continue;
        }

        decoded.push(bytes[index]);
        index += 1;
    }

    String::from_utf8(decoded).ok()
}

#[cfg(test)]
fn decode_hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    #[test]
    fn search_leaf_validates_regular_files_with_and_without_length_hints() {
        use std::os::fd::AsFd;
        let dir = tempfile::tempdir().unwrap();
        let parent = File::open(dir.path()).unwrap();
        std::fs::write(dir.path().join("input"), b"abc").unwrap();
        std::os::unix::fs::symlink("input", dir.path().join("link")).unwrap();
        rustix::fs::mkfifoat(&parent, "pipe", rustix::fs::Mode::RUSR).unwrap();
        for mut enabled in [true, false] {
            let (file, hint) = open_search_leaf(parent.as_fd(), c"input", &mut enabled).unwrap();
            assert_eq!(file.metadata().unwrap().len(), 3);
            assert_eq!(hint, if enabled { 0 } else { 3 });
            for name in [c"link", c"pipe", c".", c"missing"] {
                assert!(open_search_leaf(parent.as_fd(), name, &mut enabled).is_err());
            }
        }
    }

    #[test]
    fn validated_regular_input_returns_descriptor_and_length() {
        use std::io::Read;

        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("input");
        std::fs::File::create(&path).unwrap();
        assert_eq!(open_regular_file_with_len(&path).unwrap().1, 0);
        std::fs::write(&path, b"search input").unwrap();
        #[cfg(unix)]
        let path = {
            let link = directory.path().join("link");
            std::os::unix::fs::symlink(&path, &link).unwrap();
            link
        };
        let (mut opened, length) = open_regular_file_with_len(&path).unwrap();
        let mut input = Vec::new();
        opened.read_to_end(&mut input).unwrap();
        assert_eq!(input, b"search input");
        assert_eq!(length, input.len() as u64);
        assert_eq!(
            open_regular_file_with_len(directory.path().join("missing").as_path())
                .unwrap_err()
                .kind(),
            io::ErrorKind::NotFound
        );
        #[cfg(unix)]
        assert_eq!(
            open_regular_file_with_len(directory.path()).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn sanitize_relative_path_rejects_parent_traversal() {
        let err = sanitize_relative_path("../escape.txt", "archive entry")
            .expect_err("expected parent traversal path to be rejected");
        assert!(err.contains("parent directory traversal component"));
    }

    #[test]
    fn sanitize_relative_path_rejects_absolute_paths() {
        let err = sanitize_relative_path("/tmp/escape.txt", "archive entry")
            .expect_err("expected absolute path to be rejected");
        assert!(err.contains("absolute path"));
    }

    #[test]
    fn sanitize_relative_path_rejects_windows_drive_paths() {
        let err = sanitize_relative_path("C:/escape.txt", "archive entry")
            .expect_err("expected drive-prefixed path to be rejected");
        assert!(err.contains("drive-prefixed path"));
    }

    #[test]
    fn sanitize_relative_path_accepts_valid_nested_path() {
        let path = sanitize_relative_path("safe/nested/file.txt", "archive entry")
            .expect("expected nested path to be accepted");
        assert_eq!(PathBuf::from("safe/nested/file.txt"), path);
    }

    #[test]
    fn reject_url_encoded_parent_traversal_rejects_encoded_parent_components() {
        let err = reject_url_encoded_parent_traversal("/%2e%2e/secret.txt", "request path")
            .expect_err("expected encoded traversal to be rejected");
        assert!(err.contains("URL-encoded traversal is not allowed"));
    }

    #[test]
    fn reject_url_encoded_parent_traversal_allows_safe_encoded_paths() {
        reject_url_encoded_parent_traversal("/safe%20name/file.txt", "request path")
            .expect("expected safe encoded path to pass traversal guard");
    }
}
