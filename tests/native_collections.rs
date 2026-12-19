use std::process::Command;

fn run(source: &str, mode: &str) -> (String, String) {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("collections.kujo");
    std::fs::write(&file, source).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_kujo"));
    command.arg("run").arg(&file).arg("--scheduler-no-timeout").env("DEBUG_JIT", "1");
    if !mode.is_empty() {
        command.arg(mode);
    }
    let result = command.output().unwrap();
    let err = String::from_utf8_lossy(&result.stderr).to_string();
    assert!(result.status.success(), "{err}");
    (String::from_utf8(result.stdout).unwrap(), err)
}

#[test]
fn dynamic_rows_and_late_failure_preserve_the_input_and_error_order() {
    let src = r#"
        func fold(lines) {
            mut total := 9
            for line in lines {
                let parts := split(line, ":")
                total += to_int(parts[0])*len(parts[1]) + byte_length(parts[1])
            }
            return total
        }
        func scan(lines) {
            mut sum := 0
            for line in lines { if contains(line,"β") { sum += len(line) } }
            return sum
        }
        func decode(text) {
            let rows := parse_json(text)
            mut sum := 0
            for row in rows { sum += row["x"]*len(row["y"]) }
            return sum
        }
        let lines := ["2:β","-1:abc"," 4 :a"]
        print(fold(lines))
        print(scan(lines))
        print(fold([]))
        print(decode("[{\"x\":7,\"y\":\"β\"}]"))
        try { print(fold(["1:a","bad:x"])) } except e { print("conversion") }
        try { print(decode("bad")) } except e { print("syntax") }
        print(fold(lines))
    "#;
    let (out, log) = run(src, "");
    assert_eq!(out, "18\n3\n9\n7\nconversion\nsyntax\n18\n");
    assert_eq!(out, run(src, "--interpreter").0);
    for name in ["fold", "scan", "decode"] {
        assert!(log.contains(&format!("borrowed reduction for Some(\"{name}\")")), "{log}");
    }
    #[cfg(feature = "runtime-jit")]
    for mode in ["--jit", "--auto-jit"] {
        assert_eq!(out, run(src, mode).0);
    }
}

#[cfg(feature = "runtime-jit")]
#[test]
fn private_aggregates_keep_utf8_checked_access_and_scalar_return() {
    let src = r#"
    func rotate(n, x) {
        mut a := [x, 9, 3]
        mut i := 0
        while i < n {
            let k := i%3
            a[k] = (a[k]+i)%31
            i += 1
        }
        return a[0]+a[1]*2+a[2]
    }
    func count(n,x) {
        let lines := ["β|yes","abc|no","😀|yes"]
        mut counts := {"no":x,"yes":0}
        mut i := 0
        while i < n {
            let pair := split(lines[i%3],"|")
            let key := pair[1]
            counts[key] = counts[key]+len(pair[0])+contains(pair[0],"β")
            i += 1
        }
        return counts["yes"]*3+counts["no"]
    }
    func widths(n,x) {
        mut i := 0
        mut total := 0
        while i < n {
            let text := to_json([x,i])
            total += len(text)
            i += 1
        }
        return total
    }
    func lookup(n,k) {
        let a := [5,7]
        mut i := 0
        mut total := 0
        while i < n { total += a[k] i += 1 }
        return total
    }
    print(rotate(101,-19))
    print(rotate(0,5))
    print(count(83,2))
    print(widths(150,-9223372036854775807-1))
    print(widths(13,0))
    print(widths(13,3.75))
    print(lookup(10,1))
    try { print(lookup(2,7)) } except e { print("bounds") }
    print(lookup(2,0))
    "#;
    let (out, log) = run(src, "--jit");
    assert_eq!(out, run(src, "").0);
    assert_eq!(out, run(src, "--interpreter").0);
    for name in ["rotate", "count", "widths", "lookup"] {
        assert!(log.contains(&format!("guarded local collections for {name}")), "{log}");
    }
}

#[test]
fn private_tables_keep_duplicate_keys_order_and_nontrivial_updates() {
    let source = r#"
    func group(keys, labels) {
        mut m := {}
        for label in labels { m[label] = 4 }
        mut result := 7
        mut i := 0
        while i < len(keys) {
            let k := keys[i]
            m[k] = m[k]*2+i
            result += m[k] - i
            i += 1
        }
        return result
    }
    func bins(ids,width) {
        mut bins := []
        mut i := 0
        while i < width {
            bins = push(bins, 3)
            i += 1
        }
        mut result := 1
        i = 0
        while i < len(ids) {
            let id := ids[i]
            bins[id] += 2
            result += bins[id]*(id+2)
            i += 1
        }
        return result
    }
    let labels := ["α","β","α"]
    print(group(["α","α","β"],labels))
    print(bins([2,0,1,2,2,1],3))
    print(bins([],0))
    try { print(bins([1,10],3)) } except e { print("bounds") }
    print(group(labels,labels))
    "#;
    let (expected, _) = run(source, "--interpreter");
    let (out, log) = run(source, "");
    assert!(log.contains("typed grouped reduction for Some(\"bins\")"), "{log}");
    assert_eq!(out, expected);
    for name in ["group", "bins"] {
        assert!(log.contains(&format!("grouped reduction for Some(\"{name}\")")), "{log}");
    }
    #[cfg(feature = "runtime-jit")]
    assert_eq!(run(source, "--jit").0, expected);
}

