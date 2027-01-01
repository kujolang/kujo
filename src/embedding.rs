//! Synchronous, root-scoped embedding for trusted application modules.
//! Values travel as tagged data, never source code or callable runtime objects.
use crate::{
    ast::Stmt,
    interpreter::{Interpreter, RuntimeCapabilityPolicy, Value},
    lexer::tokenize_with_file,
    module::{read_module_source, Module, ModuleLoader},
    parser::Parser,
};
use serde_json::{json, Value as Json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    sync::Arc,
};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub(crate) fn allows_native(name: &str) -> bool {
    matches!(
        name,
        "len"
            | "push"
            | "pop"
            | "keys"
            | "values"
            | "has_key"
            | "contains"
            | "starts_with"
            | "ends_with"
            | "split"
            | "join"
            | "trim"
            | "upper"
            | "lower"
            | "replace"
            | "str"
            | "int"
            | "float"
            | "type"
            | "abs"
            | "min"
            | "max"
            | "round"
            | "ceil"
            | "floor"
            | "sqrt"
            | "pow"
            | "sum"
            | "sort"
            | "reverse"
            | "map"
            | "filter"
            | "reduce"
            | "secret"
            | "is_secret"
            | "bytes"
            | "bytes_len"
    )
}

pub struct Session {
    root: PathBuf,
    interpreter: Interpreter,
    modules: Vec<Arc<Module>>,
}

fn manifest(path: &Path, source: &str) -> Result<BTreeSet<String>, String> {
    let tokens = tokenize_with_file(source, Some(&path.to_string_lossy())).map_err(|errors| {
        let e = &errors[0];
        format!("KUJO_PARSE: {}:{}: {}", e.line, e.column, e.message)
    })?;
    let parsed = Parser::new(tokens).parse_without_ast_spans();
    if let Some(e) = parsed.diagnostics.first() {
        return Err(format!("KUJO_PARSE: {}:{}: {}", e.line, e.column, e.message));
    }
    let mut names = BTreeSet::new();
    for statement in &parsed.stmts {
        if let Stmt::Export { stmt } = statement {
            let Stmt::FuncDef { name, is_async: false, is_generator: false, .. } = stmt.as_ref()
            else {
                return Err(
                    "KUJO_EXPORT: only synchronous export func declarations are supported".into()
                );
            };
            if matches!(name.as_str(), "then" | "default") || !names.insert(name.clone()) {
                return Err(format!("KUJO_EXPORT: reserved or duplicate export {name}"));
            }
        }
    }
    Ok(names)
}

fn digest(source: &str) -> String {
    format!("{:x}", Sha256::digest(source.as_bytes()))
}

impl Session {
    pub fn new(root: &Path) -> Result<Self, String> {
        let root = root.canonicalize().map_err(|e| format!("KUJO_RESOLVE: {e}"))?;
        if !root.is_dir() {
            return Err("KUJO_RESOLVE: expected application directory".into());
        }
        let mut loader = ModuleLoader::transfer_placeholder();
        loader.embedded_root = Some(root.clone());
        loader.add_search_path(&root);
        loader.add_search_path(root.join("modules"));
        let interpreter =
            Interpreter::with_module_loader(RuntimeCapabilityPolicy::restricted(), loader);
        Ok(Self { root, interpreter, modules: Vec::new() })
    }

    fn source(&self, path: &Path) -> Result<(PathBuf, String), String> {
        let file = path.canonicalize().map_err(|e| format!("KUJO_RESOLVE: {e}"))?;
        if !file.starts_with(&self.root) || file.extension().is_none_or(|ext| ext != "kujo") {
            return Err("KUJO_RESOLVE: expected .kujo file inside application root".into());
        }
        let source = match self.interpreter.module_loader.pinned_source(&file) {
            Some(source) => source.to_owned(),
            None => read_module_source(&file).map_err(|e| format!("KUJO_RESOLVE: {e}"))?,
        };
        Ok((file, source))
    }

    pub fn inspect(&self, path: &Path) -> Result<Json, String> {
        let (file, source) = self.source(path)?;
        Ok(json!({"names":manifest(&file,&source)?,"digest":digest(&source)}))
    }

    pub fn instantiate(&mut self, path: &Path, expected: &str) -> Result<usize, String> {
        let (file, source) = self.source(path)?;
        if digest(&source) != expected {
            return Err("KUJO_INIT: source changed while linking".into());
        }
        if let Some(id) = self.modules.iter().position(|m| m.path == file) {
            return Ok(id);
        }
        let names = manifest(&file, &source)?;
        let module = self
            .interpreter
            .module_loader
            .load_entry(&file, source)
            .map_err(|e| e.message.clone())?;
        if names.len() != module.exports.len()
            || !names
                .iter()
                .all(|name| matches!(module.exports.get(name), Some(Value::Function(..))))
        {
            return Err("KUJO_EXPORT: initialized exports differ from the static manifest".into());
        }
        self.modules.push(module);
        Ok(self.modules.len() - 1)
    }

