use super::*;
use std::{
    cmp::Ordering as Cmp,
    fs,
    path::{Component, Path, PathBuf},
    time::SystemTime,
};
type Snapshot = Vec<(PathBuf, Stamp)>;
#[derive(PartialEq)]
struct Stamp {
    directory: bool,
    size: u64,
    modified: SystemTime,
}
pub(super) struct Watch(PathBuf, Snapshot);
fn norm(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::CurDir => (),
            Component::ParentDir if out.file_name().is_some() => {
                out.pop();
            }
            Component::ParentDir if out.has_root() => (),
            _ => out.push(c),
        }
    }
    if out.as_os_str().is_empty() {
        out.push(".")
    }
    out
}
fn relative(p: &Path, base: &Path) -> io::Result<PathBuf> {
    let (p, b) = (norm(p), norm(base));
    let mut a = p.components().filter(|x| *x != Component::CurDir).peekable();
    let mut b = b.components().filter(|x| *x != Component::CurDir).peekable();
    while a.peek().is_some() && a.peek() == b.peek() {
        a.next();
        b.next();
    }
    if b.clone().any(|c| !matches!(c, Component::Normal(_)))
        || a.clone().any(|c| matches!(c, Component::Prefix(_) | Component::RootDir))
    {
        return Err(invalid("incompatible roots"));
    }
    let mut out: PathBuf = b.map(|_| "..").collect();
    out.extend(a);
    Ok(norm(&out))
}
// Sort siblings once, then visit each directory before its descendants.
// This gives native component order without comparing entire paths at every insertion.
fn scan<T>(
    root: &Path,
    inspect: impl Fn(&fs::DirEntry) -> io::Result<(fs::FileType, T)>,
) -> io::Result<Vec<(PathBuf, T)>> {
    if !fs::symlink_metadata(root)?.is_dir() {
        return Err(invalid("expected real directory"));
    }
    let mut budget = LIMIT;
    let mut count = 0;
    let mut children = |dir: &Path, pending: &mut Vec<(PathBuf, bool, T)>| -> io::Result<()> {
        let first = pending.len();
        let depth = dir.components().count() + 1;
        for entry in fs::read_dir(root.join(dir))? {
            let entry = entry?;
            let path = dir.join(entry.file_name());
            budget = budget
                .checked_sub(path.as_os_str().len() + 128)
                .ok_or_else(|| invalid("tree budget exceeded"))?;
            if path.to_str().is_none() || depth > 128 || count >= 32768 {
                return Err(invalid("tree limit or invalid UTF-8 path"));
            }
            let (kind, data) = inspect(&entry)?;
            if !kind.is_dir() && !kind.is_file() {
                return Err(invalid("link or special file in tree"));
            }
            count += 1;
            pending.push((path, kind.is_dir(), data));
        }
        // These paths all have the same parent and one normal final component.
        pending[first..].sort_unstable_by(|a, b| b.0.as_os_str().cmp(a.0.as_os_str()));
        Ok(())
    };
    let mut pending = Vec::new();
    children(Path::new(""), &mut pending)?;
    let mut entries = Vec::with_capacity(pending.len());
    while let Some((path, directory, data)) = pending.pop() {
        if directory {
            children(&path, &mut pending)?;
        }
        entries.push((path, data));
    }
    Ok(entries)
}

fn snapshot(root: &Path) -> io::Result<Snapshot> {
    scan(root, |entry| {
        // DirEntry::metadata describes the entry itself without following links.
        let meta = entry.metadata()?;
        Ok((
            meta.file_type(),
            Stamp { directory: meta.is_dir(), size: meta.len(), modified: meta.modified()? },
        ))
    })
}

