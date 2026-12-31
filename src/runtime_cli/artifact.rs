//! Explicit artifacts are executable inputs. The digest catches damage, not forgery.
use super::{
    cache::codec, parse_source, read_kujo_source_for_parse, report_cli_error_and_exit, CliExitCode,
};
use crate::{
    bytecode::{BytecodeChunk, Constant, OpCode},
    compiler::Compiler,
    runtime_limits,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::Path,
};

const MAGIC: &[u8; 8] = b"KUJOBCA1";
pub(super) const MAX_MANIFEST: usize = 2 << 20;
const MAX_MODULES: usize = 64;
type Modules = BTreeMap<String, String>;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    abi: String,
    features: String,
    entry: String,
    debug_maps: String,
    // Modules use Kujo's interpreter loader, so ship their exact text.
    modules: Modules,
}

fn invalid(reason: &str) -> ! {
    report_cli_error_and_exit(format!("Bytecode: {reason}"), CliExitCode::RuntimeError)
}

fn io_error(e: std::io::Error) -> ! {
    report_cli_error_and_exit(format!("Bytecode I/O: {e}"), CliExitCode::IoError)
}

fn check_path(path: &Path) {
    if path.extension().and_then(|e| e.to_str()) != Some("kujobc") {
        report_cli_error_and_exit("Expected a .kujobc file", CliExitCode::UsageError);
    }
}

fn module_name(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

// The compiler emits the module followed by zero, one, or an array of literal names.
fn imports(chunk: &BytecodeChunk, names: &mut BTreeSet<String>) -> Option<()> {
    for (pc, op) in chunk.instructions.iter().enumerate() {
        if let OpCode::CallNative(name, count) = op {
            let width = match (name.as_str(), *count) {
                ("__vm_import_all", 1) | ("__vm_import_symbol", 2) => *count,
                ("__vm_import_symbols", 2) => {
                    let OpCode::MakeArray(n) = chunk.instructions.get(pc.checked_sub(1)?)? else {
                        return None;
                    };
                    n.checked_add(2)?
                }
                _ => return None,
            };
            let OpCode::LoadConst(i) = chunk.instructions.get(pc.checked_sub(width)?)? else {
                return None;
            };
            let Constant::String(module) = chunk.constants.get(*i)? else { return None };
            if !module_name(module) {
                return None;
            }
            names.insert(module.clone());
        }
    }
    for c in &chunk.constants {
        if let Constant::Function(f) = c {
            imports(f, names)?;
        }
    }
    Some(())
}

fn compile(source: &str, name: &str) -> BytecodeChunk {
    Compiler::new().compile(&parse_source(source, name)).unwrap_or_else(|e| invalid(&e))
}

fn bundle(entry: &Path, chunk: &BytecodeChunk) -> Modules {
    let mut pending = BTreeSet::new();
    imports(chunk, &mut pending).unwrap_or_else(|| invalid("unsupported import"));
    let mut modules = Modules::new();
    let mut remaining = MAX_MANIFEST;
    while let Some(name) = pending.pop_first() {
        if modules.contains_key(&name) {
            continue;
        }
        if modules.len() >= MAX_MODULES {
            invalid("too many modules")
        }
        let filename = format!("{name}.kujo");
        let path = entry.with_file_name(&filename);
        if path.is_symlink() {
            invalid("module must be a regular sibling file")
        }
        let source = read_kujo_source_for_parse(&path);
        remaining =
            remaining.checked_sub(source.len()).unwrap_or_else(|| invalid("bundle too large"));
        imports(&compile(&source, &filename), &mut pending)
            .unwrap_or_else(|| invalid("unsupported module import"));
        modules.insert(name, source);
    }
    modules
}

pub(super) fn build(entry: &Path, output: &Path) {
    check_path(output);
    let name = entry
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or_else(|| invalid("expected UTF-8 entry filename"));
    let chunk = compile(&read_kujo_source_for_parse(entry), name);
    let body = codec::encode(&chunk).unwrap_or_else(|| invalid("unsupported bytecode or size"));
    // Require the exact same decoder budgets and verification as the reader.
    codec::decode(&body).unwrap_or_else(|| invalid("unsupported bytecode structure"));
    let manifest = Manifest {
        abi: env!("KUJO_CACHE_ABI").into(),
        features: env!("KUJO_ARTIFACT_FEATURES").into(),
        entry: name.into(),
        debug_maps: "inline".into(),
        modules: bundle(entry, &chunk),
    };
    let json =
        serde_json::to_vec(&manifest).unwrap_or_else(|_| invalid("manifest encoding failed"));
    if json.len() > MAX_MANIFEST {
        invalid("manifest too large")
    }
    let mut payload = (json.len() as u32).to_le_bytes().to_vec();
    payload.extend(json);
    payload.extend(body);
    let mut options = fs::OpenOptions::new();
    options.create_new(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(output).unwrap_or_else(|e| io_error(e));
    file.write_all(MAGIC)
        .and_then(|_| file.write_all(&Sha256::digest(&payload)))
        .and_then(|_| file.write_all(&payload))
        .and_then(|_| file.sync_all())
        .unwrap_or_else(|e| io_error(e));
}

pub(super) fn decode(bytes: &[u8]) -> Option<(BytecodeChunk, Modules)> {
    let payload = bytes.get(40..)?;
    if bytes.get(..8)? != MAGIC || Sha256::digest(payload)[..] != bytes[8..40] {
        return None;
    }
    let n = u32::from_le_bytes(payload.get(..4)?.try_into().ok()?) as usize;
    if n > MAX_MANIFEST {
        return None;
    }
    let (json, body) = payload[4..].split_at_checked(n)?;
    let manifest: Manifest = serde_json::from_slice(json).ok()?;
    if manifest.abi != env!("KUJO_CACHE_ABI")
        || manifest.features != env!("KUJO_ARTIFACT_FEATURES")
        || manifest.debug_maps != "inline"
        || manifest.modules.len() > MAX_MODULES
        || Path::new(&manifest.entry).file_name()?.to_str()? != manifest.entry
        || manifest
            .modules
            .iter()
            .any(|(k, v)| !module_name(k) || v.len() > runtime_limits::DEFAULT_MAX_SOURCE_BYTES)
    {
        return None;
    }
    let chunk = codec::decode(body)?;
    let mut required = BTreeSet::new();
    imports(&chunk, &mut required)?;
    if !required.iter().all(|n| manifest.modules.contains_key(n)) {
        return None;
    }
    Some((chunk, manifest.modules))
}

pub(super) fn load(path: &Path) -> (BytecodeChunk, Modules) {
    check_path(path);
    runtime_limits::read_regular_file_bounded(path, 44 + MAX_MANIFEST + codec::MAX_BYTES)
        .unwrap_or_else(|e| io_error(e))
        .and_then(|bytes| decode(&bytes))
        .unwrap_or_else(|| {
            invalid(
                "invalid, unsupported or incompatible artifact. Rebuild with the matching compiler",
            )
        })
}
