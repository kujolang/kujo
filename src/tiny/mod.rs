//! Binary-safe native utility entry points. No workflow subprocess or shell.
use std::{
    collections::{HashMap, VecDeque},
    ffi::OsString,
    fs::File,
    io::{self, BufRead, BufReader, BufWriter, Read, Write},
    process::ExitCode,
};
mod compare;
mod discovery;
pub(crate) use discovery::find;
mod execute;
mod fields;
mod inspect;
mod lines;
mod order;
const MAX: usize = 8 * 1024 * 1024;
type Result<T> = io::Result<T>;
fn bad(s: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, s.into())
}
fn number(s: &str) -> Result<usize> {
    let n = s.trim_start_matches('+');
    let at = n.bytes().take_while(u8::is_ascii_digit).count();
    let (value, suffix) = n.split_at(at);
    let unit = match suffix {
        "" => 1,
        "b" => 512,
        "K" | "k" | "KiB" => 1024,
        "kB" | "KB" => 1000,
        "M" | "MiB" => 1 << 20,
        "MB" => 1000000,
        "G" | "GiB" => 1 << 30,
        "GB" => 1000000000,
        _ => return Err(bad("invalid size suffix")),
    };
    value
        .parse::<usize>()
        .ok()
        .and_then(|n| n.checked_mul(unit))
        .ok_or_else(|| bad(format!("invalid count {s}")))
}
// Letters after the colon require a value. Remaining text describes operands.
fn spec(tool: &str) -> Option<(&'static str, &'static str)> {
    Some(match tool {
        "cat" => ("AbeEnstTuv:", "[FILE]..."),
        "wc" => ("clmwL:", "[FILE]..."),
        "head" => ("qvz:nc", "[FILE]..."),
        "tail" => ("qvzfF:ncp", "[FILE]..."),
        "base64" => ("di:w", "[FILE]"),
        "hexdump" => ("Cv:ns", "[FILE]..."),
        "cut" => ("szn!:bcfdo", "[FILE]..."),
        "tr" => ("cCdst:", "SET1 [SET2]"),
        "sort" => ("bcCdfghimMnrRsuVz:STkto", "[FILE]..."),
        "uniq" => ("cdiuDz:fsw", "[INPUT [OUTPUT]]"),
        "diff" => ("aqsibwBuNc:UCDIL", "FILE1 FILE2"),
        "echo" => ("neE:", "[TEXT]..."),
        "yes" => (":", "[TEXT]..."),
        "xargs" => ("0rtx:nPIdLs", "[COMMAND [ARG]...]"),
        _ => return None,
    })
}
pub(super) fn known(n: &str) -> bool {
    spec(n).is_some()
}
#[derive(Default)]
struct Opt {
    flags: String,
    values: HashMap<char, Vec<String>>,
    args: Vec<String>,
    file_list: Option<String>,
    total: Option<String>,
    restricted: bool,
    allow: bool,
    allow_read: bool,
    allow_write: bool,
}
impl Opt {
    fn has(&self, k: char) -> bool {
        self.flags.contains(k)
    }
    fn val(&self, k: char) -> Option<&str> {
        self.values.get(&k)?.last().map(String::as_str)
    }
    fn num(&self, k: char, def: usize) -> Result<usize> {
        self.val(k).map(number).unwrap_or(Ok(def))
    }
    fn sep(&self) -> u8 {
        if self.has('z') {
            0
        } else {
            10
        }
    }
    fn files(&self) -> Vec<String> {
        if self.args.is_empty() && self.file_list.is_none() {
            vec!["-".into()]
        } else {
            self.args.clone()
        }
    }
    fn input(&self, p: &str) -> Result<Box<dyn BufRead>> {
        if p == "-" {
            Ok(Box::new(io::stdin().lock()))
        } else {
            if self.restricted && !self.allow_read {
                return Err(bad("filesystem-read required"));
            }
            Ok(Box::new(BufReader::new(
                File::open(p).map_err(|e| io::Error::new(e.kind(), format!("{p}: {e}")))?,
            )))
        }
    }
    fn writable(&self) -> Result<()> {
        if self.restricted && !self.allow_write {
            Err(bad("filesystem-write required"))
        } else {
            Ok(())
        }
    }
}
fn long(tool: &str, k: &str) -> Result<char> {
    Ok(match (tool, k) {
        ("cat", "number") => 'n',
        ("cat", "number-nonblank") => 'b',
        ("cat", "squeeze-blank") => 's',
        ("cat", "show-all") => 'A',
        ("cat", "show-ends") => 'E',
        ("cat", "show-tabs") => 'T',
        ("cat", "show-nonprinting") => 'v',
        ("wc", "lines") => 'l',
        ("wc", "bytes") => 'c',
        ("wc", "chars") => 'm',
        ("wc", "words") => 'w',
        ("wc", "max-line-length") => 'L',
        ("head" | "tail", "lines") => 'n',
        ("head" | "tail", "bytes") => 'c',
        ("head" | "tail", "quiet") => 'q',
        ("head" | "tail", "silent") => 'q',
        ("head" | "tail", "verbose") => 'v',
        ("tail", "pid") => 'p',
        ("tail", "follow") => 'f',
        ("head" | "tail" | "cut" | "sort" | "uniq", "zero-terminated") => 'z',
        ("base64", "decode") => 'd',
        ("base64", "ignore-garbage") => 'i',
        ("base64", "wrap") => 'w',
        ("hexdump", "canonical") => 'C',
        ("hexdump", "length") => 'n',
        ("hexdump", "skip") => 's',
        ("cut", "characters") => 'c',
        ("cut", "fields") => 'f',
        ("cut", "delimiter") => 'd',
        ("cut", "only-delimited") => 's',
        ("cut", "output-delimiter") => 'o',
        ("cut", "complement") => '!',
        ("tr", "delete") => 'd',
        ("tr", "squeeze-repeats") => 's',
        ("tr", "complement") => 'c',
        ("tr", "truncate-set1") => 't',
        ("sort", "reverse") => 'r',
        ("sort", "numeric-sort") => 'n',
        ("sort", "unique") => 'u',
        ("sort", "stable") => 's',
        ("sort", "key") => 'k',
        ("sort", "field-separator") => 't',
        ("sort", "ignore-case") => 'f',
        ("sort", "buffer-size") => 'S',
        ("sort", "temporary-directory") => 'T',
        ("sort", "output") => 'o',
        ("sort", "check") => 'c',
        ("sort", "merge") => 'm',
        ("sort", "version-sort") => 'V',
        ("sort", "human-numeric-sort") => 'h',
        ("sort", "general-numeric-sort") => 'g',
        ("uniq", "count") => 'c',
        ("uniq", "repeated") => 'd',
        ("uniq", "all-repeated") => 'D',
        ("uniq", "skip-fields") => 'f',
        ("uniq", "skip-chars") => 's',
        ("uniq", "check-chars") => 'w',
        ("uniq", "ignore-case") => 'i',
        ("uniq", "unique") => 'u',
        ("diff", "brief") => 'q',
        ("diff", "unified") => 'u',
        ("diff", "context") => 'c',
        ("diff", "text") => 'a',
        ("diff", "report-identical-files") => 's',
        ("diff", "ignore-blank-lines") => 'B',
        ("diff", "label") => 'L',
        ("diff", "new-file") => 'N',
        ("diff", "ignore-matching-lines") => 'I',
        ("diff", "ignore-case") => 'i',
        ("xargs", "null") => '0',
        ("xargs", "no-run-if-empty") => 'r',
        ("xargs", "max-procs") => 'P',
        ("xargs", "replace") => 'I',
        ("xargs", "max-chars") => 's',
        ("xargs", "max-lines") => 'L',
        ("xargs", "max-args") => 'n',
        ("xargs", "delimiter") => 'd',
        _ => return Err(bad(format!("unknown option --{k}"))),
    })
}
fn parse(tool: &str, raw: Vec<String>) -> Result<Opt> {
    let mut o = Opt::default();
    let (plain, takes) = spec(tool).unwrap().0.split_once(':').unwrap();
    let mut it = raw.into_iter();
    while let Some(mut s) = it.next() {
        if s == "--" {
            o.args.extend(it);
            break;
        }
        match s.as_str() {
            "--untrusted" | "--kujo-untrusted" => {
                o.restricted = true;
                continue;
            }
            "--allow-process-exec" => {
                o.restricted = true;
                o.allow = true;
                continue;
            }
            "--allow-fs-read" => {
                o.restricted = true;
                o.allow_read = true;
                continue;
            }
            "--allow-fs-write" => {
                o.restricted = true;
                o.allow_write = true;
                continue;
            }
            _ => (),
        }
        if !s.starts_with('-')
            || s == "-"
            || tool == "yes"
            || tool == "echo" && !s[1..].chars().all(|c| plain.contains(c))
        {
            o.args.push(s);
            if matches!(tool, "echo" | "yes" | "xargs") {
                o.args.extend(it);
                break;
            }
            continue;
        }
        if matches!(tool, "head" | "tail") && s[1..].bytes().all(|b| b.is_ascii_digit()) {
            s.insert(1, 'n')
        }
        let mut attached = None;
        if let Some(name) = s.strip_prefix("--") {
            let k = if let Some((k, v)) = name.split_once('=') {
                attached = Some(v.to_owned());
                k
            } else {
                name
            };
            if matches!(tool, "wc" | "sort") && k == "files0-from" {
                o.file_list =
                    Some(attached.or_else(|| it.next()).ok_or_else(|| bad("missing file list"))?);
                continue;
            }
            if tool == "wc" && k == "total" {
                let v = attached.or_else(|| it.next()).ok_or_else(|| bad("missing total mode"))?;
                if !matches!(v.as_str(), "auto" | "always" | "only" | "never") {
                    return Err(bad("invalid total mode"));
                }
                o.total = Some(v);
                continue;
            }
            let c = match (tool, k) {
                ("cut", "bytes") => 'b',
                ("xargs", "verbose") => 't',
                ("diff", "unified") if attached.is_some() => 'U',
                ("diff", "context") if attached.is_some() => 'C',
                _ => long(tool, k)?,
            };
            s = format!("-{c}");
        }
        for (i, c) in s.char_indices().skip(1) {
            if !plain.contains(c) && !takes.contains(c) {
                return Err(bad(format!("invalid option -{c}")));
            }
            o.flags.push(c);
            if takes.contains(c) {
                let v = attached
                    .take()
                    .or_else(|| s.get(i + 1..).filter(|v| !v.is_empty()).map(str::to_owned))
                    .or_else(|| it.next())
                    .ok_or_else(|| bad(format!("missing argument for -{c}")))?;
                o.values.entry(c).or_default().push(v);
                break;
            }
        }
        if attached.is_some() {
            return Err(bad("unexpected option value"));
        }
    }
    if let Some(path) = o.file_list.as_deref() {
        if !o.args.is_empty() {
            return Err(bad("cannot combine files with --files0-from"));
        }
        let mut r = o.input(path)?;
        let mut budget = MAX;
        while let Some(mut v) = record(&mut *r, 0)? {
            if v.last() == Some(&0) {
                v.pop();
            }
            if v.is_empty() || path == "-" && v == b"-" {
                return Err(bad("invalid file list entry"));
            }
            budget =
                budget.checked_sub(v.len() + 32).ok_or_else(|| bad("file list exceeds 8 MiB"))?;
            o.args.push(String::from_utf8(v).map_err(|_| bad("expected UTF-8 path"))?);
        }
    }
    Ok(o)
}
fn record(r: &mut dyn BufRead, sep: u8) -> Result<Option<Vec<u8>>> {
    let mut v = Vec::new();
    Ok(read_record(r, sep, &mut v)?.then_some(v))
}
fn read_record(r: &mut dyn BufRead, sep: u8, v: &mut Vec<u8>) -> Result<bool> {
    v.clear();
    let n = r.take(MAX as u64 + 1).read_until(sep, v)?;
    if n > MAX && v.last() != Some(&sep) {
        return Err(bad("record exceeds 8 MiB"));
    }
    Ok(n != 0)
}
fn run(tool: &str, args: Vec<String>, out: &mut dyn Write) -> Result<u8> {
    let o = parse(tool, args)?;
    match tool {
        "cat" | "wc" | "base64" | "hexdump" => inspect::run(tool, &o, out),
        "head" | "tail" => lines::run(tool, &o, out),
        "cut" | "tr" => fields::run(tool, &o, out),
        "sort" | "uniq" => order::run(tool, &o, out),
        "diff" => compare::run(&o, out),
        _ => execute::run(tool, &o, out),
    }
}
pub(super) fn cli(tool: &str, args: impl Iterator<Item = OsString>) -> ExitCode {
    let args: Vec<_> = args.collect();
    let (flags, usage) = spec(tool).unwrap();
    if args.first().is_some_and(|v| v == "--help") {
        let (f, v) = flags.split_once(':').unwrap();
        let f = if f.is_empty() { String::new() } else { format!("[-{}]", f.replace('!', "")) };
        println!("Usage: kujo {tool} {f} {} {usage}\nExperimental built-in utility. See docs/utilities/RUNTIME_TOOLS.md.",v.chars().map(|c|format!("[-{c} VALUE]")).collect::<Vec<_>>().join(" "));
        return ExitCode::SUCCESS;
    }
    if args.first().is_some_and(|v| v == "--version") {
        println!("kujo {tool} {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    let mut out = BufWriter::new(io::stdout().lock());
    let result = (|| {
        if let Ok(dir) = std::env::current_dir() {
            let (packs, errors) = kujo::workflow_pack::discovery::discover_all_packs(vec![], &dir);
            if packs.iter().any(|p| p.manifest.namespace == tool)
                || errors
                    .iter()
                    .any(|e| e.message.starts_with(&format!("Namespace '{tool}' is reserved")))
            {
                return Err(bad(
                    "workflow namespace conflicts with built-in utility. Rename the pack namespace",
                ));
            }
        }
        let a = args
            .into_iter()
            .map(|s| s.into_string().map_err(|_| bad("expected UTF-8 argument")))
            .collect::<Result<_>>()?;
        let status = run(tool, a, &mut out)?;
        out.flush()?;
        Ok(status)
    })();
    match result {
        Ok(code) => ExitCode::from(code),
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("kujo {tool}: {e}");
            ExitCode::from(
                if matches!(tool, "diff" | "sort") || e.kind() == io::ErrorKind::InvalidInput {
                    2
                } else {
                    1
                },
            )
        }
    }
}
