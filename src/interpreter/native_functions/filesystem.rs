// File: src/interpreter/native_functions/filesystem.rs
//
// Filesystem operation native functions

use crate::interpreter::{AsyncRuntime, Interpreter, NativeCapability, Value};
#[cfg(feature = "runtime-archive")]
use crate::path_security;
use crate::runtime_limits;
use crate::{builtins, interpreter::DictMap};
use cap_fs_ext::{FollowSymlinks, OpenOptionsFollowExt, OpenOptionsSyncExt};
use cap_std::ambient_authority;
use cap_std::fs::{Dir, OpenOptions as CapOpenOptions};
use sha2::{Digest, Sha256};
use std::collections::BinaryHeap;
use std::fs::OpenOptions;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read, Write};
#[cfg(feature = "runtime-archive")]
use std::path::PathBuf;
use std::path::{Component, Path};
use std::process::Command;
use std::sync::{Arc, Mutex};
use uuid::Uuid;
#[cfg(feature = "runtime-archive")]
use zip::{write::SimpleFileOptions, ZipArchive, ZipWriter};

const ZIP_UNIX_FILE_TYPE_MASK: u32 = 0o170000;
const ZIP_UNIX_SYMLINK_FILE_TYPE: u32 = 0o120000;
const MAX_FILE_WRITE_BYTES: usize = runtime_limits::MAX_FILE_IO_BYTES;

fn open_regular_output(path: &Path, create: bool) -> std::io::Result<File> {
    let mut options = CapOpenOptions::new();
    options.write(true).create(create).nonblock(true);
    let file =
        cap_std::fs::File::open_ambient_with(path, &options, ambient_authority())?.into_std();
    if !file.metadata()?.is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Destination must be a regular file",
        ));
    }
    Ok(file)
}

fn copy_regular_file(source: &Path, destination: &Path) -> std::io::Result<()> {
    use std::io::{Error, ErrorKind};

    let (source, metadata) = crate::path_security::open_regular_file(source)?;
    // Compare open handles before truncation to catch aliases.
    let destination = open_regular_output(destination, true)?;
    let mut source = same_file::Handle::from_file(source)?;
    let mut destination = same_file::Handle::from_file(destination)?;
    if source == destination {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            "Source and destination are the same file",
        ));
    }

    let destination = destination.as_file_mut();
    destination.set_len(0)?;
    std::io::copy(source.as_file_mut(), destination)?;
    destination.set_permissions(metadata.permissions())
}

// Retain only the smallest limit+1 matching names. Enumerating the directory is
// still O(N); memory and the final sort are bounded independently of N.
fn directory_page(path: &str, after: &str, limit: i64, suffix: &str) -> Result<Value, String> {
    if !(1..=10000).contains(&limit) {
        return Err("list_dir_page limit must be an integer in 1..10000".into());
    }
    let capacity = limit as usize + 1;
    let mut names = BinaryHeap::with_capacity(capacity);
    let mut examined: i64 = 0;
    let mut peak = 0;
    for entry in fs::read_dir(path).map_err(|e| format!("Cannot list directory '{path}': {e}"))? {
        let entry = entry.map_err(|e| format!("Cannot read directory entry in '{path}': {e}"))?;
        examined = examined.checked_add(1).ok_or("directory entry count overflow")?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| "list_dir_page requires UTF-8 directory names")?;
        if name.as_str() <= after || !name.ends_with(suffix) {
            continue;
        }
        if names.len() < capacity {
            names.push(name);
        } else if names.peek().is_some_and(|largest| &name < largest) {
            *names.peek_mut().unwrap() = name;
        }
        peak = peak.max(names.len());
    }
    let mut names = names.into_sorted_vec();
    let truncated = names.len() > limit as usize;
    names.truncate(limit as usize);
    let next_after = names.last().map(String::as_str).unwrap_or(after).to_string();
    let mut result = DictMap::default();
    result.insert(
        "entries".into(),
        Value::Array(Arc::new(names.into_iter().map(|name| Value::Str(Arc::new(name))).collect())),
    );
    result.insert("truncated".into(), Value::Bool(truncated));
    result.insert("next_after".into(), Value::Str(Arc::new(next_after)));
    result.insert("examined_entries".into(), Value::Int(examined));
    result.insert("buffered_entries".into(), Value::Int(peak as i64));
    Ok(Value::Dict(Arc::new(result)))
}

// This is a barrier, not a publication operation: failure never means that a
// preceding write/delete did not happen. The caller owns transaction ordering.
#[cfg(unix)]
fn sync_directory_beneath(root: &str, relative: &str) -> Result<(), String> {
    sync_directory_with(root, relative, |file| file.sync_all())
}

#[cfg(unix)]
fn sync_directory_with(
    root: &str,
    relative: &str,
    sync: impl FnOnce(&File) -> std::io::Result<()>,
) -> Result<(), String> {
    let error = |stage: &str, detail: String| format!("sync_directory_beneath[{stage}]: {detail}");
    let mut directory = Dir::open_ambient_dir(root, ambient_authority())
        .map_err(|e| error("root_open_failed", e.to_string()))?;
    if relative != "." {
        let components = validate_beneath_relative_path(Path::new(relative))
            .map_err(|e| error("invalid_relative_path", e))?;
        for component in components {
            directory = cap_fs_ext::DirExt::open_dir_nofollow(&directory, component)
                .map_err(|e| error("component_rejected", e.to_string()))?;
        }
    }
    // cap-std directory capabilities may be O_PATH descriptors on Linux,
    // which cannot be fsynced. Reopen the held directory itself for reading;
    // never resolve its original ambient pathname again.
    let mut options = CapOpenOptions::new();
    options.read(true).follow(FollowSymlinks::No);
    let sync_handle = directory
        .open_with(".", &options)
        .map_err(|e| error("sync_handle_open_failed", e.to_string()))?
        .into_std();
    sync(&sync_handle).map_err(|e| error("durability_unconfirmed", e.to_string()))
}

fn beneath_error(code: &str, detail: impl std::fmt::Display) -> String {
    format!("read_file_beneath[{}]: {}", code, detail)
}

fn validate_beneath_relative_path(relative_path: &Path) -> Result<Vec<&std::ffi::OsStr>, String> {
    if relative_path.as_os_str().is_empty() || relative_path.is_absolute() {
        return Err(beneath_error(
            "invalid_relative_path",
            "relative_path must be a non-empty relative path",
        ));
    }

    let relative_text = relative_path.to_string_lossy();
    #[cfg(windows)]
    let lexical_parts = relative_text.split(['/', '\\']);
    #[cfg(not(windows))]
    let lexical_parts = relative_text.split('/');
    if lexical_parts.clone().any(|part| part.is_empty() || part == "." || part == "..") {
        return Err(beneath_error(
            "invalid_relative_path",
            "relative_path must contain only normal non-empty components",
        ));
    }

    let mut components = Vec::new();
    for component in relative_path.components() {
        match component {
            Component::Normal(value) if !value.is_empty() => components.push(value),
            _ => {
                return Err(beneath_error(
                    "invalid_relative_path",
                    "relative_path must contain only normal components (no prefix, root, '.', or '..')",
                ));
            }
        }
    }
    if components.is_empty() {
        return Err(beneath_error("invalid_relative_path", "relative_path must name a file"));
    }
    Ok(components)
}

#[derive(Debug)]
struct DirectoryPage {
    names: Vec<String>,
    next_cursor: String,
    truncated: bool,
    scanned: usize,
}

// Retain only the smallest limit+1 keys while scanning through an opened directory.
// The suffix is removed solely for ordering/cursors; returned names are unchanged.
fn list_dir_beneath_page(
    root: &str,
    relative: &str,
    after: &str,
    suffix: &str,
    limit: usize,
    max_entries: usize,
) -> Result<DirectoryPage, String> {
    let error = |stage: &str, detail: String| format!("list_dir_beneath[{}]: {}", stage, detail);
    if !(1..=1000).contains(&limit) || !(1..=100_000).contains(&max_entries) {
        return Err(error(
            "invalid_bounds",
            "limit must be 1..1000 and max_entries 1..100000".into(),
        ));
    }
    if after.len() > 4096
        || suffix.len() > 255
        || after.contains(['/', '\\', '\0'])
        || suffix.contains(['/', '\\', '\0'])
    {
        return Err(error(
            "invalid_cursor",
            "cursor/suffix is not a bounded filename component".into(),
        ));
    }
    let components = validate_beneath_relative_path(Path::new(relative))
        .map_err(|e| error("invalid_relative_path", e))?;
    let mut directory = Dir::open_ambient_dir(root, ambient_authority())
        .map_err(|e| error("root_open_failed", e.to_string()))?;
    for component in components {
        directory = cap_fs_ext::DirExt::open_dir_nofollow(&directory, component)
            .map_err(|e| error("component_rejected", e.to_string()))?;
    }
    let entries = directory.entries().map_err(|e| error("directory_read_failed", e.to_string()))?;
    let mut selected = std::collections::BTreeSet::<String>::new();
    let mut scanned = 0;
    for entry in entries {
        if scanned >= max_entries {
            return Err(error(
                "scan_limit",
                "directory exceeds max_entries; no complete page can be returned".into(),
            ));
        }
        scanned += 1;
        let entry = entry.map_err(|e| error("entry_read_failed", e.to_string()))?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| error("invalid_utf8", "directory contains a non-UTF-8 filename".into()))?;
        if let Some(key) = name.strip_suffix(suffix) {
            if after.is_empty() || key > after {
                selected.insert(key.to_owned());
                if selected.len() > limit + 1 {
                    selected.pop_last();
                }
            }
        }
    }
    let truncated = selected.len() > limit;
    if truncated {
        selected.pop_last();
    }
    let next_cursor = selected.last().cloned().unwrap_or_else(|| after.to_owned());
    let names = selected.into_iter().map(|key| format!("{}{}", key, suffix)).collect();
    Ok(DirectoryPage { names, next_cursor, truncated, scanned })
}

fn open_regular_beneath(
    root: &str,
    relative_path: &str,
    max_bytes: u64,
) -> Result<cap_std::fs::File, String> {
    #[cfg(windows)]
    if relative_path.contains(':') {
        return Err(beneath_error("invalid_relative_path", "alternate data streams are forbidden"));
    }
    let relative_path = Path::new(relative_path);
    let components = validate_beneath_relative_path(relative_path)?;
    let mut directory = Dir::open_ambient_dir(root, ambient_authority()).map_err(|error| {
        beneath_error("root_open_failed", format!("cannot open trusted root '{}': {}", root, error))
    })?;

    for component in &components[..components.len() - 1] {
        directory =
            cap_fs_ext::DirExt::open_dir_nofollow(&directory, component).map_err(|error| {
                beneath_error(
                    "component_rejected",
                    format!(
                        "cannot traverse component '{}': {}",
                        component.to_string_lossy(),
                        error
                    ),
                )
            })?;
    }

    let final_component = components[components.len() - 1];
    let mut options = CapOpenOptions::new();
    options.read(true).follow(FollowSymlinks::No).nonblock(true);
    let file = directory.open_with(final_component, &options).map_err(|error| {
        beneath_error(
            "target_open_failed",
            format!("cannot open target '{}': {}", relative_path.display(), error),
        )
    })?;
    let metadata = file.metadata().map_err(|error| {
        beneath_error(
            "target_metadata_failed",
            format!("cannot inspect target '{}': {}", relative_path.display(), error),
        )
    })?;
    if !metadata.is_file() {
        return Err(beneath_error(
            "target_not_regular_file",
            format!("target '{}' is not a regular file", relative_path.display()),
        ));
    }
    if metadata.len() > max_bytes as u64 {
        return Err(beneath_error(
            "size_limit_exceeded",
            format!(
                "target '{}' exceeds maximum read size ({} bytes > {} bytes)",
                relative_path.display(),
                metadata.len(),
                max_bytes
            ),
        ));
    }

    Ok(file)
}

fn read_file_beneath_bytes(
    root: &str,
    relative_path: &str,
    max_bytes: usize,
) -> Result<Vec<u8>, String> {
    if max_bytes == 0 || max_bytes > MAX_FILE_WRITE_BYTES {
        return Err(beneath_error(
            "invalid_max_bytes",
            format!("max_bytes must be between 1 and {}", MAX_FILE_WRITE_BYTES),
        ));
    }

    let mut file = open_regular_beneath(root, relative_path, max_bytes as u64)?;
    let metadata =
        file.metadata().map_err(|error| beneath_error("target_metadata_failed", error))?;
    let mut bytes = Vec::with_capacity((metadata.len() as usize).min(max_bytes));
    Read::by_ref(&mut file).take(max_bytes as u64 + 1).read_to_end(&mut bytes).map_err(
        |error| {
            beneath_error(
                "read_failed",
                format!("cannot read target '{}': {}", relative_path, error),
            )
        },
    )?;
    if bytes.len() > max_bytes {
        return Err(beneath_error(
            "size_limit_exceeded",
            format!("target '{}' grew beyond maximum read size", relative_path),
        ));
    }
    Ok(bytes)
}

fn digest_file_beneath(root: &str, relative_path: &str, max_bytes: usize) -> Result<Value, String> {
    use sha2::{Digest, Sha256};
    if max_bytes == 0 || max_bytes > 67_108_864 {
        return Err("digest_file_beneath[invalid_max_bytes]: limit must be 1..=67108864".into());
    }
    let mut reader =
        open_regular_beneath(root, relative_path, max_bytes as u64)?.take(max_bytes as u64 + 1);
    let mut buffer = [0u8; 65_536];
    let mut digest = Sha256::new();
    let mut count = 0usize;
    loop {
        let bytes =
            reader.read(&mut buffer).map_err(|error| beneath_error("read_failed", error))?;
        if bytes == 0 {
            break;
        }
        count += bytes;
        if count > max_bytes {
            return Err("digest_file_beneath[size_limit_exceeded]: file exceeds byte limit".into());
        }
        digest.update(&buffer[..bytes]);
    }
    let mut result = DictMap::default();
    result.insert("bytes".into(), Value::Int(count as i64));
    result.insert("sha256".into(), Value::Str(Arc::new(format!("{:x}", digest.finalize()))));
    Ok(Value::Dict(Arc::new(result)))
}

const MAX_CONFINED_DIGEST_BYTES: u64 = 4 * 1024 * 1024 * 1024;

fn sha256_bounded_reader(reader: &mut impl Read, max_bytes: u64) -> Result<(String, u64), String> {
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 64 * 1024];
    let mut total = 0_u64;
    loop {
        let requested = (max_bytes - total + 1).min(buffer.len() as u64) as usize;
        let count = match reader.read(&mut buffer[..requested]) {
            Ok(count) => count,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(format!("sha256_file_beneath[read_failed]: {error}")),
        };
        if count == 0 {
            break;
        }
        total += count as u64;
        if total > max_bytes {
            return Err(
                "sha256_file_beneath[size_limit_exceeded]: input exceeded maximum bytes".into()
            );
        }
        hasher.update(&buffer[..count]);
    }
    Ok((format!("{:x}", hasher.finalize()), total))
}

fn sha256_file_beneath_digest(
    root: &str,
    relative: &str,
    maximum: u64,
) -> Result<(String, u64), String> {
    if maximum == 0 || maximum > MAX_CONFINED_DIGEST_BYTES {
        return Err(
            "sha256_file_beneath[invalid_max_bytes]: max_bytes must be 1..4294967296".into()
        );
    }
    let mut file = open_regular_beneath(root, relative, maximum)
        .map_err(|error| error.replacen("read_file_beneath", "sha256_file_beneath", 1))?;
    sha256_bounded_reader(&mut file, maximum)
}