fn changes(mut old: &[(PathBuf, Stamp)], mut now: &[(PathBuf, Stamp)]) -> Vec<Value> {
    let mut paths = Vec::new();
    while let (Some((a, before)), Some((b, after))) = (old.first(), now.first()) {
        match a.cmp(b) {
            Cmp::Less => {
                paths.push(string(a));
                old = &old[1..];
            }
            Cmp::Greater => {
                paths.push(string(b));
                now = &now[1..];
            }
            Cmp::Equal => {
                if before != after {
                    paths.push(string(b));
                }
                old = &old[1..];
                now = &now[1..];
            }
        }
    }
    paths.extend(old.iter().chain(now).map(|(p, _)| string(p)));
    paths
}
fn string(p: &Path) -> Value {
    Value::str(p.to_string_lossy().into_owned())
}
pub(super) fn call(h: &mut Handles, n: &str, a: &[Value]) -> io::Result<Value> {
    match (n, a) {
        ("path_normalize", [Value::Str(p)]) => Ok(string(&norm(Path::new(p.as_str())))),
        ("path_relative", [Value::Str(p), Value::Str(b)]) => {
            Ok(string(&relative(Path::new(p.as_str()), Path::new(b.as_str()))?))
        }
        ("glob_match", [Value::Str(g), Value::Str(p)]) if g.len() <= 4096 => {
            if let Some(matcher) = h.last_glob.as_ref().filter(|m| m.glob().glob() == g.as_str()) {
                return Ok(Value::Bool(matcher.is_match(p.as_str())));
            }
            let matcher = globset::GlobBuilder::new(g)
                .literal_separator(true)
                .build()
                .map_err(io::Error::other)?
                .compile_matcher();
            let matched = matcher.is_match(p.as_str());
            h.last_glob = Some(Box::new(matcher));
            Ok(Value::Bool(matched))
        }
        ("tree_list", [Value::Str(p)]) => {
            let entries = scan(Path::new(p.as_str()), |entry| Ok((entry.file_type()?, ())))?;
            Ok(Value::array(entries.into_iter().map(|(p, _)| string(&p)).collect()))
        }
        ("tree_copy", [Value::Str(src), Value::Str(dst)]) => {
            let (root, target) = (Path::new(src.as_str()), Path::new(dst.as_str()));
            let snapshot = snapshot(root)?;
            fs::create_dir(target)?;
            for (p, stamp) in &snapshot {
                let to = target.join(p);
                if stamp.directory {
                    fs::create_dir(to)?
                } else {
                    let mut f = File::open(root.join(p))?;
                    let mut out = File::create_new(to)?;
                    io::copy(&mut f, &mut out)?;
                }
            }
            Ok(Value::Int(snapshot.len() as i64))
        }
        ("watch_start", [Value::Str(p)]) => {
            let root = std::path::absolute(p.as_str())?;
            let initial = snapshot(&root)?;
            Ok(h.insert(Resource::Watcher(Watch(root, initial))))
        }
        ("watch_poll", [Value::Int(id)]) => {
            let Resource::Watcher(Watch(root, old)) = h.get(*id)? else {
                return Err(invalid("not a watcher"));
            };
            let now = snapshot(root)?;
            let changed = Value::array(changes(old, &now));
            *old = now;
            Ok(changed)
        }
        ("watch_cancel", [Value::Int(id)]) if matches!(h.get(*id)?, Resource::Watcher(_)) => {
            h.live.remove(id);
            Ok(Value::Null)
        }
        _ => Err(invalid("invalid filesystem arguments")),
    }
}

#[cfg(all(test, unix))]
#[test]
fn failed_scan_preserves_last_successful_watch() {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let argument = Value::str(root.to_str().unwrap().to_owned());
    let mut handles = Handles::default();
    let id = call(&mut handles, "watch_start", std::slice::from_ref(&argument)).unwrap();
    fs::write(root.join("added"), "ok").unwrap();
    symlink("added", root.join("link")).unwrap();
    assert!(call(&mut handles, "tree_list", &[argument]).is_err());
    assert!(call(&mut handles, "watch_poll", std::slice::from_ref(&id)).is_err());
    fs::remove_file(root.join("link")).unwrap();
    let result = call(&mut handles, "watch_poll", &[id]).unwrap();
    let Value::Array(v) = result else { panic!("expected paths") };
    assert!(matches!(v.as_slice(),[Value::Str(path)] if path.as_str()=="added"));
}
