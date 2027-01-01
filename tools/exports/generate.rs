//! Generate C ABI entry points from // @abi declarations in a trusted Kujo source.
mod variadic;
mod records;
mod cstr;
use std::{env, fs};
fn buffer_count(spec: &str, arguments: &[&str], require_bound: bool) -> String {
    let (field, bound) = match spec.split_once(':') {
        Some((field, limit)) => {
            let limit = limit.parse::<i32>().expect("invalid buffer limit");
            assert!(limit >= 0, "negative buffer limit");
            (field, Some(limit))
        }
        None => {
            assert!(!require_bound, "missing buffer limit");
            (spec, None)
        }
    };
    let index = field.parse::<usize>().expect("invalid buffer count index");
    assert_eq!(arguments.get(index), Some(&"i32"), "expected i32 buffer count");
    match bound {
        Some(limit) => format!("if (0..={limit}).contains(&a{index}) {{ a{index} }} else {{ 0 }}"),
        None => format!("a{index}"),
    }
}

fn main() {
    let source = fs::read_to_string(env::args().nth(1).expect("source file")).unwrap();
    if env::args().nth(2).as_deref() == Some("--variadic") {
        return variadic::emit(&source);
    }
    // The same declaration may be referenced by many ABI and guard entries.
    // Anchor on the exact, unindented prefix and require the opening paren.
    let exports: std::collections::BTreeSet<&str> = source
        .lines()
        .filter_map(|s| s.strip_prefix("export func ")?.split_once('(').map(|(name, _)| name))
        .collect();
    let mut helper = false;
    println!("const SOURCE: &str = {source:?};");
    let shared = source.lines().any(|line| line == "// @shared");
    if shared {
        print!(
            "{}",
            r#"
struct Shared<T>(std::sync::Mutex<T>);
impl<T> Shared<T> {
    fn with<R>(&self, f:impl FnOnce(&T)->R)->R {
        let guard=self.0.lock().expect("poisoned export store");
        f(&*guard)
    }
}
macro_rules! export_state {
    ($(static $name:ident:$ty:ty = const $init:block;)*) => {
        $(static $name:Shared<$ty>=Shared(std::sync::Mutex::new($init));)*
    };
}
"#
        );
    } else {
        println!("use std::thread_local as export_state;");
    }
    let mut policies = source.lines().filter_map(|s| s.strip_prefix("// @pool_classes "));
    let mut classes = Vec::new();
    if let Some(schedule) = policies.next() {
        assert!(policies.next().is_none(), "one shared pool class schedule");
        let mut previous = 0;
        for field in schedule.split_whitespace() {
            let (limit, step) = field.split_once(':').expect("pool class limit:step");
            let limit = limit.parse::<usize>().expect("pool class limit");
            let step = step.parse::<usize>().expect("pool class step");
            assert!(
                (8..=4096).contains(&step) && step.is_power_of_two()
                    && limit > previous && previous % step == 0 && limit % step == 0,
                "invalid pool class",
            );
            classes.push((limit, step));
            previous = limit;
        }
        assert!(!classes.is_empty(), "empty pool class schedule");
    }
    println!("const POOL_CLASSES: &[(usize,usize)] = &{classes:?};");
    print!("{}", include_str!("host.rs"));

    let mut locks = false;
    let mut guards = std::collections::BTreeMap::new();
    for spec in source.lines().filter_map(|s| s.strip_prefix("// @guard ")) {
        let mut parts = spec.split_whitespace();
        let export = parts.next().expect("guarded export");
        let selector = parts.next().expect("guard selector");
        assert!(shared, "guard requires a shared export");
        assert!(selector.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'));
        assert!(exports.contains(selector));
        let mut retire = false;
        let mut retirement = None;
        let mut slots = Vec::new();
        for token in parts {
            if token == "retire" {
                assert!(!retire && retirement.is_none(), "duplicate guard retirement");
                retire = true;
            } else if let Some(post) = token.strip_prefix("retire_if:") {
                assert!(!retire && retirement.is_none(), "duplicate guard retirement");
                assert!(exports.contains(post), "unknown retirement selector");
                retirement = Some(post);
            } else {
                slots.push(token.parse::<usize>().expect("guard handle index"));
            }
        }
        assert!(!slots.is_empty() && guards.insert(export, (selector, slots, retire, retirement)).is_none());
    }
    let mut gate_paths = std::collections::BTreeMap::new();
    for spec in source.lines().filter_map(|s| s.strip_prefix("// @guard_live ")) {
        let mut parts = spec.split_whitespace();
        let selector = parts.next().expect("live guard selector");
        let path: Vec<usize> = parts.map(|s| s.parse().expect("guard state index")).collect();
        assert!(!path.is_empty() && guards.values().any(|g| g.0 == selector));
        assert!(gate_paths.insert(selector, path).is_none());
    }
    if !guards.is_empty() {
        print!("{}", include_str!("synchronize.rs"));
        print!("{}", include_str!("guards.rs"));
        locks = true;
    }
    let hooks = |prefix: &str| {
        let mut map = std::collections::BTreeMap::new();
        for spec in source.lines().filter_map(|s| s.strip_prefix(prefix)) {
            let mut words = spec.split_whitespace();
            let fun = words.next().expect("loan selector");
            assert!(exports.contains(fun));
            if prefix == "// @resolve " {
                assert!(exports.contains(format!("{fun}_resume").as_str()));
            }
            assert!(words.clone().next().is_some());
            for name in words { assert!(map.insert(name,fun).is_none(), "duplicate loan selector"); }
        }
        map
    };
    let mut observers = hooks("// @observe ");
    let mut readers = hooks("// @observe_read ");
    println!("fn payload_selector(name: &str) -> Option<&'static str> {{ match name {{");
    for (name, selector) in &observers {
        println!("{name:?} => Some({selector:?}),");
        let resume = format!("{name}_resume");
        if exports.contains(resume.as_str()) {
            assert!(!observers.contains_key(resume.as_str()), "duplicate resume observer");
            println!("{resume:?} => Some({selector:?}),");
        }
    }
    println!("_ => None }} }}");
    let mut lends = hooks("// @lend ");
    let mut pairs = hooks("// @lend_pair ");
    let mut managed_pairs = hooks("// @lend_managed_pair ");
    let mut resolves = hooks("// @resolve ");
    let mut links = false;
    let constants = cstr::emit(&source);
    let mut count = constants.len() / 2;
    let records = records::emit(&source);
    let mut modules = source.lines().filter_map(|s| s.strip_prefix("// @modules "));
    if let Some(name) = modules.next() {
        assert!(records.contains(name) && modules.next().is_none(), "one declared module table required");
        println!("fn module_table() -> *const std::ffi::c_void {{ std::ptr::addr_of!(RECORD_{name}).cast() }}");
        print!("{}", include_str!("modules.rs"));
    } else {
        println!("fn visitor_value(a:&Value,c:i64,i:&[Value])->Option<Option<Value>> {{ Some(call_visitor(a,c,i)?.map(Value::Int)) }}");
    }
    for raw in source.lines() {
        let private = raw.starts_with("// @entry ");
        let Some(line) = raw.strip_prefix("// @abi ").or_else(|| raw.strip_prefix("// @entry ")) else { continue };
        let mut fields = line.split_whitespace();
        let name = fields.next().unwrap();
        assert!(
            name.starts_with(|c: char| c.is_ascii_alphabetic())
                && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        );
        if constants.contains(name) { continue; }
        if observers.remove(name).is_some() {
            assert!(shared, "state observation requires shared exports");
        }
        assert!(exports.contains(name));
        let failure = fields.next().unwrap().parse::<i32>().unwrap();
        let kind = fields.clone().next().and_then(|t| t.strip_prefix("->")).unwrap_or("i32");
        if fields.clone().next().is_some_and(|t| t.starts_with("->")) {
            fields.next();
        }
        let heap = match fields.clone().next() {
            Some("heap_start" | "heap_stop" | "heap_control") => {
                assert!(shared && !private, "heap requires shared public exports");
                let tag = fields.next().unwrap();
                if tag == "heap_control" {
                    assert!(kind=="i32" && fields.clone().collect::<Vec<_>>() == ["i32","noticeargs"]);
                } else { assert!(kind=="i32" || (tag=="heap_start" && kind=="resize")); }
                tag
            }
            _ => "",
        };
        let heap_slot = fields.clone().next() == Some("heap_slot");
        let heap_input = heap_slot || fields.clone().next() == Some("heap_input");
        if heap_input {
            fields.next();
            assert!(shared && !private && kind=="i32" && matches!(heap,"" | "heap_start"));
        }
        let measure = fields.clone().next() == Some("measure");
        if measure {
            fields.next();
            assert!(matches!(kind, "i32" | "i64") && fields.clone().all(|ty| matches!(ty,
                "i32" | "i64" | "handle" | "out32" | "out64" | "optout32" | "optcount64")),
                "measure requires a direct integer export");
        }
        if private {
            assert!(!fields.clone().any(|s| matches!(s,"varargs"|"varargs32"|"varargs64"|"valist"|"noticeargs")), "variadic entry");
        }
        let (ret, convert, fallback) = match kind {
            "void" => ("()", "{let _=code; Some(())}".into(), "()".into()),
            "i32" | "i64" => (kind, format!("{kind}::try_from(code).ok()"), failure.to_string()),
            "write" => {
                assert_eq!(failure, 0);
                (
                    "*mut std::ffi::c_void",
                    "unsafe {write_result(a1,a0,code)}".into(),
                    "std::ptr::null_mut()".into(),
                )
            }
            "workspace" | "handle" | "owned" | "resize" | "write_z" => {
                assert_eq!(failure, 0);
                (
                    "*mut std::ffi::c_void",
                    "Some(code as usize as *mut std::ffi::c_void)".into(),
                    "std::ptr::null_mut()".into(),
                )
            }
            "f64" => ("f64", "Some(f64::from_bits(code as u64))".into(), format!("{failure}.0")),
            "buffer" | "retained" | "loan_buffer" => {
                assert_eq!(failure, 0);
                ("*const u8", "Some(code as usize as *const u8)".into(), "std::ptr::null()".into())
            }
            _ => panic!("unsupported result {kind}"),
        };
        let scan_flag = fields.clone().next() == Some("scan_flag");
        if scan_flag {
            fields.next();
            let args=fields.clone().collect::<Vec<_>>();
            assert!(kind=="void" && matches!(args.as_slice(),["slot0",ty] if ty.starts_with("leasez:") || ty.starts_with("lease16z:")),
                "scan_flag requires slot0 leasez");
        }
        let copy_room = fields.clone().next() == Some("copy_room");
        if copy_room {
            fields.next();
            let mut args = fields.clone();
            if args.clone().next() == Some("retire_input") { args.next(); }
            assert!(shared && kind == "i32" && matches!(args.collect::<Vec<_>>().as_slice(),
                ["handle",slot,data] | ["handle",slot,data,"u8"]
                if slot.starts_with("slot-clear:") &&
                ["lease:", "leasez:", "lease16z:", "lease64:"].iter().any(|prefix| data.starts_with(prefix))),
                "copy_room requires a shared numbered lease");
        }
        let retire_input = fields.clone().next() == Some("retire_input");
        if retire_input {
            fields.next();
            let args = fields.clone().collect::<Vec<_>>();
            assert!(shared && kind=="i32" && matches!(args.as_slice(),
                ["handle",slot,data] | ["handle",slot,data,"u8"]
                if slot.starts_with("slot-clear:") &&
                ["leasez:", "lease16z:", "lease64:"].iter().any(|prefix| data.starts_with(prefix))),
                "retire_input requires a shared slot setter");
        }
        let release_slot = fields.clone().next() == Some("release_slot");
        if release_slot {
            fields.next();
            assert!(shared && matches!(kind,"i32"|"buffer"|"loan_buffer") &&
                fields.clone().all(|ty| matches!(ty,"handle"|"i32")), "release_slot requires a direct getter");
        }
        let mut pool_effect = None;
        if let Some(effect @ ("pool_reserve" | "pool_take")) = fields.clone().next() {
            fields.next();
            assert!(shared);
            if effect == "pool_take" {
                assert_eq!(kind, "owned");
            } else {
                assert!(matches!(kind, "void" | "handle" | "i64"));
            }
            pool_effect = Some(effect);
        }
        if fields.clone().next() == Some("classed") {
            fields.next();
            assert!(shared && !classes.is_empty(), "missing pool class schedule");
            pool_effect = Some(match (pool_effect, kind) {
                (None, "resize") => "class_resize",
                (None, "workspace") => "class_workspace",
                (Some("pool_reserve"), _) => "class_reserve",
                _ => panic!("classed requires resize, workspace or pool_reserve"),
            });
        }
        if fields.clone().next() == Some("retain_half") {
            fields.next();
            assert!(pool_effect == Some("class_resize"), "retain_half requires classed resize");
            pool_effect = Some("retain_resize");
        }
        if fields.clone().next() == Some("pool_resize") {
            fields.next();
            assert!(shared && kind=="i32" && pool_effect.is_none(), "pool_resize requires a shared i32 export");
            let classed = fields.clone().next() == Some("classed");
            if classed {
                fields.next();
                assert!(!classes.is_empty(), "missing pool class schedule");
            }
            pool_effect = Some(if fields.clone().next() == Some("retain_half") {
                fields.next();
                assert!(classed, "retain_half requires classed resize");
                "private_keep"
            } else if classed { "private_class" } else { "private_resize" });
        }
        let mut retire_key = None;
        let pool_bound = fields.clone().next() == Some("pool_bound");
        if pool_bound {
            fields.next();
            assert!(shared && matches!(kind, "i32" | "i64"), "pool_bound needs a shared integer export");
            if let Some(slot) = fields.clone().next().and_then(|t| t.strip_prefix("owned_except:")) {
                let key = slot.parse::<i64>().expect("invalid owned_except key");
                assert!(key != 0 && fields.clone().count() == 1, "owned_except needs one nonzero key");
                retire_key = Some(key);
            } else {
                assert!(fields.clone().all(|arg| matches!(arg, "owned_bytes" | "i32" | "i64")),
                    "pool_bound accepts only scalar integers or owned_bytes");
            }
        }
        let mut invoke = "invoke_once";
        let force_status = fields.clone().next() == Some("dispatch_status");
        if force_status || fields.clone().next() == Some("dispatch") {
            fields.next();
            invoke = "invoke_visitors";
            assert!(exports.contains(format!("{name}_resume").as_str()));
        }
        if fields.clone().next() == Some("synchronize") {
            fields.next();
            assert!(shared && invoke == "invoke_once", "synchronize requires a shared direct export");
            assert!(matches!(kind, "i32" | "i64" | "void" | "handle"));
            assert!(fields.clone().all(|t| matches!(t, "handle" | "i32" | "i64")));
            assert!(exports.contains(format!("{name}_resume").as_str()));
            if !locks {
                print!("{}", include_str!("synchronize.rs"));
                locks = true;
            }
            invoke = "invoke_synchronized";
        }
        let mut extra = if force_status { "Some(())" } else { "None" }.to_string();
        if fields.clone().next() == Some("continuations") {
            fields.next();
            assert_eq!(invoke, "invoke_once");
            invoke = "invoke_vectors";
            extra = "None,std::ptr::null_mut()".to_string();
        }
        let mut slot = None;
        let mut clear_status = None;
        let mut span_index = None;
        let mut lease = None;
        let mut params = Vec::new();
        let mut inputs = Vec::new();
        let mut outputs = Vec::new();
        let mut layout = String::new();
        let mut string_vector = None;
        let mut owned_output = None;
        let mut selected_text = None;
        let mut init = String::new();
        let mut store = String::new();
        let arguments = fields.clone().collect::<Vec<_>>();
        if heap_input {
            assert!(!heap_slot || copy_room, "heap_slot requires a numbered copy");
            assert!(copy_room || matches!(arguments.as_slice(),
                ["utf8" | "units16", "out", ..] |
                ["handle", "boundedspan" | "units16span", ..]),
                "heap_input requires a string, bounded span or numbered copy");
        }
        let refresh = if let Some(selector) = readers.remove(name) {
            assert!(shared && arguments.iter().any(|a| matches!(*a, "owned_sample" | "owned_bytes")),
                "observation reader requires shared pool statistics");
            format!("refresh_payload({selector:?})?;")
        } else { String::new() };
        let mut exported = name.to_string();
        let mut gather = String::new();
        let mut ordered = false;
        let mut prelude = String::new();
        if heap=="heap_start" {
            prelude += if kind=="resize" { "if start_heap()?!=0 {return None;}" }
                else { "let status=start_heap()?; if status!=0 {return Some(status);}" };
        }
        if heap=="heap_stop" {store += "if code==0 { stop_heap()?; }";}
        let pair = pairs.remove(name);
        let managed = managed_pairs.remove(name);
        assert!(pair.is_none() || managed.is_none(), "duplicate loan selector");
        let pair = pair.or(managed);
        let lend = lends.remove(name);
        assert!(lend.is_none() || pair.is_none(), "duplicate loan selector");
        let lend = lend.or(pair);
        if lend.is_some() {
            assert!(shared, "lending requires shared exports");
            assert!(arguments.len()>=2 && arguments[0]=="slot0" &&
                (if pair.is_some() { arguments[1].starts_with("lease16z:") || arguments[1].starts_with("lease64:") }
                 else { ["lease:", "leasez:", "lease64:"].iter().any(|t| arguments[1].starts_with(t)) })
                && matches!(&arguments[2..], [] | ["u8"]), "unsupported loan arguments");
        }
        if let Some(resolve) = resolves.remove(name) {
            assert!(shared, "resolution requires shared exports");
            assert!(invoke=="invoke_once" && !arguments.is_empty() &&
                arguments.iter().all(|arg| matches!(*arg,"handle"|"i32"|"unlease"|"invalidate"|"slot0") || arg.starts_with("slot-clear:")), "resolution requires scalar arguments");
            gather+=&format!("resolve_loan({resolve:?}, {name:?}, &args)?;");
        }
        let mut acquire = String::new();
        let mut release = String::new();
        if let Some((selector, slots, retire, retirement)) = guards.remove(name) {
            let mut handles = Vec::new();
            for index in slots {
                assert!(matches!(arguments[index], "handle" | "dispose" | "forget" | "invalidate" | "unlease" | "slot0" | "takeleases"));
                handles.push(format!("a{index} as usize as i64"));
            }
            let live = gate_paths.get(selector).map(Vec::as_slice).unwrap_or_default();
            acquire = format!("let _guards = std::panic::catch_unwind(|| CallGuards::acquire({selector:?}, &{live:?}, &[{}])).ok().flatten();",handles.join(","));
            prelude.insert_str(0, "let _held = _guards.as_ref()?;");
            if retire {
                assert_eq!(kind, "i32");
                release = "if code == 0 { _guards.as_ref()?.1.store(true,std::sync::atomic::Ordering::Relaxed); }".into();
            } else if let Some(post) = retirement {
                assert_eq!(kind, "i32");
                release = format!("_held.retire_if({post:?});");
            }
        }
        let mut unpin = String::new();
        if kind == "write_z" {
            assert!(invoke == "invoke_once" && matches!(arguments.as_slice(),
                ["i32", "destination", "utf8", "varargs" | "valist"]),
                "write_z requires a direct variadic destination");
        }
        if kind == "write" {
            assert!(arguments.starts_with(&["i32", "destination"]));
        }
        for (i, ty) in fields.enumerate() {
            let arg = format!("a{i}");
            let native = match ty {
                token if token.starts_with("relink:") => {
                    // A lookup adds one copied name before the synthetic records.
                    // Neither form accepts a caller-supplied link address.
                    let reset = kind == "i32" && i == 0;
                    let lookup = kind == "handle" && i == 1 && arguments[0] == "utf8";
                    assert!(shared && invoke == "invoke_once" && pool_effect.is_none()
                        && (reset || lookup), "relink requires a shared direct i32 reset or utf8 handle lookup");
                    let id = &token[7..];
                    assert!(records.contains(id));
                    records::validate_member(&source, id, id);
                    let mut statics = vec![format!("std::ptr::addr_of!(RECORD_{id}) as usize")];
                    for ty in &arguments[i + 1..] {
                        let member = ty.strip_prefix("record:").expect("expected linked record");
                        records::validate_member(&source, id, member);
                        statics.push(format!("std::ptr::addr_of!(RECORD_{member}) as usize"));
                    }
                    if !links {
                        print!("{}", include_str!("links.rs"));
                        links = true;
                    }
                    invoke = "invoke_links";
                    inputs.push(format!("Value::Int(std::ptr::addr_of!(RECORD_{id}) as usize as i64)"));
                    extra = format!("LinkLayout{{methods:&[],known:&LINKS_{id},statics:&[{}],incoming:0,offset:LINK_{id}}}",statics.join(","));
                    continue;
                }
                token if token.starts_with("node:") => {
                    assert!(shared && i == 0 && invoke == "invoke_once" && kind == "i32");
                    let (id, label) = token[5..].split_once(':').expect("node:record:label");
                    assert!(records.contains(id));
                    let (label, members) = label.split_once(':').unwrap_or((label, ""));
                    let label = label.parse::<usize>().expect("label index");
                    let declaration = source.lines().filter_map(|s| s.strip_prefix("// @record "))
                        .find(|s| s.split_whitespace().next()==Some(id)).unwrap();
                    assert!(declaration.split_whitespace().nth(label+1).unwrap().starts_with("str:"));
                    records::validate_member(&source, id, id);
                    let mut statics = vec![format!("std::ptr::addr_of!(RECORD_{id}) as usize")];
                    for ty in &arguments[1..] {
                        if matches!(*ty, "i32" | "i64") { continue; }
                        let member = ty.strip_prefix("record:").expect("expected integer or linked record");
                        records::validate_member(&source, id, member);
                        statics.push(format!("std::ptr::addr_of!(RECORD_{member}) as usize"));
                    }
                    if !links {
                        print!("{}", include_str!("links.rs"));
                        links = true;
                    }
                    invoke = "invoke_links";
                    inputs.push("Value::Int(a0 as usize as i64)".into());
                    inputs.push(format!("if a0.is_null() {{Value::Null}} else {{unsafe {{text(std::ptr::addr_of!((*a0.cast::<Record{id}>()).a{label}).read().cast(),-1)?}}}}"));
                    inputs.push(format!("Value::Int(std::ptr::addr_of!(RECORD_{id}) as usize as i64)"));
                    prelude += "#[allow(unused_mut)] let mut methods:Vec<(i64,Registered)>=Vec::new();";
                    for member in members.split(',').filter(|s| !s.is_empty()) {
                        let (kind, field) = member.split_once('@').expect("kind@field");
                        // A versioned tail can be absent from the caller's allocation.
                        // Read only the leading i32 until the requested version exists.
                        let (field, guard) = if matches!(kind, "out64" | "outdouble") {
                            let (field, minimum) = field.split_once(':').expect("output field:version");
                            let minimum = minimum.parse::<i32>().expect("minimum version");
                            assert!(minimum > 0 && declaration.split_whitespace().nth(1).unwrap().starts_with("i32:"), "expected leading i32 version");
                            (field, format!(" || unsafe {{ std::ptr::addr_of!((*a0.cast::<Record{id}>()).a0).read() }} < {minimum}"))
                        } else {
                            (field, String::new())
                        };
                        let index = field.parse::<usize>().expect("field index");
                        let ty = declaration.split_whitespace().nth(index+1).expect("node field");
                        let read = format!("std::ptr::addr_of!((*a0.cast::<Record{id}>()).a{index})");
                        match kind {
                            "scalar" if ty.starts_with("i32:") =>
                                inputs.push(format!("Value::Int(if a0.is_null() {{0}} else {{i64::from(unsafe {{ {read}.read() }})}})")),
                            "probe" | "remove" | "expand" | "scoped" | "step" | "fill" | "out64" | "outdouble" if ty.starts_with("fn:") => {
                                if matches!(kind, "step" | "fill") || !guard.is_empty() {
                                    let argument = if kind == "step" { "i32" } else { kind };
                                    let entry = &ty[3..];
                                    assert!(source.lines().any(|line| {
                                        let Some(rest) = line.strip_prefix("// @entry ").or_else(|| line.strip_prefix("// @abi ")) else { return false };
                                        let mut parts = rest.split_whitespace();
                                        if parts.next() != Some(entry) { return false; }
                                        if kind == "fill" { return parts.skip(1).eq(["handle","i32","fill:1"]); }
                                        parts.skip(1).eq(["handle", argument])
                                    }), "incompatible output method signature");
                                }
                                let variant = match kind {
                                    "out64" => "OwnerInt",
                                    "outdouble" => "OwnerReal",
                                    "step" => "OwnerStep",
                                    "fill" => "OwnerFill",
                                    "expand" => "Expand",
                                    "probe" => "Probe",
                                    "remove" => "Remove",
                                    _ => "Scoped",
                                };
                                prelude += &format!("let method{index}=if a0.is_null(){guard} {{0}} else {{
                                    let fun=unsafe {{ {read}.cast::<Option<{variant}>>().read() }}.map(Registered::{variant});
                                    let token=visitor_token(a0 as usize as i64,fun)?;
                                    if let Some(cb)=fun {{methods.push((token,cb));}}
                                    token
                                }};");
                                inputs.push(format!("Value::Int(method{index})"));
                            }
                            _ => panic!("incompatible node field"),
                        }
                    }
                    extra = format!("LinkLayout{{methods:&methods,known:&LINKS_{id},statics:&[{}],incoming:a0 as usize,offset:LINK_{id}}}",statics.join(","));
                    "*mut std::ffi::c_void"
                }
                token if token.starts_with("region:") => {
                    let (used, capacity) = token[7..].split_once(':').expect("region:used:capacity");
                    let used = used.parse::<usize>().expect("used index");
                    let capacity = capacity.parse::<usize>().expect("capacity index");
                    assert_eq!(arguments.get(used), Some(&"i64"));
                    assert_eq!(arguments.get(capacity), Some(&"i64"));
                    assert_eq!(invoke, "invoke_visitors");
                    assert!(arguments.iter().filter(|t| t.starts_with("region:")).count() == 1);
                    prelude += &format!("let region = unsafe {{ incoming_region({arg},a{used},a{capacity})? }};");
                    inputs.push("region.1.clone()".into());
                    "*mut u8"
                }
                token if token.starts_with("initializer:") || token.starts_with("initializer_key:") => {
                    let (mode, record) = token.split_once(':').unwrap();
                    assert!(records.contains(record) && i == 0);
                    let register = mode == "initializer";
                    inputs.push(format!(
                        "Value::Int(initializer_token({arg},std::ptr::addr_of!(RECORD_{record}) as usize,{register})?)"
                    ));
                    "Option<Initializer>"
                }
                "destination" => {
                    assert!(matches!(kind, "write" | "write_z") && i == 1);
                    "*mut std::ffi::c_void"
                }
                "varargs" | "varargs32" | "varargs64" | "valist" | "noticeargs" => {
                    let staged = ty == "noticeargs";
                    let dispatch = invoke == "invoke_visitors";
                    let stateful = dispatch || staged;
                    assert!(i > 0 && i + 1 == arguments.len());
                    assert!(invoke == "invoke_once" || (dispatch && matches!(ty, "varargs" | "valist") && kind == "void"));
                    if staged {
                        assert!(shared && !dispatch && kind == "i32");
                        store += "if code == 0 { publish_code_notice(pending_notice); }";
                    }
                    assert!(exports.contains(format!("{name}_types").as_str()));
                    if !helper {
                        print!("{}", include_str!("variadic_host.rs"));
                        helper = true;
                    }
                    exported = format!("kujo_va_{name}");
                    ordered = matches!(ty, "varargs" | "valist");
                    let slots = if ordered {
                        prelude += "let mut ordered = OrderedOutputs::default();";
                        "Some(&mut ordered)"
                    } else { "None" };
                    let destination = if ty == "varargs32" {
                        assert!(outputs.is_empty() && kind == "i32");
                        outputs.push("destination".to_string());
                        layout.push('o');
                        store += "if !destination.is_null() && values[0] != i64::MIN { unsafe { destination.write_unaligned(values[0] as i32); } }";
                        "Some(&mut destination),None"
                    } else if ty == "varargs64" {
                        assert!(outputs.is_empty() && kind == "i32");
                        outputs.push("wide".to_string());
                        layout.push('q');
                        store += "if code == 0 && !wide.is_null() { unsafe { wide.write_unaligned(values[0] as u64); } }";
                        "None,Some(&mut wide)"
                    } else {
                        "None,None"
                    };
                    gather = format!(r#"let mut args=args;
                        #[allow(unused_mut,unused_variables)]
                        let mut destination: *mut i32 = std::ptr::null_mut();
                        #[allow(unused_mut,unused_variables)]
                        let mut wide: *mut u64 = std::ptr::null_mut();
                        #[allow(unused_variables)]
                        let pending_notice=unsafe {{collect_arguments("{name}_types",&mut args,{arg},pull,{destination},{slots},{stateful},{staged})?}};"#);
                    "*mut std::ffi::c_void,pull:Pull"
                }
                "u8" => {
                    inputs.push(format!("Value::Int({arg} as i64)"));
                    "u8"
                }
                "i32" => {
                    inputs.push(format!("Value::Int({arg} as i64)"));
                    "i32"
                }
                "i64" => {
                    inputs.push(format!("Value::Int({arg})"));
                    "i64"
                }
                "f64" => {
                    inputs.push(format!("Value::Float({arg})"));
                    "f64"
                }
                token if token.starts_with("callbacks:") => {
                    assert!(i > 0 && arguments[0] == "handle" && kind == "i32");
                    let mut packet = vec![format!("Value::Int({arg} as usize as i64)")];
                    // Successful installation publishes all slots together.
                    // Preserve identity within this record before publication.
                    prelude += &format!("let mut pending{i}:Vec<(Registered,i64)>=Vec::new();");
                    for (n, slot) in token[10..].split(',').enumerate() {
                        let (signature, index) = slot.split_once('@').expect("signature@word");
                        let index = index.parse::<u16>().expect("callback word offset");
                        let variant = match signature {
                            "child" => "Child",
                            "number" => "Number",
                            "field" => "Field",
                            "object_name" => "ObjectName",
                            "vector_i64" => "VectorI64",
                            "vector_i64_message" => "VectorI64Message",
                            "batch" => "Batch",
                            "resolver" => "Resolver",
                            "frame" => "Frame",
                            "factory" => "Factory",
                            "poll" => "Poll",
                            _ => panic!("unknown callback signature"),
                        };
                        let key = format!("slot{i}_{n}");
                        prelude += &format!(
                            "let {key}=if {arg}.is_null() {{None}} else {{
                                unsafe {{ {arg}.add({index}).cast::<Option<{variant}>>().read() }}.map(Registered::{variant})
                            }};
                            let t{key}=if let Some(cb)={key} {{
                                if let Some(id)=pending{i}.iter().find_map(|(f,id)|f.same(cb).then_some(*id)) {{
                                    id
                                }} else {{
                                    let id=visitor_token(a0 as usize as i64,Some(cb))?;
                                    pending{i}.push((cb,id));
                                    id
                                }}
                            }} else {{0}};"
                        );
                        packet.push(format!("Value::Int(t{key})"));
                        store += &format!(
                            "if code==0 {{if let Some(cb)={key} {{
                                VISITORS.with(|m|m.borrow_mut().insert(t{key},(a0 as usize as i64,cb)));
                            }}}}"
                        );
                    }
                    inputs.push(format!("Value::Array(vec![{}].into())", packet.join(",")));
                    "*const usize"
                }
                "vectors" => {
                    assert_eq!(invoke, "invoke_once");
                    invoke = "invoke_vectors";
                    extra = format!("{arg},ctx{i}");
                    "Option<PairCallback>"
                }
                "named_predicate" | "tagged_object" | "object_predicate" | "byte_sink" | "byte_source" => {
                    let owner = if matches!(ty, "byte_sink" | "byte_source") {
                        assert_eq!(invoke, "invoke_vectors");
                        // Scoped binary callbacks need no persistent registration.
                        "0"
                    } else {
                        assert!(i > 0 && arguments[0] == "handle");
                        assert!(matches!(invoke, "invoke_vectors" | "invoke_visitors"));
                        "a0 as usize as i64"
                    };
                    let (variant, native) = match ty {
                        "named_predicate" => ("NamedPredicate", "Option<NamedPredicate>"),
                        "object_predicate" => ("ObjectPredicate", "Option<ObjectPredicate>"),
                        "byte_source" => ("ByteSource", "Option<ByteSource>"),
                        "byte_sink" => ("ByteSink", "Option<ByteSink>"),
                        _ => ("TaggedObject", "Option<TaggedObject>"),
                    };
                    prelude += &format!(
                        "let cb{i}={arg}.map(Registered::{variant});let token{i}=visitor_token({owner},cb{i})?;let _scope{i}=CallVisitor::enter(token{i},cb{i})?;"
                    );
                    inputs.push(format!("Value::Int(token{i})"));
                    native
                }
                "visitor" | "notice" | "tagged_event" | "tagged_notice" | "tagged_notice16" | "filter4" | "progress" | "pair_bytes"
                | "measured_notice" | "paired_notice" | "range_notice" | "named_status" | "named_u32x3"
                | "finalizer" | "destructor" | "eager_destructor" | "poll" | "stored_named_predicate" => {
                    assert!(i > 0);
                    let (variant, native) = match ty {
                        "destructor" | "eager_destructor" => ("Destructor", "Option<Finalizer>"),
                        "finalizer" => ("Finalizer", "Option<Finalizer>"),
                        "tagged_event" => ("TaggedEvent", "Option<TaggedEvent>"),
                        "tagged_notice" => ("TaggedNotice", "Option<TaggedNotice>"),
                        "tagged_notice16" => ("TaggedNotice16", "Option<TaggedNotice16>"),
                        "measured_notice" => ("MeasuredNotice", "Option<MeasuredNotice>"),
                        "paired_notice" => ("PairedNotice", "Option<PairedNotice>"),
                        "range_notice" => ("RangeNotice", "Option<RangeNotice>"),
                        "named_u32x3" => ("NamedU32x3", "Option<NamedU32x3>"),
                        "named_status" => ("NamedStatus", "Option<NamedStatus>"),
                        "notice" => ("Notice", "Option<Notice>"),
                        "pair_bytes" => ("PairBytes", "Option<PairBytes>"),
                        "stored_named_predicate" => ("NamedPredicate", "Option<NamedPredicate>"),
                        "poll" => ("Poll", "Option<Poll>"),
                        "progress" => ("Progress", "Option<Progress>"),
                        "filter4" => ("Filter4", "Option<Filter4>"),
                        _ => ("Visitor", "Option<Visitor>"),
                    };
                    if ty == "eager_destructor" {
                        assert!(invoke == "invoke_visitors" && kind == "i32");
                        prelude += &format!("let _pending{i}=CallVisitor::enter(token{i}?,cb{i})?;");
                    }
                    let success = if kind == "handle" { "true" } else { "code==0" };
                    init+=&format!("let cb{i}={arg}.map(Registered::{variant});let token{i}=visitor_token(a0 as usize as i64,cb{i});");
                    inputs.push(format!("Value::Int(token{i}?)"));
                    if ty == "stored_named_predicate" {
                        assert_eq!(arguments[0], "handle");
                        assert!(matches!(kind, "i32" | "void"));
                        store+="if code==0 {VISITORS.with(|m|m.borrow_mut().retain(|_,v|v.0!=a0 as usize as i64 || !matches!(v.1,Registered::NamedPredicate(_))));}";
                    }
                    store+=&format!("if {success} {{if let Some(cb)=cb{i} {{VISITORS.with(|m|m.borrow_mut().insert(token{i}?,(a0 as usize as i64,cb)));}}}}");
                    native
                }
                "stored_byte_source" => {
                    assert!(i == 1 && arguments[0] == "out" && kind == "i32" && invoke == "invoke_once");
                    prelude += "if a0.is_null() {return None;} let source=a1.map(Registered::ByteSource);let source_token=visitor_token(0,source)?;";
                    inputs.push("Value::Int(source_token)".to_string());
                    store += "if code==0 && values[0]!=0 {if let Some(cb)=source {VISITORS.with(|m|m.borrow_mut().insert(source_token,(values[0],cb)));}}";
                    "Option<ByteSource>"
                }
                "forget_if" => {
                    assert!(i == 0 && arguments.len() == 1 && kind == "i32" && invoke == "invoke_once");
                    inputs.push("Value::Int(a0 as usize as i64)".into());
                    outputs.push(arg.clone());
                    layout.push('f');
                    store += "if values[0]==1 {forget_visitors(a0 as usize as i64);clear_buffers(a0 as usize as i64,true);}";
                    "*mut std::ffi::c_void"
                }
                "forget" => {
                    assert_eq!(i, 0);
                    inputs.push("Value::Int(a0 as usize as i64)".into());
                    store+="if code==0 {forget_visitors(a0 as usize as i64);clear_buffers(a0 as usize as i64,true);}";
                    "*mut std::ffi::c_void"
                }
                s if s.starts_with("lease64:") || s.starts_with("copy64:") => {
                    let mut parts = s.split(':');
                    let borrowed = parts.next().unwrap() == "lease64";
                    let tag = parts.next().unwrap().parse::<isize>().unwrap();
                    let max = parts.next().unwrap().parse::<i32>().unwrap();
                    assert!(max >= 0 && parts.next().is_none());
                    let binding = if borrowed {
                        assert!(slot.is_some() && lease.is_none());
                        lease = Some("Some(lease)");
                        "lease".to_string()
                    } else {
                        format!("copy{i}")
                    };
                    init += &format!(
                        "let {binding}=Lease{{snapshot:None,loan:None,data:{arg} as usize,release:r{i},copy_tag:Some({tag})}};"
                    );
                    inputs.push(format!(
                        "if {arg}.is_null() {{Value::Null}} else if n{i}>{max}u64 {{Value::Int(-1)}} else {{unsafe {{{binding}.copy(n{i} as i32,false)?}}}}"
                    ));
                    "*const u8"
                }
                s if s.starts_with("copy:") || s.starts_with("copyz:") || s.starts_with("copy16z:") => {
                    let tag = s.split_once(':').unwrap().1.parse::<isize>().unwrap();
                    let wide = s.starts_with("copy16z:");
                    let guard = if wide { "_copy" } else { "copy" };
                    init += &format!(
                        "let {guard}{i}=Lease{{snapshot:None,loan:None,data:{arg} as usize,release:r{i},copy_tag:Some({tag})}};"
                    );
                    if wide {
                        inputs.push(format!("unsafe {{ units16({arg}, n{i})? }}"));
                    } else {
                        inputs.push(format!(
                            "unsafe {{copy{i}.copy(n{i},{})?}}",
                            s.starts_with("copyz:")
                        ));
                    }
                    "*const u8"
                }
                "opaque" => {
                    assert_eq!(arguments.first(), Some(&"handle"));
                    assert!(lease.is_none() && arguments.last() == Some(&"release"));
                    let end = arguments.len()-1;
                    assert!(i < end && arguments[i+1..end].iter().all(|t| matches!(*t, "zbytes" | "utf8" | "i32")));
                    if slot.is_none() {
                        assert_eq!(i, 1);
                        slot = Some("0".to_string());
                    } else {
                        assert_eq!(i, 2);
                    }
                    lease = Some("Some(lease)");
                    init += &format!(
                        "let lease=Lease{{snapshot:None,loan:None,data:{arg} as usize,release:a{end}.map_or(0, |f| f as usize),copy_tag:None}};"
                    );
                    inputs.push(format!("Value::Int({arg} as usize as i64)"));
                    "*mut std::ffi::c_void"
                }
                "release" => {
                    assert_eq!(i+1, arguments.len());
                    assert!(arguments.contains(&"opaque"));
                    "Option<Finalizer>"
                }
                s if s == "slot" || s.starts_with("slot-clear:") => {
                    if let Some(raw) = s.strip_prefix("slot-clear:") {
                        let mut statuses = Vec::new();
                        for text in raw.split(',') {
                            let status = text.parse::<i32>().expect("invalid slot-clear status");
                            assert!(status != 0 && !statuses.contains(&status) && kind == "i32" && arguments[0] == "handle", "invalid slot-clear signature");
                            statuses.push(status);
                        }
                        clear_status = Some(statuses);
                    }
                    assert_eq!(i, 1);
                    assert!(slot.is_none());
                    slot = Some(arg.clone());
                    inputs.push(format!("Value::Int({arg} as i64)"));
                    "i32"
                }
                "takeleases" => {
                    assert_eq!(arguments.as_slice(), &["handle", "takeleases"]);
                    assert_eq!(kind, "i32");
                    assert_ne!(fallback, "0");
                    inputs.push(format!("Value::Int({arg} as usize as i64)"));
                    store += "if code==0 {take_leases(a0 as usize as i64,a1 as usize as i64);}";
                    "*mut std::ffi::c_void"
                }
                "invalidate" | "unlease" | "dispose" => {
                    assert_eq!(i, 0);
                    inputs.push(format!("Value::Int({arg} as usize as i64)"));
                    if ty != "unlease" {
                        store +=
                            &format!("clear_buffers({arg} as usize as i64,{});", ty == "dispose");
                    }
                    if ty != "invalidate" {
                        store += &format!("clear_leases({arg} as usize as i64);");
                    }
                    "*mut std::ffi::c_void"
                }
                "units16" => {
                    inputs.push(format!("unsafe {{ units16({arg},-1)? }}"));
                    "*const u8"
                }
                s if s.starts_with("lease:")
                    || s.starts_with("leasez:")
                    || s.starts_with("lease16z:") =>
                {
                    assert!(slot.is_some() && lease.is_none());
                    let tag = s.split_once(':').unwrap().1.parse::<isize>().unwrap();
                    init += &format!(
                        "let lease=Lease{{snapshot:None,loan:None,data:{arg} as usize,release:r{i},copy_tag:Some({tag})}};"
                    );
                    if s.starts_with("lease16z:") {
                        inputs.push(format!("unsafe {{units16({arg}, n{i})?}}"));
                    } else {
                        inputs.push(format!(
                            "unsafe {{lease.copy(n{i},{})?}}",
                            s.starts_with("leasez:")
                        ));
                    }
                    lease = Some("Some(lease)");
                    "*const u8"
                }
                record if record.starts_with("record:") => {
                    let id = &record[7..];
                    assert!(records.contains(id), "unknown record");
                    inputs.push(format!("Value::Int(std::ptr::addr_of!(RECORD_{id}) as usize as i64)"));
                    continue;
                }
                "owned_sample" => {
                    assert_eq!(i + 1, arguments.len());
                    assert_eq!(invoke, "invoke_once");
                    assert!(arguments[..i].iter().all(|s| matches!(*s, "i32" | "out32" | "out64" | "optout32" | "optcount64")));
                    assert!(exports.contains(format!("{name}_reset").as_str()));
                    gather = format!(r#"let mut args=args;
                        let (mask, _) = invoke_once("{name}_reset", args.clone(), 0, "i64", None)?;
                        args.push(owned_sample(mask)?);"#);
                    continue;
                }
                token if token.starts_with("owned_except:") => {
                    let key = retire_key.expect("owned_except requires pool_bound");
                    inputs.push(format!("owned_except({key})?"));
                    continue;
                }
                "owned_bytes" => {
                    assert_eq!(arguments.len(), 1, "owned_bytes takes no foreign arguments");
                    inputs.push("owned_bytes()?".to_string());
                    continue;
                }
                "extent" => {
                    inputs.push(format!("owned_extent({arg} as usize)?"));
                    "*const std::ffi::c_void"
                }
                "release_owned" => {
                    assert_eq!(kind, "void");
                    inputs.push(format!("Value::Int({arg} as usize as i64)"));
                    store += &format!("if code==0 {{owned_resize({arg} as usize,0,None)?;}}");
                    "*mut std::ffi::c_void"
                }
                "editbuf" | "viewbuf" => {
                    let key = format!("{arg} as usize as i64");
                    inputs.push(format!("Value::Int({key})"));
                    inputs.push(format!("edited_bytes({key})"));
                    if ty == "editbuf" {
                        unpin += &format!("BUFFERS.with(|m| m.borrow_mut().remove(&({key},0,false)));");
                    }
                    "*mut std::ffi::c_void"
                }
                "handle" | "slot0" => {
                    if ty == "slot0" {
                        assert!(i == 0 && kind == "void" && invoke == "invoke_once");
                        slot = Some("0".to_string());
                    }
                    inputs.push(format!("Value::Int({arg} as usize as i64)"));
                    "*mut std::ffi::c_void"
                }
                token if token.starts_with("bytes:") => {
                    let count = buffer_count(&token[6..], &arguments, true);
                    inputs.push(format!("unsafe {{ copy_bytes({arg}, {count})? }}"));
                    "*const u8"
                }
                s if s == "zbytes" || s.starts_with("zbytes:") => {
                    let limit = if let Some(field) = s.strip_prefix("zbytes:") {
                        let index: usize = field.parse().expect("invalid length argument");
                        assert_eq!(arguments.get(index), Some(&"i32"));
                        format!("Some(a{index})")
                    } else {
                        "None".to_owned()
                    };
                    inputs.push(format!("unsafe {{ zbytes({arg}, {limit})? }}"));
                    "*const u8"
                }
                "label_parent" => {
                    inputs.push(format!("label_parent({arg})"));
                    "*const u8"
                }
                "label_or_retained" => {
                    inputs.push(format!("label_or_retained({arg})"));
                    "*const u8"
                }
                "retained_key" => {
                    inputs.push(format!("retained_key({arg})"));
                    "*const u8"
                }
                "dispose_retained" => {
                    assert!(
                        arguments.len() == 1 && kind == "void" && invoke == "invoke_once",
                        "dispose_retained requires one direct void input"
                    );
                    // The input is a borrowed address, not the owner's handle.
                    // Resolve it once before invoking Kujo. Only a successful
                    // status retires the owner's pins and then its input leases.
                    prelude += "let retained = retained_key(a0);";
                    inputs.push("retained.clone()".into());
                    store += r#"
                    if code == 0 {
                        if let Value::Array(key) = retained {
                            if let [Value::Int(owner), _] = key.as_slice() {
                                clear_buffers(*owner, true);
                                clear_leases(*owner);
                            }
                        }
                    }"#;
                    "*const u8"
                }
                "framekey" => {
                    inputs.push(format!("frame_key({arg} as usize)"));
                    "*const std::ffi::c_void"
                }
                token if token.starts_with("utf8v:") => {
                    let mut parts = token[6..].split(':');
                    let index = parts.next().unwrap().parse::<usize>().expect("utf8v count index");
                    assert_eq!(arguments.get(index), Some(&"i32"), "utf8v count must be i32");
                    let width = parts.next().and_then(|s| s.parse::<usize>().ok()).expect("utf8v width");
                    let max = parts.next().and_then(|s| s.parse::<i32>().ok()).expect("utf8v maximum");
                    assert!(width > 0 && max >= 0 && parts.next().is_none(), "invalid utf8v dimensions");
                    let slots = width.checked_mul(max as usize).expect("utf8v slot overflow");
                    std::alloc::Layout::array::<*const i8>(slots).expect("utf8v pointer size overflow");
                    inputs.push(format!("unsafe {{ counted_text_vector({arg}, a{index}, {width}, {max})? }}"));
                    "*const *const i8"
                }
                "utf8v" => {
                    inputs.push(format!("unsafe {{ text_vector({arg})? }}"));
                    "*const *const i8"
                }
                "utf8" => {
                    inputs.push(format!("unsafe {{ text({arg}, -1)? }}"));
                    "*const i8"
                }
                "units16span" => {
                    span_index.get_or_insert(i);
                    inputs.push(format!("unsafe {{ units16span({arg}.cast(), n{i})? }}"));
                    "*const i8"
                }
                token if token.starts_with("rawpair:") || token.starts_with("textpair:") => {
                    let limit = token.split_once(':').unwrap().1.parse::<i32>().expect("pair limit");
                    assert!(limit > 0 && limit < i32::MAX);
                    let neg = if token.starts_with("textpair:") {
                        format!("unsafe {{ zbytes({arg}, Some({limit}+1))? }}")
                    } else {
                        "Value::Null".to_string()
                    };
                    inputs.push(format!("if n{i}<0 {{ {neg} }} else if n{i}>{limit} {{Value::Null}} else {{unsafe {{copy_bytes({arg}, n{i})?}}}}"));
                    inputs.push(format!("Value::Int(i64::from(n{i}))"));
                    "*const u8"
                }
                "boundedspan" => {
                    span_index.get_or_insert(i);
                    inputs.push(format!("unsafe {{ boundedspan({arg}.cast(), n{i})? }}"));
                    "*const i8"
                }
                "span" | "bytespan" => {
                    span_index.get_or_insert(i);
                    if ty == "bytespan" {
                        inputs.push(format!(
                            "unsafe {{ zbytes({arg}.cast(), (n{i} >= 0).then_some(n{i}))? }}"
                        ));
                    } else {
                        inputs.push(format!("unsafe {{ text({arg}, n{i})? }}"));
                    }
                    "*const i8"
                }
                "yield_fill:0" => {
                    assert_eq!(arguments.as_slice(), ["i32", "yield_fill:0"]);
                    assert_eq!(invoke, "invoke_once");
                    assert!(matches!(kind, "i32" | "void"));
                    invoke = "invoke_yield_fill";
                    extra = format!("{arg},a0");
                    "*mut u8"
                }
                token if token.starts_with("fill:") => {
                    let count = buffer_count(&token[5..], &arguments, false);
                    assert_eq!(invoke, "invoke_once");
                    assert!(matches!(kind, "i32" | "void"));
                    assert!(arguments.iter().all(|s| matches!(*s, "handle" | "i32" | "i64" | "utf8") || s.starts_with("record:") || s.starts_with("fill:")));
                    invoke = "invoke_fill";
                    extra = format!("{arg},{count},&mut OrderedOutputs::default()");
                    "*mut u8"
                }
                "outdouble" => {
                    let index = outputs.len();
                    outputs.push(arg.clone());
                    layout.push('d');
                    store += &format!(
                        "if !{arg}.is_null() {{unsafe {{ {arg}.write_unaligned(f64::from_bits(values[{index}] as u64)); }} }}"
                    );
                    "*mut f64"
                }
                "optcount64" => {
                    let index = outputs.len();
                    outputs.push(arg.clone());
                    layout.push('n');
                    store += &format!(
                        "if !{arg}.is_null() && values[{index}] >= 0 {{unsafe {{ {arg}.write_unaligned(values[{index}]); }} }}"
                    );
                    "*mut i64"
                }
                token if token.starts_with("exchange32:") => {
                    let (slot, tag) = token[11..].split_once(':').expect("exchange selector");
                    let slot = slot.parse::<usize>().expect("selector index");
                    assert!(slot < i && arguments[slot] == "i32");
                    let (tag, write_only) = tag.split_once(':').map_or((tag, None), |(r, w)| (r, Some(w)));
                    let mut tags = tag.split(',').map(|s| {
                        s.parse::<i32>().expect("selector value").to_string()
                    }).collect::<Vec<_>>().join("|");
                    let index = outputs.len();
                    outputs.push(arg.clone());
                    layout.push('o');
                    inputs.push(format!("if matches!(a{slot},{tags}) && !{arg}.is_null() {{Value::Int(i64::from(unsafe {{ {arg}.read_unaligned() }}))}} else {{Value::Null}}"));
                    let (write_only, text) = match write_only.and_then(|v| v.split_once(':')) {
                        Some((w, t)) => (Some(w), Some(t)),
                        None => (write_only, None),
                    };
                    if let Some(extra) = write_only {
                        for value in extra.split(',') {
                            let value = value.parse::<i32>().expect("write-only selector").to_string();
                            assert!(!tags.split('|').any(|v| v == value), "overlapping selectors");
                            tags.push('|');
                            tags.push_str(&value);
                        }
                    }
                    if let Some(text) = text {
                        let selector = text.parse::<i32>().expect("owned selector");
                        assert!(!tags.split('|').any(|v| v == selector.to_string()), "overlapping selectors");
                        let test = format!("a{slot}=={selector}");
                        // The selector chooses the destination width. No read or initialization
                        // is valid on this branch. A null result leaves the buffer untouched.
                        store += &format!("if {test} && !{arg}.is_null() && values[{index}]!=0 {{unsafe {{ {arg}.cast::<*mut i8>().write_unaligned(values[{index}] as usize as *mut i8); }} }}");
                        selected_text = Some((test, arg.clone()));
                    }
                    store += &format!("if matches!(a{slot},{tags}) && !{arg}.is_null() && values[{index}] != i64::MIN {{unsafe {{ {arg}.write_unaligned(values[{index}] as i32); }} }}");
                    "*mut i32"
                }
                "optout32" => {
                    let index = outputs.len();
                    outputs.push(arg.clone());
                    layout.push('o');
                    store += &format!(
                        "if !{arg}.is_null() && values[{index}] != i64::MIN {{unsafe {{ {arg}.cast::<i32>().write_unaligned(values[{index}] as i32); }} }}"
                    );
                    "*mut std::ffi::c_void"
                }
                "outstrings" => {
                    assert!(string_vector.is_none(), "one outstrings per export");
                    string_vector = Some(arg.clone());
                    let index = outputs.len();
                    outputs.push(arg.clone());
                    layout.push('v');
                    init += &format!(
                        "if !{arg}.is_null() {{unsafe {{ {arg}.write(std::ptr::null_mut()); }} }}"
                    );
                    store += &format!(
                        "if !{arg}.is_null() {{unsafe {{ {arg}.write(values[{index}] as usize as *mut *mut i8); }} }}"
                    );
                    "*mut *mut *mut i8"
                }
                "optoutpacket" => {
                    assert!(owned_output.is_none() && layout.is_empty() && arguments.get(i+1)==Some(&"optout32"),
                        "optoutpacket requires a following optout32");
                    let count = format!("a{}", i+1);
                    owned_output = Some(arg.clone());
                    outputs.push(arg.clone());
                    layout.push('r');
                    init += &format!(
                        "if !{arg}.is_null() && !{count}.is_null() {{ unsafe {{ {arg}.write(std::ptr::null_mut()); {count}.cast::<i32>().write_unaligned(0); }} }}"
                    );
                    store += &format!(
                        "if !{arg}.is_null() && !{count}.is_null() {{ unsafe {{ {arg}.write(values[0] as usize as *mut std::ffi::c_void); }} }}"
                    );
                    "*mut *mut std::ffi::c_void"
                }
                "outpacket" => {
                    assert!(owned_output.is_none() && layout == "i", "outpacket requires one preceding out32");
                    owned_output = Some(arg.clone());
                    outputs.push(arg.clone());
                    layout.push('r');
                    init += &format!(
                        "if !{arg}.is_null() {{unsafe {{ {arg}.write(std::ptr::null_mut()); }} }}"
                    );
                    store += &format!(
                        "if !{arg}.is_null() {{unsafe {{ {arg}.write(values[1] as usize as *mut std::ffi::c_void); }} }}"
                    );
                    "*mut *mut std::ffi::c_void"
                }
                "outowned" => {
                    assert!(owned_output.is_none(), "one outowned per export");
                    owned_output = Some(arg.clone());
                    let index = outputs.len();
                    outputs.push(arg.clone());
                    layout.push('a');
                    init += &format!(
                        "if !{arg}.is_null() {{unsafe {{ {arg}.write(std::ptr::null_mut()); }} }}"
                    );
                    store += &format!(
                        "if !{arg}.is_null() {{unsafe {{ {arg}.write(values[{index}] as usize as *mut i8); }} }}"
                    );
                    "*mut *mut i8"
                }
                "out32" | "out64" | "outbuf" => {
                    let index = outputs.len();
                    outputs.push(arg.clone());
                    let (symbol, native, zero, cast) = if ty == "out32" {
                        ('i', "*mut i32", "0", "i32")
                    } else if ty == "out64" {
                        ('q', "*mut i64", "0", "i64")
                    } else {
                        ('b', "*mut *const u8", "std::ptr::null()", "*const u8")
                    };
                    layout.push(symbol);
                    init += &format!("if !{arg}.is_null() {{unsafe {{ {arg}.write({zero}); }} }}");
                    store += &format!(
                        "if !{arg}.is_null() {{unsafe {{ {arg}.write(values[{index}] as {cast}); }} }}"
                    );
                    native
                }
                "optional_tail" => {
                    let j = span_index.expect("optional_tail needs preceding span");
                    let index = outputs.len();
                    outputs.push(arg.clone());
                    layout.push('t');
                    store += &format!(
                        "if !{arg}.is_null() && values[{index}] >= 0 {{unsafe {{ {arg}.write(a{j}.wrapping_add(values[{index}] as usize).cast_mut()); }} }}"
                    );
                    "*mut *mut i8"
                }
                "out" | "outkey" | "tail" => {
                    if ty == "outkey" { inputs.push(format!("Value::Int({arg} as usize as i64)")); }
                    layout.push('p');
                    init += &format!(
                        "if !{arg}.is_null() {{unsafe {{ {arg}.write(std::ptr::null_mut()); }} }}"
                    );
                    let index = outputs.len();
                    outputs.push(arg.clone());
                    let ptr = if ty == "tail" {
                        let j = span_index.expect("tail needs preceding span");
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
            // A single-slot owner only needs retirement bookkeeping for
            // inputs with a live callback. Preserve the payload separately.
            if arguments.first() == Some(&"slot0") && ty.starts_with("lease") {
                let payload = inputs.pop().expect("byte input");
                let scanned=if scan_flag { ",Value::Bool(n1<0)" } else { "" };
                if let Some(selector) = lend {
                    let option = if arguments.len()==3 { "a2 as i64" } else { "0" };
                    let max = if ty.starts_with("lease64:") { ty.rsplit(':').next().unwrap().parse::<i32>().unwrap() } else { i32::MAX };
                    let unit = if ty.starts_with("lease16z:") { 2 } else if ty.starts_with("leasez:") { 1 } else { 0 };
                    let prefix = pair.is_some();
                    let managed = managed.is_some();
                    // Out-of-range u64 counts are handled by the original bounded copy path.
                    prelude += "let mut lease=lease;";
                    inputs.push(format!("{{let input=if let Some(view)=unsafe {{loan_input(&mut lease,{selector:?},{name:?},a0 as usize as i64,i64::try_from(n1).unwrap_or(i64::MAX),{max},{unit},{prefix},{managed},{option})?}} {{view}} else {{{payload}}};Value::Array(vec![input,Value::Int((lease.needs_release()||lease.loan.is_some()) as i64){scanned}].into())}}"));
                } else {
                    inputs.push(format!("Value::Array(vec![{payload}, Value::Int(lease.needs_release() as i64){scanned}].into())"));
                }
            }
            if heap_input && ((copy_room && i==2) ||
                (!copy_room && i==0 && matches!(ty,"utf8"|"units16")) ||
                (!copy_room && i==1 && matches!(ty,"boundedspan"|"units16span"))) {
                let fallback = inputs.pop().unwrap();
                let mode = ty.split(':').next().unwrap();
                let length = if i==0 { "-1".to_string() } else {format!("n{i} as i32")};
                let mut check = format!("!{arg}.is_null()");
                if copy_room {
                    check += " && lease.copy_tag==Some(lease.release as isize)";
                    if mode=="lease64" {
                        let max=ty.rsplit(':').next().unwrap().parse::<i32>().unwrap();
                        check += &format!(" && n{i}<={max}u64");
                    }
                }
                let retain = if heap_slot {
                    prelude += "let mut lease=lease;";
                    "Some(&mut lease)"
                } else { "None" };
                inputs.push(format!("if let Some(heap)=({check}).then(active_heap).flatten() {{unsafe {{heap_input(heap,{arg}.cast(),{length},{mode:?},{retain})?}}}} else {{{fallback}}}"));
            }
            params.push(format!("{arg}:{native}"));
            if ty.starts_with("lease64:") || ty.starts_with("copy64:") {
                params.push(format!("n{i}:u64"));
                params.push(format!("r{i}:usize"));
            }
            if ty.starts_with("copy:")
                || ty.starts_with("copyz:")
                || ty.starts_with("copy16z:")
                || ty.starts_with("lease:")
                || ty.starts_with("leasez:")
                || ty.starts_with("lease16z:")
            {
                params.push(format!("n{i}:i32"));
                params.push(format!("r{i}:usize"));
            }
            if ty == "vectors" {
                params.push(format!("ctx{i}:*mut std::ffi::c_void"));
            }
            if matches!(ty, "span" | "bytespan" | "boundedspan" | "units16span") || ty.starts_with("rawpair:") || ty.starts_with("textpair:") {
                params.push(format!("n{i}:i32"));
            }
        }
        if let Some(index) = slot {
            let next = if retire_input {
                assert!(lease.is_some() && invoke=="invoke_once" && outputs.is_empty());
                "if _values.is_empty() { Some(lease) } else { None }"
            } else { lease.unwrap_or("None") };
            store += &format!(
                "if code==0 {{replace_lease((a0 as usize as i64,{index} as i64),{next});}}"
            );
            if arguments.first() == Some(&"slot0") && lease.is_some() {
                store += "else if code == -1 { drop(lease); replace_lease((a0 as usize as i64,0),None); }";
            }
            if let Some(statuses) = clear_status {
                let check = statuses.iter().map(|n| format!("code=={n}")).collect::<Vec<_>>().join(" || ");
                store += &format!(
                    "else if {check} {{replace_lease((a0 as usize as i64,{index} as i64),None);}}"
                );
            }
        }
        let typed;
        let invoke_kind = if let Some((test, arg)) = selected_text {
            assert_eq!(layout, "o", "selected text must be the only output");
            assert_eq!(kind, "i32");
            assert!(invoke == "invoke_once" && !pool_bound && pool_effect.is_none() && !retire_input && !release_slot);
            typed = format!(r#"if {test} {{ if {arg}.is_null() {{"outputs:x"}} else {{"outputs:a"}} }} else {{"outputs:o"}}"#);
            typed.as_str()
        } else if retire_input {
            r#""retire_input""#
        } else if release_slot {
            typed = format!("\"release_slot:{kind}\"");
            typed.as_str()
        } else if let Some(effect) = pool_effect {
            assert!(!pool_bound && invoke == "invoke_once" && outputs.is_empty());
            typed = format!("{effect:?}");
            typed.as_str()
        } else if pool_bound {
            typed = match retire_key {
                Some(key) => format!("\"pool_bound:{kind}:{key}\""),
                None => format!("\"pool_bound:{kind}\""),
            };
            typed.as_str()
        } else if layout == "ro" {
            assert_eq!(kind, "i32", "packet status");
            assert!(matches!(invoke, "invoke_once" | "invoke_visitors" | "invoke_vectors"));
            let arg = owned_output.expect("packet destination");
            let count = &outputs[1];
            typed = format!(r#"if {arg}.is_null() || {count}.is_null() {{"outputs:zo"}} else {{"outputs:ro"}}"#);
            typed.as_str()
        } else if layout.contains('r') {
            assert_eq!(kind, "i32", "packet status");
            assert_eq!(layout, "ir", "packet length and address only");
            assert_eq!(invoke, "invoke_once", "packet requires a direct call");
            let arg = owned_output.expect("packet destination");
            typed = format!(r#"if {arg}.is_null() {{"outputs:iz"}} else {{"outputs:ir"}}"#);
            typed.as_str()
        } else if let Some(vector) = string_vector {
            assert_eq!(kind, "i32", "outstrings requires an i32 status");
            assert!(matches!(invoke, "invoke_once" | "invoke_vectors" | "invoke_visitors"));
            let skip = layout.replace('v', "y");
            typed = if let Some(text) = owned_output {
                let both = skip.replace('a', "x");
                let vector_only = layout.replace('a', "x");
                format!(r#"match ({vector}.is_null(),{text}.is_null()) {{
                    (true,true)=>"outputs:{both}",(false,true)=>"outputs:{vector_only}",
                    (true,false)=>"outputs:{skip}",(false,false)=>"outputs:{layout}"
                }}"#)
            } else {
                format!(r#"if {vector}.is_null() {{"outputs:{skip}"}} else {{"outputs:{layout}"}}"#)
            };
            typed.as_str()
        } else if let Some(arg) = owned_output {
            assert_eq!(kind, "i32", "outowned requires an i32 status");
            assert!(matches!(invoke, "invoke_once" | "invoke_vectors" | "invoke_visitors"));
            // Select a static layout per destination. A discarded string
            // still has its type checked, but never enters the owned pool.
            let discard = layout.replace('a', "x");
            typed = format!(r#"if {arg}.is_null() {{"outputs:{discard}"}} else {{"outputs:{layout}"}}"#);
            typed.as_str()
        } else if kind == "owned" && layout == "q" {
            assert_eq!(invoke, "invoke_once", "owned length requires a direct call");
            r#""owned_length""#
        } else if layout.contains(['i', 'b', 'o', 'q', 'n', 'd', 'f', 't']) {
            assert_eq!(kind, "i32", "typed outputs require an i32 status");
            assert!(
                invoke == "invoke_once"
                    || (force_status && invoke == "invoke_visitors"
                        && (layout.bytes().all(|b| b == b'o')
                            || (layout.contains('t') && layout.bytes().all(|b| matches!(b, b'p' | b't'))))),
                "typed outputs require a direct call or a status visitor with optout32 outputs or optional tails and pointers"
            );
            typed = format!(r#""outputs:{layout}""#);
            typed.as_str()
        } else if kind == "write_z" {
            assert!(!gather.is_empty() && invoke == "invoke_once" && outputs.is_empty());
            invoke = "invoke_fill";
            extra = "a1.cast::<u8>(),a0".to_string();
            r#""write_z""#
        } else if kind == "write" {
            assert!(!gather.is_empty());
            r#""write""#
        } else {
            typed = format!("{kind:?}");
            typed.as_str()
        };
        let invoke_kind = if copy_room {
            assert!(invoke == "invoke_once" && lease.is_some() && !measure && outputs.is_empty());
            inputs.push("Value::Bool(lease.copy_tag==Some(lease.release as isize))".into());
            if retire_input { r#""copy_room:retire_input""# } else { r#""copy_room:i32""# }
        } else { invoke_kind };
        let invoke_kind = if heap=="heap_control" { r#""heap_control""# } else { invoke_kind };
        let measured_kind;
        let invoke_kind = if measure {
            assert_eq!(invoke, "invoke_once");
            measured_kind = format!(r#"concat!("measure:",{invoke_kind})"#);
            measured_kind.as_str()
        } else { invoke_kind };
        let convert = if invoke == "invoke_visitors" {
            extra += if ordered { ",Some(ordered)" } else { ",None" };
            convert
        } else if ordered {
            if invoke == "invoke_once" { invoke = "invoke_ordered"; }
            extra += ",&mut ordered";
            let publish = if kind == "owned" {
                "if code != 0 { unsafe { ordered.publish(); } }"
            } else {
                "unsafe { ordered.publish(); }"
            };
            format!("let answer = {convert}?; {publish} Some(answer)")
        } else { convert };
        println!(
            r#"
{visibility}
pub unsafe extern "C" fn {exported}({}) -> {ret} {{
    {acquire}
    {init}
    std::panic::catch_unwind(|| -> Option<{ret}> {{
        {prelude}
        {refresh}
        let args=vec![{}];
        {gather}
        {unpin}
        let (code, _values)={invoke}("{name}", args, {}, {invoke_kind},{extra})?;
        let _ = &_values;
        {release}
        {store}
        {convert}
    }}).ok().flatten().unwrap_or({fallback})
}}"#,

            params.join(","),
            inputs.join(","),
            outputs.len(),
            visibility = if private { "" } else { "#[no_mangle]" },
            store = store.replace("values[", "_values[")
        );
        count += 1;
    }
    assert!(lends.is_empty() && pairs.is_empty() && managed_pairs.is_empty() && resolves.is_empty(),"unknown loan export");
    assert!(guards.is_empty(), "unknown guarded export");
    assert!(observers.is_empty(), "unknown observed export");
    assert!(readers.is_empty(), "unknown observation reader");
    assert!(count > 0, "no exports");
}
