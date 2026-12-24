// Standalone Linux measurement driver. Run inside a private copy of the kit.
// Rust gives us monotonic sub-millisecond timings with no package dependencies.
use std::{
    fs,
    io::Write,
    process::{Command, Stdio},
    time::Instant,
};

fn measure(argv: &[&str], input: &str, expected: Option<&[u8]>) -> f64 {
    let mut cmd = Command::new(argv[0]);
    cmd.args(&argv[1..]).stdin(fs::File::open(input).unwrap());
    let start = Instant::now();
    let out = cmd.output().unwrap();
    let ms = start.elapsed().as_secs_f64() * 1000.;
    assert!(out.status.success() && out.stderr.is_empty(), "{argv:?} {out:?}");
    assert_eq!(out.stdout, expected.unwrap_or_default(), "{argv:?}");
    ms
}

fn evict(path: &str) {
    let status = Command::new("dd")
        .args([&format!("if={path}"), "iflag=nocache", "count=0", "status=none"])
        .stdin(Stdio::null())
        .status()
        .unwrap();
    assert!(status.success());
}

fn summarize(file: &mut fs::File, name: &str, mode: &str, samples: &[f64]) -> (f64, f64) {
    let mut sorted = samples.to_vec();
    sorted.sort_by(f64::total_cmp);
    let n = samples.len();
    let mean = samples.iter().sum::<f64>() / n as f64;
    let sd = (samples.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1) as f64).sqrt();
    let median = sorted[n / 2];
    writeln!(
        file,
        "{name}\t{mode}\t{n}\t{median:.6}\t{mean:.6}\t{sd:.6}\t{:.6}\t{:.6}",
        sorted[0],
        sorted[n - 1]
    )
    .unwrap();
    (median, 1000. / mean)
}

fn main() {
    let mut raw = fs::File::create("samples.tsv").unwrap();
    let mut stats = fs::File::create("timing.tsv").unwrap();
    let mut report = fs::File::create("results.tsv").unwrap();
    writeln!(raw, "workload\tmode\tsample\tunit\tvalue").unwrap();
    writeln!(stats, "workload\tmode\tn\tmedian_ms\tmean_ms\tsd_ms\tmin_ms\tmax_ms").unwrap();
    writeln!(report,"workload\theader_B\tcode_B\tliteral_B\telf_B\tspill_B\tcompile_ms\tcompile_kib\telf_kib\tvm_kib\telf_cold_ms\tvm_cold_ms\telf_per_s\tvm_per_s\tbudget").unwrap();
    let mut all = true;
    let budgets = fs::read_to_string("budgets.tsv").unwrap();
    let mut names = Vec::new();
    for row in budgets.lines().skip(1) {
        let mut fields = row.split('\t');
        let name = fields.next().unwrap();
        names.push(name);
        let limits: Vec<f64> = fields.map(|s| s.parse().unwrap()).collect();
        assert_eq!(limits.len(), 6);
        let src = format!("{name}.kujo");
        let input = format!("{name}.in");
        let expected = fs::read(format!("{name}.expected")).unwrap();
        let reference = fs::read(name).unwrap();
        let layout = fs::read_to_string(format!("{name}.stats")).unwrap();
        let sizes: Vec<u64> = layout
            .split_whitespace()
            .map(|s| s.split_once('=').unwrap().1.parse().unwrap())
            .collect();
        let [header, code, literal, total, spill]: [u64; 5] = sizes.try_into().unwrap();
        assert_eq!(header + code + literal, total);
        assert_eq!(reference.len() as u64, total);
        if name == "spills" {
            assert!(spill > 0);
        }
        let build = ["./kujo", "native", &src, "--allow-stdin", "--allow-stdout", "-o", "rebuilt"];
        let elf = format!("./{name}");
        let direct = [elf.as_str()];
        let vm = ["./kujo", "run", "--vm", &src];
        let mut samples = Vec::new();
        for i in 1..=11 {
            let ms = measure(&build, "/dev/null", None);
            samples.push(ms);
            writeln!(raw, "{name}\tcompile\t{i}\tms\t{ms:.6}").unwrap();
            assert_eq!(fs::read("rebuilt").unwrap(), reference);
            fs::remove_file("rebuilt").unwrap();
        }
        let (compile, _) = summarize(&mut stats, name, "compile", &samples);
        let mut peak = [0u64; 3];
        for (j, (mode, cmd)) in
            [("compile", &build[..]), ("elf", &direct[..]), ("vm", &vm[..])].iter().enumerate()
        {
            for i in 1..=3 {
                let mut timed = vec!["/usr/bin/time", "-f", "%M", "-o", "peak"];
                timed.extend_from_slice(cmd);
                measure(
                    &timed,
                    if j == 0 { "/dev/null" } else { &input },
                    if j == 0 { None } else { Some(&expected) },
                );
                if j == 0 {
                    assert_eq!(fs::read("rebuilt").unwrap(), reference);
                    fs::remove_file("rebuilt").unwrap();
                }
                let rss = fs::read_to_string("peak").unwrap().trim().parse().unwrap();
                peak[j] = peak[j].max(rss);
                writeln!(raw, "{name}\t{mode}_rss\t{i}\tKiB\t{rss}").unwrap();
            }
        }
        let cap = format!("--as={}", (limits[3] * 1024.) as u64);
        measure(&["prlimit", &cap, "--", &elf], &input, Some(&expected));
        for path in ["./kujo", &src, &elf] {
            fs::File::open(path).unwrap().sync_all().unwrap();
        }
        let mut cold = [0.; 2];
        let mut rate = [0.; 2];
        for (phase, n) in [("cold", 11), ("warm", 31)] {
            let mut times = [Vec::new(), Vec::new()];
            for i in 0..n {
                for j in [i % 2, 1 - i % 2] {
                    if phase == "cold" {
                        if j == 0 {
                            evict(&elf);
                        } else {
                            evict("./kujo");
                            evict(&src);
                        }
                    }
                    let cmd = if j == 0 { &direct[..] } else { &vm[..] };
                    let ms = measure(cmd, &input, Some(&expected));
                    times[j].push(ms);
                    writeln!(raw, "{name}\t{}_{phase}\t{}\tms\t{ms:.6}", ["elf", "vm"][j], i + 1)
                        .unwrap();
                }
            }
            for j in 0..2 {
                let (median, per_s) = summarize(
                    &mut stats,
                    name,
                    &format!("{}_{phase}", ["elf", "vm"][j]),
                    &times[j],
                );
                if phase == "cold" {
                    cold[j] = median;
                } else {
                    rate[j] = per_s;
                }
            }
        }
        let ok = total as f64 <= limits[0]
            && compile <= limits[1]
            && peak[0] > 0
            && peak[0] as f64 <= limits[2]
            && peak[1] as f64 <= limits[3]
            && cold[0] <= limits[4]
            && rate[0] >= limits[5];
        all &= ok;
        writeln!(report,"{name}\t{header}\t{code}\t{literal}\t{total}\t{spill}\t{compile:.6}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{:.2}\t{:.2}\t{}",peak[0],peak[1],peak[2],cold[0],cold[1],rate[0],rate[1],if ok {"PASS"}else{"FAIL"}).unwrap();
    }
    assert_eq!(names, ["filter", "spills", "quote"]);
    assert!(all, "budget exceeded, inspect results.tsv");
}
