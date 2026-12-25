//! Offline discovery. Only static registration data is inspected here.
use crate::{
    ast::TypeAnnotation,
    interpreter::Interpreter,
    type_checker::{AnalysisSnapshot, TypeChecker},
};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub(crate) fn process_signature(name: &str, facts: &AnalysisSnapshot) -> Option<String> {
    let first = match name {
        "spawn_process" => "argv",
        "execute_status" => "command",
        "pipe_commands" => "commands",
        _ => return None,
    };
    let sig = facts.functions.get(name)?;
    Some(format!(
        "func {name}({first}: {}, options?: Dict) -> {}",
        sig.params.first()?,
        sig.return_type
    ))
}

fn example(name: &str) -> Option<&'static str> {
    Some(match name {
        "spawn_process" => {
            r#"let p := spawn_process(["kujo", "--version"])
print(p.success)"#
        }
        "execute_status" => r#"print(execute_status("echo ok").success)"#,
        "pipe_commands" => r#"print(pipe_commands([["kujo", "--version"]]))"#,
        "parse_csv_rows" => r#"print(parse_csv_rows("a,b"))"#,
        "ai_count_tokens" => r#"print(ai_count_tokens("hello"))"#,
        _ => return None,
    })
}

// Reviewed alongside the per-name checker baseline. Never infer coverage from
// this table: the drift test compares it against the live registration.
fn coverage_reason(name: &str) -> Option<&'static str> {
    static REASONS: std::sync::OnceLock<BTreeMap<&'static str, &'static str>> =
        std::sync::OnceLock::new();
    REASONS
        .get_or_init(|| {
            let mut entries = BTreeMap::new();
            for line in include_str!("native_gradual.tsv").lines() {
                let mut columns = line.split('\t');
                if let (Some(_), Some(reason), Some(names)) =
                    (columns.next(), columns.next(), columns.next())
                {
                    for name in names.split_whitespace() {
                        entries.insert(name, reason);
                    }
                }
            }
            entries
        })
        .get(name)
        .copied()
}

fn feature(name: &str) -> Option<(&'static str, bool)> {
    if name.starts_with("db_") {
        return Some(("runtime-db", cfg!(feature = "runtime-db")));
    }
    match name {
        n if n.starts_with("http_")
            || matches!(
                n,
                "ai_text"
                    | "ai_message"
                    | "ai_image_url"
                    | "ai_chat"
                    | "ai_request_hash"
                    | "ai_stream_chat"
                    | "ai_embedding"
                    | "ai_tool_loop"
            ) =>
        {
            Some(("runtime-network", cfg!(feature = "runtime-network")))
        }
        "pdf_render_html_to_file" => Some(("runtime-pdf", cfg!(feature = "runtime-pdf"))),
        _ => None,
    }
}

fn gradual(t: &TypeAnnotation) -> bool {
    use TypeAnnotation::*;
    match t {
        Any => true,
        Array(t) | Promise(t) | Option { inner_type: t } => gradual(t),
        Dict { key, value } => gradual(key) || gradual(value),
        Result { ok_type, err_type } => gradual(ok_type) || gradual(err_type),
        Union(types) => types.iter().any(gradual),
        Function { params, return_type } => params.iter().any(gradual) || gradual(return_type),
        _ => false,
    }
}

pub(crate) fn search(query: &str, exact: bool, offset: usize, limit: usize) -> Value {
    let facts = TypeChecker::new().analysis_snapshot();
    let mut names = Interpreter::get_builtin_names();
    names.sort_unstable();
    names.dedup();
    let mut counts =
        BTreeMap::from([("precise", 0), ("partial", 0), ("dynamic", 0), ("missing", 0)]);
    let mut matches = Vec::new();
    let mut aliases = BTreeMap::<_, Vec<_>>::new();
    for &name in &names {
        let canonical = Interpreter::canonical_native_function_name(name);
        if name != canonical {
            aliases.entry(canonical).or_default().push(name);
        }
        let sig = facts.functions.get(name);
        let coverage = match sig {
            None => "missing",
            Some(s) if s.params.is_empty() && s.return_type == TypeAnnotation::Any => "dynamic",
            Some(s)
                if s.params.iter().chain([&s.return_type]).any(gradual) || s.params.is_empty() =>
            {
                "partial"
            }
            _ => "precise",
        };
        *counts.get_mut(coverage).unwrap() += 1;
        let rank = if name == query {
            0
        } else if exact {
            continue;
        } else if name.starts_with(query) {
            1
        } else if name.contains(query) {
            2
        } else if canonical.contains(query) {
            3
        } else if Interpreter::native_function_capabilities(name)
            .iter()
            .any(|c| c.as_str().contains(query))
        {
            4
        } else {
            continue;
        };
        matches.push((rank, name, canonical, coverage));
    }
    matches.sort_unstable();
    let rows: Vec<_> = matches
        .iter()
        .skip(offset)
        .take(limit)
        .map(|&(_, name, canonical, coverage)| {
            describe(
                &facts,
                aliases.get(canonical).map(Vec::as_slice).unwrap_or_default(),
                name,
                canonical,
                coverage,
            )
        })
        .collect();
    json!({"schema":"kujo.api/v1","runtime":env!("CARGO_PKG_VERSION"),"query":query,"exact":exact,
        "coverage":counts,"total":matches.len(),"offset":offset,"limit":limit,"items":rows})
}

fn describe(
    facts: &AnalysisSnapshot,
    aliases: &[&str],
    name: &str,
    canonical: &str,
    coverage: &str,
) -> Value {
    let caps = Interpreter::native_function_capabilities(name);
    let sig = facts.functions.get(name);
    let process = process_signature(name, facts);
    let arity = Interpreter::native_function_arity(name)
        .map(|a| json!({"min":a.min_args,"max":a.max_args}))
        .or_else(|| process.as_ref().map(|_| json!({"min":1,"max":2})));
    let fields = sig
        .and_then(|s| match &s.return_type {
            TypeAnnotation::Struct(n) => facts.structs.get(n),
            _ => None,
        })
        .map(|s| s.fields.iter().map(|(k, v)| (k, v.to_string())).collect::<BTreeMap<_, _>>());
    let errors = match canonical {
        "spawn_process" | "execute_status" => Some(concat!(
            "Invalid options, permission or launch failure raise errors. ",
            "Check success, timeout, cancellation and truncation fields."
        )),
        "pipe_commands" => Some(concat!(
            "Invalid commands, permission denial, failed stage, timeout, ",
            "truncation or invalid UTF-8 raise errors."
        )),
        _ => None,
    };
    let feature = feature(canonical);
    let result_type = sig.map(|s| s.return_type.to_string());
    json!({
        "name":name,"canonical":canonical,"aliases":aliases,"coverage":coverage,
        "signature":process.or_else(||sig.filter(|_|coverage=="precise").map(|s|s.display_signature(name))),
        "coverage_reason":coverage_reason(name),
        "result_type":result_type,"fields":fields,"arity":arity,
        "capabilities":caps.iter().map(|c|c.as_str()).collect::<Vec<_>>(),
        "allow_flags":caps.iter().map(|c|c.allow_flag()).collect::<Vec<_>>(),
        "feature":feature.map(|f|f.0),"feature_enabled":feature.map(|f|f.1),
        "example":example(canonical),"errors":errors,"reference":"docs/STANDARD_LIBRARY.md"
    })
}