    pub fn call(&mut self, id: usize, name: &str, args: Json) -> Result<Json, String> {
        let Some(func @ Value::Function(params, ..)) =
            self.modules.get(id).and_then(|m| m.exports.get(name))
        else {
            return Err("KUJO_EXPORT: missing function".into());
        };
        let args = args.as_array().ok_or("KUJO_CONVERSION: expected arguments")?;
        if args.len() != params.len() {
            return Err(format!("KUJO_ARITY: expected {}, received {}", params.len(), args.len()));
        }
        let mut budget = Budget::default();
        let args = args.iter().map(|v| budget.decode(v, 0)).collect::<Result<Vec<_>, _>>()?;
        let result = self.interpreter.call_user_function_owned(func, args);
        self.interpreter.return_value = None;
        match result {
            Value::Error(message) | Value::ErrorObject { message, .. } => Err(message),
            value => Budget::default().encode(&value, 0),
        }
    }
}

const LIMIT: &str = "KUJO_LIMIT: conversion budget exceeded";
const INVALID: &str = "KUJO_CONVERSION: unsupported data";
#[derive(Default)]
struct Budget {
    nodes: usize,
    bytes: usize,
}
impl Budget {
    fn visit(&mut self, depth: usize) -> Result<(), String> {
        self.nodes += 1;
        if depth > 32 || self.nodes > 65536 {
            return Err(LIMIT.into());
        }
        Ok(())
    }
    fn charge(&mut self, len: usize) -> Result<(), String> {
        self.bytes += len;
        if self.bytes > 1048576 {
            return Err(LIMIT.into());
        }
        Ok(())
    }
    fn decode(&mut self, v: &Json, d: usize) -> Result<Value, String> {
        self.visit(d)?;
        let x = &v[1];
        Ok(match v[0].as_str().ok_or(INVALID)? {
            "n" => Value::Null,
            "b" => Value::Bool(x.as_bool().ok_or(INVALID)?),
            "i" => Value::Int(x.as_str().ok_or(INVALID)?.parse().map_err(|_| INVALID)?),
            "f" => Value::Float(
                x.as_str()
                    .ok_or(INVALID)?
                    .parse::<f64>()
                    .ok()
                    .filter(|f| f.is_finite())
                    .ok_or(INVALID)?,
            ),
            "s" => {
                let s = x.as_str().ok_or(INVALID)?;
                self.charge(s.len())?;
                Value::str(s.to_owned())
            }
            "y" => {
                let bytes = x.as_array().ok_or(INVALID)?;
                self.charge(bytes.len())?;
                Value::Bytes(Arc::new(
                    bytes
                        .iter()
                        .map(|n| n.as_u64().and_then(|u| u8::try_from(u).ok()).ok_or(INVALID))
                        .collect::<Result<_, _>>()?,
                ))
            }
            "a" => Value::array(
                x.as_array()
                    .ok_or(INVALID)?
                    .iter()
                    .map(|item| self.decode(item, d + 1))
                    .collect::<Result<_, _>>()?,
            ),
            "o" => Value::dict(
                x.as_array()
                    .ok_or(INVALID)?
                    .iter()
                    .map(|pair| {
                        let key = pair[0].as_str().ok_or(INVALID)?;
                        self.charge(key.len())?;
                        Ok((Arc::from(key), self.decode(&pair[1], d + 1)?))
                    })
                    .collect::<Result<_, String>>()?,
            ),
            _ => return Err(INVALID.into()),
        })
    }

    fn encode(&mut self, v: &Value, d: usize) -> Result<Json, String> {
        self.visit(d)?;
        Ok(match v {
            Value::Null => json!(["n"]),
            Value::Int(i) => json!(["i", i.to_string()]),
            Value::Float(f) if f.is_finite() => json!(["f", f.to_string()]),
            Value::Bool(b) => json!(["b", b]),
            Value::Str(s) => {
                self.charge(s.len())?;
                json!(["s", s.as_str()])
            }
            Value::Bytes(bytes) => {
                self.charge(bytes.len())?;
                json!(["y", bytes.as_slice()])
            }
            Value::Array(a) => {
                let mut items = Vec::new();
                for item in a.iter() {
                    items.push(self.encode(item, d + 1)?)
                }
                json!(["a", items])
            }
            _ => {
                if v.dictionary_len().ok_or(INVALID)? > 65536 - self.nodes {
                    return Err(LIMIT.into());
                }
                let mut entries = Value::map_entries(v).ok_or(INVALID)?;
                entries.sort_by(|a, b| a.0.cmp(&b.0));
                let mut pairs = Vec::new();
                for (k, value) in entries {
                    self.charge(k.len())?;
                    pairs.push(json!([k, self.encode(&value, d + 1)?]));
                }
                json!(["o", pairs])
            }
        })
    }
}
