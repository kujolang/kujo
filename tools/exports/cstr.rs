// Compile a stateless literal accessor and its public array from one value.
// The exact body is deliberate. More general expressions need the VM.
use std::collections::BTreeSet;

pub fn emit(source: &str) -> BTreeSet<&str> {
    let mut consumed = BTreeSet::new();
    if !source.contains("cstr") {
        return consumed;
    }
    let mut arrays = BTreeSet::new();
    let mut getters = std::collections::BTreeMap::new();
    let mut names = BTreeSet::new();
    let mut lines = source.lines();
    while let Some(raw) = lines.next() {
        let Some(spec) = raw.strip_prefix("// @abi ").or_else(|| raw.strip_prefix("// @entry "))
        else {
            continue;
        };
        let mut parts = spec.split_whitespace();
        let name = parts.next().expect("missing ABI name");
        assert!(super::records::identifier(name), "invalid ABI name");
        assert!(names.insert(name), "duplicate ABI name {name}");
        let status = parts.next().expect("missing ABI status");
        if status == "cstr" {
            assert!(raw.starts_with("// @abi ") && parts.next().is_none(), "invalid cstr array");
            arrays.insert(name);
            continue;
        }
        let Some(symbol) = parts.next().and_then(|p| p.strip_prefix("->cstr:")) else {
            continue;
        };
        assert!(
            raw.starts_with("// @abi ") && status == "0" && parts.next().is_none(),
            "invalid cstr accessor"
        );
        let prefix = format!("export func {name}(state) {{ return [state,\"");
        let value = lines
            .clone()
            .next()
            .and_then(|body| body.strip_prefix(&prefix))
            .and_then(|s| s.strip_suffix("\"] }"))
            .expect("expected adjacent literal cstr accessor");
        assert!(
            value.len() <= 8192
                && value.bytes().all(|b| matches!(b, b' '..=b'~') && b != b'"' && b != b'\\')
                && !value.contains("${"),
            "expected unescaped printable ASCII cstr literal"
        );
        assert!(getters.insert(symbol, (name, value)).is_none(), "duplicate cstr accessor");
    }
    if arrays.is_empty() && getters.is_empty() {
        return consumed;
    }
    let mut functions = BTreeSet::new();
    for line in source.lines() {
        let line = line.trim_start();
        let Some(signature) =
            line.strip_prefix("export func ").or_else(|| line.strip_prefix("func "))
        else {
            continue;
        };
        if let Some((name, _)) = signature.split_once('(') {
            assert!(!arrays.contains(name.trim()), "cstr array conflicts with function");
            if !functions.insert(name.trim()) {
                assert!(
                    !getters.values().any(|(getter, _)| *getter == name.trim()),
                    "duplicate cstr function"
                );
            }
        }
    }
    for (index, (symbol, (name, value))) in getters.into_iter().enumerate() {
        assert!(arrays.remove(symbol), "missing cstr array");
        let mut bytes = value.as_bytes().to_vec();
        bytes.push(0);
        println!(
            "#[export_name={symbol:?}] pub static __KUJO_CSTR_{index}: [u8; {}] = {bytes:?};",
            bytes.len()
        );
        println!("#[no_mangle] pub extern \"C\" fn {name}() -> *const std::ffi::c_char {{ __KUJO_CSTR_{index}.as_ptr().cast() }}");
        consumed.insert(symbol);
        consumed.insert(name);
    }
    assert!(arrays.is_empty(), "missing cstr accessor");
    consumed
}
