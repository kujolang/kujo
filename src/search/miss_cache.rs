//! Optional Linux cache for repeated queries on trusted local source trees.
//! Only negative results are reusable. Traversal, ignore rules, matching files
//! and diagnostics on changed files always use the ordinary search path.
use super::args::{Action, Config, Output};
use super::RegexEngine;
use rustix::fs::{self, Mode, OFlags};
use sha2::{Digest, Sha256};
use std::fs::{File, Metadata};
use std::io::{Read, Write};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_FILES: usize = 32768;
const WIDTH: usize = 7 * 8;
const LIMIT: usize = 64 + MAX_FILES * WIDTH;
type Stamp = [u64; 7];

pub(super) struct MissCache {
    dir: File,
    key: [u8; 32],
    slot: String,
    uid: u32,
    cutoff: i64,
    known: ahash::AHashSet<Stamp>,
    added: Mutex<Vec<Stamp>>,
}

impl MissCache {
    pub(super) fn open(config: &Config, direct: bool) -> Option<Self> {
        let root = PathBuf::from(std::env::var_os("KUJO_GREP_CACHE")?);
        Self::in_dir(config, direct, &root)
    }

    fn in_dir(config: &Config, direct: bool, root: &Path) -> Option<Self> {
        if !root.is_absolute()
            || !direct
            || config.action != Action::Search
            || config.output != Output::Normal
            || config.search_zip
            || config.patterns.len() != 1
            || config.engine != RegexEngine::Default
            || config.multiline
            || config.passthru
            || config.invert
            || config.stop_on_nonmatch
            || config.max_count.is_some()
            || config.max_bytes.is_some()
            || config.encoding.is_some()
            || config.binary
            || config.text
            || config.null_data
            || config.crlf
            || config.follow
            || config.only_matching
            || config.replace.is_some()
            || config.before != 0
            || config.after != 0
            || config.stats
        {
            return None;
        }
        let dir = File::from(
            fs::open(
                root,
                OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC | OFlags::NOFOLLOW,
                Mode::empty(),
            )
            .ok()?,
        );
        let uid = rustix::process::geteuid().as_raw();
        let meta = dir.metadata().ok()?;
        if meta.uid() != uid || meta.mode() & 0o777 != 0o700 {
            return None;
        }
        let tree = config.roots.first()?.canonicalize().ok()?;
        if root.canonicalize().ok()?.starts_with(&tree) {
            return None;
        }
        let mut hash = Sha256::new();
        hash.update(b"kujo-grep-misses-v1");
        hash.update(env!("CARGO_PKG_VERSION"));
        hash.update((tree.as_os_str().len() as u64).to_le_bytes());
        hash.update(tree.as_os_str().as_encoded_bytes());
        hash.update(format!("{:?}", config.case));
        hash.update([
            config.fixed as u8,
            config.word as u8,
            config.whole_line as u8,
            config.no_unicode as u8,
        ]);
        hash.update(&config.patterns[0]);
        let key: [u8; 32] = hash.finalize().into();
        let slot = format!("kujo-grep-{:02x}.bin", key[0] % 8);
        let cutoff = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs() as i64;
        let mut cache = Self {
            dir,
            key,
            slot,
            uid,
            cutoff,
            known: Default::default(),
            added: Mutex::default(),
        };
        let _ = cache.load();
        Some(cache)
    }

    fn load(&mut self) -> Option<()> {
        let file = File::from(
            fs::openat(
                &self.dir,
                self.slot.as_str(),
                OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NONBLOCK | OFlags::NOFOLLOW,
                Mode::empty(),
            )
            .ok()?,
        );
        let meta = file.metadata().ok()?;
        if !meta.is_file()
            || meta.uid() != self.uid
            || meta.mode() & 0o777 != 0o600
            || meta.nlink() != 1
            || meta.len() > LIMIT as u64
        {
            return None;
        }
        let mut data = Vec::with_capacity(meta.len() as usize);
        file.take(LIMIT as u64 + 1).read_to_end(&mut data).ok()?;
        let body = data.get(64..)?;
        if data.len() > LIMIT
            || data[..32] != self.key
            || body.len() % WIDTH != 0
            || Sha256::digest(body)[..] != data[32..64]
        {
            return None;
        }
        self.known.reserve(body.len() / WIDTH);
        for record in body.chunks_exact(WIDTH) {
            self.known.insert(std::array::from_fn(|i| {
                u64::from_le_bytes(record[i * 8..i * 8 + 8].try_into().unwrap())
            }));
        }
        Some(())
    }

