// Emit fixed C layouts with immutable fields and an optional list link.
use std::collections::BTreeSet;

pub(super) fn identifier(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphabetic())
        && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
}

// A native list may rewrite the link field of every member. Require
// matching field kinds, including link position, before exposing another
// static record as a writable member. Labels and callbacks may differ.
fn fields<'a>(source: &'a str, name: &str) -> Vec<&'a str> {
    source.lines().filter_map(|s| s.strip_prefix("// @record "))
        .map(str::split_whitespace)
        .find_map(|mut words| (words.next() == Some(name)).then(|| words.collect()))
        .expect("unknown linked record")
}

pub fn validate_member(source: &str, base: &str, member: &str) {
    let shape = |name| fields(source, name).into_iter()
        .map(|word| word.split(':').next().unwrap()).collect::<Vec<_>>();
    let layout = shape(base);
    assert!(layout.contains(&"link"), "missing link field");
    assert_eq!(layout, shape(member), "incompatible linked records");
}

fn initial_link(source: &str, name: &str, next: &str) -> String {
    let mut seen = BTreeSet::from([name]);
    let mut member = Some(next);
    while let Some(id) = member {
        assert!(seen.insert(id), "cyclic record links");
        validate_member(source, name, id);
        member = fields(source, id).into_iter().find_map(|word| word.strip_prefix("link:"));
    }
    format!("std::ptr::addr_of!(RECORD_{next}).cast()")
}

pub fn emit(source: &str) -> BTreeSet<&str> {
    // Variadic symbols are defined by the generated C object. The record
    // takes the public address, never the internal Rust va_list adapter.
    for line in source.lines().filter_map(|s| s.strip_prefix("// @abi ")) {
        if matches!(line.split_whitespace().last(), Some("varargs" | "varargs32" | "varargs64" | "valist" | "noticeargs")) {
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
        .filter_map(|s| {
            let mut fields = s.split_whitespace();
            let name = fields.next().expect("missing entry name");
            (fields.next() != Some("cstr")).then_some(name)
        })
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
            } else if token == "link" || token.starts_with("link:") {
                assert!(link.replace(index).is_none(), "one link per record");
                let address = match token.strip_prefix("link:") {
                    Some(next) => initial_link(source, name, next),
                    None => "std::ptr::null()".into(),
                };
                ("std::cell::UnsafeCell<*const std::ffi::c_void>", format!("std::cell::UnsafeCell::new({address})"))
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
        // A static list member may never itself serve as a list head.
        let descriptor = format!("node:{name}:");
        if let Some(index) = link.filter(|_| source.lines()
            .filter(|s| s.starts_with("// @entry ") || s.starts_with("// @abi "))
            .flat_map(str::split_whitespace).any(|s| s.starts_with(&descriptor))) {
            println!("static LINKS_{name}:Mutex<std::collections::BTreeSet<usize>>=Mutex::new(std::collections::BTreeSet::new());");
            println!("const LINK_{name}:usize=std::mem::offset_of!(Record{name},a{index});");
        }
        println!("unsafe impl Sync for Record{name} {{}}");
        println!("static RECORD_{name}:Record{name}=Record{name}{{{values}}};");
    }
    records
}