/// Read a bounded prefix through a single handle rooted at `root`. Unlike the
/// whole-file reader, an in-root relative symlink is permitted and a large
/// regular file does not fail just because its tail exceeds `max_bytes`.
fn read_binary_prefix_beneath_bytes(
    root: &str,
    relative_path: &str,
    max_bytes: usize,
) -> Result<Vec<u8>, String> {
    let error =
        |code: &str, detail: String| format!("read_binary_prefix_beneath[{}]: {}", code, detail);
    let relative_path = Path::new(relative_path);
    validate_beneath_relative_path(relative_path).map_err(|message| {
        message.replacen("read_file_beneath", "read_binary_prefix_beneath", 1)
    })?;
    let directory = Dir::open_ambient_dir(root, ambient_authority())
        .map_err(|source| error("root_open_failed", source.to_string()))?;
    let mut options = CapOpenOptions::new();
    options.read(true).nonblock(true);
    let mut file = directory
        .open_with(relative_path, &options)
        .map_err(|source| error("target_open_failed", source.to_string()))?;
    let metadata =
        file.metadata().map_err(|source| error("target_metadata_failed", source.to_string()))?;
    if !metadata.is_file() {
        return Err(error(
            "target_not_regular_file",
            format!("target '{}' is not a regular file", relative_path.display()),
        ));
    }

    let mut bytes = Vec::with_capacity(
        metadata.len().min(max_bytes as u64).min(MAX_FILE_WRITE_BYTES as u64) as usize,
    );
    Read::by_ref(&mut file)
        .take(max_bytes as u64)
        .read_to_end(&mut bytes)
        .map_err(|source| error("read_failed", source.to_string()))?;
    Ok(bytes)
}

#[derive(Clone, Copy)]
struct ZipExtractionLimits {
    max_entries: usize,
    max_total_uncompressed_bytes: u64,
    max_single_entry_uncompressed_bytes: u64,
}

impl ZipExtractionLimits {
    const DEFAULT: Self = Self {
        max_entries: 1024,
        max_total_uncompressed_bytes: 64 * 1024 * 1024,
        max_single_entry_uncompressed_bytes: 16 * 1024 * 1024,
    };
}

fn read_file_bytes(path: &str) -> Result<Vec<u8>, String> {
    let limit = runtime_limits::MAX_FILE_IO_BYTES;
    runtime_limits::read_regular_file_bounded(Path::new(path), limit)
        .map_err(|error| format!("Cannot read file '{path}': {error}"))?
        .ok_or_else(|| {
            format!("Cannot read file '{path}': exceeds maximum read size of {limit} bytes")
        })
}

fn read_file_text(path: &str) -> Result<String, String> {
    runtime_limits::validated_text(read_file_bytes(path)?)
        .ok_or_else(|| format!("Cannot read file '{path}': stream did not contain valid UTF-8"))
}

fn validate_write_size_limit(path: &str, payload_size: usize) -> Result<(), String> {
    if payload_size > MAX_FILE_WRITE_BYTES {
        return Err(format!(
            "Cannot write file '{}': payload exceeds maximum write size ({} bytes > {} bytes)",
            path, payload_size, MAX_FILE_WRITE_BYTES
        ));
    }

    Ok(())
}

fn validate_append_size_limit(path: &str, payload_size: usize) -> Result<(), String> {
    if payload_size > MAX_FILE_WRITE_BYTES {
        return Err(format!(
            "Cannot append to file '{}': payload exceeds maximum write size ({} bytes > {} bytes)",
            path, payload_size, MAX_FILE_WRITE_BYTES
        ));
    }

    Ok(())
}

const MAX_JSONL_LINE_BYTES: usize = 1_048_576;
const MAX_JSONL_QUERY_ROWS: usize = 100_000;

fn option_value<'a>(options: &'a DictMap, name: &str) -> Option<&'a Value> {
    options.get(name)
}

fn option_string(options: &DictMap, name: &str, fallback: &str) -> Result<String, String> {
    match option_value(options, name) {
        None => Ok(fallback.to_string()),
        Some(Value::Str(value)) => Ok(value.to_string()),
        Some(_) => Err(format!("jsonl_query option '{}' must be a string", name)),
    }
}

fn option_usize(options: &DictMap, name: &str, fallback: usize) -> Result<usize, String> {
    match option_value(options, name) {
        None => Ok(fallback),
        Some(Value::Int(value)) if *value > 0 => usize::try_from(*value)
            .map_err(|_| format!("jsonl_query option '{}' is too large", name)),
        Some(_) => Err(format!("jsonl_query option '{}' must be a positive integer", name)),
    }
}

fn dotted_value<'a>(value: &'a Value, path: &str) -> Option<&'a Value> {
    if path.is_empty() {
        return Some(value);
    }
    let mut current = value;
    for component in path.split('.') {
        match current {
            Value::Dict(record) => current = record.get(component)?,
            _ => return None,
        }
    }
    Some(current)
}

fn values_equal(left: &Value, right: &Value) -> bool {
    match (builtins::to_json(left), builtins::to_json(right)) {
        (Ok(left_json), Ok(right_json)) => left_json == right_json,
        _ => false,
    }
}

fn read_jsonl_values(
    path: &str,
    mut visit: impl FnMut(Value) -> Result<bool, String>,
) -> Result<(), String> {
    let file = fs::File::open(path)
        .map_err(|error| format!("Cannot read JSONL file '{}': {}", path, error))?;
    let mut reader = BufReader::new(file);
    let mut line = String::new();
    let mut line_number = 0usize;
    loop {
        line.clear();
        let bytes = reader
            .read_line(&mut line)
            .map_err(|error| format!("Cannot read JSONL file '{}': {}", path, error))?;
        if bytes == 0 {
            break;
        }
        line_number += 1;
        if bytes > MAX_JSONL_LINE_BYTES {
            return Err(format!(
                "JSONL line {} exceeds {} bytes",
                line_number, MAX_JSONL_LINE_BYTES
            ));
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let value = builtins::parse_json(trimmed)
            .map_err(|error| format!("JSONL line {} is invalid: {}", line_number, error))?;
        if !visit(value)? {
            break;
        }
    }
    Ok(())
}

fn jsonl_query(path: &str, options: &DictMap) -> Result<Value, String> {
    let filter_field = option_string(options, "filter_field", "")?;
    let filter_value = option_value(options, "filter_equals");
    let max_rows = option_usize(options, "max_rows", 1_000)?;
    if max_rows > MAX_JSONL_QUERY_ROWS {
        return Err(format!("jsonl_query max_rows cannot exceed {}", MAX_JSONL_QUERY_ROWS));
    }
    let join_path = option_string(options, "join_path", "")?;
    let left_field = option_string(options, "left_field", "")?;
    let right_field = option_string(options, "right_field", "")?;
    let join_parts_present =
        [!join_path.is_empty(), !left_field.is_empty(), !right_field.is_empty()];
    if join_parts_present.iter().any(|present| *present)
        && !join_parts_present.iter().all(|present| *present)
    {
        return Err(
            "jsonl_query joins require join_path, left_field, and right_field together".to_string()
        );
    }

    let mut output = Vec::new();
    read_jsonl_values(path, |left| {
        if !filter_field.is_empty()
            && !filter_value.is_some_and(|wanted| {
                dotted_value(&left, &filter_field)
                    .is_some_and(|actual| values_equal(actual, wanted))
            })
        {
            return Ok(true);
        }
        if join_path.is_empty() {
            output.push(left);
            return Ok(output.len() < max_rows);
        }
        let Some(left_key) = dotted_value(&left, &left_field).cloned() else {
            return Ok(true);
        };
        read_jsonl_values(&join_path, |right| {
            if dotted_value(&right, &right_field)
                .is_some_and(|right_key| values_equal(&left_key, right_key))
            {
                let mut joined = DictMap::default();
                joined.insert(Arc::from("left"), left.clone());
                joined.insert(Arc::from("right"), right);
                output.push(Value::Dict(Arc::new(joined)));
            }
            Ok(output.len() < max_rows)
        })?;
        Ok(output.len() < max_rows)
    })?;
    Ok(Value::Array(Arc::new(output)))
}

fn parse_overwrite_flag(function_name: &str, arg_values: &[Value]) -> Result<bool, Value> {
    match arg_values.len() {
        2 => Ok(false),
        3 => match arg_values.get(2) {
            Some(Value::Bool(flag)) => Ok(*flag),
            _ => Err(Value::Error(format!(
                "{} optional overwrite flag must be a bool",
                function_name
            ))),
        },
        _ => Err(Value::Error(format!(
            "{} requires 2 or 3 arguments: path, content/bytes, [overwrite]",
            function_name
        ))),
    }
}

// Use a single exclusive open for the usual new-file case. Checking exists()
// before a truncating write costs an extra lookup and races other writers.
fn write_text_file(path: &str, content: &str, overwrite: bool) -> Result<(), String> {
    validate_write_size_limit(path, content.len())?;
    let result = if overwrite {
        fs::write(path, content)
    } else {
        match File::create_new(path) {
            Ok(mut file) => file.write_all(content.as_bytes()),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                return Err(existing_file_error(path));
            }
            Err(error) => {
                // Some systems report PermissionDenied for existing directories.
                enforce_overwrite_policy(path, false)?;
                Err(error)
            }
        }
    };
    result.map_err(|error| format!("Cannot write file '{}': {}", path, error))
}

fn existing_file_error(path: &str) -> String {
    format!("Cannot write file '{}': file already exists (pass overwrite=true to replace it)", path)
}

fn enforce_overwrite_policy(path: &str, overwrite: bool) -> Result<(), String> {
    if !overwrite && Path::new(path).exists() {
        return Err(existing_file_error(path));
    }

    Ok(())
}

fn write_file_atomically(path: &str, payload: &[u8], overwrite: bool) -> Result<(), String> {
    let target = Path::new(path);
    let parent = target.parent().unwrap_or_else(|| Path::new("."));
    let file_name = target
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| format!("Cannot write file '{}': path must name a file", path))?;
    let temporary_path = parent.join(format!(".{}.kujo-atomic-{}.tmp", file_name, Uuid::new_v4()));

    let result = (|| {
        let mut temporary_file =
            OpenOptions::new().write(true).create_new(true).open(&temporary_path).map_err(
                |error| {
                    format!(
                        "Cannot write file '{}': unable to create temporary file '{}': {}",
                        path,
                        temporary_path.display(),
                        error
                    )
                },
            )?;
        temporary_file.write_all(payload).map_err(|error| {
            format!("Cannot write file '{}': failed writing temporary file: {}", path, error)
        })?;
        temporary_file.flush().map_err(|error| {
            format!("Cannot write file '{}': failed flushing temporary file: {}", path, error)
        })?;
        temporary_file.sync_all().map_err(|error| {
            format!("Cannot write file '{}': failed syncing temporary file: {}", path, error)
        })?;
        drop(temporary_file);

        if overwrite {
            fs::rename(&temporary_path, target)
                .map_err(|error| format!("Cannot atomically replace file '{}': {}", path, error))?;
        } else {
            // Linking the completed temporary inode into place makes the
            // no-overwrite case atomic and fails if the destination appears
            // between validation and finalization.
            fs::hard_link(&temporary_path, target).map_err(|error| {
                format!(
                    "Cannot atomically create file '{}': {} (pass overwrite=true to replace it)",
                    path, error
                )
            })?;
            fs::remove_file(&temporary_path).map_err(|error| {
                format!("Cannot clean up temporary file for '{}': {}", path, error)
            })?;
        }

        Ok(())
    })();

    if result.is_err() {
        let _ = fs::remove_file(&temporary_path);
    }
    result
}

// The returned digest covers the exact bytes copied through retained handles.
// Concurrent source mutation is not a snapshot; callers can compare this
// receipt to an expected content digest before publishing a backup manifest.
fn copy_file_beneath_stream(
    source_root: &str,
    source_path: &str,
    target_root: &str,
    target_path: &str,
    maximum: u64,
) -> Result<(String, u64), String> {
    if maximum == 0 || maximum > 4_294_967_296 {
        return Err("copy_file_beneath max_bytes must be in 1..4294967296".into());
    }
    let mut source = open_regular_beneath(source_root, source_path, maximum)?;
    let mut receipt = None;
    write_stream_beneath_with_hook(
        target_root,
        target_path,
        false,
        |_| {},
        |target| {
            receipt = Some(copy_bounded_reader(&mut source, target, maximum)?);
            Ok(())
        },
    )?;
    Ok(receipt.expect("successful writer produced a receipt"))
}

fn copy_bounded_reader(
    source: &mut impl Read,
    target: &mut impl Write,
    maximum: u64,
) -> Result<(String, u64), String> {
    let mut observed = 0_u64;
    let mut digest = Sha256::new();
    let mut buffer = [0_u8; 65536];
    loop {
        let wanted = (maximum - observed + 1).min(buffer.len() as u64) as usize;
        let count = source
            .read(&mut buffer[..wanted])
            .map_err(|error| format!("copy_file_beneath[read_failed]: {error}"))?;
        if count == 0 {
            break;
        }
        observed += count as u64;
        if observed > maximum {
            return Err(
                "copy_file_beneath[size_limit_exceeded]: source grew beyond its bound".into()
            );
        }
        target
            .write_all(&buffer[..count])
            .map_err(|error| format!("copy_file_beneath[write_failed]: {error}"))?;
        digest.update(&buffer[..count]);
    }
    Ok((format!("{:x}", digest.finalize()), observed))
}

// All names after the trusted root open are single components relative to held
// directory handles. Renaming an ancestor cannot redirect later publication.
fn write_file_atomic_beneath(
    root: &str,
    path: &str,
    payload: &[u8],
    overwrite: bool,
) -> Result<(), String> {
    write_beneath_with_hook(root, path, payload, overwrite, |_| {})
}

fn write_beneath_with_hook(
    root: &str,
    path: &str,
    payload: &[u8],
    overwrite: bool,
    hook: impl FnMut(&str),
) -> Result<(), String> {
    validate_write_size_limit(path, payload.len())?;
    write_stream_beneath_with_hook(root, path, overwrite, hook, |file| {
        file.write_all(payload)
            .map_err(|error| format!("write_file_atomic_beneath[write_failed]: {error}"))
    })
}

fn write_stream_beneath_with_hook(
    root: &str,
    path: &str,
    overwrite: bool,
    hook: impl FnMut(&str),
    write_payload: impl FnOnce(&mut File) -> Result<(), String>,
) -> Result<(), String> {
    let error =
        |stage: &str, detail: String| format!("write_file_atomic_beneath[{}]: {}", stage, detail);
    let components = validate_beneath_relative_path(Path::new(path))
        .map_err(|e| error("invalid_relative_path", e))?;
    if path.contains('\0') {
        return Err(error("invalid_relative_path", "NUL is forbidden".into()));
    }
    #[cfg(windows)]
    if path.contains(':') {
        return Err(error("invalid_relative_path", "alternate data streams are forbidden".into()));
    }
    #[cfg(windows)]
    {
        super::confined_write_windows::write(root, &components, overwrite, hook, write_payload)
    }
    #[cfg(not(windows))]
    {
        let mut hook = hook;
        let mut dir = Dir::open_ambient_dir(root, ambient_authority())
            .map_err(|e| error("root_open_failed", e.to_string()))?;
        for component in &components[..components.len() - 1] {
            match dir.create_dir(component) {
                Ok(()) => (),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => (),
                Err(e) => return Err(error("parent_create_failed", e.to_string())),
            }
            dir = cap_fs_ext::DirExt::open_dir_nofollow(&dir, component)
                .map_err(|e| error("component_rejected", e.to_string()))?;
        }
        hook("parent_opened");
        let target = components[components.len() - 1];
        let temporary = format!(".kujo-beneath-{}.tmp", Uuid::new_v4());
        let mut options = CapOpenOptions::new();
        options.write(true).create_new(true).follow(FollowSymlinks::No);
        let mut file = dir
            .open_with(&temporary, &options)
            .map_err(|e| error("temporary_create_failed", e.to_string()))?
            .into_std();
        let result = (|| {
            write_payload(&mut file)?;
            file.sync_all().map_err(|e| error("sync_failed", e.to_string()))?;
            drop(file);
            hook("before_publish");
            // Reject stable final symlinks. A racing replacement is never followed:
            // rename replaces the directory entry; hard_link fails if it exists.
            match dir.symlink_metadata(target) {
                Ok(m) if !m.is_file() => {
                    return Err(error("target_rejected", "target is not a regular file".into()))
                }
                Ok(_) => (),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                Err(e) => return Err(error("target_metadata_failed", e.to_string())),
            }
            if overwrite {
                dir.rename(&temporary, &dir, target)
                    .map_err(|e| error("publish_failed", e.to_string()))?;
            } else {
                dir.hard_link(&temporary, &dir, target)
                    .map_err(|e| error("publish_failed", e.to_string()))?;
                dir.remove_file(&temporary)
                    .map_err(|e| error("cleanup_failed_after_publish", e.to_string()))?;
            }
            Ok(())
        })();
        if let Err(original) = result {
            if let Err(cleanup) = dir.remove_file(&temporary) {
                if cleanup.kind() != std::io::ErrorKind::NotFound {
                    return Err(error(
                        "cleanup_failed",
                        format!("{}; original: {}", cleanup, original),
                    ));
                }
            }
            return Err(original);
        }
        Ok(())
    }
}

