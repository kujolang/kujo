//! Generate C ABI entry points from // @abi declarations in a trusted Kujo source.
use std::{env, fs};
fn main() {
    let source = fs::read_to_string(env::args().nth(1).expect("source file")).unwrap();
    println!("const SOURCE: &str = {source:?};");
    print!("{}", include_str!("host.rs"));
    let mut count = 0;
    for line in source.lines().filter_map(|s| s.strip_prefix("// @abi ")) {
        let mut fields = line.split_whitespace();
        let name = fields.next().unwrap();
        assert!(
            name.starts_with(|c: char| c.is_ascii_alphabetic())
                && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        );
        assert!(source.lines().any(|s| s.starts_with(&format!("export func {name}("))));
        let failure = fields.next().unwrap().parse::<i32>().unwrap();
        let ret = if fields.clone().next() == Some("->i64") {
            fields.next();
            "i64"
        } else {
            "i32"
        };
        let mut params = Vec::new();
        let mut inputs = Vec::new();
        let mut outputs = Vec::new();
        let mut init = String::new();
        let mut store = String::new();
        for (i, ty) in fields.enumerate() {
            let arg = format!("a{i}");
            let native = match ty {
                "i32" => {
                    inputs.push(format!("Value::Int({arg} as i64)"));
                    "i32"
                }
                "i64" => {
                    inputs.push(format!("Value::Int({arg})"));
                    "i64"
                }
                "handle" => {
                    inputs.push(format!("Value::Int({arg} as usize as i64)"));
                    "*mut std::ffi::c_void"
                }
                "utf8" => {
                    inputs.push(format!("unsafe {{ text({arg}, -1)? }}"));
                    "*const i8"
                }
                "span" => {
                    inputs.push(format!("unsafe {{ text({arg}, n{i})? }}"));
                    "*const i8"
                }
                "out" | "tail" => {
                    init += &format!(
                        "if !{arg}.is_null() {{unsafe {{ {arg}.write(std::ptr::null_mut()); }} }}"
                    );
                    let index = outputs.len();
                    outputs.push(arg.clone());
                    let ptr = if ty == "tail" {
                        let j = fields_span_index(line);
                        format!("a{j}.wrapping_add(values[{index}] as usize).cast_mut()")
                    } else {
                        format!("values[{index}] as usize as *mut std::ffi::c_void")
                    };
                    store += &format!("if !{arg}.is_null() {{unsafe {{ {arg}.write({ptr}); }} }}");
                    if ty == "tail" {
                        "*mut *mut i8"
                    } else {
                        "*mut *mut std::ffi::c_void"
                    }
                }
                _ => panic!("unsupported type {ty}"),
            };
            params.push(format!("{arg}:{native}"));
            if ty == "span" {
                params.push(format!("n{i}:i32"));
            }
        }
        println!(
            r#"
#[no_mangle]
pub unsafe extern "C" fn {name}({}) -> {ret} {{
    {init}
    std::panic::catch_unwind(|| -> Option<{ret}> {{
        let (code, _values)=invoke("{name}", vec![{}], {})?;
        let _ = &_values;
        {store}
        {ret}::try_from(code).ok()
    }}).ok().flatten().unwrap_or({failure})
}}"#,
            params.join(","),
            inputs.join(","),
            outputs.len(),
            store = store.replace("values[", "_values[")
        );
        count += 1;
    }
    assert!(count > 0, "no exports");
}
fn fields_span_index(line: &str) -> usize {
    line.split_whitespace().skip(2).position(|t| t == "span").expect("tail needs span")
}
