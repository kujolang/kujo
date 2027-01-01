// Generate the platform-dependent parts with the target C compiler. Never
// inspect register save areas or assume va_list is assignable or a pointer.
pub fn emit(source: &str) {
    let mut first = true;
    for line in source.lines().filter_map(|s| s.strip_prefix("// @abi ")) {
        let mut words = line.split_whitespace();
        let name = words.next().unwrap();
        let _failure = words.next().unwrap();
        let mut args = words.collect::<Vec<_>>();
        let Some(last @ ("varargs" | "varargs32" | "varargs64" | "valist" | "noticeargs")) = args.pop() else { continue };
        assert!(
            name.starts_with(|c: char| c.is_ascii_alphabetic())
                && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        );
        let result = match args.first() {
            Some(&"->void") => {
                args.remove(0);
                "void"
            }
            Some(&"->owned") | Some(&"->write") | Some(&"->write_z") => {
                args.remove(0);
                "char *"
            }
            Some(&"->i64") => {
                args.remove(0);
                "long long"
            }
            Some(&"->i32") => {
                args.remove(0);
                "int"
            }
            _ => "int",
        };
        if args.first() == Some(&"dispatch") { args.remove(0); }
        assert!(!args.is_empty());
        if first {
            first = false;
            println!("#include <stdarg.h>\n#include <stdint.h>\n#include <string.h>");
            println!("static uint64_t pull(void *opaque, int kind) {{\n  va_list *ap = opaque;\n  switch(kind) {{");
            for (i, ty) in [
                "int",
                "unsigned int",
                "long long",
                "unsigned long long",
                "double",
                "void *",
                "const char *",
                "char *",
                "long",
                "unsigned long",
                "int *",
            ]
            .iter()
            .enumerate()
            {
                let convert = match *ty {
                    "double" => "uint64_t bits; memcpy(&bits,&value,sizeof bits); return bits;",
                    "int *" | "void *" | "const char *" | "char *" => "return (uintptr_t)value;",
                    _ => "return (uint64_t)value;",
                };
                println!("    case {i}: {{ {ty} value = va_arg(*ap,{ty}); {convert} }}");
            }
            println!("    case 11: {{ typedef void (*notice)(void *,int,const char *); notice cb = va_arg(*ap,notice); return (uintptr_t)cb; }}");
            println!("    case 12: return (uintptr_t)va_arg(*ap,unsigned long long *);");
            println!("    default: return 0;\n  }}\n}}");
        }
        if args.first() == Some(&"heap_control") { args.remove(0); }
        if args.first() == Some(&"pool_reserve") { args.remove(0); }
        if args.first() == Some(&"classed") { args.remove(0); }
        let mut params = Vec::new();
        let mut names = Vec::new();
        for (i, t) in args.iter().enumerate() {
            let ty = match *t {
                "i32" => "int",
                "handle" | "editbuf" => "void *",
                "utf8" => "const char *",
                "destination" => "char *",
                _ => panic!("unsupported fixed argument {t}"),
            };
            params.push(format!("{ty} a{i}"));
            names.push(format!("a{i}"));
        }
        let fixed = params.join(", ");
        let names = names.join(", ");
        let (tail, start) = if last == "valist" {
            ("va_list original", "va_copy(cursor,original)".to_string())
        } else {
            ("...", format!("va_start(cursor,a{})", args.len() - 1))
        };
        println!("extern {result} kujo_va_{name}({fixed},void *,uint64_t (*)(void *,int));");
        let call = format!("kujo_va_{name}({names},&cursor,pull)");
        println!("{result} {name}({fixed}, {tail}) {{\n  va_list cursor;\n  {start};");
        if result == "void" {
            println!("  {call};\n  va_end(cursor);\n}}");
        } else {
            println!("  {result} answer={call};\n  va_end(cursor);\n  return answer;\n}}");
        }
    }
}