#[cfg(feature = "runtime-archive")]
fn zip_add_regular_file(
    writer: &mut ZipWriter<File>,
    source: &Path,
    name: &str,
    archive: &same_file::Handle,
) -> Result<(), String> {
    let (source_file, metadata) = crate::path_security::open_regular_file(source)
        .map_err(|error| format!("Failed to read '{}': {error}", source.display()))?;
    let mut source_file = same_file::Handle::from_file(source_file)
        .map_err(|error| format!("Failed to identify '{}': {error}", source.display()))?;
    if &source_file == archive {
        return Err("Cannot add the output archive to itself".into());
    }
    let length = metadata.len();
    let options = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .large_file(length >= zip::ZIP64_BYTES_THR);
    writer
        .start_file(name, options)
        .map_err(|error| format!("Failed to start zip entry '{name}': {error}"))?;
    let copied = std::io::copy(&mut source_file.as_file_mut().take(length), writer);
    let error = match copied {
        Ok(copied) if copied == length => return Ok(()),
        Ok(_) => format!("Source '{}' was truncated while archiving", source.display()),
        Err(error) => format!("Failed to write zip entry '{name}': {error}"),
    };
    match writer.abort_file() {
        Ok(()) => Err(error),
        Err(abort) => Err(format!("{error}; could not discard the entry: {abort}")),
    }
}

#[cfg(feature = "runtime-archive")]
fn zip_add_dir_recursive(
    writer: &mut ZipWriter<File>,
    directory: &Path,
    prefix: &str,
    archive: &same_file::Handle,
    ancestors: &mut Vec<PathBuf>,
) -> Result<(), String> {
    const MAX_DIRECTORY_DEPTH: usize = 128;
    if ancestors.len() >= MAX_DIRECTORY_DEPTH {
        return Err(format!("Zip directory nesting exceeds {MAX_DIRECTORY_DEPTH}"));
    }
    let canonical = directory
        .canonicalize()
        .map_err(|error| format!("Failed to resolve '{}': {error}", directory.display()))?;
    if ancestors.contains(&canonical) {
        return Err(format!("Zip directory cycle at '{}'", directory.display()));
    }
    ancestors.push(canonical);
    let result = (|| {
        let entries = fs::read_dir(directory)
            .map_err(|error| format!("Failed to read '{}': {error}", directory.display()))?;
        for entry in entries {
            let entry = entry.map_err(|error| format!("Failed to read entry: {error}"))?;
            let source = entry.path();
            let file_name = entry.file_name();
            let file_name = file_name.to_string_lossy();
            let name = if prefix.is_empty() {
                file_name.into_owned()
            } else {
                format!("{prefix}/{file_name}")
            };
            if source.is_dir() {
                writer
                    .add_directory(&name, SimpleFileOptions::default())
                    .map_err(|error| format!("Failed to add directory '{name}': {error}"))?;
                zip_add_dir_recursive(writer, &source, &name, archive, ancestors)?;
            } else {
                zip_add_regular_file(writer, &source, &name, archive)?;
            }
        }
        Ok(())
    })();
    ancestors.pop();
    result
}

#[cfg(feature = "runtime-archive")]
fn zip_archive_identity(path: &str) -> Result<same_file::Handle, String> {
    open_regular_output(Path::new(path), false)
        .and_then(same_file::Handle::from_file)
        .map_err(|error| format!("Failed to identify zip archive '{path}': {error}"))
}

#[cfg(feature = "runtime-archive")]
fn sanitize_archive_entry_path(raw_name: &str) -> Result<PathBuf, String> {
    path_security::sanitize_relative_path(raw_name, "archive entry")
}

#[cfg(feature = "runtime-archive")]
fn archive_entry_is_symlink<R: std::io::Read>(entry: &zip::read::ZipFile<'_, R>) -> bool {
    entry
        .unix_mode()
        .map(|mode| (mode & ZIP_UNIX_FILE_TYPE_MASK) == ZIP_UNIX_SYMLINK_FILE_TYPE)
        .unwrap_or(false)
}

#[cfg(feature = "runtime-archive")]
fn resolve_extraction_output_path(
    output_root: &Path,
    relative_entry_path: &Path,
    entry_name: &str,
) -> Result<PathBuf, String> {
    path_security::join_within_root(output_root, relative_entry_path, "archive entry").map_err(
        |_| {
            format!(
                "Unsafe archive entry '{}': extraction path escapes output directory",
                entry_name
            )
        },
    )
}

#[cfg(feature = "runtime-archive")]
fn ensure_canonical_path_within_root(
    path: &Path,
    canonical_output_root: &Path,
    entry_name: &str,
) -> Result<(), String> {
    match path_security::ensure_canonical_path_within_root(
        path,
        canonical_output_root,
        "extraction path",
    ) {
        Ok(()) => Ok(()),
        Err(error) => {
            if error.starts_with("Failed to resolve") {
                return Err(format!(
                    "Failed to resolve extraction path for '{}': {}",
                    entry_name, error
                ));
            }

            Err(format!(
                "Unsafe archive entry '{}': extraction path escapes output directory",
                entry_name
            ))
        }
    }
}

#[cfg(feature = "runtime-archive")]
fn ensure_existing_extraction_ancestor_within_root(
    path: &Path,
    canonical_output_root: &Path,
    entry_name: &str,
) -> Result<(), String> {
    // Check before create_dir_all: its missing descendants may otherwise be
    // created outside the root through a pre-existing ancestor symlink. Keep
    // compatible aliases whose resolved destination is inside the root.
    for ancestor in path.ancestors() {
        match fs::symlink_metadata(ancestor) {
            Ok(_) => {
                return ensure_canonical_path_within_root(
                    ancestor,
                    canonical_output_root,
                    entry_name,
                );
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(format!(
                    "Failed to resolve extraction path for '{}': {}",
                    entry_name, error
                ));
            }
        }
    }
    Err(format!("Failed to resolve extraction path for '{}': no existing ancestor", entry_name))
}

#[cfg(feature = "runtime-archive")]
fn reject_symlink_target_path(path: &Path, entry_name: &str) -> Result<(), String> {
    path_security::reject_symlink_target_path(path, "archive entry target path").map_err(|_| {
        format!(
            "Unsafe archive entry '{}': symbolic link target path '{}' is not allowed",
            entry_name,
            path.display()
        )
    })
}

#[cfg(feature = "runtime-archive")]
fn extract_zip_archive_with_limits(
    archive: &mut ZipArchive<File>,
    output_root: &Path,
    limits: ZipExtractionLimits,
) -> Result<Vec<Value>, String> {
    if archive.len() > limits.max_entries {
        return Err(format!(
            "Archive contains {} entries which exceeds maximum entry count ({})",
            archive.len(),
            limits.max_entries
        ));
    }

    std::fs::create_dir_all(output_root).map_err(|error| {
        format!("Failed to create output directory '{}': {}", output_root.display(), error)
    })?;

    let canonical_output_root = path_security::canonicalize_root(output_root, "output directory")?;

    let mut extracted_files = Vec::new();
    let mut total_uncompressed_bytes = 0_u64;

    for entry_index in 0..archive.len() {
        let mut archive_file = archive
            .by_index(entry_index)
            .map_err(|error| format!("Failed to read zip entry {}: {}", entry_index, error))?;
        let entry_name = crate::zip_compat::entry_name(&archive_file);

        if archive_entry_is_symlink(&archive_file) {
            return Err(format!(
                "Unsafe archive entry '{}': symbolic links are not allowed",
                entry_name
            ));
        }

        let relative_entry_path = sanitize_archive_entry_path(&entry_name)?;
        let entry_size = archive_file.size();

        if entry_size > limits.max_single_entry_uncompressed_bytes {
            return Err(format!(
                "Archive entry '{}' exceeds maximum per-entry size ({} bytes > {} bytes)",
                entry_name, entry_size, limits.max_single_entry_uncompressed_bytes
            ));
        }

        total_uncompressed_bytes =
            total_uncompressed_bytes.checked_add(entry_size).ok_or_else(|| {
                format!("Archive extraction size overflow while processing entry '{}'", entry_name)
            })?;

        if total_uncompressed_bytes > limits.max_total_uncompressed_bytes {
            return Err(format!(
                "Archive extraction exceeds maximum total extraction size ({} bytes > {} bytes)",
                total_uncompressed_bytes, limits.max_total_uncompressed_bytes
            ));
        }

        let output_path =
            resolve_extraction_output_path(output_root, &relative_entry_path, &entry_name)?;

        if archive_file.is_dir() {
            reject_symlink_target_path(&output_path, &entry_name)?;
            ensure_existing_extraction_ancestor_within_root(
                &output_path,
                &canonical_output_root,
                &entry_name,
            )?;
            std::fs::create_dir_all(&output_path).map_err(|error| {
                format!("Failed to create directory '{}': {}", output_path.display(), error)
            })?;
            ensure_canonical_path_within_root(&output_path, &canonical_output_root, &entry_name)?;
            continue;
        }

        if let Some(parent) = output_path.parent() {
            ensure_existing_extraction_ancestor_within_root(
                parent,
                &canonical_output_root,
                &entry_name,
            )?;
            std::fs::create_dir_all(parent).map_err(|error| {
                format!(
                    "Failed to create parent directory for '{}': {}",
                    output_path.display(),
                    error
                )
            })?;
            ensure_canonical_path_within_root(parent, &canonical_output_root, &entry_name)?;
        }

        reject_symlink_target_path(&output_path, &entry_name)?;

        // Stage each entry until both the decoder and the declared length validate.
        // Header sizes alone do not bound a malicious compressed stream.
        let existing_permissions = match std::fs::metadata(&output_path) {
            Ok(metadata) => Some(metadata.permissions()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => {
                return Err(format!(
                    "Failed to inspect output file '{}': {}",
                    output_path.display(),
                    error
                ))
            }
        };
        if existing_permissions.as_ref().is_some_and(|p| p.readonly()) {
            return Err(format!(
                "Failed to create output file '{}': target is read-only",
                output_path.display()
            ));
        }
        // Probe the normal creation mode with a separate empty inode. Never put
        // payload bytes into it: chmod would not revoke a reader's open handle.
        let final_permissions = match existing_permissions {
            Some(permissions) => permissions,
            None => {
                let mut probe = tempfile::Builder::new();
                probe.prefix(".kujo-unzip-mode-");
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    probe.permissions(std::fs::Permissions::from_mode(0o666));
                }
                let probe = probe.tempfile_in(output_path.parent().unwrap()).map_err(|error| {
                    format!("Failed to create extraction mode probe: {}", error)
                })?;
                probe
                    .as_file()
                    .metadata()
                    .map_err(|error| format!("Failed to inspect extraction mode probe: {}", error))?
                    .permissions()
            }
        };
        // NamedTempFile starts private; keep this distinct inode private until
        // validation is complete and final permissions are applied below.
        let mut output_file = tempfile::Builder::new()
            .prefix(".kujo-unzip-")
            .tempfile_in(output_path.parent().unwrap())
            .map_err(|error| {
                format!("Failed to create output file '{}': {}", output_path.display(), error)
            })?;

        let copied = std::io::copy(&mut (&mut archive_file).take(entry_size + 1), &mut output_file)
            .map_err(|error| {
                // ZIP 9 rejects oversize output inside its decoder, before our
                // post-copy check. It exposes this as an untyped I/O error;
                // retain Kujo's established diagnostic for this exact case.
                if error.kind() == std::io::ErrorKind::InvalidData
                    && error.to_string() == "File is larger than its declared uncompressed size"
                {
                    format!(
                        "Archive entry '{}' decoded size does not match declared size (more than {} bytes)",
                        entry_name, entry_size
                    )
                } else {
                    format!("Failed to extract file '{}': {}", entry_name, error)
                }
            })?;
        if copied != entry_size {
            return Err(format!(
                "Archive entry '{}' decoded size does not match declared size ({} != {})",
                entry_name, copied, entry_size
            ));
        }
        output_file.as_file().set_permissions(final_permissions).map_err(|error| {
            format!("Failed to preserve permissions for '{}': {}", entry_name, error)
        })?;
        output_file.persist(&output_path).map_err(|error| {
            format!("Failed to publish extracted file '{}': {}", entry_name, error)
        })?;

        ensure_canonical_path_within_root(&output_path, &canonical_output_root, &entry_name)?;
        extracted_files.push(Value::Str(Arc::new(output_path.to_string_lossy().to_string())));
    }

    Ok(extracted_files)
}

pub(super) fn read_text_value(path: &str) -> Value {
    match read_file_text(path) {
        Ok(content) => Value::Str(Arc::new(content)),
        Err(error) => Value::Error(error),
    }
}

// Keep decoder setup out of the general filesystem dispatch frame.
#[cfg(feature = "runtime-image")]
#[inline(never)]
fn load_image(args: &[Value]) -> Value {
    let [Value::Str(path)] = args else {
        return Value::Error("load_image requires a string path argument".to_string());
    };
    match image::open(path.as_ref()) {
        Ok(image_data) => {
            let format = Path::new(path.as_ref())
                .extension()
                .and_then(|extension| extension.to_str())
                .unwrap_or("unknown")
                .to_lowercase();
            Value::Image { data: Arc::new(Mutex::new(image_data)), format }
        }
        Err(error) => Value::Error(format!("Cannot load image '{}': {}", path.as_ref(), error)),
    }
}

