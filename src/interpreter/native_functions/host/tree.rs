use super::*;
use std::{
    collections::BTreeMap,
    fs,
    path::{Component, Path, PathBuf},
    time::SystemTime,
};
type Snapshot = BTreeMap<PathBuf, (bool, u64, SystemTime)>;
pub(super) struct Watch(pub PathBuf, pub Snapshot);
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
fn scan(root: &Path) -> io::Result<Snapshot> {
    if !fs::symlink_metadata(root)?.is_dir() {
        return Err(invalid("expected real directory"));
    }
    let mut pending = vec![PathBuf::new()];
    let mut budget = LIMIT;
    let mut map = Snapshot::new();
    while let Some(dir) = pending.pop() {
        for e in fs::read_dir(root.join(&dir))? {
            let path = dir.join(e?.file_name());
            budget = budget
                .checked_sub(path.as_os_str().len() + 128)
                .ok_or_else(|| invalid("tree budget exceeded"))?;
            if path.to_str().is_none() || path.components().count() > 128 || map.len() >= 32768 {
                return Err(invalid("tree limit or invalid UTF-8 path"));
            }
            let m = fs::symlink_metadata(root.join(&path))?;
            if m.is_dir() {
                pending.push(path.clone())
            } else if !m.is_file() {
                return Err(invalid("link or special file in tree"));
            }
            map.insert(path, (m.is_dir(), m.len(), m.modified()?));
        }
    }
    Ok(map)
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
            Ok(Value::array(scan(Path::new(p.as_str()))?.keys().map(|p| string(p)).collect()))
        }
        ("tree_copy", [Value::Str(src), Value::Str(dst)]) => {
            let (root, target) = (Path::new(src.as_str()), Path::new(dst.as_str()));
            let snapshot = scan(root)?;
            fs::create_dir(target)?;
            for (p, (dir, _, _)) in &snapshot {
                let to = target.join(p);
                if *dir {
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
            let initial = scan(&root)?;
            Ok(h.insert(Resource::Watcher(Watch(root, initial))))
        }
        ("watch_poll", [Value::Int(id)]) => {
            let Resource::Watcher(Watch(root, old)) = h.get(*id)? else {
                return Err(invalid("not a watcher"));
            };
            let now = scan(root)?;
            let mut paths: Vec<_> =
                old.keys().chain(now.keys()).filter(|k| old.get(*k) != now.get(*k)).collect();
            paths.sort();
            paths.dedup();
            let changed = Value::array(paths.into_iter().map(|p| string(p)).collect());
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
