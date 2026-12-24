//! Opt-in local cache for trusted source execution. The directory must be
//! dedicated to Kujo. A digest detects corruption, not malicious same-user code.
mod codec;
mod verify;

use crate::bytecode::BytecodeChunk;
use rustix::fs::{self, AtFlags, FlockOperation, Mode, OFlags};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{Read, Write};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

const HEADER: &[u8; 8] = b"KUJOBC01";
const SLOTS: u8 = 64;
const LIMIT: usize = codec::MAX_BYTES + 72;

pub(super) struct Cache {
    dir: File,
    key: [u8; 32],
    slot: String,
}

impl Cache {
    pub(super) fn open(file: &Path, code: &str) -> Option<Self> {
        let root = PathBuf::from(std::env::var_os("KUJO_BYTECODE_CACHE")?);
        if !root.is_absolute() {
            return None;
        }
        let dir = File::from(
            fs::open(
                &root,
                OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC | OFlags::NOFOLLOW,
                Mode::empty(),
            )
            .ok()?,
        );
        let meta = dir.metadata().ok()?;
        if meta.uid() != rustix::process::geteuid().as_raw() || meta.mode() & 0o777 != 0o700 {
            return None;
        }
        let mut hash = Sha256::new();
        for field in [
            HEADER.as_slice(),
            env!("KUJO_CACHE_ABI").as_bytes(),
            file.as_os_str().as_encoded_bytes(),
            file.canonicalize().ok()?.as_os_str().as_encoded_bytes(),
            code.as_bytes(),
        ] {
            hash.update((field.len() as u64).to_le_bytes());
            hash.update(field);
        }
        let key: [u8; 32] = hash.finalize().into();
        // Direct mapping bounds disk usage and makes eviction independent of
        // directory size. A collision is a miss, never a partial key match.
        let slot = format!("kujo-bc-{:02x}.bin", key[0] % SLOTS);
        Some(Self { dir, key, slot })
    }

    pub(super) fn load(&self) -> Option<BytecodeChunk> {
        let file = File::from(
            fs::openat(
                &self.dir,
                self.slot.as_str(),
                OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK,
                Mode::empty(),
            )
            .ok()?,
        );
        let meta = file.metadata().ok()?;
        if !meta.is_file()
            || meta.uid() != rustix::process::geteuid().as_raw()
            || meta.mode() & 0o777 != 0o600
            || meta.nlink() != 1
            || meta.len() > LIMIT as u64
        {
            return None;
        }
        let mut bytes = Vec::with_capacity(meta.len() as usize);
        file.take(LIMIT as u64 + 1).read_to_end(&mut bytes).ok()?;
        if bytes.len() > LIMIT || bytes.get(..8)? != HEADER || bytes.get(8..40)? != self.key {
            return None;
        }
        let body = bytes.get(72..)?;
        if Sha256::digest(body)[..] != bytes[40..72] {
            return None;
        }
        codec::decode(body)
    }

    pub(super) fn store(&self, chunk: &BytecodeChunk) -> Option<()> {
        let bytes = codec::encode(chunk)?;
        // Compiler output is already in memory. Validate before execution on
        // every read, without allocating a second full chunk tree on first fill.
        if !verify::valid(chunk, None) {
            return None;
        }
        fs::flock(&self.dir, FlockOperation::NonBlockingLockExclusive).ok()?;
        // Only writers holding the directory lock may clean a crashed writer's temp.
        let tmp = "kujo-bc-pending.tmp";
        let _ = fs::unlinkat(&self.dir, tmp, AtFlags::empty());
        let mut file = File::from(
            fs::openat(
                &self.dir,
                tmp,
                OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::CLOEXEC | OFlags::NOFOLLOW,
                Mode::RUSR | Mode::WUSR,
            )
            .ok()?,
        );
        let written = (|| {
            file.write_all(HEADER).ok()?;
            file.write_all(&self.key).ok()?;
            file.write_all(&Sha256::digest(&bytes)).ok()?;
            file.write_all(&bytes).ok()?;
            fs::renameat(&self.dir, tmp, &self.dir, self.slot.as_str()).ok()
        })();
        if written.is_none() {
            let _ = fs::unlinkat(&self.dir, tmp, AtFlags::empty());
        }
        written
    }
}