pub fn handle(interp: &mut Interpreter, name: &str, arg_values: &[Value]) -> Option<Value> {
    let result = match name {
        // Async file operations - return Promises for true concurrency
        "read_file_async" => {
            if let Some(Value::Str(path)) = arg_values.first() {
                let path_clone = path.clone();

                // Create oneshot channel for result
                let (tx, rx) = tokio::sync::oneshot::channel();

                // Spawn async task to read file
                AsyncRuntime::spawn_task(async move {
                    let result = tokio::task::spawn_blocking(move || read_file_text(&path_clone))
                        .await
                        .map_err(|error| format!("File read task failed: {error}"))
                        .and_then(|result| result)
                        .map(|text| Value::Str(Arc::new(text)));
                    let _ = tx.send(result);
                    Value::Null
                });

                Value::Promise {
                    receiver: Arc::new(Mutex::new(rx.into())),
                    is_polled: Arc::new(Mutex::new(false)),
                    cached_result: Arc::new(Mutex::new(None)),
                    task_handle: None,
                }
            } else {
                Value::Error("read_file requires a string path argument".to_string())
            }
        }

        "write_file_async" => {
            let overwrite = match parse_overwrite_flag("write_file", arg_values) {
                Ok(flag) => flag,
                Err(error) => return Some(error),
            };
            if let (Some(Value::Str(path)), Some(Value::Str(content))) =
                (arg_values.first(), arg_values.get(1))
            {
                let path_clone = path.clone();
                let content_clone = content.clone();
                let payload_size = content_clone.as_ref().as_bytes().len();

                // Create oneshot channel for result
                let (tx, rx) = tokio::sync::oneshot::channel();

                // Spawn async task to write file
                AsyncRuntime::spawn_task(async move {
                    if let Err(error) = validate_write_size_limit(path_clone.as_ref(), payload_size)
                    {
                        let _ = tx.send(Err(error));
                        return Value::Null;
                    }

                    if let Err(error) = enforce_overwrite_policy(path_clone.as_ref(), overwrite) {
                        let _ = tx.send(Err(error));
                        return Value::Null;
                    }

                    match tokio::fs::write(path_clone.as_ref(), content_clone.as_ref()).await {
                        Ok(_) => {
                            let _ = tx.send(Ok(Value::Bool(true)));
                        }
                        Err(e) => {
                            let path_str = path_clone.as_ref().clone();
                            let _ =
                                tx.send(Err(format!("Cannot write file '{}': {}", path_str, e)));
                        }
                    }
                    Value::Null
                });

                Value::Promise {
                    receiver: Arc::new(Mutex::new(rx.into())),
                    is_polled: Arc::new(Mutex::new(false)),
                    cached_result: Arc::new(Mutex::new(None)),
                    task_handle: None,
                }
            } else {
                Value::Error("write_file requires string arguments".to_string())
            }
        }

        "list_dir_async" => {
            if let Some(Value::Str(path)) = arg_values.first() {
                let path_clone = path.clone();

                // Create oneshot channel for result
                let (tx, rx) = tokio::sync::oneshot::channel();

                // Spawn async task to list directory
                AsyncRuntime::spawn_task(async move {
                    match tokio::fs::read_dir(path_clone.as_ref()).await {
                        Ok(mut entries) => {
                            let mut files = Vec::new();
                            while let Ok(Some(entry)) = entries.next_entry().await {
                                if let Some(name) = entry.file_name().to_str() {
                                    files.push(Value::Str(Arc::new(name.to_string())));
                                }
                            }
                            let _ = tx.send(Ok(Value::Array(Arc::new(files))));
                        }
                        Err(e) => {
                            let path_str = path_clone.as_ref().clone();
                            let _ = tx
                                .send(Err(format!("Cannot list directory '{}': {}", path_str, e)));
                        }
                    }
                    Value::Null
                });

                Value::Promise {
                    receiver: Arc::new(Mutex::new(rx.into())),
                    is_polled: Arc::new(Mutex::new(false)),
                    cached_result: Arc::new(Mutex::new(None)),
                    task_handle: None,
                }
            } else {
                Value::Error("list_dir requires a string path argument".to_string())
            }
        }

        "write_file" => {
            let overwrite = match parse_overwrite_flag("write_file", arg_values) {
                Ok(flag) => flag,
                Err(error) => return Some(error),
            };
            if let (Some(Value::Str(path)), Some(Value::Str(content))) =
                (arg_values.first(), arg_values.get(1))
            {
                match write_text_file(path.as_ref(), content.as_ref(), overwrite) {
                    Ok(()) => Value::Bool(true),
                    Err(error) => Value::Error(error),
                }
            } else {
                Value::Error("write_file requires string arguments".to_string())
            }
        }

        "sync_directory_beneath" => {
            let [Value::Str(root), Value::Str(relative)] = arg_values else {
                return Some(Value::Error(
                    "sync_directory_beneath requires root and relative directory strings".into(),
                ));
            };
            #[cfg(unix)]
            {
                match sync_directory_beneath(root, relative) {
                    Ok(()) => Value::Bool(true),
                    Err(error) => Value::Error(error),
                }
            }
            #[cfg(not(unix))]
            {
                let _ = (root, relative);
                Value::Error(
                    "sync_directory_beneath[unsupported_platform]: POSIX directory sync required"
                        .into(),
                )
            }
        }

        "write_file_atomic_beneath" => {
            let (Some(Value::Str(root)), Some(Value::Str(path)), Some(payload)) =
                (arg_values.first(), arg_values.get(1), arg_values.get(2))
            else {
                return Some(Value::Error(
                    "write_file_atomic_beneath requires root, relative path and content/bytes"
                        .into(),
                ));
            };
            let overwrite =
                match parse_overwrite_flag("write_file_atomic_beneath", &arg_values[1..]) {
                    Ok(value) => value,
                    Err(error) => return Some(error),
                };
            let bytes: &[u8] = match payload {
                Value::Str(text) => text.as_bytes(),
                Value::Bytes(bytes) => bytes.as_slice(),
                _ => {
                    return Some(Value::Error(
                        "write_file_atomic_beneath requires text or bytes payload".into(),
                    ))
                }
            };
            match write_file_atomic_beneath(root, path, bytes, overwrite) {
                Ok(()) => Value::Bool(true),
                Err(error) => Value::Error(error),
            }
        }
        "write_file_atomic" => {
            let overwrite = match parse_overwrite_flag("write_file_atomic", arg_values) {
                Ok(flag) => flag,
                Err(error) => return Some(error),
            };
            let (Some(Value::Str(path)), Some(payload)) = (arg_values.first(), arg_values.get(1))
            else {
                return Some(Value::Error(
                    "write_file_atomic requires path (string) and content/bytes arguments"
                        .to_string(),
                ));
            };
            let bytes = match payload {
                Value::Str(content) => content.as_bytes().to_vec(),
                Value::Bytes(bytes) => bytes.to_vec(),
                _ => {
                    return Some(Value::Error(
                        "write_file_atomic requires path (string) and content/bytes arguments"
                            .to_string(),
                    ));
                }
            };
            if let Err(error) = validate_write_size_limit(path.as_ref(), bytes.len()) {
                return Some(Value::Error(error));
            }
            if !overwrite && Path::new(path.as_ref()).exists() {
                return Some(Value::Error(format!(
                    "Cannot write file '{}': file already exists (pass overwrite=true to replace it)",
                    path.as_ref()
                )));
            }

            match write_file_atomically(path.as_ref(), &bytes, overwrite) {
                Ok(()) => Value::Bool(true),
                Err(error) => Value::Error(error),
            }
        }

        // Synchronous fallback versions for compatibility
        "read_file_sync" | "read_file" => {
            if arg_values.len() != 1 {
                return Some(Value::Error(
                    "read_file_sync requires a string path argument".to_string(),
                ));
            }

            if let Some(Value::Str(path)) = arg_values.first() {
                read_text_value(path)
            } else {
                Value::Error("read_file_sync requires a string path argument".to_string())
            }
        }

        "read_file_lossy" => {
            if arg_values.len() != 1 {
                return Some(Value::Error(
                    "read_file_lossy requires a string path argument".to_string(),
                ));
            }

            if let Some(Value::Str(path)) = arg_values.first() {
                match read_file_bytes(path) {
                    Ok(bytes) => {
                        let text = String::from_utf8(bytes).unwrap_or_else(|error| {
                            String::from_utf8_lossy(error.as_bytes()).into_owned()
                        });
                        Value::Str(Arc::new(text))
                    }
                    Err(error) => Value::Error(error),
                }
            } else {
                Value::Error("read_file_lossy requires a string path argument".to_string())
            }
        }

        "list_dir_beneath" => {
            if arg_values.len() != 6 {
                return Some(Value::Error("list_dir_beneath requires root, relative directory, after, suffix, limit, max_entries".into()));
            }
            let [Value::Str(root), Value::Str(relative), Value::Str(after), Value::Str(suffix), Value::Int(limit), Value::Int(max_entries)] =
                arg_values
            else {
                return Some(Value::Error(
                    "list_dir_beneath requires four strings and two integer bounds".into(),
                ));
            };
            let (Ok(limit), Ok(max_entries)) =
                (usize::try_from(*limit), usize::try_from(*max_entries))
            else {
                return Some(Value::Error("list_dir_beneath bounds must be positive".into()));
            };
            match list_dir_beneath_page(root, relative, after, suffix, limit, max_entries) {
                Ok(page) => {
                    let mut result = DictMap::default();
                    result.insert(
                        "names".into(),
                        Value::Array(Arc::new(
                            page.names.into_iter().map(|n| Value::Str(Arc::new(n))).collect(),
                        )),
                    );
                    result.insert("next_cursor".into(), Value::Str(Arc::new(page.next_cursor)));
                    result.insert("truncated".into(), Value::Bool(page.truncated));
                    result.insert("scanned".into(), Value::Int(page.scanned as i64));
                    Value::Dict(Arc::new(result))
                }
                Err(error) => Value::Error(error),
            }
        }

        "copy_file_beneath" => {
            let [Value::Str(source_root), Value::Str(source), Value::Str(target_root), Value::Str(target), Value::Int(maximum)] =
                arg_values
            else {
                return Some(Value::Error("copy_file_beneath requires source_root, source_path, target_root, target_path (strings), max_bytes (integer)".into()));
            };
            if *maximum < 1 {
                return Some(Value::Error("copy_file_beneath max_bytes must be positive".into()));
            }
            match copy_file_beneath_stream(
                source_root,
                source,
                target_root,
                target,
                *maximum as u64,
            ) {
                Ok((digest, bytes)) => {
                    let mut result = DictMap::default();
                    result.insert("sha256".into(), Value::Str(Arc::new(digest)));
                    result.insert("bytes".into(), Value::Int(bytes as i64));
                    Value::Dict(Arc::new(result))
                }
                Err(error) => Value::Error(error),
            }
        }

        "sha256_file_beneath" => {
            let [Value::Str(root), Value::Str(relative), Value::Int(maximum)] = arg_values else {
                return Some(Value::Error("sha256_file_beneath requires root (string), relative_path (string), and max_bytes (int)".into()));
            };
            if *maximum < 1 {
                return Some(Value::Error(
                    "sha256_file_beneath[invalid_max_bytes]: max_bytes must be 1..4294967296"
                        .into(),
                ));
            }
            match sha256_file_beneath_digest(root, relative, *maximum as u64) {
                Ok((digest, bytes)) => {
                    let mut result = DictMap::default();
                    result.insert("sha256".into(), Value::Str(Arc::new(digest)));
                    result.insert("bytes".into(), Value::Int(bytes as i64));
                    Value::Dict(Arc::new(result))
                }
                Err(error) => Value::Error(error),
            }
        }

        "read_file_beneath"
        | "read_binary_file_beneath"
        | "read_binary_prefix_beneath"
        | "digest_file_beneath" => {
            if arg_values.len() != 3 {
                return Some(Value::Error(format!(
                    "{} requires root, relative_path, and max_bytes arguments",
                    name
                )));
            }
            let (
                Some(Value::Str(root)),
                Some(Value::Str(relative_path)),
                Some(Value::Int(max_bytes)),
            ) = (arg_values.first(), arg_values.get(1), arg_values.get(2))
            else {
                return Some(Value::Error(format!(
                    "{} requires root (string), relative_path (string), and max_bytes (int) arguments",
                    name
                )));
            };
            let max_bytes = match usize::try_from(*max_bytes) {
                Ok(value) => value,
                Err(_) => {
                    let message = if name == "read_binary_prefix_beneath" {
                        "read_binary_prefix_beneath[invalid_max_bytes]: max_bytes must be non-negative".to_string()
                    } else {
                        beneath_error(
                            "invalid_max_bytes",
                            format!("max_bytes must be between 1 and {}", MAX_FILE_WRITE_BYTES),
                        )
                    };
                    return Some(Value::Error(message));
                }
            };
            if name == "digest_file_beneath" {
                return Some(
                    digest_file_beneath(root, relative_path, max_bytes)
                        .unwrap_or_else(Value::Error),
                );
            }
            let result = if name == "read_binary_prefix_beneath" {
                read_binary_prefix_beneath_bytes(root.as_ref(), relative_path.as_ref(), max_bytes)
            } else {
                read_file_beneath_bytes(root.as_ref(), relative_path.as_ref(), max_bytes)
            };
            match result {
                Ok(bytes) if name != "read_file_beneath" => Value::bytes(bytes),
                Ok(bytes) => match String::from_utf8(bytes) {
                    Ok(content) => Value::Str(Arc::new(content)),
                    Err(_) => Value::Error(beneath_error(
                        "invalid_utf8",
                        format!("target '{}' is not valid UTF-8", relative_path),
                    )),
                },
                Err(error) => Value::Error(error),
            }
        }

        "write_file_sync" => {
            let overwrite = match parse_overwrite_flag("write_file_sync", arg_values) {
                Ok(flag) => flag,
                Err(error) => return Some(error),
            };
            if let (Some(Value::Str(path)), Some(Value::Str(content))) =
                (arg_values.first(), arg_values.get(1))
            {
                if let Err(error) = validate_write_size_limit(path.as_ref(), content.len()) {
                    return Some(Value::Error(error));
                }

                if let Err(error) = enforce_overwrite_policy(path.as_ref(), overwrite) {
                    return Some(Value::Error(error));
                }

                match std::fs::write(path.as_ref(), content.as_ref()) {
                    Ok(_) => Value::Bool(true),
                    Err(e) => Value::Error(format!("Cannot write file '{}': {}", path.as_ref(), e)),
                }
            } else {
                Value::Error("write_file_sync requires string arguments".to_string())
            }
        }

        "list_dir_sync" => {
            if let Some(Value::Str(path)) = arg_values.first() {
                match std::fs::read_dir(path.as_ref()) {
                    Ok(entries) => {
                        let mut files = Vec::new();
                        for entry in entries.flatten() {
                            if let Some(name) = entry.file_name().to_str() {
                                files.push(Value::Str(Arc::new(name.to_string())));
                            }
                        }
                        Value::Array(Arc::new(files))
                    }
                    Err(e) => {
                        Value::Error(format!("Cannot list directory '{}': {}", path.as_ref(), e))
                    }
                }
            } else {
                Value::Error("list_dir_sync requires a string path argument".to_string())
            }
        }

        "read_binary_file" => {
            if arg_values.len() != 1 {
                return Some(Value::Error(
                    "read_binary_file requires a string path argument".to_string(),
                ));
            }

            if let Some(Value::Str(path)) = arg_values.first() {
                match read_file_bytes(path) {
                    Ok(bytes) => Value::bytes(bytes),
                    Err(error) => Value::Error(error),
                }
            } else {
                Value::Error("read_binary_file requires a string path argument".to_string())
            }
        }

        "write_binary_file" => {
            let overwrite = match parse_overwrite_flag("write_binary_file", arg_values) {
                Ok(flag) => flag,
                Err(error) => return Some(error),
            };
            if let (Some(Value::Str(path)), Some(Value::Bytes(bytes))) =
                (arg_values.first(), arg_values.get(1))
            {
                if let Err(error) = validate_write_size_limit(path.as_ref(), bytes.len()) {
                    return Some(Value::Error(error));
                }

                if let Err(error) = enforce_overwrite_policy(path.as_ref(), overwrite) {
                    return Some(Value::Error(error));
                }

                match std::fs::write(path.as_ref(), bytes.as_slice()) {
                    Ok(_) => Value::Bool(true),
                    Err(e) => {
                        Value::Error(format!("Cannot write binary file '{}': {}", path.as_ref(), e))
                    }
                }
            } else {
                Value::Error(
                    "write_binary_file requires path (string) and bytes arguments".to_string(),
                )
            }
        }

        #[cfg(feature = "runtime-image")]
        "load_image" => load_image(arg_values),

        #[cfg(not(feature = "runtime-image"))]
        "load_image" => Value::Error(
            "Image native APIs are disabled in this build (enable the 'runtime-image' feature)"
                .to_string(),
        ),

        "gif_to_webp" => {
            if arg_values.len() < 2 || arg_values.len() > 5 {
                return Some(Value::Error("gif_to_webp requires 2 to 5 arguments: input_path, output_path, [quality(0-100)], [method(0-6)], [lossless(bool)]".to_string()));
            }

            let input_path = match arg_values.first() {
                Some(Value::Str(path)) => path.as_ref().clone(),
                _ => {
                    return Some(Value::Error(
                        "gif_to_webp requires a string input_path argument".to_string(),
                    ));
                }
            };

            let output_path = match arg_values.get(1) {
                Some(Value::Str(path)) => path.as_ref().clone(),
                _ => {
                    return Some(Value::Error(
                        "gif_to_webp requires a string output_path argument".to_string(),
                    ));
                }
            };

            let quality = match arg_values.get(2) {
                Some(Value::Int(n)) => *n,
                Some(Value::Float(n)) => *n as i64,
                Some(_) => {
                    return Some(Value::Error(
                        "gif_to_webp quality must be numeric (0-100)".to_string(),
                    ));
                }
                None => 85,
            };

            let method = match arg_values.get(3) {
                Some(Value::Int(n)) => *n,
                Some(Value::Float(n)) => *n as i64,
                Some(_) => {
                    return Some(Value::Error(
                        "gif_to_webp method must be numeric (0-6)".to_string(),
                    ));
                }
                None => 4,
            };

            let lossless = match arg_values.get(4) {
                Some(Value::Bool(flag)) => *flag,
                Some(_) => {
                    return Some(Value::Error(
                        "gif_to_webp lossless flag must be bool".to_string(),
                    ));
                }
                None => false,
            };

            if quality < 0 || quality > 100 {
                return Some(Value::Error(
                    "gif_to_webp quality must be in range 0-100".to_string(),
                ));
            }

            if method < 0 || method > 6 {
                return Some(Value::Error("gif_to_webp method must be in range 0-6".to_string()));
            }

            if !Path::new(&input_path).exists() {
                return Some(Value::Error(format!(
                    "gif_to_webp input file does not exist: {}",
                    input_path
                )));
            }

            let mut command = Command::new("gif2webp");
            command
                .arg("-o")
                .arg(&output_path)
                .arg("-q")
                .arg(quality.to_string())
                .arg("-m")
                .arg(method.to_string())
                .arg("-mt");

            // gif2webp defaults to lossless; unlike cwebp it has no -lossless flag.
            if !lossless {
                command.arg("-lossy");
            }
            // The converter requires its explicit input marker to be last.
            command.arg("--").arg(&input_path);

            super::system::run_gif_converter(command)
        }

        #[cfg(feature = "runtime-archive")]
        "zip_create" => {
            if arg_values.len() != 1 {
                return Some(Value::Error(
                    "zip_create requires a string path argument".to_string(),
                ));
            }

            if let Some(Value::Str(path)) = arg_values.first() {
                match open_regular_output(Path::new(path.as_ref()), true).and_then(|file| {
                    file.set_len(0)?;
                    Ok(file)
                }) {
                    Ok(file) => {
                        let writer = ZipWriter::new(file);
                        Value::ZipArchive {
                            writer: Arc::new(Mutex::new(Some(writer))),
                            path: path.as_ref().clone(),
                        }
                    }
                    Err(error) => Value::ErrorObject {
                        message: format!(
                            "Failed to create zip file '{}': {}",
                            path.as_ref(),
                            error
                        ),
                        stack: Vec::new(),
                        line: None,
                        cause: None,
                    },
                }
            } else {
                Value::Error("zip_create requires a string path argument".to_string())
            }
        }

        #[cfg(feature = "runtime-archive")]
        "zip_add_file" => {
            if arg_values.len() != 2 {
                return Some(Value::Error(
                    "zip_add_file requires (ZipArchive, string_path) arguments".to_string(),
                ));
            }

            match (arg_values.first(), arg_values.get(1)) {
                (Some(Value::ZipArchive { writer, path }), Some(Value::Str(source_path))) => {
                    let mut writer_guard = writer.lock().unwrap();
                    if let Some(zip_writer) = writer_guard.as_mut() {
                        let source = Path::new(source_path.as_ref());
                        let name = source
                            .file_name()
                            .and_then(|name| name.to_str())
                            .unwrap_or(source_path.as_ref());
                        match zip_archive_identity(path).and_then(|archive| {
                            zip_add_regular_file(zip_writer, source, name, &archive)
                        }) {
                            Ok(()) => Value::Bool(true),
                            Err(message) => Value::ErrorObject {
                                message,
                                stack: Vec::new(),
                                line: None,
                                cause: None,
                            },
                        }
                    } else {
                        Value::Error("Zip archive has been closed".to_string())
                    }
                }
                _ => Value::Error(
                    "zip_add_file requires (ZipArchive, string_path) arguments".to_string(),
                ),
            }
        }

        #[cfg(feature = "runtime-archive")]
        "zip_add_dir" => {
            if arg_values.len() != 2 {
                return Some(Value::Error(
                    "zip_add_dir requires (ZipArchive, string_path) arguments".to_string(),
                ));
            }

            match (arg_values.first(), arg_values.get(1)) {
                (Some(Value::ZipArchive { writer, path }), Some(Value::Str(directory_path))) => {
                    let mut writer_guard = writer.lock().unwrap();
                    if let Some(zip_writer) = writer_guard.as_mut() {
                        let directory_path = Path::new(directory_path.as_ref());
                        match zip_archive_identity(path).and_then(|archive| {
                            zip_add_dir_recursive(
                                zip_writer,
                                directory_path,
                                "",
                                &archive,
                                &mut Vec::new(),
                            )
                        }) {
                            Ok(_) => Value::Bool(true),
                            Err(message) => Value::ErrorObject {
                                message,
                                stack: Vec::new(),
                                line: None,
                                cause: None,
                            },
                        }
                    } else {
                        Value::Error("Zip archive has been closed".to_string())
                    }
                }
                _ => Value::Error(
                    "zip_add_dir requires (ZipArchive, string_path) arguments".to_string(),
                ),
            }
        }

        #[cfg(feature = "runtime-archive")]
        "zip_close" => {
            if arg_values.len() != 1 {
                return Some(Value::Error("zip_close requires a ZipArchive argument".to_string()));
            }

            if let Some(Value::ZipArchive { writer, .. }) = arg_values.first() {
                let mut writer_guard = writer.lock().unwrap();
                if let Some(zip_writer) = writer_guard.take() {
                    match zip_writer.finish() {
                        Ok(_) => Value::Bool(true),
                        Err(error) => Value::ErrorObject {
                            message: format!("Failed to finalize zip archive: {}", error),
                            stack: Vec::new(),
                            line: None,
                            cause: None,
                        },
                    }
                } else {
                    Value::Error("Zip archive has already been closed".to_string())
                }
            } else {
                Value::Error("zip_close requires a ZipArchive argument".to_string())
            }
        }

        #[cfg(feature = "runtime-archive")]
        "unzip" => {
            if arg_values.len() != 2 {
                return Some(Value::Error(
                    "unzip requires (string_zip_path, string_output_dir) arguments".to_string(),
                ));
            }

            match (arg_values.first(), arg_values.get(1)) {
                (Some(Value::Str(zip_path)), Some(Value::Str(output_dir))) => {
                    match File::open(zip_path.as_ref()) {
                        Ok(file) => match ZipArchive::new(file) {
                            Ok(mut archive) => match extract_zip_archive_with_limits(
                                &mut archive,
                                Path::new(output_dir.as_ref()),
                                ZipExtractionLimits::DEFAULT,
                            ) {
                                Ok(extracted_files) => Value::Array(Arc::new(extracted_files)),
                                Err(message) => Value::ErrorObject {
                                    message,
                                    stack: Vec::new(),
                                    line: None,
                                    cause: None,
                                },
                            },
                            Err(error) => Value::ErrorObject {
                                message: format!(
                                    "Failed to open zip archive '{}': {}",
                                    zip_path.as_ref(),
                                    error
                                ),
                                stack: Vec::new(),
                                line: None,
                                cause: None,
                            },
                        },
                        Err(error) => Value::ErrorObject {
                            message: format!(
                                "Failed to open file '{}': {}",
                                zip_path.as_ref(),
                                error
                            ),
                            stack: Vec::new(),
                            line: None,
                            cause: None,
                        },
                    }
                }
                _ => Value::Error(
                    "unzip requires (string_zip_path, string_output_dir) arguments".to_string(),
                ),
            }
        }

        #[cfg(not(feature = "runtime-archive"))]
        "zip_create" | "zip_add_file" | "zip_add_dir" | "zip_close" | "unzip" => Value::Error(
            "Archive native APIs are disabled in this build (enable the 'runtime-archive' feature)"
                .to_string(),
        ),

        "append_file" => {
            if arg_values.len() != 2 {
                return Some(Value::Error(
                    "append_file requires two arguments: path and content".to_string(),
                ));
            }
            if let (Some(Value::Str(path)), Some(Value::Str(content))) =
                (arg_values.first(), arg_values.get(1))
            {
                if let Err(error) = validate_append_size_limit(path.as_ref(), content.len()) {
                    return Some(Value::Error(error));
                }

                match OpenOptions::new().create(true).append(true).open(path.as_ref()) {
                    Ok(mut file) => match file.write_all(content.as_ref().as_bytes()) {
                        Ok(_) => Value::Bool(true),
                        Err(e) => Value::Error(format!(
                            "Cannot append to file '{}': {}",
                            path.as_ref(),
                            e
                        )),
                    },
                    Err(e) => Value::Error(format!("Cannot open file '{}': {}", path.as_ref(), e)),
                }
            } else {
                Value::Error("append_file requires string arguments".to_string())
            }
        }

        "file_exists" => {
            if arg_values.len() != 1 {
                return Some(Value::Error(
                    "file_exists requires a string path argument".to_string(),
                ));
            }

            if let Some(Value::Str(path)) = arg_values.first() {
                if Path::new(path.as_ref()).exists() {
                    Value::Bool(true)
                } else {
                    Value::Bool(false)
                }
            } else {
                Value::Error("file_exists requires a string path argument".to_string())
            }
        }

        "read_lines" => {
            if arg_values.len() != 1 {
                return Some(Value::Error(
                    "read_lines requires a string path argument".to_string(),
                ));
            }

            if let Some(Value::Str(path)) = arg_values.first() {
                match read_file_text(path) {
                    Ok(content) => {
                        let lines: Vec<Value> = content
                            .lines()
                            .map(|line| Value::Str(Arc::new(line.to_string())))
                            .collect();
                        Value::Array(Arc::new(lines))
                    }
                    Err(error) => Value::Error(error),
                }
            } else {
                Value::Error("read_lines requires a string path argument".to_string())
            }
        }

        "jsonl_query" => {
            if arg_values.len() != 2 {
                return Some(Value::Error(
                    "jsonl_query requires (path, options) arguments".to_string(),
                ));
            }
            match (arg_values.first(), arg_values.get(1)) {
                (Some(Value::Str(path)), Some(Value::Dict(options))) => {
                    match jsonl_query(path.as_ref(), options.as_ref()) {
                        Ok(value) => value,
                        Err(error) => Value::Error(error),
                    }
                }
                _ => Value::Error(
                    "jsonl_query requires a string path and options dictionary".to_string(),
                ),
            }
        }

        "list_dir_page" => match arg_values {
            [Value::Str(path), Value::Str(after), Value::Int(limit), Value::Str(suffix)] => {
                directory_page(path, after, *limit, suffix).unwrap_or_else(Value::Error)
            }
            _ => {
                Value::Error("list_dir_page requires path, after, integer limit, and suffix".into())
            }
        },

        "list_dir" => {
            if arg_values.len() != 1 {
                return Some(Value::Error("list_dir requires a string path argument".to_string()));
            }

            if let Some(Value::Str(path)) = arg_values.first() {
                match std::fs::read_dir(path.as_ref()) {
                    Ok(entries) => {
                        let mut files = Vec::new();
                        for entry in entries.flatten() {
                            if let Some(name) = entry.file_name().to_str() {
                                files.push(Value::Str(Arc::new(name.to_string())));
                            }
                        }
                        Value::Array(Arc::new(files))
                    }
                    Err(e) => {
                        Value::Error(format!("Cannot list directory '{}': {}", path.as_ref(), e))
                    }
                }
            } else {
                Value::Error("list_dir requires a string path argument".to_string())
            }
        }

        "create_dir" => {
            if arg_values.len() != 1 {
                return Some(Value::Error(
                    "create_dir requires a string path argument".to_string(),
                ));
            }

            if let Some(Value::Str(path)) = arg_values.first() {
                match std::fs::create_dir_all(path.as_ref()) {
                    Ok(_) => Value::Bool(true),
                    Err(e) => {
                        Value::Error(format!("Cannot create directory '{}': {}", path.as_ref(), e))
                    }
                }
            } else {
                Value::Error("create_dir requires a string path argument".to_string())
            }
        }

        "file_size" => {
            if arg_values.len() != 1 {
                return Some(Value::Error("file_size requires a string path argument".to_string()));
            }

            if let Some(Value::Str(path)) = arg_values.first() {
                match std::fs::metadata(path.as_ref()) {
                    Ok(metadata) => Value::Int(metadata.len() as i64),
                    Err(e) => {
                        Value::Error(format!("Cannot get file size for '{}': {}", path.as_ref(), e))
                    }
                }
            } else {
                Value::Error("file_size requires a string path argument".to_string())
            }
        }

        "delete_file" => {
            if arg_values.len() != 1 {
                return Some(Value::Error(
                    "delete_file requires a string path argument".to_string(),
                ));
            }

            if let Some(Value::Str(path)) = arg_values.first() {
                if fs::symlink_metadata(path.as_ref()).is_ok_and(|metadata| metadata.is_dir()) {
                    return Some(Value::Error(format!(
                        "Cannot delete file '{}': path is a directory",
                        path.as_ref()
                    )));
                }

                match std::fs::remove_file(path.as_ref()) {
                    Ok(_) => Value::Bool(true),
                    Err(e) => {
                        Value::Error(format!("Cannot delete file '{}': {}", path.as_ref(), e))
                    }
                }
            } else {
                Value::Error("delete_file requires a string path argument".to_string())
            }
        }

        "rename_file" => {
            if arg_values.len() != 2 {
                return Some(Value::Error(
                    "rename_file requires two arguments: old_path and new_path".to_string(),
                ));
            }
            if let (Some(Value::Str(old_path)), Some(Value::Str(new_path))) =
                (arg_values.first(), arg_values.get(1))
            {
                match std::fs::rename(old_path.as_ref(), new_path.as_ref()) {
                    Ok(_) => Value::Bool(true),
                    Err(e) => Value::Error(format!(
                        "Cannot rename file '{}' to '{}': {}",
                        old_path.as_ref(),
                        new_path.as_ref(),
                        e
                    )),
                }
            } else {
                Value::Error("rename_file requires string arguments".to_string())
            }
        }

        "publish_file_noreplace" => {
            if arg_values.len() != 2 {
                return Some(Value::Error(
                    "publish_file_noreplace requires two arguments: source_path and destination_path"
                        .to_string(),
                ));
            }
            if let Err(error) = interp
                .require_capability(NativeCapability::FilesystemDelete, "publish_file_noreplace")
            {
                return Some(error);
            }
            if let (Some(Value::Str(source)), Some(Value::Str(destination))) =
                (arg_values.first(), arg_values.get(1))
            {
                let operation = (|| -> Result<Value, String> {
                    let source_path = Path::new(source.as_ref());
                    let destination_path = Path::new(destination.as_ref());
                    if source_path == destination_path {
                        return Err("source and destination must differ".to_string());
                    }
                    let source_metadata = fs::symlink_metadata(source_path)
                        .map_err(|error| format!("cannot inspect source: {}", error))?;
                    if source_metadata.file_type().is_symlink() || !source_metadata.is_file() {
                        return Err("source must be a regular non-symlink file".to_string());
                    }
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::MetadataExt;
                        if source_metadata.nlink() != 1 {
                            return Err(
                                "source must have exactly one link before publication".to_string()
                            );
                        }
                    }
                    let destination_parent =
                        destination_path.parent().unwrap_or_else(|| Path::new("."));
                    let parent_metadata =
                        fs::symlink_metadata(destination_parent).map_err(|error| {
                            format!("cannot inspect destination directory: {}", error)
                        })?;
                    if parent_metadata.file_type().is_symlink() || !parent_metadata.is_dir() {
                        return Err(
                            "destination parent must be a non-symlink directory".to_string()
                        );
                    }
                    let destination_directory = File::open(destination_parent)
                        .map_err(|error| format!("cannot open destination directory: {}", error))?;
                    fs::hard_link(source_path, destination_path).map_err(|error| {
                        format!("atomic no-replace publication failed: {}", error)
                    })?;

                    let source_removed = fs::remove_file(source_path).is_ok();
                    let destination_directory_synced = destination_directory.sync_all().is_ok();
                    let source_parent = source_path.parent().unwrap_or_else(|| Path::new("."));
                    let source_directory_synced = if source_parent == destination_parent {
                        destination_directory_synced
                    } else {
                        File::open(source_parent).and_then(|directory| directory.sync_all()).is_ok()
                    };
                    let destination_metadata = fs::symlink_metadata(destination_path).ok();
                    let mut identity_verified =
                        destination_metadata.as_ref().is_some_and(|metadata| {
                            metadata.is_file() && metadata.len() == source_metadata.len()
                        });
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::MetadataExt;
                        identity_verified = identity_verified
                            && destination_metadata.as_ref().is_some_and(|metadata| {
                                metadata.dev() == source_metadata.dev()
                                    && metadata.ino() == source_metadata.ino()
                                    && metadata.nlink() == 1
                            });
                    }
                    let verified = source_removed
                        && destination_directory_synced
                        && source_directory_synced
                        && identity_verified;
                    let mut receipt = DictMap::default();
                    receipt.insert("published".into(), Value::Bool(true));
                    receipt.insert("source_removed".into(), Value::Bool(source_removed));
                    receipt.insert(
                        "destination_directory_synced".into(),
                        Value::Bool(destination_directory_synced),
                    );
                    receipt.insert(
                        "source_directory_synced".into(),
                        Value::Bool(source_directory_synced),
                    );
                    receipt.insert("identity_verified".into(), Value::Bool(identity_verified));
                    receipt.insert("verified".into(), Value::Bool(verified));
                    receipt.insert(
                        "bytes".into(),
                        Value::Int(i64::try_from(source_metadata.len()).unwrap_or(i64::MAX)),
                    );
                    Ok(Value::Dict(Arc::new(receipt)))
                })();
                match operation {
                    Ok(receipt) => receipt,
                    Err(error) => Value::Error(format!(
                        "Cannot publish file '{}' without replacement: {}",
                        destination.as_ref(),
                        error
                    )),
                }
            } else {
                Value::Error("publish_file_noreplace requires string arguments".to_string())
            }
        }

        "copy_file" => {
            if arg_values.len() != 2 {
                return Some(Value::Error(
                    "copy_file requires two arguments: source and dest".to_string(),
                ));
            }
            if let (Some(Value::Str(source)), Some(Value::Str(dest))) =
                (arg_values.first(), arg_values.get(1))
            {
                match copy_regular_file(Path::new(source.as_ref()), Path::new(dest.as_ref())) {
                    Ok(()) => Value::Bool(true),
                    Err(e) => Value::Error(format!(
                        "Cannot copy file '{}' to '{}': {}",
                        source.as_ref(),
                        dest.as_ref(),
                        e
                    )),
                }
            } else {
                Value::Error("copy_file requires string arguments".to_string())
            }
        }

        // OS module functions
        "os_getcwd" => {
            if !arg_values.is_empty() {
                return Some(Value::Error(format!(
                    "os_getcwd() expects 0 arguments, got {}",
                    arg_values.len()
                )));
            }

            match std::env::current_dir() {
                Ok(path) => Value::Str(Arc::new(path.to_string_lossy().to_string())),
                Err(e) => Value::Error(format!("Cannot get current directory: {}", e)),
            }
        }

        "os_chdir" => {
            if arg_values.len() != 1 {
                return Some(Value::Error(format!(
                    "os_chdir() expects 1 argument (path), got {}",
                    arg_values.len()
                )));
            }

            if let Some(Value::Str(path)) = arg_values.first() {
                match std::env::set_current_dir(path.as_ref()) {
                    Ok(_) => Value::Bool(true),
                    Err(e) => Value::Error(format!(
                        "Cannot change directory to '{}': {}",
                        path.as_ref(),
                        e
                    )),
                }
            } else {
                Value::Error("os_chdir requires a string argument (path)".to_string())
            }
        }

        "os_rmdir" => {
            if arg_values.len() != 1 {
                return Some(Value::Error(format!(
                    "os_rmdir() expects 1 argument (path), got {}",
                    arg_values.len()
                )));
            }

            if let Some(Value::Str(path)) = arg_values.first() {
                match std::fs::remove_dir(path.as_ref()) {
                    Ok(_) => Value::Bool(true),
                    Err(e) => {
                        Value::Error(format!("Cannot remove directory '{}': {}", path.as_ref(), e))
                    }
                }
            } else {
                Value::Error("os_rmdir requires a string argument (path)".to_string())
            }
        }

        "os_environ" => {
            if !arg_values.is_empty() {
                return Some(Value::Error(format!(
                    "os_environ() expects 0 arguments, got {}",
                    arg_values.len()
                )));
            }

            let mut dict = DictMap::default();
            for (key, value) in std::env::vars() {
                dict.insert(Arc::<str>::from(key), Value::Str(Arc::new(value)));
            }
            Value::Dict(Arc::new(dict))
        }

        // Path operation functions
        "join_path" | "path_join" => {
            if arg_values.is_empty() {
                Value::Error(format!("{} requires at least one string argument", name))
            } else {
                let mut parts: Vec<String> = Vec::with_capacity(arg_values.len());
                for (index, value) in arg_values.iter().enumerate() {
                    match value {
                        Value::Str(s) => parts.push(s.as_ref().clone()),
                        _ => {
                            return Some(Value::Error(format!(
                                "{} argument {} must be a string",
                                name,
                                index + 1
                            )));
                        }
                    }
                }

                Value::Str(Arc::new(builtins::join_path(&parts)))
            }
        }

        "dirname" => {
            if arg_values.len() != 1 {
                return Some(Value::Error(format!(
                    "dirname() expects 1 argument (path), got {}",
                    arg_values.len()
                )));
            }

            if let Some(Value::Str(path)) = arg_values.first() {
                Value::Str(Arc::new(builtins::dirname(path.as_ref())))
            } else {
                Value::Error("dirname requires a string argument (path)".to_string())
            }
        }

        "basename" => {
            if arg_values.len() != 1 {
                return Some(Value::Error(format!(
                    "basename() expects 1 argument (path), got {}",
                    arg_values.len()
                )));
            }

            if let Some(Value::Str(path)) = arg_values.first() {
                Value::Str(Arc::new(builtins::basename(path.as_ref())))
            } else {
                Value::Error("basename requires a string argument (path)".to_string())
            }
        }

        // Pure host-native syntax check: no filesystem access or canonicalization.
        "path_is_absolute" => {
            if arg_values.len() != 1 {
                return Some(Value::Error("path_is_absolute expects one string argument".into()));
            }
            match &arg_values[0] {
                Value::Str(path) => {
                    Value::Bool(!path.contains('\0') && Path::new(path.as_ref()).is_absolute())
                }
                _ => Value::Error("path_is_absolute expects one string argument".into()),
            }
        }

        "path_exists" => {
            if arg_values.len() != 1 {
                return Some(Value::Error(format!(
                    "path_exists() expects 1 argument (path), got {}",
                    arg_values.len()
                )));
            }

            if let Some(Value::Str(path)) = arg_values.first() {
                Value::Bool(builtins::path_exists(path.as_ref()))
            } else {
                Value::Error("path_exists requires a string argument (path)".to_string())
            }
        }

        "path_absolute" => {
            if arg_values.len() != 1 {
                return Some(Value::Error(format!(
                    "path_absolute() expects 1 argument (path), got {}",
                    arg_values.len()
                )));
            }

            if let Some(Value::Str(path)) = arg_values.first() {
                match std::fs::canonicalize(Path::new(path.as_ref())) {
                    Ok(abs_path) => Value::Str(Arc::new(abs_path.to_string_lossy().to_string())),
                    Err(e) => Value::Error(format!(
                        "Cannot get absolute path for '{}': {}",
                        path.as_ref(),
                        e
                    )),
                }
            } else {
                Value::Error("path_absolute requires a string argument (path)".to_string())
            }
        }

        "path_is_dir" => {
            if arg_values.len() != 1 {
                return Some(Value::Error(format!(
                    "path_is_dir() expects 1 argument (path), got {}",
                    arg_values.len()
                )));
            }

            if let Some(Value::Str(path)) = arg_values.first() {
                Value::Bool(Path::new(path.as_ref()).is_dir())
            } else {
                Value::Error("path_is_dir requires a string argument (path)".to_string())
            }
        }

        "path_is_file" => {
            if arg_values.len() != 1 {
                return Some(Value::Error(format!(
                    "path_is_file() expects 1 argument (path), got {}",
                    arg_values.len()
                )));
            }

            if let Some(Value::Str(path)) = arg_values.first() {
                Value::Bool(Path::new(path.as_ref()).is_file())
            } else {
                Value::Error("path_is_file requires a string argument (path)".to_string())
            }
        }

        "path_is_symlink" => {
            if arg_values.len() != 1 {
                return Some(Value::Error(format!(
                    "path_is_symlink() expects 1 argument (path), got {}",
                    arg_values.len()
                )));
            }

            if let Some(Value::Str(path)) = arg_values.first() {
                match fs::symlink_metadata(path.as_ref()) {
                    Ok(metadata) => Value::Bool(metadata.file_type().is_symlink()),
                    Err(e) => Value::Error(format!(
                        "Cannot inspect symlink status for '{}': {}",
                        path.as_ref(),
                        e
                    )),
                }
            } else {
                Value::Error("path_is_symlink requires a string argument (path)".to_string())
            }
        }

        "path_extension" => {
            if arg_values.len() != 1 {
                return Some(Value::Error(format!(
                    "path_extension() expects 1 argument (path), got {}",
                    arg_values.len()
                )));
            }

            if let Some(Value::Str(path)) = arg_values.first() {
                match Path::new(path.as_ref()).extension() {
                    Some(ext) => Value::Str(Arc::new(ext.to_string_lossy().to_string())),
                    None => Value::Str(Arc::new(String::new())),
                }
            } else {
                Value::Error("path_extension requires a string argument (path)".to_string())
            }
        }

        _ => return None,
    };

    Some(result)
}

