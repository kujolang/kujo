//! Explicit Tiny Builds predicate spelling for the native find engine.
use super::*;
pub(crate) fn find(args: impl Iterator<Item = OsString>) -> ExitCode {
    match convert(args) {
        Ok(argv) => ExitCode::from(kujo::find::cli_status(argv, "kujo find")),
        Err(e) => {
            eprintln!("kujo find: {e}");
            ExitCode::from(2)
        }
    }
}
fn convert(mut args: impl Iterator<Item = OsString>) -> Result<Vec<OsString>> {
    let mut flags: Vec<OsString> =
        vec!["--hidden".into(), "--no-ignore".into(), "--case-sensitive".into()];
    let mut roots = Vec::new();
    let mut exec = vec![];
    let mut pattern = None;
    while let Some(v) = args.next() {
        let Some(k) = v.to_str() else {
            roots.push(v);
            continue;
        };
        match k {
            "-name" | "-iname" => {
                if pattern.is_some() {
                    return Err(bad("only one name predicate is supported"));
                }
                flags.push("--glob".into());
                if k == "-iname" {
                    flags.retain(|s| s != "--case-sensitive");
                    flags.push("--ignore-case".into())
                }
                pattern = Some(args.next().ok_or_else(|| bad("missing pattern"))?);
            }
            "-type" | "-maxdepth" | "-mindepth" => {
                flags.push(
                    match k {
                        "-type" => "--type",
                        "-maxdepth" => "--max-depth",
                        _ => "--min-depth",
                    }
                    .into(),
                );
                flags.push(args.next().ok_or_else(|| bad("missing predicate value"))?)
            }
            "-print" => (),
            "-print0" => flags.push("--print0".into()),
            "-L" | "--allow-process-exec" | "-xdev" => {
                flags.push(if k == "-xdev" { "--xdev".into() } else { v })
            }
            "-empty" => flags.push("--type=empty".into()),
            "-executable" => flags.push("--type=executable".into()),
            "-exec" => {
                let mut rest: Vec<_> = args.collect();
                let option = match rest.pop().as_deref().and_then(|s| s.to_str()) {
                    Some(";") => "--exec",
                    Some("+") => "--exec-batch",
                    _ => return Err(bad("expected ; or + after command")),
                };
                if rest.is_empty() || !flags.iter().any(|f| f == "--allow-process-exec") {
                    return Err(bad("execution requires --allow-process-exec and argv"));
                }
                exec.push(option.into());
                exec.extend(rest);
                break;
            }
            _ if k.starts_with('-') => return Err(bad(format!("unsupported predicate {k}"))),
            _ => roots.push(v),
        }
    }
    for root in roots {
        flags.push("--search-path".into());
        flags.push(root)
    }
    if let Some(p) = pattern {
        if p.as_encoded_bytes().starts_with(b"-") {
            return Err(bad("pattern cannot begin with dash"));
        }
        flags.push(p)
    }
    flags.extend(exec);
    Ok(flags)
}
