// Emit fixed immutable C layouts. A record may contain only inline
// scalars, nulls, static strings, and entrypoints of the same library.
use std::collections::BTreeSet;

fn identifier(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphabetic())
        && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
}

pub fn emit(source: &str) -> BTreeSet<&str> {
    // Variadic symbols are defined by the generated C object. The record
    // takes the public address, never the internal Rust va_list adapter.
    for line in source.lines().filter_map(|s| s.strip_prefix("// @abi ")) {
        if matches!(line.split_whitespace().last(), Some("varargs" | "varargs32" | "valist")) {
            let name = line.split_whitespace().next().unwrap();
            assert!(identifier(name));
            if !source.lines().filter_map(|s| s.strip_prefix("// @record "))
                .flat_map(str::split_whitespace).any(|s| s.strip_prefix("fn:") == Some(name)) {
                continue;
            }
            println!("extern \"C\" {{ fn {name}(); }}");
        }
    }
    let entries = source
        .lines()
        .filter_map(|s| s.strip_prefix("// @entry ").or_else(|| s.strip_prefix("// @abi ")))
        .map(|s| s.split_whitespace().next().expect("missing entry name"))
        .collect::<BTreeSet<_>>();
    let mut records = BTreeSet::new();
    for declaration in source.lines().filter_map(|s| s.strip_prefix("// @record ")) {
        let mut words = declaration.split_whitespace();
        let name = words.next().expect("missing record name");
        assert!(identifier(name) && records.insert(name), "invalid record");
        let mut fields = String::new();
        let mut values = String::new();
        let mut link = None;
        for (index, token) in words.enumerate() {
            let pointer = "*const std::ffi::c_void";
            let (kind, value) = if let Some(n) = token.strip_prefix("i32:") {
                ("i32", n.parse::<i32>().expect("invalid record i32").to_string())
            } else if token == "link" {
                assert!(link.replace(index).is_none(), "one link per record");
                ("std::cell::UnsafeCell<*const std::ffi::c_void>", "std::cell::UnsafeCell::new(std::ptr::null())".into())
            } else if let Some(s) = token.strip_prefix("str:") {
                assert!(!s.contains('\0'));
                let terminated = format!("{s}\0");
                (pointer, format!("{terminated:?}.as_ptr().cast()"))
            } else if let Some(entry) = token.strip_prefix("fn:") {
                assert!(identifier(entry) && entries.contains(entry), "unknown entry");
                (pointer, format!("{entry} as *const () as {pointer}"))
            } else {
                assert_eq!(token, "null", "unknown record field");
                (pointer, "std::ptr::null()".into())
            };
            fields.push_str(&format!("a{index}:{kind},"));
            values.push_str(&format!("a{index}:{value},"));
        }
        assert!(!fields.is_empty(), "empty record");
        // Aside from an optional caller-synchronized link, pointer fields
        // are immutable and refer only to static data or entry points.
        println!("#[repr(C)] struct Record{name} {{ {fields} }}");
        if let Some(index) = link {
            println!("static LINKS_{name}:Mutex<std::collections::BTreeSet<usize>>=Mutex::new(std::collections::BTreeSet::new());");
            println!("const LINK_{name}:usize=std::mem::offset_of!(Record{name},a{index});");
        }
        println!("unsafe impl Sync for Record{name} {{}}");
        println!("static RECORD_{name}:Record{name}=Record{name}{{{values}}};");
    }
    records
}