#[cfg(test)]
mod beneath_tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::thread;

    #[test]
    fn copy_file_rejects_the_same_open_file_before_truncating() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("original");
        let alias = root.path().join("alias");
        let target = root.path().join("target");
        fs::write(&source, b"original").unwrap();
        fs::hard_link(&source, &alias).unwrap();

        for path in [&source, &alias] {
            assert!(copy_regular_file(&source, path).is_err());
            assert_eq!(fs::read(&source).unwrap(), b"original");
        }
        #[cfg(unix)]
        {
            let link = root.path().join("symlink");
            std::os::unix::fs::symlink(&source, &link).unwrap();
            assert!(copy_regular_file(&source, &link).is_err());
            assert_eq!(fs::read(&source).unwrap(), b"original");
        }

        copy_regular_file(&source, &target).unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"original");
        fs::write(&target, b"a longer previous file").unwrap();
        copy_regular_file(&source, &target).unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"original");
        assert!(copy_regular_file(root.path(), &target).is_err());
    }

    #[test]
    fn text_write_has_one_winner_and_explicit_overwrite_still_replaces() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("page.html");
        let name = path.to_str().unwrap();
        let barrier = std::sync::Barrier::new(8);
        let results = thread::scope(|scope| {
            let tasks: Vec<_> = (0..8)
                .map(|i| {
                    let start = &barrier;
                    scope.spawn(move || {
                        start.wait();
                        write_text_file(name, &i.to_string(), false)
                    })
                })
                .collect();
            tasks.into_iter().map(|task| task.join().unwrap()).collect::<Vec<_>>()
        });
        assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1);
        let winner = results.iter().position(Result::is_ok).unwrap();
        assert_eq!(fs::read_to_string(name).unwrap(), winner.to_string());
        assert_eq!(write_text_file(name, "blocked", false), Err(existing_file_error(name)));
        write_text_file(name, "replacement", true).unwrap();
        assert_eq!(fs::read_to_string(name).unwrap(), "replacement");
    }

    #[cfg(unix)]
    #[test]
    fn text_write_does_not_follow_a_dangling_destination() {
        let directory = tempfile::tempdir().unwrap();
        let target = directory.path().join("target");
        let path = directory.path().join("page.html");
        std::os::unix::fs::symlink(&target, &path).unwrap();
        let name = path.to_str().unwrap();
        assert_eq!(write_text_file(name, "blocked", false), Err(existing_file_error(name)));
        assert!(!target.exists());
    }

    #[cfg(all(unix, feature = "runtime-archive"))]
    #[test]
    fn zip_create_rejects_nonregular_output_without_blocking() {
        let root = tempfile::tempdir().unwrap();
        let fifo = root.path().join("fifo");
        nix::unistd::mkfifo(&fifo, nix::sys::stat::Mode::S_IRUSR).unwrap();

        let mut interp = Interpreter::new();
        let args = [Value::Str(Arc::new(fifo.to_str().unwrap().to_string()))];
        assert!(matches!(
            handle(&mut interp, "zip_create", &args),
            Some(Value::ErrorObject { .. })
        ));
    }

    #[cfg(feature = "runtime-archive")]
    #[test]
    fn zip_add_streams_regular_files_and_rejects_output_aliases() {
        let root = tempfile::tempdir().unwrap();
        let output = root.path().join("out.zip");
        let source = root.path().join("payload");
        let alias = root.path().join("alias");
        let bytes = vec![b'x'; 1024 * 1024 + 1];
        fs::write(&source, &bytes).unwrap();
        let mut writer = ZipWriter::new(File::create(&output).unwrap());
        let identity = zip_archive_identity(output.to_str().unwrap()).unwrap();
        fs::hard_link(&output, &alias).unwrap();
        assert!(zip_add_regular_file(&mut writer, &alias, "alias", &identity).is_err());
        assert!(zip_add_regular_file(&mut writer, root.path(), "directory", &identity).is_err());
        zip_add_regular_file(&mut writer, &source, "payload", &identity).unwrap();
        writer.finish().unwrap();
        let mut archive = ZipArchive::new(File::open(&output).unwrap()).unwrap();
        assert_eq!(archive.len(), 1);
        let mut data = Vec::new();
        archive.by_name("payload").unwrap().read_to_end(&mut data).unwrap();
        assert_eq!(data, bytes);
    }

    #[cfg(all(unix, feature = "runtime-archive"))]
    #[test]
    fn zip_add_dir_detects_directory_symlink_cycles() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("input");
        fs::create_dir(&source).unwrap();
        std::os::unix::fs::symlink(&source, source.join("loop")).unwrap();
        let output = root.path().join("out.zip");
        let mut writer = ZipWriter::new(File::create(&output).unwrap());
        let identity = zip_archive_identity(output.to_str().unwrap()).unwrap();
        let error = zip_add_dir_recursive(&mut writer, &source, "", &identity, &mut Vec::new())
            .unwrap_err();
        assert!(error.contains("directory cycle"), "{error}");
    }

    #[test]
    fn whole_file_readers_check_the_regular_file_and_byte_limit() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("sample.txt");
        let path_text = path.to_str().unwrap();
        fs::write(&path, vec![b'a'; runtime_limits::MAX_FILE_IO_BYTES]).unwrap();
        assert_eq!(read_file_text(path_text).unwrap().len(), runtime_limits::MAX_FILE_IO_BYTES);
        assert!(read_file_bytes(directory.path().to_str().unwrap()).is_err());

        fs::OpenOptions::new()
            .write(true)
            .open(&path)
            .unwrap()
            .set_len(runtime_limits::MAX_FILE_IO_BYTES as u64 + 1)
            .unwrap();
        let input = Value::Str(Arc::new(path_text.to_string()));
        let mut interpreter = Interpreter::new();
        for name in
            ["read_file", "read_file_sync", "read_file_lossy", "read_binary_file", "read_lines"]
        {
            let result = handle(&mut interpreter, name, std::slice::from_ref(&input));
            assert!(
                matches!(result, Some(Value::Error(message)) if message.contains("maximum read size")),
                "{name}"
            );
        }
        let Some(Value::Promise { receiver, .. }) =
            handle(&mut interpreter, "read_file_async", &[input])
        else {
            panic!("expected an async read promise");
        };
        let error = AsyncRuntime::block_on(receiver.lock().unwrap().clone()).unwrap().unwrap_err();
        assert!(error.contains("maximum read size"));
    }

    #[cfg(unix)]
    #[test]
    fn directory_sync_confines_paths_and_reports_failure() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().to_str().unwrap();
        fs::create_dir(root.path().join("nested")).unwrap();
        fs::write(root.path().join("file"), b"data").unwrap();
        sync_directory_beneath(path, ".").unwrap();
        sync_directory_beneath(path, "nested").unwrap();
        for relative in ["", "..", "nested/..", "/", "file", "missing"] {
            assert!(sync_directory_beneath(path, relative).is_err(), "{relative}");
        }
        std::os::unix::fs::symlink("nested", root.path().join("link")).unwrap();
        assert!(sync_directory_beneath(path, "link").is_err());
        let failure =
            sync_directory_with(path, ".", |_| Err(std::io::Error::other("injected sync failure")))
                .unwrap_err();
        assert!(failure.contains("durability_unconfirmed"));
        assert_eq!(fs::read(root.path().join("file")).unwrap(), b"data");
    }

    #[test]
    fn digest_beneath_streams_large_files_and_enforces_exact_limit() {
        use sha2::{Digest, Sha256};
        let root = tempfile::tempdir().unwrap();
        let data = vec![0x61; 9 * 1024 * 1024];
        fs::write(root.path().join("large.bin"), &data).unwrap();
        let path = root.path().to_str().unwrap();
        let result = digest_file_beneath(path, "large.bin", data.len()).unwrap();
        let Value::Dict(result) = result else { panic!("digest must be a dictionary") };
        assert!(matches!(result.get("bytes"), Some(Value::Int(n)) if *n == data.len() as i64));
        assert!(
            matches!(result.get("sha256"), Some(Value::Str(hash)) if hash.as_str() == format!("{:x}", Sha256::digest(&data)))
        );
        assert!(digest_file_beneath(path, "large.bin", data.len() - 1)
            .unwrap_err()
            .contains("size_limit_exceeded"));
        assert!(digest_file_beneath(path, "large.bin", 0).is_err());
        assert!(digest_file_beneath(path, "large.bin", 67_108_865).is_err());
        fs::write(root.path().join("empty"), "").unwrap();
        assert!(digest_file_beneath(path, "empty", 1).is_ok());
        assert!(digest_file_beneath(path, "../outside", 100).is_err());
        fs::create_dir(root.path().join("directory")).unwrap();
        assert!(digest_file_beneath(path, "directory", 100).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn digest_beneath_rejects_links_and_fifo() {
        use std::os::unix::fs::symlink;
        let root = tempfile::tempdir().unwrap();
        fs::write(root.path().join("target"), "private").unwrap();
        symlink("target", root.path().join("alias")).unwrap();
        let path = root.path().to_str().unwrap();
        assert!(digest_file_beneath(path, "alias", 100).is_err());
        let status =
            std::process::Command::new("mkfifo").arg(root.path().join("pipe")).status().unwrap();
        assert!(status.success());
        assert!(digest_file_beneath(path, "pipe", 100).is_err());
    }

    #[test]
    fn list_beneath_pages_stems_with_bounded_memory_and_scan() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir(root.path().join("records")).unwrap();
        for name in ["review-a-b.json", "review-a.json", "review-z.json", "ignored.txt"] {
            fs::write(root.path().join("records").join(name), "{}").unwrap();
        }
        let root = root.path().to_str().unwrap();
        let first = list_dir_beneath_page(root, "records", "", ".json", 1, 4).unwrap();
        assert_eq!(first.names, ["review-a.json"]);
        assert_eq!(first.next_cursor, "review-a");
        assert!(first.truncated);
        assert_eq!(first.scanned, 4);
        let second =
            list_dir_beneath_page(root, "records", &first.next_cursor, ".json", 2, 4).unwrap();
        assert_eq!(second.names, ["review-a-b.json", "review-z.json"]);
        assert!(!second.truncated);
        assert!(list_dir_beneath_page(root, "records", "", ".json", 1, 3)
            .unwrap_err()
            .contains("scan_limit"));
        for relative in ["../escape", "/absolute", "records/../records", "records//child", ""] {
            assert!(list_dir_beneath_page(root, relative, "", "", 1, 100).is_err());
        }
        for (limit, scan) in [(0, 1), (1001, 1), (1, 0), (1, 100001)] {
            assert!(list_dir_beneath_page(root, "records", "", "", limit, scan).is_err());
        }
        assert!(list_dir_beneath_page(root, "records", "../bad", "", 1, 100).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn list_beneath_rejects_symlinks_and_ancestor_swaps() {
        use std::os::unix::fs::symlink;
        let root = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        fs::write(outside.path().join("secret.json"), "outside").unwrap();
        symlink(outside.path(), root.path().join("linked")).unwrap();
        symlink(root.path().join("missing"), root.path().join("dangling")).unwrap();
        for relative in ["linked", "dangling"] {
            assert!(list_dir_beneath_page(
                root.path().to_str().unwrap(),
                relative,
                "",
                ".json",
                10,
                100
            )
            .is_err());
        }
        fs::create_dir(root.path().join("live")).unwrap();
        fs::write(root.path().join("live/inside.json"), "inside").unwrap();
        let running = Arc::new(AtomicBool::new(true));
        let flag = running.clone();
        let root_path = root.path().to_path_buf();
        let outside_path = outside.path().to_path_buf();
        let mover = thread::spawn(move || {
            while flag.load(Ordering::Relaxed) {
                if fs::rename(root_path.join("live"), root_path.join("parked")).is_ok() {
                    let _ = symlink(&outside_path, root_path.join("live"));
                    let _ = fs::remove_file(root_path.join("live"));
                    let _ = fs::rename(root_path.join("parked"), root_path.join("live"));
                }
            }
        });
        for _ in 0..500 {
            if let Ok(page) =
                list_dir_beneath_page(root.path().to_str().unwrap(), "live", "", ".json", 10, 100)
            {
                assert!(!page.names.iter().any(|name| name == "secret.json"));
            }
        }
        running.store(false, Ordering::Relaxed);
        mover.join().unwrap();
    }

    #[test]
    fn directory_pages_are_ordered_filtered_and_bounded() {
        let root = tempfile::tempdir().unwrap();
        for i in (0..2000).rev() {
            fs::write(root.path().join(format!("item-{i:04}.json")), "").unwrap();
        }
        fs::write(root.path().join("ignored.txt"), "").unwrap();
        let mut cursor = String::new();
        let mut all = Vec::new();
        loop {
            let Value::Dict(page) =
                directory_page(root.path().to_str().unwrap(), &cursor, 137, ".json").unwrap()
            else {
                panic!()
            };
            assert!(matches!(page.get("buffered_entries"), Some(Value::Int(n)) if *n <= 138));
            assert!(matches!(page.get("examined_entries"), Some(Value::Int(2001))));
            let Value::Array(entries) = &page["entries"] else { panic!() };
            for entry in entries.iter() {
                let Value::Str(name) = entry else { panic!() };
                all.push(name.to_string());
            }
            let Value::Str(next) = &page["next_after"] else { panic!() };
            cursor = next.to_string();
            if matches!(page.get("truncated"), Some(Value::Bool(false))) {
                break;
            }
        }
        assert_eq!(all, (0..2000).map(|i| format!("item-{i:04}.json")).collect::<Vec<_>>());
        for limit in [0, -1, 10001] {
            assert!(directory_page(root.path().to_str().unwrap(), "", limit, "").is_err());
        }
        assert!(directory_page(root.path().join("missing").to_str().unwrap(), "", 1, "").is_err());
        let Value::Dict(empty) =
            directory_page(root.path().to_str().unwrap(), "zzz", 1, "").unwrap()
        else {
            panic!()
        };
        assert!(matches!(&empty["entries"], Value::Array(v) if v.is_empty()));
        assert!(matches!(&empty["next_after"], Value::Str(v) if v.as_str() == "zzz"));
    }

    #[test]
    fn write_beneath_creates_parents_overwrites_and_cleans_failures() {
        let root = tempfile::tempdir().unwrap();
        let root_str = root.path().to_str().unwrap();
        write_file_atomic_beneath(root_str, "nested/é.txt", b"one", false).unwrap();
        assert!(write_file_atomic_beneath(root_str, "nested/é.txt", b"two", false).is_err());
        assert_eq!(fs::read(root.path().join("nested/é.txt")).unwrap(), b"one");
        write_file_atomic_beneath(root_str, "nested/é.txt", b"two", true).unwrap();
        assert_eq!(fs::read(root.path().join("nested/é.txt")).unwrap(), b"two");
        assert_eq!(fs::read_dir(root.path().join("nested")).unwrap().count(), 1);
        for path in ["", "../escape", "/absolute", "a/../b", "a//b", "a/", "a/./b", "a\0b"] {
            assert!(write_file_atomic_beneath(root_str, path, b"bad", true).is_err(), "{path:?}");
        }
        assert!(write_file_atomic_beneath(root_str, "nested", b"bad", true).is_err());
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
    }

    #[test]
    fn write_beneath_concurrent_no_replace_has_one_winner() {
        let root = tempfile::tempdir().unwrap();
        let barrier = Arc::new(std::sync::Barrier::new(2));
        let workers: Vec<_> = (0..2)
            .map(|i| {
                let root = root.path().to_owned();
                let barrier = barrier.clone();
                thread::spawn(move || {
                    write_beneath_with_hook(
                        root.to_str().unwrap(),
                        "result",
                        &[i],
                        false,
                        |stage| {
                            if stage == "before_publish" {
                                barrier.wait();
                            }
                        },
                    )
                })
            })
            .collect();
        let results: Vec<_> = workers.into_iter().map(|w| w.join().unwrap()).collect();
        assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1);
        assert_eq!(fs::read(root.path().join("result")).unwrap().len(), 1);
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
    }

    #[cfg(any(unix, windows))]
    #[test]
    fn write_beneath_ancestor_swaps_do_not_redirect_creation_or_publication() {
        #[cfg(unix)]
        use std::os::unix::fs::symlink;
        #[cfg(windows)]
        fn symlink(source: &Path, destination: std::path::PathBuf) -> std::io::Result<()> {
            let output = Command::new("cmd")
                .args(["/C", "mklink", "/J"])
                // cmd's mklink treats forward slashes as switches, unlike the
                // filesystem APIs. Rebuild components using native separators.
                .arg(destination.components().collect::<std::path::PathBuf>())
                .arg(source.components().collect::<std::path::PathBuf>())
                .output()?;
            if output.status.success() {
                Ok(())
            } else {
                Err(std::io::Error::other(String::from_utf8_lossy(&output.stderr).into_owned()))
            }
        }
        for stage in ["parent_opened", "before_publish"] {
            for ancestor in ["parent", "parent/child"] {
                let root = tempfile::tempdir().unwrap();
                let outside = tempfile::tempdir().unwrap();
                fs::create_dir(outside.path().join("child")).unwrap();
                fs::write(outside.path().join("result"), b"sentinel").unwrap();
                fs::write(outside.path().join("child/result"), b"sentinel").unwrap();
                // The hook runs synchronously at the exact vulnerable boundary;
                // there is no scheduling-dependent sleep or probabilistic race.
                let mut attempted = false;
                let mut moved = false;
                write_beneath_with_hook(
                    root.path().to_str().unwrap(),
                    "parent/child/result",
                    b"inside",
                    true,
                    |point| {
                        if point == stage {
                            attempted = true;
                            match fs::rename(root.path().join(ancestor), root.path().join("held")) {
                                Ok(()) => {
                                    symlink(outside.path(), root.path().join(ancestor)).unwrap();
                                    moved = true;
                                }
                                // NT forbids renaming directories containing open
                                // handles (FILE_RENAME_INFORMATION, rename rules).
                                // This is kernel prevention of the attempted attack;
                                // still require successful confined output below.
                                #[cfg(windows)]
                                Err(error) if error.raw_os_error() == Some(5) => (),
                                Err(error) => panic!("ancestor mutation failed: {error}"),
                            }
                        }
                    },
                )
                .unwrap();
                assert!(attempted, "mutation hook must execute");
                assert_eq!(fs::read(outside.path().join("result")).unwrap(), b"sentinel");
                assert_eq!(fs::read(outside.path().join("child/result")).unwrap(), b"sentinel");
                let held = if !moved {
                    "parent/child/result"
                } else if ancestor == "parent" {
                    "held/child/result"
                } else {
                    "held/result"
                };
                assert_eq!(fs::read(root.path().join(held)).unwrap(), b"inside");
            }
        }
    }

    #[cfg(unix)]
    #[test]
    fn write_beneath_rejects_symlinks_and_preserves_outside_targets() {
        use std::os::unix::fs::symlink;
        let root = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        fs::write(outside.path().join("sentinel"), b"original").unwrap();
        symlink(outside.path(), root.path().join("link")).unwrap();
        symlink(outside.path().join("sentinel"), root.path().join("final")).unwrap();
        symlink(outside.path().join("missing"), root.path().join("dangling")).unwrap();
        for path in ["link/sentinel", "final", "dangling"] {
            assert!(write_file_atomic_beneath(root.path().to_str().unwrap(), path, b"bad", true)
                .is_err());
        }
        assert_eq!(fs::read(outside.path().join("sentinel")).unwrap(), b"original");
        assert!(!outside.path().join("missing").exists());
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 3);
    }

    fn fixture_root(label: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!("kujo_beneath_{}_{}", label, Uuid::new_v4()));
        fs::create_dir_all(&path).expect("fixture root");
        path
    }

    #[test]
    fn read_file_beneath_reads_text_and_binary_with_exact_bounds() {
        let root = fixture_root("valid");
        fs::create_dir(root.join("nested")).unwrap();
        fs::write(root.join("nested/note.txt"), b"hello").unwrap();
        assert_eq!(
            read_file_beneath_bytes(root.to_str().unwrap(), "nested/note.txt", 5).unwrap(),
            b"hello"
        );
        let error =
            read_file_beneath_bytes(root.to_str().unwrap(), "nested/note.txt", 4).unwrap_err();
        assert!(error.contains("[size_limit_exceeded]"));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn read_file_beneath_rejects_lexical_escape_and_non_files() {
        let root = fixture_root("lexical");
        fs::create_dir(root.join("nested")).unwrap();
        for path in ["", ".", "..", "../outside", "nested/../outside"] {
            let error = read_file_beneath_bytes(root.to_str().unwrap(), path, 16).unwrap_err();
            assert!(error.contains("[invalid_relative_path]"), "{path}: {error}");
        }
        let absolute = root.join("nested");
        let error = read_file_beneath_bytes(root.to_str().unwrap(), absolute.to_str().unwrap(), 16)
            .unwrap_err();
        assert!(error.contains("[invalid_relative_path]"));
        let error = read_file_beneath_bytes(root.to_str().unwrap(), "nested", 16).unwrap_err();
        assert!(
            error.contains("[target_not_regular_file]")
                || cfg!(windows) && error.contains("[target_open_failed]"),
            "directory target must fail closed: {error}"
        );
        let _ = fs::remove_dir_all(root);
    }

    #[cfg(unix)]
    #[test]
    fn read_file_beneath_rejects_final_and_intermediate_symlinks() {
        use std::os::unix::fs::symlink;

        let root = fixture_root("symlink");
        let outside = fixture_root("outside");
        fs::create_dir(root.join("safe")).unwrap();
        fs::write(root.join("safe/note.txt"), b"safe").unwrap();
        fs::write(outside.join("secret.txt"), b"outside").unwrap();
        symlink(outside.join("secret.txt"), root.join("final-link")).unwrap();
        symlink(&outside, root.join("dir-link")).unwrap();

        let final_error =
            read_file_beneath_bytes(root.to_str().unwrap(), "final-link", 64).unwrap_err();
        assert!(final_error.contains("[target_open_failed]"));
        let intermediate_error =
            read_file_beneath_bytes(root.to_str().unwrap(), "dir-link/secret.txt", 64).unwrap_err();
        assert!(intermediate_error.contains("[component_rejected]"));
        let _ = fs::remove_dir_all(root);
        let _ = fs::remove_dir_all(outside);
    }

    #[cfg(unix)]
    #[test]
    fn read_file_beneath_rejects_fifo_without_blocking() {
        use nix::sys::stat::Mode;

        let root = fixture_root("fifo");
        let fifo = root.join("pipe");
        nix::unistd::mkfifo(&fifo, Mode::S_IRUSR | Mode::S_IWUSR).unwrap();
        let error = read_file_beneath_bytes(root.to_str().unwrap(), "pipe", 64).unwrap_err();
        assert!(error.contains("[target_not_regular_file]"), "{error}");
        let prefix_error =
            read_binary_prefix_beneath_bytes(root.to_str().unwrap(), "pipe", 64).unwrap_err();
        assert!(prefix_error.contains("[target_not_regular_file]"), "{prefix_error}");
        let _ = fs::remove_file(fifo);
        let _ = fs::remove_dir_all(root);
    }

    #[cfg(unix)]
    #[test]
    fn read_file_beneath_race_never_reads_outside_root() {
        use std::os::unix::fs::symlink;

        let root = fixture_root("race");
        let outside = fixture_root("race_outside");
        let live = root.join("live");
        fs::create_dir(&live).unwrap();
        fs::write(live.join("note.txt"), b"safe").unwrap();
        fs::write(outside.join("note.txt"), b"outside").unwrap();
        let stop = std::sync::Arc::new(AtomicBool::new(false));
        let stop_attacker = stop.clone();
        let root_attacker = root.clone();
        let outside_attacker = outside.clone();
        let attacker = thread::spawn(move || {
            while !stop_attacker.load(Ordering::Relaxed) {
                if fs::rename(root_attacker.join("live"), root_attacker.join("parked")).is_ok() {
                    let _ = symlink(&outside_attacker, root_attacker.join("live"));
                    let _ = fs::remove_file(root_attacker.join("live"));
                    let _ = fs::rename(root_attacker.join("parked"), root_attacker.join("live"));
                }
            }
        });
        for _ in 0..2_000 {
            if let Ok(bytes) = read_file_beneath_bytes(root.to_str().unwrap(), "live/note.txt", 64)
            {
                assert_eq!(bytes, b"safe", "capability traversal escaped trusted root");
            }
        }
        stop.store(true, Ordering::Relaxed);
        attacker.join().unwrap();
        let _ = fs::remove_file(&live);
        let _ = fs::remove_dir_all(root);
        let _ = fs::remove_dir_all(outside);
    }

    #[test]
    fn read_binary_prefix_beneath_bounds_large_regular_files() {
        let root = fixture_root("prefix_large");
        let mut file = File::create(root.join("large.py")).unwrap();
        file.write_all(b"import pathlib\n").unwrap();
        file.set_len(64 * 1024 * 1024).unwrap();
        assert_eq!(
            read_binary_prefix_beneath_bytes(root.to_str().unwrap(), "large.py", 14).unwrap(),
            b"import pathlib"
        );
        assert!(read_binary_prefix_beneath_bytes(root.to_str().unwrap(), "large.py", 0)
            .unwrap()
            .is_empty());
        assert_eq!(
            read_binary_prefix_beneath_bytes(
                root.to_str().unwrap(),
                "large.py",
                MAX_FILE_WRITE_BYTES + 1
            )
            .unwrap()
            .len(),
            MAX_FILE_WRITE_BYTES + 1
        );
        assert!(read_binary_prefix_beneath_bytes(root.to_str().unwrap(), "../large.py", 14)
            .unwrap_err()
            .contains("[invalid_relative_path]"));
        let _ = fs::remove_dir_all(root);
    }

    #[cfg(unix)]
    #[test]
    fn read_binary_prefix_beneath_follows_inside_aliases_not_outside_aliases() {
        use std::os::unix::fs::symlink;
        let root = fixture_root("prefix_alias");
        let outside = fixture_root("prefix_outside");
        fs::create_dir(root.join("safe")).unwrap();
        fs::create_dir(root.join("nested")).unwrap();
        fs::write(root.join("safe/note.txt"), b"safe").unwrap();
        fs::write(outside.join("note.txt"), b"secret").unwrap();
        symlink("safe", root.join("inside-dir")).unwrap();
        symlink("../safe", root.join("nested/inside-parent")).unwrap();
        symlink("safe/note.txt", root.join("inside-file")).unwrap();
        symlink(&outside, root.join("outside-dir")).unwrap();
        symlink(outside.join("note.txt"), root.join("outside-file")).unwrap();
        for path in ["inside-dir/note.txt", "inside-file", "nested/inside-parent/note.txt"] {
            assert_eq!(
                read_binary_prefix_beneath_bytes(root.to_str().unwrap(), path, 64).unwrap(),
                b"safe"
            );
        }
        for path in ["outside-dir/note.txt", "outside-file"] {
            assert!(read_binary_prefix_beneath_bytes(root.to_str().unwrap(), path, 64).is_err());
        }
        let _ = fs::remove_dir_all(root);
        let _ = fs::remove_dir_all(outside);
    }

    #[cfg(unix)]
    #[test]
    fn read_binary_prefix_beneath_race_does_not_escape() {
        use std::os::unix::fs::symlink;
        let root = fixture_root("prefix_race");
        let outside = fixture_root("prefix_race_outside");
        fs::create_dir(root.join("live")).unwrap();
        fs::write(root.join("live/note.txt"), b"safe").unwrap();
        fs::write(outside.join("note.txt"), b"secret").unwrap();
        let stop = std::sync::Arc::new(AtomicBool::new(false));
        let signal = stop.clone();
        let mutable_root = root.clone();
        let mutable_outside = outside.clone();
        let attacker = thread::spawn(move || {
            while !signal.load(Ordering::Relaxed) {
                if fs::rename(mutable_root.join("live"), mutable_root.join("parked")).is_ok() {
                    let _ = symlink(&mutable_outside, mutable_root.join("live"));
                    let _ = fs::remove_file(mutable_root.join("live"));
                    let _ = fs::rename(mutable_root.join("parked"), mutable_root.join("live"));
                }
            }
        });
        for _ in 0..2_000 {
            if let Ok(bytes) =
                read_binary_prefix_beneath_bytes(root.to_str().unwrap(), "live/note.txt", 64)
            {
                assert_eq!(bytes, b"safe", "rooted read escaped during symlink swap");
            }
        }
        stop.store(true, Ordering::Relaxed);
        attacker.join().unwrap();
        let _ = fs::remove_file(root.join("live"));
        let _ = fs::remove_dir_all(root);
        let _ = fs::remove_dir_all(outside);
    }

    #[cfg(windows)]
    #[test]
    fn read_file_beneath_rejects_windows_directory_reparse_points() {
        let root = fixture_root("windows_reparse");
        let outside = fixture_root("windows_reparse_outside");
        fs::write(outside.join("secret.txt"), b"outside").unwrap();
        let link = root.join("dir-link");
        let output = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&link)
            .arg(&outside)
            .output()
            .expect("cmd should create a junction fixture");
        assert!(
            output.status.success(),
            "junction fixture failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );

        let error =
            read_file_beneath_bytes(root.to_str().unwrap(), "dir-link/secret.txt", 64).unwrap_err();
        assert!(error.contains("[component_rejected]"), "{error}");
        assert!(list_dir_beneath_page(root.to_str().unwrap(), "dir-link", "", "", 10, 100)
            .unwrap_err()
            .contains("[component_rejected]"));
        let write_error = write_file_atomic_beneath(
            root.to_str().unwrap(),
            "dir-link/secret.txt",
            b"changed",
            true,
        )
        .unwrap_err();
        assert!(write_error.contains("[component_rejected]"), "{write_error}");
        assert_eq!(fs::read(outside.join("secret.txt")).unwrap(), b"outside");
        let _ = fs::remove_dir(&link);
        let _ = fs::remove_dir_all(root);
        let _ = fs::remove_dir_all(outside);
    }

    #[cfg(windows)]
    #[test]
    fn read_binary_prefix_beneath_confines_windows_junctions() {
        let root = fixture_root("prefix_windows_reparse");
        let outside = fixture_root("prefix_windows_outside");
        fs::create_dir(root.join("safe")).unwrap();
        fs::write(root.join("safe/note.txt"), b"safe").unwrap();
        fs::write(outside.join("note.txt"), b"secret").unwrap();
        for (name, target) in [("inside", root.join("safe")), ("outside", outside.clone())] {
            let output = std::process::Command::new("cmd")
                .args(["/C", "mklink", "/J"])
                .arg(root.join(name))
                .arg(target)
                .output()
                .expect("cmd junction fixture");
            assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        }
        // The Windows capability resolver rejects junction traversal, even
        // when the junction happens to point inside the root. A caller such as
        // Scout can canonicalize a known in-root alias and pass its rooted
        // target-relative path, while the actual read remains descriptor-bound.
        let canonical_root = fs::canonicalize(&root).unwrap();
        let canonical_inside = fs::canonicalize(root.join("inside/note.txt")).unwrap();
        let inside_relative = canonical_inside.strip_prefix(canonical_root).unwrap();
        assert_eq!(
            read_binary_prefix_beneath_bytes(
                root.to_str().unwrap(),
                inside_relative.to_str().unwrap(),
                64
            )
            .unwrap(),
            b"safe"
        );
        assert!(read_binary_prefix_beneath_bytes(root.to_str().unwrap(), "inside/note.txt", 64)
            .is_err());
        assert!(read_binary_prefix_beneath_bytes(root.to_str().unwrap(), "outside/note.txt", 64)
            .is_err());
        let _ = fs::remove_dir(root.join("inside"));
        let _ = fs::remove_dir(root.join("outside"));
        let _ = fs::remove_dir_all(root);
        let _ = fs::remove_dir_all(outside);
    }
    #[test]
    fn copy_beneath_streams_exact_bytes_and_never_replaces() {
        let root = fixture_root("copy_bounds");
        let anchor = root.to_str().unwrap();
        let bytes = vec![0x9f; 131073];
        fs::write(root.join("source"), &bytes).unwrap();
        fs::write(root.join("empty"), []).unwrap();
        let receipt =
            copy_file_beneath_stream(anchor, "source", anchor, "nested/copy", bytes.len() as u64)
                .unwrap();
        assert_eq!(receipt, (format!("{:x}", Sha256::digest(&bytes)), bytes.len() as u64));
        assert_eq!(fs::read(root.join("nested/copy")).unwrap(), bytes);
        assert!(copy_file_beneath_stream(anchor, "empty", anchor, "nested/copy", 1).is_err());
        assert_eq!(fs::read(root.join("nested/copy")).unwrap(), bytes);
        assert_eq!(
            copy_file_beneath_stream(anchor, "empty", anchor, "empty-copy", 1).unwrap().1,
            0
        );
        for maximum in [0, 131072, 4294967297] {
            assert!(
                copy_file_beneath_stream(anchor, "source", anchor, "rejected", maximum).is_err()
            );
            assert!(!root.join("rejected").exists());
        }
        for path in ["../source", "/source", "nested/../source", "nested", ""] {
            assert!(copy_file_beneath_stream(anchor, path, anchor, "rejected", 200000).is_err());
        }
        // Simulate growth after metadata was inspected. The partial temporary
        // must be discarded, and no visible destination may be published.
        let result = write_stream_beneath_with_hook(
            anchor,
            "failed",
            false,
            |_| {},
            |file| {
                copy_bounded_reader(&mut std::io::Cursor::new(vec![7; 65537]), file, 65536)
                    .map(|_| ())
            },
        );
        assert!(result.unwrap_err().contains("size_limit_exceeded"));
        assert!(!root.join("failed").exists());
        assert!(!fs::read_dir(&root).unwrap().any(|e| e
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".kujo-beneath-")));
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn copy_beneath_rejects_source_and_destination_links() {
        use std::os::unix::fs::symlink;
        let root = fixture_root("copy_links");
        let outside = fixture_root("copy_outside");
        let anchor = root.to_str().unwrap();
        fs::write(root.join("source"), b"safe").unwrap();
        fs::write(outside.join("sentinel"), b"outside").unwrap();
        symlink(&outside, root.join("alias")).unwrap();
        symlink(outside.join("sentinel"), root.join("link")).unwrap();
        symlink(outside.join("missing"), root.join("dangling")).unwrap();
        for path in ["alias/sentinel", "link", "dangling"] {
            assert!(copy_file_beneath_stream(anchor, path, anchor, "copy", 32).is_err());
            assert!(copy_file_beneath_stream(anchor, "source", anchor, path, 32).is_err());
        }
        assert!(!root.join("copy").exists());
        assert_eq!(fs::read(outside.join("sentinel")).unwrap(), b"outside");
        assert!(!outside.join("missing").exists());
        fs::remove_dir_all(root).unwrap();
        fs::remove_dir_all(outside).unwrap();
    }

    #[test]
    fn sha256_beneath_bounds_and_streaming() {
        let root = fixture_root("digest_bounds");
        fs::write(root.join("binary"), [0, 255, 1, 2]).unwrap();
        fs::write(root.join("empty"), []).unwrap();
        let (digest, bytes) =
            sha256_file_beneath_digest(root.to_str().unwrap(), "binary", 4).unwrap();
        assert_eq!(digest, format!("{:x}", Sha256::digest([0, 255, 1, 2])));
        assert_eq!(bytes, 4);
        assert_eq!(sha256_file_beneath_digest(root.to_str().unwrap(), "empty", 1).unwrap().1, 0);
        assert!(sha256_file_beneath_digest(root.to_str().unwrap(), "binary", 3)
            .unwrap_err()
            .contains("size_limit_exceeded"));
        for maximum in [0, MAX_CONFINED_DIGEST_BYTES + 1] {
            assert!(sha256_file_beneath_digest(root.to_str().unwrap(), "binary", maximum).is_err());
        }
        assert!(sha256_file_beneath_digest(
            root.to_str().unwrap(),
            "binary",
            MAX_CONFINED_DIGEST_BYTES
        )
        .is_ok());
        for path in ["", ".", "..", "../binary", "/binary", "a/../binary", "a//binary", "binary/"] {
            assert!(
                sha256_file_beneath_digest(root.to_str().unwrap(), path, 10).is_err(),
                "{path}"
            );
        }
        fs::create_dir(root.join("directory")).unwrap();
        assert!(sha256_file_beneath_digest(root.to_str().unwrap(), "directory", 10).is_err());
        // Enforce observed bytes independently of the earlier file metadata check.
        let mut growing = std::io::Cursor::new(vec![7; 65537]);
        assert!(sha256_bounded_reader(&mut growing, 65536)
            .unwrap_err()
            .contains("size_limit_exceeded"));
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn sha256_beneath_rejects_links_and_keeps_open_handle_after_rename() {
        use std::os::unix::fs::symlink;
        let root = fixture_root("digest_links");
        let outside = fixture_root("digest_outside");
        fs::create_dir(root.join("nested")).unwrap();
        fs::write(root.join("nested/file"), b"safe").unwrap();
        fs::write(outside.join("file"), b"outside").unwrap();
        symlink(outside.join("file"), root.join("link")).unwrap();
        symlink(&outside, root.join("dir-link")).unwrap();
        symlink(outside.join("absent"), root.join("dangling")).unwrap();
        for path in ["link", "dir-link/file", "dangling"] {
            assert!(sha256_file_beneath_digest(root.to_str().unwrap(), path, 32).is_err());
        }
        let mut file = open_regular_beneath(root.to_str().unwrap(), "nested/file", 32).unwrap();
        fs::rename(root.join("nested"), root.join("held")).unwrap();
        symlink(&outside, root.join("nested")).unwrap();
        assert_eq!(
            sha256_bounded_reader(&mut file, 32).unwrap().0,
            format!("{:x}", Sha256::digest(b"safe"))
        );
        assert!(sha256_file_beneath_digest(root.to_str().unwrap(), "nested/file", 32).is_err());
        fs::remove_dir_all(root).unwrap();
        fs::remove_dir_all(outside).unwrap();
    }
}
