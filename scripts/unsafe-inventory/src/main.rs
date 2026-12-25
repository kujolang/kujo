//! Source inventory before cfg evaluation and macro expansion. A token in a
//! macro template counts once, independent of its eventual expansion count.
#![forbid(unsafe_code)]

mod report;

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use serde_json::{json, Value};
use std::{collections::BTreeMap, env, fs, path::Path, process::Command};

fn word(t: Option<&TokenTree>, name: &str) -> bool {
    matches!(t, Some(TokenTree::Ident(id)) if id == name)
}

fn classify(rest: &[TokenTree]) -> &'static str {
    use TokenTree::*;
    match rest.first() {
        Some(Group(g)) if g.delimiter() == Delimiter::Brace => "block",
        Some(Group(g)) if g.delimiter() == Delimiter::Parenthesis => "attribute",
        Some(Ident(id)) if id == "impl" => "impl",
        Some(Ident(id)) if id == "trait" => "trait",
        _ => {
            let mut tail = rest;
            if word(tail.first(), "extern") {
                tail = &tail[1..];
                if matches!(tail.first(), Some(Literal(_))) {
                    tail = &tail[1..];
                }
                if !word(tail.first(), "fn") {
                    return "extern";
                }
            }
            if word(tail.first(), "fn") {
                if matches!(tail.get(1), Some(Group(_))) {
                    "function_type"
                } else {
                    "function"
                }
            } else {
                // Include optional qualifiers and metavariables in macro syntax.
                "other_token"
            }
        }
    }
}

fn scan(tokens: TokenStream, sites: &mut Vec<Value>) {
    visit(tokens, sites, false);
}

fn visit(tokens: TokenStream, sites: &mut Vec<Value>, attribute: bool) {
    let ts: Vec<_> = tokens.into_iter().collect();
    for (index, token) in ts.iter().enumerate() {
        let kind = if word(Some(token), "unsafe") {
            classify(&ts[index + 1..])
        } else if attribute
            && ["no_mangle", "export_name", "link_section"]
                .iter()
                .any(|name| word(Some(token), name))
        {
            "attribute"
        } else {
            if let TokenTree::Group(group) = token {
                let is_attribute = group.delimiter() == Delimiter::Bracket
                    && index > 0
                    && matches!(&ts[index-1],TokenTree::Punct(p) if matches!(p.as_char(), '#' | '!'));
                let conditional = attribute && word(ts.first(), "cfg_attr");
                visit(group.stream(), sites, is_attribute || conditional);
            }
            continue;
        };
        let start = token.span().start();
        sites.push(json!([start.line, start.column + 1, kind]));
    }
}

fn inventory(file: &Path, report: &mut Option<report::Report>) -> Result<Vec<Value>, String> {
    let text = fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let tokens = text.parse().map_err(|e| format!("{}: {e}", file.display()))?;
    let mut sites = Vec::new();
    scan(tokens, &mut sites);
    if let Some(output) = report {
        output.collect(file.to_str().unwrap(), &text, &sites);
    }
    Ok(sites)
}

fn main() -> Result<(), String> {
    let mut tables = None;
    let mut strict = false;
    let mut zero = false;
    let mut check = false;
    let mut extra = Vec::new();
    for arg in env::args().skip(1) {
        match arg.as_str() {
            "--tables" => tables = Some(report::Report::default()),
            "--strict" => strict = true,
            "--zero" => zero = true,
            "--check" => check = true,
            s if s.starts_with('-') => return Err(format!("unknown option {s}")),
            _ => extra.push(arg),
        }
    }
    let output = Command::new("git")
        .args(["ls-files", "-z", "--cached", "--others", "--exclude-standard", "--", "*.rs"])
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() || output.stdout.is_empty() || !Path::new("src/jit.rs").is_file() {
        return Err("run at the Kujo repository root with Git available".into());
    }
    let mut files = BTreeMap::new();
    let paths = String::from_utf8(output.stdout).map_err(|e| e.to_string())?;
    for name in paths.split_terminator('\0').chain(extra.iter().map(String::as_str)) {
        let sites = inventory(Path::new(name), &mut tables)?;
        if !sites.is_empty() {
            files.insert(name, sites);
        }
    }
    let blocks = files.values().flatten().filter(|s| s[2] == "block").count();
    let total: usize = files.values().map(Vec::len).sum();
    eprintln!(
        "{blocks} explicit blocks, {total} source sites including declarations and macro tokens"
    );
    if strict && files.values().flatten().any(|s| s[2] == "other_token") {
        return Err("unclassified unsafe tokens in source".into());
    }
    if let Some(tables) = tables {
        tables.save()?;
    }
    let mut report = String::from("{\n");
    for (i, (name, sites)) in files.iter().enumerate() {
        if i > 0 {
            report.push_str(",\n");
        }
        report.push_str(&format!("  {}: [\n", json!(name)));
        for (j, item) in sites.iter().enumerate() {
            if j > 0 {
                report.push_str(",\n");
            }
            report.push_str(&format!("    {item}"));
        }
        report.push_str("\n  ]");
    }
    report.push_str("\n}\n");
    if check {
        let saved = fs::read_to_string("docs/generated/UNSAFE_INVENTORY.json")
            .map_err(|e| e.to_string())?;
        if saved != report {
            return Err(
                "Rust source inventory changed. Review additions and regenerate the report.".into(),
            );
        }
    } else {
        print!("{report}");
    }
    if zero && total != 0 {
        return Err("unsafe source sites remain".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(source: &str) -> Vec<String> {
        let mut sites = Vec::new();
        scan(source.parse().unwrap(), &mut sites);
        sites.into_iter().map(|s| s[2].as_str().unwrap().to_owned()).collect()
    }

    #[test]
    fn counts_multiple_sites_and_inactive_code() {
        assert_eq!(
            kinds(
                r#"#[cfg(any())] unsafe extern "C" fn f() { unsafe /* gap */ {} unsafe {} }
            unsafe impl T for A {} unsafe trait T {} unsafe extern "C" {}
            type F = unsafe fn(); macro_rules! m { () => { unsafe {} } }"#
            ),
            ["function", "block", "block", "impl", "trait", "extern", "function_type", "block"]
        );
    }

    #[test]
    fn includes_legacy_and_explicit_attributes_once() {
        assert_eq!(
            kinds(
                r#"#[unsafe(no_mangle)] #[export_name = "a"] #[cfg_attr(test,link_section="a")] fn f(no_mangle: u8) {}"#
            ),
            ["attribute", "attribute", "attribute"]
        );
    }

    #[test]
    fn excludes_comments_strings_and_raw_identifiers() {
        assert!(kinds(r#"/* unsafe {} */ let r#unsafe = "unsafe fn"; // unsafe"#).is_empty());
    }
}
