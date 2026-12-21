//! Each compiler writes a fresh executable. The Go cache has two explicit
//! treatments. OS file caches and installed compiler libraries remain intact.
use std::{path::Path, process::Command, time::Instant};
fn call(c: &mut Command) -> (u128, Vec<u8>) {
    let t = Instant::now();
    let out = c.output().expect("start child");
    let ns = t.elapsed().as_nanos();
    assert!(out.status.success(), "{c:?} {}", String::from_utf8_lossy(&out.stderr));
    (ns, out.stdout)
}
fn main() {
    let aot = std::env::args_os().nth(1).expect("AOT compiler");
    let root = std::env::args_os().nth(2).expect("fresh workspace");
    let root = Path::new(&root);
    std::fs::create_dir(root).unwrap();
    let root = root.canonicalize().unwrap();
    let warm = root.join("reused");
    let go = |cache: &Path, exe: &Path| {
        let mut c = Command::new("go");
        c.env("GOCACHE", cache)
            .env("GOPROXY", "off")
            .env("GOTOOLCHAIN", "local")
            .args(["build", "-o"])
            .arg(exe)
            .arg("reduce.go");
        c
    };
    call(&mut go(&warm, &root.join("prime")));
    for r in 0..15 {
        let n = 5000000 + r * 29;
        let seed = 197 + r;
        let total = (0..n).fold(seed as i64, |x, i| (x * 37 + i as i64 * 5) % 999983);
        for offset in 0..5 {
            let index = (offset + r) % 5;
            let label = ["kujo", "clang", "rustc", "go_fresh", "go_reused"][index];
            let exe = root.join(format!("{label}-{r}{}", std::env::consts::EXE_SUFFIX));
            let cold = root.join(format!("go-{r}"));
            let mut command = match index {
                0 => {
                    let mut c = Command::new(&aot);
                    c.arg("reduce.kujo").arg(&exe);
                    c
                }
                1 => {
                    let mut c = Command::new("clang");
                    c.args(["-std=c11", "-O3", "reduce.c", "-o"]).arg(&exe);
                    c
                }
                2 => {
                    let mut c = Command::new("rustc");
                    c.args(["--edition=2021", "-O", "-C", "strip=symbols", "reduce.rs", "-o"])
                        .arg(&exe);
                    c
                }
                3 => go(&cold, &exe),
                _ => go(&warm, &exe),
            };
            let (build, _) = call(&mut command);
            let (run, out) = call(Command::new(&exe).args([n.to_string(), seed.to_string()]));
            assert_eq!(out, format!("{total}\n").as_bytes());
            let bytes = exe.metadata().unwrap().len();
            println!(
                r#"{{"round":{r},"system":"{label}","build_ns":{build},"process_ns":{run},"n":{n},"seed":{seed},"result":{total},"bytes":{bytes}}}"#
            );
            if index == 3 {
                std::fs::remove_dir_all(&cold).unwrap();
            }
        }
    }
}