#[test]
fn arithmetic_leaf_windows_fall_back_before_observable_errors() {
    let source = r#"
    func calc(x,y,z) {return (x-y)*z}
    func rem(x,y) {return x%y}
    func quotient(x,y) {return x/y}
    print(calc(3,5,7))
    print(calc(3.5,1,4))
    print(rem(-19,7))
    print(quotient(-18,4))
    try { print(quotient(5,0)) } except e {print("zero")}
    try { print(calc(9223372036854775807,-1,2)) } except e {print("overflow")}
    print(calc(7,1,5))
    "#;
    let (expected, _) = run(source, "--interpreter");
    assert_eq!(run(source, "").0, expected);
}

#[cfg(feature = "runtime-jit")]
#[test]
fn signed_widths_and_array_mutations_match_across_varying_inputs() {
    use std::fmt::Write;
    let mut src = String::from(
        r#"
        func sum_lengths(n, x) {
            mut i := 0
            mut total := 0
            while i < n {
                let s := to_json([x,i,-19,0])
                total += len(s)
                i += 1
            }
            return total
        }
        func mutate(n, seed) {
            mut a := [3,seed,-8,10,27]
            mut i := 0
            while i < n {
                let k := i%5
                a[k] = (a[k]*3-i)%103
                i += 1
            }
            return a[1]+a[3]-a[2]
        }
    "#,
    );
    let mut state = 0xbad5eed_u64;
    for _ in 0..64 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let x = state as i64;
        writeln!(src, "print(sum_lengths({}, {x}))", state % 23).unwrap();
        writeln!(src, "print(mutate({}, {}))", state % 43, x % 999).unwrap();
    }
    let expected = run(&src, "--interpreter").0;
    for mode in ["", "--jit", "--auto-jit"] {
        assert_eq!(run(&src, mode).0, expected);
    }
}

#[cfg(feature = "runtime-jit")]
#[test]
fn outer_loop_scopes_select_workers_and_guard_real_dependencies() {
    let src = r#"
        func bump(x) { return x+3 }
        func steps(n) {
            mut i := 0
            while i < n { i = bump(i) }
            return i
        }
        func tally(n) {
            let items := [1,2]
            mut result := 0
            mut i := 0
            while i < n { result += items[i%2] i += 1 }
            return result
        }
        mut pass := 0
        while pass < 3 {
            print(steps(10))
            print(tally(5))
            pass += 1
        }
    "#;
    let (out, log) = run(src, "--jit");
    assert_eq!(out, "12\n7\n12\n7\n12\n7\n");
    for name in ["steps", "tally"] {
        assert!(
            log.matches(&format!("selected guarded entry for Some(\"{name}\")")).count() >= 3,
            "{log}"
        );
    }
}

#[test]
fn early_leaf_return_preserves_fallthrough_and_noninteger_dispatch() {
    let src = r#"
        func clamp(x) {
            if x <= 7 { return 2*x+1 }
            print("slow")
            return x
        }
        func guarded_divide(x) {
            if x < 1 { return 6/x }
            return 42
        }
        print(clamp(7))
        print(clamp(9))
        print(clamp(0.5))
        try { print(guarded_divide(0)) } except e { print("caught") }
        print(guarded_divide(5))
    "#;
    let expected = run(src, "--interpreter").0;
    assert_eq!(expected, run(src, "").0);
    assert!(expected.contains("slow\n9\n"));
    assert!(expected.contains("caught\n42\n"));
}

#[test]
fn streaming_json_and_split_projections_preserve_fallback() {
    let source = r#"
    func score(text) {
        let rows := parse_json(text)
        mut total := 5
        for row in rows { total += row["n"] * len(row["s"]) }
        return total
    }
    func project(lines) {
        mut total := 0
        for line in lines {
            let p := split(line, "→")
            total += len(p[0]) + to_int(p[2])
        }
        return total
    }
    print(score("[{\"n\":4,\"n\":-3,\"s\":\"β😀\"}]"))
    print(score("[{\"n\":3,\"s\":\"a\\nb\",\"nested\":[{}]}]"))
    try { print(score("[{\"n\":1,\"s\":\"a\"}]x")) } except e { print("bad tail") }
    try { print(score("[{\"n\":1,\"s\":\"a\"},{}]")) } except e { print("missing") }
    print(project(["β→→3→ignored→x","→a→-1"]))
    try { print(project(["a→b→2","c→d"])) } except e { print("short") }
    "#;
    let expected = run(source, "--interpreter").0;
    let (out, log) = run(source, "--vm");
    assert_eq!(out, expected);
    assert!(log.contains("streaming borrowed reduction"), "{log}");
    for mode in ["", "--jit", "--auto-jit"] {
        assert_eq!(run(source, mode).0, expected);
    }
}