    fn stamp(&self, m: &Metadata) -> Option<Stamp> {
        // Avoid same-tick updates and virtual files reporting zero size.
        if !m.is_file()
            || m.uid() != self.uid
            || m.mode() & 0o400 == 0
            || m.len() == 0
            || m.ctime() >= self.cutoff
            || m.nlink() != 1
        {
            return None;
        }
        Some([
            m.dev(),
            m.ino(),
            m.len(),
            m.mtime() as u64,
            m.mtime_nsec() as u64,
            m.ctime() as u64,
            m.ctime_nsec() as u64,
        ])
    }

    pub(super) fn misses(&self, path: &Path) -> bool {
        !self.known.is_empty()
            && path
                .symlink_metadata()
                .ok()
                .and_then(|m| self.stamp(&m))
                .is_some_and(|stamp| self.known.contains(&stamp))
    }

    pub(super) fn before(&self, file: &File) -> Option<Stamp> {
        self.stamp(&file.metadata().ok()?)
    }

    pub(super) fn remember(&self, path: &Path, stamp: Stamp) {
        if path.symlink_metadata().ok().and_then(|m| self.stamp(&m)) == Some(stamp) {
            let mut added = self.added.lock().unwrap();
            if added.len() < MAX_FILES {
                added.push(stamp);
            }
        }
    }

    pub(super) fn publish(self) -> Option<()> {
        let added = self.added.into_inner().ok()?;
        if added.is_empty() {
            return Some(());
        }
        let mut body = Vec::with_capacity((added.len() + self.known.len()).min(MAX_FILES) * WIDTH);
        for stamp in added.into_iter().chain(self.known).take(MAX_FILES) {
            for value in stamp {
                body.extend_from_slice(&value.to_le_bytes());
            }
        }
        fs::flock(&self.dir, fs::FlockOperation::NonBlockingLockExclusive).ok()?;
        let pending = "kujo-grep-pending.tmp";
        let _ = fs::unlinkat(&self.dir, pending, fs::AtFlags::empty());
        let mut file = File::from(
            fs::openat(
                &self.dir,
                pending,
                OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::CLOEXEC | OFlags::NOFOLLOW,
                Mode::RUSR | Mode::WUSR,
            )
            .ok()?,
        );
        let result = (|| {
            file.write_all(&self.key).ok()?;
            file.write_all(&Sha256::digest(&body)).ok()?;
            file.write_all(&body).ok()?;
            fs::renameat(&self.dir, pending, &self.dir, self.slot.as_str()).ok()
        })();
        if result.is_none() {
            let _ = fs::unlinkat(&self.dir, pending, fs::AtFlags::empty());
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::{symlink, PermissionsExt};

    #[test]
    fn private_cache_rechecks_files_and_query_and_recovers_from_corruption() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("data");
        let dir = temp.path().join("cache");
        std::fs::create_dir(&root).unwrap();
        std::fs::create_dir(&dir).unwrap();
        let path = root.join("file");
        std::fs::write(&path, "nothing").unwrap();
        let config = Config {
            roots: vec![root.clone()],
            patterns: vec!["[a-z]+_end".into()],
            ..Config::default()
        };
        let open = |config: &Config| {
            let mut cache = MissCache::in_dir(config, true, &dir).unwrap();
            // Model a later query without waiting for a wall-clock tick.
            cache.cutoff += 2;
            cache
        };
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(MissCache::in_dir(&config, true, &dir).is_none());
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).unwrap();
        assert!(MissCache::in_dir(&config, false, &dir).is_none());
        let cache = open(&config);
        let slot = dir.join(&cache.slot);
        let stamp = cache.before(&File::open(&path).unwrap()).unwrap();
        cache.remember(&path, stamp);
        cache.publish().unwrap();
        assert!(open(&config).misses(&path));
        let link = root.join("link");
        symlink(&path, &link).unwrap();
        assert!(!open(&config).misses(&link));
        let mut data = std::fs::read(&slot).unwrap();
        data[64] ^= 1;
        std::fs::write(&slot, &data).unwrap();
        assert!(!open(&config).misses(&path));
        data[64] ^= 1;
        std::fs::write(&slot, &data).unwrap();
        let mut other = Config { fixed: true, ..config };
        assert!(!open(&other).misses(&path));
        other.fixed = false;
        other.invert = true;
        assert!(MissCache::in_dir(&other, true, &dir).is_none());
        other.invert = false;
        let replacement = root.join("replacement");
        std::fs::write(&replacement, "foo_end").unwrap();
        std::fs::rename(replacement, &path).unwrap();
        assert!(!open(&other).misses(&path));
        let cache = open(&other);
        cache.remember(&path, stamp);
        assert!(cache.added.into_inner().unwrap().is_empty());
    }
}
