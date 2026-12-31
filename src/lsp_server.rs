use crate::analyzed_program::AnalyzedProgram;
use crate::formatter::{self, FormatterOptions};
use crate::lexer::{self, Token, TokenKind};
use crate::lsp_code_actions;
use crate::lsp_completion::{self, CompletionItemKind};
use crate::lsp_definition;
use crate::lsp_diagnostics;
use crate::lsp_hover;
use crate::lsp_references;
use crate::lsp_rename;
use crate::type_checker::ModuleAnalysisCache;
use serde_json::{json, Value};
use std::borrow::Cow;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

const MAX_LSP_MESSAGE_BYTES: usize = 8 * 1024 * 1024;
const MAX_LSP_HEADER_BYTES: usize = 8 * 1024;
const MAX_PENDING_CANCELLATIONS: usize = 1024;

#[derive(Debug, Clone, Copy)]
pub struct LspServerConfig {
    pub deterministic_logging: bool,
    pub request_timeout_ms: u64,
}

impl Default for LspServerConfig {
    fn default() -> Self {
        Self { deterministic_logging: false, request_timeout_ms: 5000 }
    }
}

pub struct LspServer {
    documents: HashMap<String, DocumentState>,
    module_cache: Arc<ModuleAnalysisCache>,
    analysis_count: usize,
    shutdown_requested: bool,
    exit_requested: bool,
    deterministic_logging: bool,
    log_sequence: u64,
    request_timeout_ms: u64,
    cancelled_requests: VecDeque<Value>,
    cancelled_request_bytes: usize,
}

#[derive(Clone)]
struct DocumentState {
    analysis: Arc<AnalyzedProgram>,
    path: Option<PathBuf>,
}

impl LspServer {
    pub fn new(config: LspServerConfig) -> Self {
        Self {
            documents: HashMap::new(),
            module_cache: Arc::new(ModuleAnalysisCache::default()),
            analysis_count: 0,
            shutdown_requested: false,
            exit_requested: false,
            deterministic_logging: config.deterministic_logging,
            log_sequence: 0,
            request_timeout_ms: config.request_timeout_ms.max(1),
            cancelled_requests: VecDeque::new(),
            cancelled_request_bytes: 0,
        }
    }

    pub fn process_message(&mut self, message: &Value) -> Vec<Value> {
        self.log_json("recv", message);

        let mut outbound = Vec::new();

        if let Some(method) = message.get("method").and_then(Value::as_str) {
            if message.get("id").is_some() {
                let id = message.get("id").cloned().unwrap_or(Value::Null);
                let params = message.get("params");
                if self.take_cancellation(&id) {
                    outbound.push(request_cancelled_response(id));
                } else {
                    let start = Instant::now();
                    let response = self.handle_request(method, id.clone(), params);
                    if start.elapsed().as_millis() > u128::from(self.request_timeout_ms) {
                        outbound.push(request_timeout_response(id, self.request_timeout_ms));
                    } else {
                        outbound.push(response);
                    }
                }
            } else {
                outbound.extend(self.handle_notification(method, message.get("params")));
            }
        }

        for item in outbound.iter() {
            self.log_json("send", item);
        }

        outbound
    }

    pub fn is_exit_requested(&self) -> bool {
        self.exit_requested
    }

    pub fn exit_code(&self) -> i32 {
        if self.shutdown_requested {
            0
        } else {
            1
        }
    }

    #[allow(dead_code)] // Exposed for integration reliability tests that assert bounded lifecycle state.
    pub fn open_document_count(&self) -> usize {
        self.documents.len()
    }

    #[allow(dead_code)]
    pub fn analysis_count(&self) -> usize {
        self.analysis_count
    }

    #[allow(dead_code)]
    pub fn module_cache_stats(&self) -> crate::type_checker::ModuleCacheStats {
        self.module_cache.stats()
    }

    fn remember_cancellation(&mut self, id: &Value) {
        let bytes = cancellation_id_bytes(id);
        if (!id.is_string() && !id.is_number())
            || bytes > MAX_LSP_MESSAGE_BYTES
            || self.cancelled_requests.contains(id)
        {
            return;
        }
        // The stdio loop processes one message at a time. Cancellations for
        // requests that already finished can otherwise remain here forever.
        while self.cancelled_requests.len() == MAX_PENDING_CANCELLATIONS
            || self.cancelled_request_bytes > MAX_LSP_MESSAGE_BYTES - bytes
        {
            let oldest = self.cancelled_requests.pop_front().expect("cancellation budget exceeded");
            self.cancelled_request_bytes -= cancellation_id_bytes(&oldest);
        }
        self.cancelled_requests.push_back(id.clone());
        self.cancelled_request_bytes += bytes;
    }

    fn take_cancellation(&mut self, id: &Value) -> bool {
        if let Some(index) = self.cancelled_requests.iter().position(|pending| pending == id) {
            self.cancelled_requests.remove(index);
            self.cancelled_request_bytes -= cancellation_id_bytes(id);
            true
        } else {
            false
        }
    }

    fn handle_request(&mut self, method: &str, id: Value, params: Option<&Value>) -> Value {
        match method {
            "initialize" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "capabilities": {
                        "textDocumentSync": 1,
                        "completionProvider": {
                            "resolveProvider": false,
                            "triggerCharacters": ["."]
                        },
                        "hoverProvider": true,
                        "definitionProvider": true,
                        "referencesProvider": true,
                        "renameProvider": true,
                        "codeActionProvider": true,
                        "codeLensProvider": {
                            "resolveProvider": false
                        },
                        "inlayHintProvider": true,
                        "semanticTokensProvider": {
                            "legend": {
                                "tokenTypes": [
                                    "namespace",
                                    "type",
                                    "class",
                                    "enum",
                                    "interface",
                                    "struct",
                                    "typeParameter",
                                    "parameter",
                                    "variable",
                                    "property",
                                    "enumMember",
                                    "event",
                                    "function",
                                    "method",
                                    "macro",
                                    "keyword",
                                    "modifier",
                                    "comment",
                                    "string",
                                    "number",
                                    "regexp",
                                    "operator",
                                    "decorator"
                                ],
                                "tokenModifiers": []
                            },
                            "full": true,
                            "range": false
                        },
                        "documentFormattingProvider": true,
                        "documentRangeFormattingProvider": true,
                        "documentSymbolProvider": true,
                        "workspaceSymbolProvider": true
                    },
                    "serverInfo": {
                        "name": "kujo",
                        "version": env!("CARGO_PKG_VERSION")
                    }
                }
            }),
            "shutdown" => {
                self.shutdown_requested = true;
                json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": Value::Null
                })
            }
            "textDocument/completion" => {
                let uri = match request_uri(params) {
                    Some(value) => value,
                    None => {
                        return invalid_params_response(id, "Missing textDocument.uri");
                    }
                };
                let analysis = match self.resolve_document_analysis(&uri) {
                    Ok(content) => content,
                    Err(message) => {
                        return invalid_params_response(id, &message);
                    }
                };
                let (line, column) = match request_position(params, &analysis.source) {
                    Some(value) => value,
                    None => {
                        return invalid_params_response(id, "Missing or invalid position");
                    }
                };

                let items = lsp_completion::complete_with_analysis(&analysis, line, column)
                    .into_iter()
                    .map(|item| {
                        let mut value = json!({
                            "label": item.label,
                            "kind": completion_item_kind_to_lsp(item.kind),
                        });
                        if let Some(detail) = item.detail {
                            value["detail"] = Value::String(detail);
                        }
                        value
                    })
                    .collect::<Vec<Value>>();

                json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "isIncomplete": false,
                        "items": items,
                    }
                })
            }
            "textDocument/hover" => {
                let uri = match request_uri(params) {
                    Some(value) => value,
                    None => {
                        return invalid_params_response(id, "Missing textDocument.uri");
                    }
                };
                let analysis = match self.resolve_document_analysis(&uri) {
                    Ok(content) => content,
                    Err(message) => {
                        return invalid_params_response(id, &message);
                    }
                };
                let source = &analysis.source;
                let (line, column) = match request_position(params, source) {
                    Some(value) => value,
                    None => {
                        return invalid_params_response(id, "Missing or invalid position");
                    }
                };
                let line_index = Utf16LineIndex::new(source);

                let result = lsp_hover::hover_with_analysis(&analysis, line, column).map(|info| {
                    let start_character = line_index.column(info.line, info.column);
                    let end_character =
                        line_index.column(info.line, info.column + info.symbol.chars().count());
                    json!({
                        "contents": {
                            "kind": "markdown",
                            "value": info.detail,
                        },
                        "range": {
                            "start": {
                                "line": zero_based(info.line),
                                "character": start_character,
                            },
                            "end": {
                                "line": zero_based(info.line),
                                "character": end_character,
                            }
                        }
                    })
                });

                json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": result.unwrap_or(Value::Null)
                })
            }
            "textDocument/definition" => {
                let uri = match request_uri(params) {
                    Some(value) => value,
                    None => {
                        return invalid_params_response(id, "Missing textDocument.uri");
                    }
                };
                let source = match self.resolve_document_source(&uri) {
                    Ok(content) => content,
                    Err(message) => {
                        return invalid_params_response(id, &message);
                    }
                };
                let (line, column) = match request_position(params, &source) {
                    Some(value) => value,
                    None => {
                        return invalid_params_response(id, "Missing or invalid position");
                    }
                };
                let line_index = Utf16LineIndex::new(&source);

                let result = lsp_definition::find_definition(&source, line, column)
                    .map(|location| {
                        let start_character = line_index.column(location.line, location.column);
                        let end_character = line_index
                            .column(location.line, location.column + location.name.chars().count());
                        json!({
                            "uri": uri,
                            "range": {
                                "start": {
                                    "line": zero_based(location.line),
                                    "character": start_character,
                                },
                                "end": {
                                    "line": zero_based(location.line),
                                    "character": end_character,
                                }
                            }
                        })
                    })
                    .unwrap_or(Value::Null);

                json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": result
                })
            }
            "textDocument/references" => {
                let uri = match request_uri(params) {
                    Some(value) => value,
                    None => {
                        return invalid_params_response(id, "Missing textDocument.uri");
                    }
                };
                let include_definition = params
                    .and_then(|value| value.get("context"))
                    .and_then(|value| value.get("includeDeclaration"))
                    .and_then(Value::as_bool)
                    .unwrap_or(true);

                let source = match self.resolve_document_source(&uri) {
                    Ok(content) => content,
                    Err(message) => {
                        return invalid_params_response(id, &message);
                    }
                };
                let (line, column) = match request_position(params, &source) {
                    Some(value) => value,
                    None => {
                        return invalid_params_response(id, "Missing or invalid position");
                    }
                };
                let line_index = Utf16LineIndex::new(&source);

                let references =
                    lsp_references::find_references(&source, line, column, include_definition)
                        .into_iter()
                        .map(|reference| {
                            let start_character =
                                line_index.column(reference.line, reference.column);
                            let end_character = line_index
                                .column(reference.line, reference.column + reference.length);
                            json!({
                                "uri": uri,
                                "range": {
                                    "start": {
                                        "line": zero_based(reference.line),
                                        "character": start_character,
                                    },
                                    "end": {
                                        "line": zero_based(reference.line),
                                        "character": end_character,
                                    }
                                }
                            })
                        })
                        .collect::<Vec<Value>>();

                json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": references
                })
            }
            "textDocument/rename" => {
                let uri = match request_uri(params) {
                    Some(value) => value,
                    None => {
                        return invalid_params_response(id, "Missing textDocument.uri");
                    }
                };
                let new_name =
                    match params.and_then(|value| value.get("newName")).and_then(Value::as_str) {
                        Some(value) => value,
                        None => {
                            return invalid_params_response(id, "Missing newName");
                        }
                    };

                let source = match self.resolve_document_source(&uri) {
                    Ok(content) => content,
                    Err(message) => {
                        return invalid_params_response(id, &message);
                    }
                };
                let (line, column) = match request_position(params, &source) {
                    Some(value) => value,
                    None => {
                        return invalid_params_response(id, "Missing or invalid position");
                    }
                };

                let edits = match lsp_rename::rename_edits(&source, line, column, new_name) {
                    Ok(value) => value,
                    Err(message) => {
                        return invalid_params_response(id, &message);
                    }
                };
                let line_index = Utf16LineIndex::new(&source);

                let edits = edits
                    .into_iter()
                    .map(|edit| {
                        let start_character = line_index.column(edit.line, edit.column);
                        let end_character = line_index
                            .column(edit.line, edit.column + edit.old_name.chars().count());
                        json!({
                            "range": {
                                "start": {
                                    "line": zero_based(edit.line),
                                    "character": start_character,
                                },
                                "end": {
                                    "line": zero_based(edit.line),
                                    "character": end_character,
                                }
                            },
                            "newText": edit.new_name,
                        })
                    })
                    .collect::<Vec<Value>>();

                json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "changes": {
                            uri: edits,
                        }
                    }
                })
            }
            "textDocument/codeAction" => {
                let uri = match request_uri(params) {
                    Some(value) => value,
                    None => {
                        return invalid_params_response(id, "Missing textDocument.uri");
                    }
                };
                let source = match self.resolve_document_source(&uri) {
                    Ok(content) => content,
                    Err(message) => {
                        return invalid_params_response(id, &message);
                    }
                };
                let line_index = Utf16LineIndex::new(&source);

                let actions = lsp_code_actions::code_actions(&source)
                    .into_iter()
                    .map(|action| {
                        let action_uri = uri.clone();
                        let start_character = line_index.column(action.line, action.column);
                        let end_character = line_index
                            .column(action.line, action.column + action.replaced_characters);
                        json!({
                            "title": action.title,
                            "kind": "quickfix",
                            "edit": {
                                "changes": {
                                    action_uri: [{
                                        "range": {
                                            "start": {
                                                "line": zero_based(action.line),
                                                "character": start_character,
                                            },
                                            "end": {
                                                "line": zero_based(action.line),
                                                "character": end_character,
                                            }
                                        },
                                        "newText": action.replacement,
                                    }]
                                }
                            }
                        })
                    })
                    .collect::<Vec<Value>>();

                json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": actions
                })
            }
            "textDocument/semanticTokens/full" => {
                let uri = match request_uri(params) {
                    Some(value) => value,
                    None => {
                        return invalid_params_response(id, "Missing textDocument.uri");
                    }
                };

                let source = match self.resolve_document_source(&uri) {
                    Ok(content) => content,
                    Err(message) => {
                        return invalid_params_response(id, &message);
                    }
                };

                let data = collect_semantic_token_data(&source);
                json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "data": data
                    }
                })
            }
            "textDocument/inlayHint" => {
                let uri = match request_uri(params) {
                    Some(value) => value,
                    None => {
                        return invalid_params_response(id, "Missing textDocument.uri");
                    }
                };

                let source = match self.resolve_document_source(&uri) {
                    Ok(content) => content,
                    Err(message) => {
                        return invalid_params_response(id, &message);
                    }
                };

                let range = match request_range(params) {
                    Some(value) => value,
                    None => {
                        return invalid_params_response(id, "Missing or invalid range");
                    }
                };
                let hints = collect_inlay_hints(&source)
                    .into_iter()
                    .filter(|hint| {
                        let line = hint["position"]["line"].as_u64().unwrap_or(0) as usize;
                        let character =
                            hint["position"]["character"].as_u64().unwrap_or(0) as usize;
                        position_in_range((line, character), range)
                    })
                    .collect::<Vec<Value>>();
                json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": hints
                })
            }
            "textDocument/codeLens" => {
                let uri = match request_uri(params) {
                    Some(value) => value,
                    None => {
                        return invalid_params_response(id, "Missing textDocument.uri");
                    }
                };

                let source = match self.resolve_document_source(&uri) {
                    Ok(content) => content,
                    Err(message) => {
                        return invalid_params_response(id, &message);
                    }
                };

                let lenses = collect_code_lenses(&source);
                json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": lenses
                })
            }
            "textDocument/formatting" => {
                let uri = match request_uri(params) {
                    Some(value) => value,
                    None => {
                        return invalid_params_response(id, "Missing textDocument.uri");
                    }
                };

                let source = match self.resolve_document_source(&uri) {
                    Ok(content) => content,
                    Err(message) => {
                        return invalid_params_response(id, &message);
                    }
                };

                let options = formatter_options_from_lsp_params(params);
                let Some(formatted) = formatter::format_source_with_limit(
                    &source,
                    &options,
                    crate::runtime_limits::MAX_FILE_IO_BYTES,
                ) else {
                    return invalid_params_response(id, "Formatted source exceeds 8 MiB");
                };

                let edits = if formatted == source.as_ref() {
                    Vec::new()
                } else {
                    vec![full_document_text_edit(&source, formatted)]
                };

                json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": edits
                })
            }
            "textDocument/rangeFormatting" => {
                let uri = match request_uri(params) {
                    Some(value) => value,
                    None => {
                        return invalid_params_response(id, "Missing textDocument.uri");
                    }
                };

                let source = match self.resolve_document_source(&uri) {
                    Ok(content) => content,
                    Err(message) => {
                        return invalid_params_response(id, &message);
                    }
                };

                let range = match request_range(params) {
                    Some(value) => value,
                    None => {
                        return invalid_params_response(id, "Missing or invalid range");
                    }
                };
                let byte_range = match source_byte_range(&source, range) {
                    Some(value) => value,
                    None => {
                        return invalid_params_response(id, "Range is outside the document");
                    }
                };
                if byte_range.is_empty() || formatter::splits_protected_text(&source, &byte_range) {
                    return json!({ "jsonrpc": "2.0", "id": id, "result": [] });
                }
                let selected = &source[byte_range];
                let options = formatter_options_from_lsp_params(params);
                let Some(formatted) = formatter::format_source_with_limit(
                    selected,
                    &options,
                    crate::runtime_limits::MAX_FILE_IO_BYTES,
                ) else {
                    return invalid_params_response(id, "Formatted source exceeds 8 MiB");
                };
                let edits = if formatted == selected {
                    Vec::new()
                } else {
                    vec![json!({
                        "range": {
                            "start": {
                                "line": range.0.0,
                                "character": range.0.1,
                            },
                            "end": {
                                "line": range.1.0,
                                "character": range.1.1,
                            }
                        },
                        "newText": formatted,
                    })]
                };

                json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": edits
                })
            }
            "textDocument/documentSymbol" => {
                let uri = match request_uri(params) {
                    Some(value) => value,
                    None => {
                        return invalid_params_response(id, "Missing textDocument.uri");
                    }
                };

                let source = match self.resolve_document_source(&uri) {
                    Ok(content) => content,
                    Err(message) => {
                        return invalid_params_response(id, &message);
                    }
                };
                let line_index = Utf16LineIndex::new(&source);

                let symbols = collect_document_symbols(&source)
                    .into_iter()
                    .map(|symbol| {
                        let start_character = line_index.column(symbol.line, symbol.column);
                        let end_character =
                            line_index.column(symbol.line, symbol.column + symbol.length);
                        json!({
                            "name": symbol.name,
                            "kind": symbol.kind,
                            "range": {
                                "start": {
                                    "line": zero_based(symbol.line),
                                    "character": start_character,
                                },
                                "end": {
                                    "line": zero_based(symbol.line),
                                    "character": end_character,
                                }
                            },
                            "selectionRange": {
                                "start": {
                                    "line": zero_based(symbol.line),
                                    "character": start_character,
                                },
                                "end": {
                                    "line": zero_based(symbol.line),
                                    "character": end_character,
                                }
                            }
                        })
                    })
                    .collect::<Vec<Value>>();

                json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": symbols
                })
            }
            "workspace/symbol" => {
                let query = params
                    .and_then(|value| value.get("query"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_lowercase();

                let mut symbols = Vec::new();
                let mut uris: Vec<String> = self.documents.keys().cloned().collect();
                uris.sort();

                for uri in uris.into_iter() {
                    let source = match self.documents.get(&uri) {
                        Some(content) => &content.analysis.source,
                        None => continue,
                    };
                    let line_index = Utf16LineIndex::new(source);

                    for symbol in collect_document_symbols(source).into_iter() {
                        if !query.is_empty() && !symbol.name.to_lowercase().contains(&query) {
                            continue;
                        }

                        let start_character = line_index.column(symbol.line, symbol.column);
                        let end_character =
                            line_index.column(symbol.line, symbol.column + symbol.length);
                        symbols.push(json!({
                            "name": symbol.name,
                            "kind": symbol.kind,
                            "location": {
                                "uri": uri,
                                "range": {
                                    "start": {
                                        "line": zero_based(symbol.line),
                                        "character": start_character,
                                    },
                                    "end": {
                                        "line": zero_based(symbol.line),
                                        "character": end_character,
                                    }
                                }
                            }
                        }));
                    }
                }

                json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": symbols
                })
            }
            _ => method_not_found_response(id, method),
        }
    }

    fn handle_notification(&mut self, method: &str, params: Option<&Value>) -> Vec<Value> {
        match method {
            "initialized" => Vec::new(),
            "$/cancelRequest" => {
                if let Some(id) = params.and_then(|value| value.get("id")) {
                    self.remember_cancellation(id);
                }
                Vec::new()
            }
            "exit" => {
                self.exit_requested = true;
                Vec::new()
            }
            "textDocument/didOpen" => {
                let uri = params
                    .and_then(|value| value.get("textDocument"))
                    .and_then(|value| value.get("uri"))
                    .and_then(Value::as_str)
                    .map(|value| value.to_string());
                let text = params
                    .and_then(|value| value.get("textDocument"))
                    .and_then(|value| value.get("text"))
                    .and_then(Value::as_str)
                    .map(|value| value.to_string());

                match (uri, text) {
                    (Some(uri_value), Some(text_value)) => {
                        let affected = self.store_document(&uri_value, text_value);
                        self.publish_diagnostics_for(&affected)
                    }
                    _ => Vec::new(),
                }
            }
            "textDocument/didChange" => {
                let uri = params
                    .and_then(|value| value.get("textDocument"))
                    .and_then(|value| value.get("uri"))
                    .and_then(Value::as_str)
                    .map(|value| value.to_string());
                let new_text = params
                    .and_then(|value| value.get("contentChanges"))
                    .and_then(Value::as_array)
                    .and_then(|changes| changes.first())
                    .and_then(|change| change.get("text"))
                    .and_then(Value::as_str)
                    .map(|value| value.to_string());

                match (uri, new_text) {
                    (Some(uri_value), Some(text_value)) => {
                        let affected = self.store_document(&uri_value, text_value);
                        self.publish_diagnostics_for(&affected)
                    }
                    _ => Vec::new(),
                }
            }
            "textDocument/didClose" => {
                if let Some(uri) = params
                    .and_then(|value| value.get("textDocument"))
                    .and_then(|value| value.get("uri"))
                    .and_then(Value::as_str)
                {
                    let closed_path = self.documents.remove(uri).and_then(|state| state.path);
                    let mut notifications = vec![json!({
                        "jsonrpc": "2.0",
                        "method": "textDocument/publishDiagnostics",
                        "params": {
                            "uri": uri,
                            "diagnostics": [],
                        }
                    })];
                    if let Some(path) = closed_path {
                        self.module_cache.clear_source_override(&path);
                        let affected = self.refresh_dependents(&path, None);
                        notifications.extend(self.publish_diagnostics_for(&affected));
                    }
                    return notifications;
                }

                Vec::new()
            }
            _ => Vec::new(),
        }
    }

    fn publish_diagnostics_notification(&self, uri: &str) -> Value {
        let state = self.documents.get(uri);
        let source = state.map_or("", |state| state.analysis.source.as_ref());
        let line_index = Utf16LineIndex::new(source);
        let diagnostics = state
            .map(|state| lsp_diagnostics::diagnose_with_analysis(&state.analysis))
            .unwrap_or_default()
            .into_iter()
            .map(|diagnostic| {
                let start_character = line_index.column(diagnostic.line, diagnostic.column);
                let end_character = line_index.column(diagnostic.line, diagnostic.column + 1);
                json!({
                    "range": {
                        "start": {
                            "line": zero_based(diagnostic.line),
                            "character": start_character,
                        },
                        "end": {
                            "line": zero_based(diagnostic.line),
                            "character": end_character,
                        }
                    },
                    "severity": match diagnostic.severity {
                        crate::errors::DiagnosticSeverity::Error => 1,
                        crate::errors::DiagnosticSeverity::Warning => 2,
                    },
                    "source": "kujo",
                    "message": diagnostic.message,
                })
            })
            .collect::<Vec<Value>>();

        json!({
            "jsonrpc": "2.0",
            "method": "textDocument/publishDiagnostics",
            "params": {
                "uri": uri,
                "diagnostics": diagnostics,
            }
        })
    }

    fn resolve_document_source(&self, uri: &str) -> Result<Cow<'_, str>, String> {
        if let Some(existing) = self.documents.get(uri) {
            return Ok(Cow::Borrowed(&existing.analysis.source));
        }

        let path = file_uri_to_path(uri)
            .ok_or_else(|| format!("Unable to resolve URI '{}' to a local file", uri))?;

        read_document_file(&path).map(Cow::Owned)
    }

    fn resolve_document_analysis(&self, uri: &str) -> Result<Arc<AnalyzedProgram>, String> {
        if let Some(existing) = self.documents.get(uri) {
            return Ok(Arc::clone(&existing.analysis));
        }
        let path = file_uri_to_path(uri)
            .ok_or_else(|| format!("Unable to resolve URI '{}' to a local file", uri))?;
        let source = read_document_file(&path)?;
        Ok(Arc::new(AnalyzedProgram::analyze(source, Some(&path), Arc::clone(&self.module_cache))))
    }

    fn store_document(&mut self, uri: &str, source: String) -> Vec<String> {
        let path = file_uri_to_path(uri).map(|path| fs::canonicalize(&path).unwrap_or(path));
        let source = Arc::<str>::from(source);
        if let Some(path) = path.as_ref() {
            self.module_cache.set_source_override(path.clone(), Arc::clone(&source));
        }
        let analysis = Arc::new(AnalyzedProgram::analyze(
            source,
            path.as_deref(),
            Arc::clone(&self.module_cache),
        ));
        self.analysis_count = self.analysis_count.saturating_add(1);
        self.documents.insert(uri.to_string(), DocumentState { analysis, path: path.clone() });

        let mut affected = vec![uri.to_string()];
        if let Some(path) = path.as_ref() {
            affected.extend(self.refresh_dependents(path, Some(uri)));
        }
        affected
    }

    fn refresh_dependents(
        &mut self,
        changed_path: &PathBuf,
        excluded_uri: Option<&str>,
    ) -> Vec<String> {
        let mut changed_paths = HashSet::from([changed_path.clone()]);
        let mut refreshed = HashSet::<String>::new();

        loop {
            let mut next = self
                .documents
                .iter()
                .filter(|(uri, state)| {
                    excluded_uri != Some(uri.as_str())
                        && !refreshed.contains(uri.as_str())
                        && state
                            .analysis
                            .facts
                            .module_dependencies
                            .iter()
                            .any(|dependency| changed_paths.contains(dependency))
                })
                .map(|(uri, _)| uri.clone())
                .collect::<Vec<_>>();
            next.sort();
            if next.is_empty() {
                break;
            }

            for uri in next {
                let Some(state) = self.documents.get(&uri).cloned() else {
                    continue;
                };
                let analysis = Arc::new(AnalyzedProgram::analyze(
                    Arc::clone(&state.analysis.source),
                    state.path.as_deref(),
                    Arc::clone(&self.module_cache),
                ));
                self.analysis_count = self.analysis_count.saturating_add(1);
                if let Some(path) = state.path.as_ref() {
                    changed_paths.insert(path.clone());
                }
                self.documents.insert(uri.clone(), DocumentState { analysis, path: state.path });
                refreshed.insert(uri);
            }
        }

        let mut dependent_uris = refreshed.into_iter().collect::<Vec<_>>();
        dependent_uris.sort();
        dependent_uris
    }

    fn publish_diagnostics_for(&self, uris: &[String]) -> Vec<Value> {
        uris.iter().map(|uri| self.publish_diagnostics_notification(uri)).collect()
    }

    fn log_json(&mut self, direction: &str, value: &Value) {
        if !self.deterministic_logging {
            return;
        }

        let serialized = match serde_json::to_string(value) {
            Ok(content) => content,
            Err(_) => "{\"error\":\"serialization\"}".to_string(),
        };

        eprintln!("lsp-log[{}] {} {}", self.log_sequence, direction, serialized);
        self.log_sequence += 1;
    }
}

pub fn run_stdio_server(config: LspServerConfig) -> i32 {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut reader = BufReader::new(stdin.lock());
    let mut writer = stdout.lock();

    let mut server = LspServer::new(config);

    loop {
        let payload = match read_lsp_message(&mut reader) {
            Ok(Some(message)) => message,
            Ok(None) => break,
            Err(error) => {
                eprintln!("LSP transport read error: {}", error);
                return 1;
            }
        };

        let value: Value = match serde_json::from_str(&payload) {
            Ok(parsed) => parsed,
            Err(error) => {
                eprintln!("Invalid LSP JSON payload: {}", error);
                continue;
            }
        };

        let responses = server.process_message(&value);
        for response in responses.iter() {
            if let Err(error) = write_lsp_message(&mut writer, response) {
                eprintln!("LSP transport write error: {}", error);
                return 1;
            }
        }

        if server.is_exit_requested() {
            return server.exit_code();
        }
    }

    server.exit_code()
}

fn read_lsp_message<R: BufRead>(reader: &mut R) -> io::Result<Option<String>> {
    let mut content_length: Option<usize> = None;
    let mut header_bytes = 0;
    let mut line = String::new();

    loop {
        line.clear();
        let remaining = MAX_LSP_HEADER_BYTES - header_bytes;
        let read = (&mut *reader).take((remaining + 1) as u64).read_line(&mut line)?;
        if read > remaining {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("LSP headers exceed maximum size ({MAX_LSP_HEADER_BYTES} bytes)"),
            ));
        }

        if read == 0 && header_bytes == 0 {
            return Ok(None);
        }
        if !line.ends_with('\n') {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "EOF before LSP payload body",
            ));
        }
        header_bytes += read;

        if line == "\r\n" || line == "\n" {
            break;
        }

        let trimmed = line.trim();
        if let Some((name, value)) = trimmed.split_once(':') {
            if name.eq_ignore_ascii_case("Content-Length") {
                if content_length.is_some() {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "Duplicate Content-Length header",
                    ));
                }
                content_length = Some(value.trim().parse::<usize>().map_err(|_| {
                    io::Error::new(io::ErrorKind::InvalidData, "Invalid Content-Length header")
                })?);
            }
        }
    }

    let size = match content_length {
        Some(value) => value,
        None => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Missing Content-Length header",
            ));
        }
    };
    if size > MAX_LSP_MESSAGE_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "LSP payload exceeds maximum message size ({} bytes > {} bytes)",
                size, MAX_LSP_MESSAGE_BYTES
            ),
        ));
    }

    let mut buffer = vec![0u8; size];
    reader.read_exact(&mut buffer)?;

    String::from_utf8(buffer)
        .map(Some)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error.to_string()))
}

fn write_lsp_message<W: Write>(writer: &mut W, value: &Value) -> io::Result<()> {
    let payload = serde_json::to_string(value)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error.to_string()))?;

    write!(writer, "Content-Length: {}\r\n\r\n{}", payload.len(), payload)?;
    writer.flush()
}

fn read_document_file(path: &Path) -> Result<String, String> {
    let read_error = |error: io::Error| format!("Failed to read '{}': {}", path.display(), error);
    let (file, metadata) = crate::path_security::open_regular_file(path).map_err(read_error)?;
    let limit = MAX_LSP_MESSAGE_BYTES as u64;
    let size_error = || {
        format!(
            "Failed to read '{}': document exceeds maximum size ({} bytes)",
            path.display(),
            limit
        )
    };
    if metadata.len() > limit {
        return Err(size_error());
    }

    let mut bytes = Vec::new();
    file.take(limit + 1).read_to_end(&mut bytes).map_err(read_error)?;
    if bytes.len() as u64 > limit {
        return Err(size_error());
    }
    String::from_utf8(bytes).map_err(|_| {
        format!("Failed to read '{}': stream did not contain valid UTF-8", path.display())
    })
}

fn request_uri(params: Option<&Value>) -> Option<String> {
    params
        .and_then(|value| value.get("textDocument"))
        .and_then(|value| value.get("uri"))
        .and_then(Value::as_str)
        .map(|value| value.to_string())
}

fn request_position(params: Option<&Value>, source: &str) -> Option<(usize, usize)> {
    let line = params
        .and_then(|value| value.get("position"))
        .and_then(|value| value.get("line"))
        .and_then(Value::as_u64)? as usize;
    let utf16_column = params
        .and_then(|value| value.get("position"))
        .and_then(|value| value.get("character"))
        .and_then(Value::as_u64)? as usize;

    let column = utf16_column_to_char_column(source, line, utf16_column)?;
    Some((line + 1, column + 1))
}

fn utf16_column_to_char_column(source: &str, line: usize, utf16_column: usize) -> Option<usize> {
    let (content, _) = crate::lexer::source_lines(source).nth(line)?;
    let mut utf16_offset = 0usize;
    let mut char_column = 0usize;
    for character in content.chars() {
        if utf16_offset == utf16_column {
            return Some(char_column);
        }
        utf16_offset = utf16_offset.saturating_add(character.len_utf16());
        if utf16_offset > utf16_column {
            return None;
        }
        char_column += 1;
    }
    (utf16_offset == utf16_column).then_some(char_column)
}

struct Utf16LineIndex {
    lines: Vec<(usize, usize)>,
    surrogate_positions: Vec<usize>,
}

impl Utf16LineIndex {
    fn new(source: &str) -> Self {
        let mut lines = Vec::new();
        let mut surrogate_positions = Vec::new();
        let mut line_start = 0;
        for (line, _) in crate::lexer::source_lines(source) {
            let char_count = if line.is_ascii() {
                line.len()
            } else {
                let mut count = 0;
                for character in line.chars() {
                    if character.len_utf16() == 2 {
                        surrogate_positions.push(line_start + count);
                    }
                    count += 1;
                }
                count
            };
            lines.push((line_start, char_count));
            line_start += char_count + 1;
        }
        Self { lines, surrogate_positions }
    }

    fn column(&self, line: usize, column: usize) -> usize {
        let Some(&(start, len)) = self.lines.get(line.saturating_sub(1)) else {
            return 0;
        };
        let chars = len.min(column.saturating_sub(1));
        let first = self.surrogate_positions.partition_point(|&position| position < start);
        let next =
            self.surrogate_positions[first..].partition_point(|&position| position < start + chars);
        chars + next
    }
}

type LspRange = ((usize, usize), (usize, usize));

fn request_range(params: Option<&Value>) -> Option<LspRange> {
    let range = params?.get("range")?;
    let start = range.get("start")?;
    let end = range.get("end")?;
    let start_position = (
        usize::try_from(start.get("line")?.as_u64()?).ok()?,
        usize::try_from(start.get("character")?.as_u64()?).ok()?,
    );
    let end_position = (
        usize::try_from(end.get("line")?.as_u64()?).ok()?,
        usize::try_from(end.get("character")?.as_u64()?).ok()?,
    );
    (start_position <= end_position).then_some((start_position, end_position))
}

fn position_in_range(position: (usize, usize), range: LspRange) -> bool {
    range.0 <= position && position < range.1
}

fn source_byte_range(source: &str, range: LspRange) -> Option<std::ops::Range<usize>> {
    let start = source_byte_offset(source, range.0)?;
    let end = source_byte_offset(source, range.1)?;
    Some(start..end)
}

fn source_byte_offset(source: &str, position: (usize, usize)) -> Option<usize> {
    let (target_line, target_character) = position;
    let mut line_start = 0usize;

    for (line_number, (content, ending)) in crate::lexer::source_lines(source).enumerate() {
        if line_number == target_line {
            let mut utf16_offset = 0usize;
            for (byte_index, character) in content.char_indices() {
                if utf16_offset == target_character {
                    return Some(line_start + byte_index);
                }
                utf16_offset = utf16_offset.saturating_add(character.len_utf16());
                if utf16_offset > target_character {
                    return None;
                }
            }
            return (utf16_offset == target_character).then_some(line_start + content.len());
        }
        line_start += content.len() + ending.len();
    }

    None
}

fn file_uri_to_path(uri: &str) -> Option<PathBuf> {
    if !uri.starts_with("file://") {
        return None;
    }

    let encoded_path = &uri[7..];
    let decoded = urlencoding::decode(encoded_path).ok()?;

    #[cfg(windows)]
    {
        let normalized = decoded.trim_start_matches('/').replace('/', "\\");
        return Some(PathBuf::from(normalized));
    }

    #[cfg(not(windows))]
    {
        Some(PathBuf::from(decoded.into_owned()))
    }
}

fn zero_based(one_based: usize) -> usize {
    one_based.saturating_sub(1)
}

fn completion_item_kind_to_lsp(kind: CompletionItemKind) -> u8 {
    match kind {
        CompletionItemKind::Builtin => 3,
        CompletionItemKind::Function => 3,
        CompletionItemKind::Variable => 6,
        CompletionItemKind::Struct => 22,
        CompletionItemKind::Field => 5,
        CompletionItemKind::Method => 2,
        CompletionItemKind::Module => 9,
    }
}

#[derive(Debug, Clone)]
struct SymbolEntry {
    name: String,
    line: usize,
    column: usize,
    length: usize,
    kind: u8,
}

fn formatter_options_from_lsp_params(params: Option<&Value>) -> FormatterOptions {
    let tab_size = params
        .and_then(|value| value.get("options"))
        .and_then(|value| value.get("tabSize"))
        .and_then(Value::as_u64)
        .map(|value| value as usize)
        .unwrap_or(4);

    FormatterOptions { indent_width: tab_size.max(1), line_length: 100, sort_imports: true }
}

fn full_document_text_edit(source: &str, new_text: String) -> Value {
    let (end_line, end_character) = source_end_position(source);
    json!({
        "range": {
            "start": {
                "line": 0,
                "character": 0,
            },
            "end": {
                "line": end_line,
                "character": end_character,
            }
        },
        "newText": new_text,
    })
}

fn source_end_position(source: &str) -> (usize, usize) {
    if source.is_empty() {
        return (0, 0);
    }

    let end_line = source.bytes().filter(|byte| *byte == b'\n').count();
    let final_line = source.rsplit_once('\n').map_or(source, |(_, tail)| tail);
    let end_character = final_line.encode_utf16().count();
    (end_line, end_character)
}

fn collect_document_symbols(source: &str) -> Vec<SymbolEntry> {
    let mut symbols = Vec::new();
    let tokens = match lexer::tokenize(source) {
        Ok(tokens) => tokens,
        Err(_) => return symbols,
    };
    let mut index = 0;

    while index < tokens.len() {
        let token = &tokens[index];
        match &token.kind {
            TokenKind::Keyword(keyword) if keyword == "func" => {
                if let Some(name_token) = tokens.get(index + 1) {
                    if let TokenKind::Identifier(name) = &name_token.kind {
                        let start = name_token.column.saturating_sub(name.chars().count());
                        if start > 0 {
                            symbols.push(SymbolEntry {
                                name: name.clone(),
                                line: name_token.line,
                                column: start,
                                length: name.chars().count(),
                                kind: 12,
                            });
                        }
                    }
                }
            }
            TokenKind::Keyword(keyword)
                if keyword == "let" || keyword == "mut" || keyword == "const" =>
            {
                let mut name_index = index + 1;
                if keyword == "let" {
                    if let Some(next_token) = tokens.get(name_index) {
                        if let TokenKind::Keyword(next_keyword) = &next_token.kind {
                            if next_keyword == "mut" {
                                name_index += 1;
                            }
                        }
                    }
                }

                if let Some(name_token) = tokens.get(name_index) {
                    if let TokenKind::Identifier(name) = &name_token.kind {
                        let start = name_token.column.saturating_sub(name.chars().count());
                        if start > 0 {
                            symbols.push(SymbolEntry {
                                name: name.clone(),
                                line: name_token.line,
                                column: start,
                                length: name.chars().count(),
                                kind: 13,
                            });
                        }
                    }
                }
            }
            _ => {}
        }

        index += 1;
    }

    symbols
}

fn token_type_index(kind: &TokenKind) -> Option<u32> {
    match kind {
        TokenKind::Identifier(_) => Some(8), // variable
        TokenKind::Keyword(_) => Some(15),   // keyword
        TokenKind::String(_) | TokenKind::InterpolatedString(_) => Some(18), // string
        TokenKind::Int(_) | TokenKind::Float(_) => Some(19), // number
        TokenKind::Operator(_) => Some(21),  // operator
        TokenKind::Bool(_) => Some(15),      // keyword-like literal
        _ => None,
    }
}

fn token_source<'a>(
    source: &'a str,
    token: &Token,
    string_ends: &mut impl Iterator<Item = usize>,
) -> Option<&'a str> {
    let tail = source.get(token.byte_offset..)?;
    match &token.kind {
        TokenKind::Identifier(name) | TokenKind::Keyword(name) | TokenKind::Operator(name) => {
            tail.get(..name.len())
        }
        TokenKind::String(_) | TokenKind::InterpolatedString(_) => {
            source.get(token.byte_offset..string_ends.next()?)
        }
        TokenKind::Int(_) | TokenKind::Float(_) => {
            let bytes = tail.as_bytes();
            let mut byte_len = bytes.iter().take_while(|byte| byte.is_ascii_digit()).count();
            if bytes.get(byte_len) == Some(&b'.')
                && bytes.get(byte_len + 1).is_some_and(u8::is_ascii_digit)
            {
                byte_len += 1;
                byte_len +=
                    bytes[byte_len..].iter().take_while(|byte| byte.is_ascii_digit()).count();
            }
            tail.get(..byte_len)
        }
        TokenKind::Bool(value) => {
            let text = if *value { "true" } else { "false" };
            tail.get(..text.len())
        }
        TokenKind::Punctuation(character) => tail.get(..character.len_utf8()),
        TokenKind::Eof => None,
    }
}

fn collect_semantic_token_data(source: &str) -> Vec<u32> {
    let mut string_ends = Vec::new();
    let tokens = match lexer::tokenize_with_string_ends(source, &mut string_ends) {
        Ok(tokens) => tokens,
        Err(_) => return Vec::new(),
    };

    let mut string_ends = string_ends.into_iter();
    let mut encoded = Vec::new();
    let mut previous_line = 0usize;
    let mut previous_start = 0usize;
    let mut previous_offset = 0usize;

    for token in tokens.iter() {
        let Some(token_type) = token_type_index(&token.kind) else {
            continue;
        };
        let Some(raw) = token_source(source, token, &mut string_ends) else {
            continue;
        };
        // Lexer offsets are ordered. Visit each gap once, resetting the
        // column after the last newline even if skipped tokens span lines.
        let gap = &source[previous_offset..token.byte_offset];
        let mut start_zero = if let Some((_, line_prefix)) = gap.rsplit_once(['\r', '\n']) {
            line_prefix.encode_utf16().count()
        } else {
            previous_start + gap.encode_utf16().count()
        };
        let mut offset = token.byte_offset;
        // Clients can decode line-local tokens without multiline support.
        let mut line_zero = zero_based(token.line);
        let mut parts = raw.split_inclusive(['\r', '\n']).peekable();
        while let Some(part) = parts.next() {
            let text = part.trim_end_matches(['\r', '\n']);
            if !text.is_empty() {
                let delta_line = line_zero - previous_line;
                let delta_start =
                    if delta_line == 0 { start_zero - previous_start } else { start_zero };
                encoded.extend([
                    delta_line as u32,
                    delta_start as u32,
                    text.encode_utf16().count() as u32,
                    token_type,
                    0,
                ]);
                previous_line = line_zero;
                previous_start = start_zero;
                previous_offset = offset;
            }
            offset += part.len();
            if part.ends_with('\r') && parts.next_if_eq(&"\n").is_some() {
                offset += 1;
            }
            line_zero += 1;
            start_zero = 0;
        }
    }

    encoded
}

fn infer_binding_type_hint(token: &TokenKind) -> Option<&'static str> {
    match token {
        TokenKind::Int(_) => Some("int"),
        TokenKind::Float(_) => Some("float"),
        TokenKind::String(_) | TokenKind::InterpolatedString(_) => Some("string"),
        TokenKind::Bool(_) => Some("bool"),
        TokenKind::Keyword(keyword) if keyword == "func" => Some("function"),
        TokenKind::Punctuation('[') => Some("array"),
        TokenKind::Punctuation('{') => Some("dict"),
        _ => None,
    }
}

fn collect_inlay_hints(source: &str) -> Vec<Value> {
    let tokens = match lexer::tokenize(source) {
        Ok(tokens) => tokens,
        Err(_) => return Vec::new(),
    };
    let line_index = Utf16LineIndex::new(source);

    let mut hints = Vec::new();
    let mut index = 0usize;
    while index < tokens.len() {
        let token = &tokens[index];
        let keyword = match &token.kind {
            TokenKind::Keyword(keyword)
                if keyword == "let" || keyword == "mut" || keyword == "const" =>
            {
                keyword
            }
            _ => {
                index += 1;
                continue;
            }
        };

        let mut name_index = index + 1;
        if keyword == "let" {
            if let Some(TokenKind::Keyword(next_keyword)) = tokens.get(name_index).map(|t| &t.kind)
            {
                if next_keyword == "mut" {
                    name_index += 1;
                }
            }
        }

        let Some(name_token) = tokens.get(name_index) else {
            index += 1;
            continue;
        };
        let TokenKind::Identifier(_) = &name_token.kind else {
            index += 1;
            continue;
        };

        let Some(operator_token) = tokens.get(name_index + 1) else {
            index += 1;
            continue;
        };
        let TokenKind::Operator(operator) = &operator_token.kind else {
            index += 1;
            continue;
        };
        if operator != ":=" {
            index += 1;
            continue;
        }

        let Some(value_token) = tokens.get(name_index + 2) else {
            index += 1;
            continue;
        };
        let Some(type_label) = infer_binding_type_hint(&value_token.kind) else {
            index += 1;
            continue;
        };

        hints.push(json!({
            "position": {
                "line": zero_based(name_token.line),
                "character": line_index.column(name_token.line, name_token.column),
            },
            "label": format!(": {}", type_label),
            "kind": 1
        }));

        index += 1;
    }

    hints
}

fn collect_code_lenses(source: &str) -> Vec<Value> {
    let line_index = Utf16LineIndex::new(source);
    collect_document_symbols(source)
        .into_iter()
        .filter(|symbol| symbol.kind == 12)
        .map(|symbol| {
            let start_character = line_index.column(symbol.line, symbol.column);
            let end_character = line_index.column(symbol.line, symbol.column + symbol.length);
            json!({
                "range": {
                    "start": {
                        "line": zero_based(symbol.line),
                        "character": start_character,
                    },
                    "end": {
                        "line": zero_based(symbol.line),
                        "character": end_character,
                    }
                },
                "command": {
                    "title": format!("symbol {}", symbol.name),
                    "command": "kujo.symbolInfo",
                    "arguments": [symbol.name]
                }
            })
        })
        .collect()
}

fn method_not_found_response(id: Value, method: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {
            "code": -32601,
            "message": format!("Method '{}' is not supported", method),
        }
    })
}

fn invalid_params_response(id: Value, message: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {
            "code": -32602,
            "message": message,
        }
    })
}

fn request_cancelled_response(id: Value) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {
            "code": -32800,
            "message": "Request cancelled",
        }
    })
}

fn request_timeout_response(id: Value, timeout_ms: u64) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {
            "code": -32001,
            "message": format!("Request timed out after {}ms", timeout_ms),
        }
    })
}

fn cancellation_id_bytes(id: &Value) -> usize {
    id.as_str().map_or(0, str::len)
}

#[cfg(test)]
mod tests {
    use super::{
        collect_document_symbols, collect_inlay_hints, read_document_file, read_lsp_message,
        source_end_position, LspServer, LspServerConfig, MAX_LSP_MESSAGE_BYTES,
    };
    use rand::Rng;
    use serde_json::{json, Value};
    use std::collections::HashSet;
    use std::fs;
    use std::io::Cursor;

    #[test]
    fn editor_positions_agree_on_mixed_newlines_and_surrogates() {
        let source = "first\r🙂x\r\nlast\n";
        assert_eq!(super::utf16_column_to_char_column(source, 1, 2), Some(1));
        assert_eq!(super::utf16_column_to_char_column(source, 1, 1), None);
        assert_eq!(super::source_byte_offset(source, (1, 2)), Some(10));
        assert_eq!(super::source_byte_offset(source, (3, 0)), Some(source.len()));
        let index = super::Utf16LineIndex::new(source);
        assert_eq!(index.column(2, 2), 2);
        assert_eq!(index.column(2, usize::MAX), 3);
        assert_eq!(index.column(3, 2), 1);
    }

    #[test]
    fn lifecycle_initialize_shutdown_exit_returns_clean_exit() {
        let mut server = LspServer::new(LspServerConfig::default());

        let initialize_response = server.process_message(&json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {}
        }));
        assert_eq!(initialize_response.len(), 1);
        assert!(initialize_response[0].get("result").is_some());

        let initialized_response = server.process_message(&json!({
            "jsonrpc": "2.0",
            "method": "initialized",
            "params": {}
        }));
        assert!(initialized_response.is_empty());

        let shutdown_response = server.process_message(&json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "shutdown",
            "params": Value::Null
        }));
        assert_eq!(shutdown_response.len(), 1);
        assert!(shutdown_response[0].get("result").is_some());

        let exit_response = server.process_message(&json!({
            "jsonrpc": "2.0",
            "method": "exit"
        }));
        assert!(exit_response.is_empty());
        assert!(server.is_exit_requested());
        assert_eq!(server.exit_code(), 0);
    }

    #[test]
    fn lifecycle_exit_without_shutdown_returns_failure_exit() {
        let mut server = LspServer::new(LspServerConfig::default());
        let response = server.process_message(&json!({
            "jsonrpc": "2.0",
            "method": "exit"
        }));

        assert!(response.is_empty());
        assert!(server.is_exit_requested());
        assert_eq!(server.exit_code(), 1);
    }

    #[test]
    fn open_analysis_is_reused_until_document_changes() {
        let mut server = LspServer::new(LspServerConfig::default());
        let uri = "file:///tmp/cache-reuse.kujo";
        let _ = server.process_message(&json!({
            "jsonrpc": "2.0", "method": "textDocument/didOpen",
            "params": { "textDocument": { "uri": uri, "text": "let value := 1\nprint(value)\n" } }
        }));
        assert_eq!(server.analysis_count(), 1);

        for (id, method) in [(1, "textDocument/hover"), (2, "textDocument/completion")] {
            let _ = server.process_message(&json!({
                "jsonrpc": "2.0", "id": id, "method": method,
                "params": { "textDocument": { "uri": uri }, "position": { "line": 1, "character": 7 } }
            }));
        }
        assert_eq!(server.analysis_count(), 1);

        let _ = server.process_message(&json!({
            "jsonrpc": "2.0", "method": "textDocument/didChange",
            "params": { "textDocument": { "uri": uri }, "contentChanges": [{ "text": "let value := 2\nprint(value)\n" }] }
        }));
        assert_eq!(server.analysis_count(), 2);
    }

    #[test]
    fn unsaved_module_edits_refresh_open_dependents_without_stale_types() {
        let temp = tempfile::tempdir().unwrap();
        let module_path = temp.path().join("helpers.kujo");
        let main_path = temp.path().join("main.kujo");
        fs::write(&module_path, "export const answer := 1\n").unwrap();
        fs::write(&main_path, "").unwrap();

        let module_uri = format!("file://{}", module_path.display());
        let main_uri = format!("file://{}", main_path.display());
        let main_source = "import helpers\nprint(helpers.answer)\n";
        let mut server = LspServer::new(LspServerConfig::default());

        let initial = server.process_message(&json!({
            "jsonrpc": "2.0", "method": "textDocument/didOpen",
            "params": { "textDocument": { "uri": main_uri, "text": main_source } }
        }));
        assert_eq!(initial.len(), 1);
        assert!(initial[0]["params"]["diagnostics"].as_array().unwrap().is_empty());

        let refreshed = server.process_message(&json!({
            "jsonrpc": "2.0", "method": "textDocument/didOpen",
            "params": { "textDocument": {
                "uri": module_uri,
                "text": "export const result := 1\n"
            } }
        }));
        assert_eq!(refreshed.len(), 2, "module and its open dependent should be refreshed");
        let main_diagnostics = refreshed
            .iter()
            .find(|notification| notification["params"]["uri"] == json!(main_uri))
            .unwrap();
        assert!(!main_diagnostics["params"]["diagnostics"].as_array().unwrap().is_empty());
        assert_eq!(server.analysis_count(), 3);

        let changed_back = server.process_message(&json!({
            "jsonrpc": "2.0", "method": "textDocument/didChange",
            "params": {
                "textDocument": { "uri": module_uri },
                "contentChanges": [{
                    "text": "export const answer := 2\n"
                }]
            }
        }));
        let main_diagnostics = changed_back
            .iter()
            .find(|notification| notification["params"]["uri"] == json!(main_uri))
            .unwrap();
        assert!(main_diagnostics["params"]["diagnostics"].as_array().unwrap().is_empty());

        fs::remove_file(&module_path).unwrap();
        let closed = server.process_message(&json!({
            "jsonrpc": "2.0", "method": "textDocument/didClose",
            "params": { "textDocument": { "uri": module_uri } }
        }));
        assert_eq!(closed.len(), 2, "closing an imported buffer should refresh its dependent");
        let main_diagnostics = closed
            .iter()
            .find(|notification| notification["params"]["uri"] == json!(main_uri))
            .unwrap();
        assert!(
            !main_diagnostics["params"]["diagnostics"].as_array().unwrap().is_empty(),
            "deleting a referenced file must not leave stale analysis behind"
        );
    }

    #[test]
    fn unsaved_module_edits_refresh_transitive_open_dependents() {
        let temp = tempfile::tempdir().unwrap();
        let leaf_path = temp.path().join("leaf.kujo");
        let middle_path = temp.path().join("middle.kujo");
        let root_path = temp.path().join("root.kujo");
        fs::write(&leaf_path, "export const answer := 1\n").unwrap();
        fs::write(&middle_path, "import leaf\nexport const answer := leaf.answer\n").unwrap();
        fs::write(&root_path, "import middle\nprint(middle.answer)\n").unwrap();

        let leaf_uri = format!("file://{}", leaf_path.display());
        let middle_uri = format!("file://{}", middle_path.display());
        let root_uri = format!("file://{}", root_path.display());
        let mut server = LspServer::new(LspServerConfig::default());

        for (uri, text) in [
            (&root_uri, "import middle\nprint(middle.answer)\n"),
            (&middle_uri, "import leaf\nexport const answer := leaf.answer\n"),
        ] {
            server.process_message(&json!({
                "jsonrpc": "2.0", "method": "textDocument/didOpen",
                "params": { "textDocument": { "uri": uri, "text": text } }
            }));
        }

        let notifications = server.process_message(&json!({
            "jsonrpc": "2.0", "method": "textDocument/didOpen",
            "params": { "textDocument": {
                "uri": &leaf_uri,
                "text": "export const result := 1\n"
            } }
        }));
        let notified = notifications
            .iter()
            .filter_map(|value| value["params"]["uri"].as_str())
            .collect::<HashSet<_>>();
        assert_eq!(
            notified,
            HashSet::from([leaf_uri.as_str(), middle_uri.as_str(), root_uri.as_str()])
        );
    }

    #[test]
    fn did_open_publishes_diagnostics_for_document() {
        let mut server = LspServer::new(LspServerConfig::default());

        let notifications = server.process_message(&json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didOpen",
            "params": {
                "textDocument": {
                    "uri": "file:///tmp/test.kujo",
                    "text": "print((1 + 2)\n"
                }
            }
        }));

        assert_eq!(notifications.len(), 1);
        assert_eq!(
            notifications[0].get("method").and_then(|value| value.as_str()),
            Some("textDocument/publishDiagnostics")
        );
        assert!(notifications[0]
            .get("params")
            .and_then(|value| value.get("diagnostics"))
            .and_then(|value| value.as_array())
            .map(|items| !items.is_empty())
            .unwrap_or(false));
    }

    #[test]
    fn completion_request_uses_shared_analysis_logic() {
        let mut server = LspServer::new(LspServerConfig::default());

        let _ = server.process_message(&json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didOpen",
            "params": {
                "textDocument": {
                    "uri": "file:///tmp/complete.kujo",
                    "text": "let printer := 1\npr\n"
                }
            }
        }));

        let response = server.process_message(&json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "textDocument/completion",
            "params": {
                "textDocument": {
                    "uri": "file:///tmp/complete.kujo"
                },
                "position": {
                    "line": 1,
                    "character": 2
                }
            }
        }));

        assert_eq!(response.len(), 1);
        let items = response[0]
            .get("result")
            .and_then(|value| value.get("items"))
            .and_then(|value| value.as_array())
            .cloned()
            .unwrap_or_default();

        assert!(items
            .iter()
            .any(|item| { item.get("label").and_then(|value| value.as_str()) == Some("print") }));
        assert!(items
            .iter()
            .any(|item| { item.get("label").and_then(|value| value.as_str()) == Some("printer") }));
    }

    #[test]
    fn formatting_request_returns_text_edit_when_source_changes() {
        let mut server = LspServer::new(LspServerConfig::default());

        let _ = server.process_message(&json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didOpen",
            "params": {
                "textDocument": {
                    "uri": "file:///tmp/format.kujo",
                    "text": "let value:=1\n"
                }
            }
        }));

        let response = server.process_message(&json!({
            "jsonrpc": "2.0",
            "id": 4,
            "method": "textDocument/formatting",
            "params": {
                "textDocument": {
                    "uri": "file:///tmp/format.kujo"
                },
                "options": {
                    "tabSize": 4,
                    "insertSpaces": true
                }
            }
        }));

        let edits =
            response[0].get("result").and_then(Value::as_array).cloned().unwrap_or_default();

        assert_eq!(edits.len(), 1);
        assert!(edits[0]
            .get("newText")
            .and_then(Value::as_str)
            .map(|text| text.contains("let value := 1"))
            .unwrap_or(false));
    }

    #[test]
    fn formatting_edit_range_includes_a_trailing_newline() {
        assert_eq!(source_end_position("let value:=1\n"), (1, 0));
        assert_eq!(source_end_position("let value:=1"), (0, 12));
    }

    #[test]
    fn range_formatting_only_edits_the_requested_range() {
        let mut server = LspServer::new(LspServerConfig::default());
        let uri = "file:///tmp/range_format.kujo";
        let _ = server.process_message(&json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didOpen",
            "params": {
                "textDocument": {
                    "uri": uri,
                    "text": "let first:=1\nlet second:=2\n"
                }
            }
        }));

        let response = server.process_message(&json!({
            "jsonrpc": "2.0",
            "id": 41,
            "method": "textDocument/rangeFormatting",
            "params": {
                "textDocument": { "uri": uri },
                "range": {
                    "start": { "line": 1, "character": 0 },
                    "end": { "line": 1, "character": 13 }
                },
                "options": { "tabSize": 4, "insertSpaces": true }
            }
        }));

        let edits = response[0]["result"].as_array().expect("expected range formatting edits");
        assert_eq!(edits.len(), 1);
        assert_eq!(edits[0]["range"]["start"], json!({"line": 1, "character": 0}));
        assert_eq!(edits[0]["range"]["end"], json!({"line": 1, "character": 13}));
        assert_eq!(edits[0]["newText"], "let second := 2");
    }

    #[test]
    fn range_formatting_leaves_partial_comments_and_literals_untouched() {
        let mut server = LspServer::new(LspServerConfig::default());
        let uri = "file:///tmp/range_protected_text.kujo";
        server.process_message(&json!({
            "jsonrpc": "2.0", "method": "textDocument/didOpen",
            "params": { "textDocument": {
                "uri": uri, "text": "/* first\na+b */\nprint(\"x+y\")\n"
            }}
        }));

        for (line, start, end) in [(1, 0, 3), (2, 7, 10)] {
            let response = server.process_message(&json!({
                "jsonrpc": "2.0", "id": 42, "method": "textDocument/rangeFormatting",
                "params": {
                    "textDocument": { "uri": uri },
                    "range": {
                        "start": { "line": line, "character": start },
                        "end": { "line": line, "character": end }
                    }
                }
            }));
            assert_eq!(response[0]["result"], json!([]));
        }
    }

    #[test]
    fn reference_ranges_span_the_complete_identifier() {
        let mut server = LspServer::new(LspServerConfig::default());
        let uri = "file:///tmp/reference_width.kujo";
        let _ = server.process_message(&json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didOpen",
            "params": {
                "textDocument": {
                    "uri": uri,
                    "text": "let value := 1\nprint(value)\n"
                }
            }
        }));

        let response = server.process_message(&json!({
            "jsonrpc": "2.0",
            "id": 42,
            "method": "textDocument/references",
            "params": {
                "textDocument": { "uri": uri },
                "position": { "line": 1, "character": 7 },
                "context": { "includeDeclaration": true }
            }
        }));

        let references = response[0]["result"].as_array().expect("expected references");
        assert_eq!(references.len(), 2);
        for reference in references {
            let start = reference["range"]["start"]["character"].as_u64().unwrap();
            let end = reference["range"]["end"]["character"].as_u64().unwrap();
            assert_eq!(end - start, 5);
        }
    }

    #[test]
    fn reference_positions_use_lsp_utf16_code_units() {
        let mut server = LspServer::new(LspServerConfig::default());
        let uri = "file:///tmp/reference_utf16.kujo";
        let _ = server.process_message(&json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didOpen",
            "params": {
                "textDocument": {
                    "uri": uri,
                    "text": "let x := 1\nprint(\"😀\", x)\n"
                }
            }
        }));

        let response = server.process_message(&json!({
            "jsonrpc": "2.0",
            "id": 421,
            "method": "textDocument/references",
            "params": {
                "textDocument": { "uri": uri },
                "position": { "line": 1, "character": 12 },
                "context": { "includeDeclaration": true }
            }
        }));

        let references = response[0]["result"].as_array().expect("expected references");
        assert_eq!(references.len(), 2);
        assert!(references.iter().any(|reference| {
            reference["range"]["start"] == json!({"line": 1, "character": 12})
                && reference["range"]["end"] == json!({"line": 1, "character": 13})
        }));
    }

    #[test]
    fn insertion_code_actions_use_zero_width_ranges() {
        let mut server = LspServer::new(LspServerConfig::default());
        let uri = "file:///tmp/code_action_insert.kujo";
        let _ = server.process_message(&json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didOpen",
            "params": {
                "textDocument": { "uri": uri, "text": "print((1 + 2)\n" }
            }
        }));

        let response = server.process_message(&json!({
            "jsonrpc": "2.0",
            "id": 43,
            "method": "textDocument/codeAction",
            "params": { "textDocument": { "uri": uri } }
        }));

        let actions = response[0]["result"].as_array().expect("expected code actions");
        let insertion = actions
            .iter()
            .find(|action| action["title"] == "Insert missing closing parenthesis")
            .expect("expected insertion action");
        let edit = &insertion["edit"]["changes"][uri][0];
        assert_eq!(edit["range"]["start"], edit["range"]["end"]);
    }

    #[test]
    fn inlay_hints_are_limited_to_the_requested_range() {
        let mut server = LspServer::new(LspServerConfig::default());
        let uri = "file:///tmp/inlay_range.kujo";
        let _ = server.process_message(&json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didOpen",
            "params": {
                "textDocument": { "uri": uri, "text": "let first := 1\nlet second := 2\n" }
            }
        }));

        let response = server.process_message(&json!({
            "jsonrpc": "2.0",
            "id": 44,
            "method": "textDocument/inlayHint",
            "params": {
                "textDocument": { "uri": uri },
                "range": {
                    "start": { "line": 1, "character": 0 },
                    "end": { "line": 2, "character": 0 }
                }
            }
        }));

        let hints = response[0]["result"].as_array().expect("expected inlay hints");
        assert_eq!(hints.len(), 1);
        assert_eq!(hints[0]["position"]["line"], 1);
    }

    #[test]
    fn document_symbol_returns_function_and_variable_entries() {
        let mut server = LspServer::new(LspServerConfig::default());

        let _ = server.process_message(&json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didOpen",
            "params": {
                "textDocument": {
                    "uri": "file:///tmp/symbols.kujo",
                    "text": "func greet(name) {\n    return name\n}\nlet value := 1\n"
                }
            }
        }));

        let response = server.process_message(&json!({
            "jsonrpc": "2.0",
            "id": 5,
            "method": "textDocument/documentSymbol",
            "params": {
                "textDocument": {
                    "uri": "file:///tmp/symbols.kujo"
                }
            }
        }));

        let symbols =
            response[0].get("result").and_then(Value::as_array).cloned().unwrap_or_default();

        assert!(symbols
            .iter()
            .any(|symbol| { symbol.get("name").and_then(Value::as_str) == Some("greet") }));
        assert!(symbols
            .iter()
            .any(|symbol| { symbol.get("name").and_then(Value::as_str) == Some("value") }));
    }

    #[test]
    fn mutable_bindings_have_document_symbols_and_inlay_hints() {
        let source = "mut counter := 0\n";

        let symbols = collect_document_symbols(source);
        assert!(symbols.iter().any(|symbol| symbol.name == "counter"));

        let hints = collect_inlay_hints(source);
        assert_eq!(hints.len(), 1);
        assert_eq!(hints[0]["label"], json!(": int"));
    }

    #[test]
    fn semantic_tokens_preserve_non_identifier_source_ranges() {
        let encoded = super::collect_semantic_token_data("let message := \"hi\"\n");
        let mut line = 0u32;
        let mut start = 0u32;
        let mut string_range = None;
        for token in encoded.chunks_exact(5) {
            line += token[0];
            start = if token[0] == 0 { start + token[1] } else { token[1] };
            if token[3] == 18 {
                string_range = Some((line, start, token[2]));
            }
        }

        assert_eq!(string_range, Some((0, 15, 4)));
    }

    #[test]
    fn semantic_tokens_keep_utf16_deltas_across_skipped_source() {
        let encoded = super::collect_semantic_token_data(
            "print(\"😀\",0007)\r\n// comment\r\n  print(\"ok\", true)\n",
        );
        assert_eq!(
            encoded,
            [
                0, 0, 5, 8, 0, // print
                0, 6, 4, 18, 0, // emoji string
                0, 5, 4, 19, 0, // 0007
                2, 2, 5, 8, 0, // indented print
                0, 6, 4, 18, 0, // "ok"
                0, 6, 4, 15, 0, // true
            ]
        );
    }

    #[test]
    fn semantic_tokens_cover_multiline_interpolation_with_inner_quotes() {
        let encoded = super::collect_semantic_token_data("print(\"${\r\n\r\n\"😀\"}\", 7)");
        assert_eq!(
            encoded,
            [
                0, 0, 5, 8, 0, // print
                0, 6, 3, 18, 0, // opening quote and interpolation opener
                2, 0, 6, 18, 0, // quoted emoji, interpolation closer, closing quote
                0, 8, 1, 19, 0, // 7
            ]
        );
    }

    #[test]
    fn utf16_line_index_matches_prefix_counting_for_each_column() {
        let source = "é😀𐐀\r\nabc\n\n中🎨x\n";
        let index = super::Utf16LineIndex::new(source);
        for (line, segment) in source.split('\n').enumerate() {
            let text = segment.strip_suffix('\r').unwrap_or(segment);
            for column in 0usize..=8 {
                assert_eq!(
                    index.column(line + 1, column),
                    text.chars().take(column.saturating_sub(1)).map(char::len_utf16).sum::<usize>()
                );
            }
        }
        assert_eq!(index.column(20, 3), 0);
    }

    #[test]
    fn workspace_symbol_filters_results_by_query() {
        let mut server = LspServer::new(LspServerConfig::default());

        let _ = server.process_message(&json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didOpen",
            "params": {
                "textDocument": {
                    "uri": "file:///tmp/workspace_symbols.kujo",
                    "text": "func render_page() {\n    return 1\n}\nfunc build_site() {\n    return 2\n}\n"
                }
            }
        }));

        let response = server.process_message(&json!({
            "jsonrpc": "2.0",
            "id": 6,
            "method": "workspace/symbol",
            "params": {
                "query": "render"
            }
        }));

        let symbols =
            response[0].get("result").and_then(Value::as_array).cloned().unwrap_or_default();

        assert!(symbols
            .iter()
            .any(|symbol| { symbol.get("name").and_then(Value::as_str) == Some("render_page") }));
        assert!(!symbols
            .iter()
            .any(|symbol| { symbol.get("name").and_then(Value::as_str) == Some("build_site") }));
    }

    #[test]
    fn initialize_advertises_advanced_lsp_capabilities() {
        let mut server = LspServer::new(LspServerConfig::default());
        let response = server.process_message(&json!({
            "jsonrpc": "2.0",
            "id": 61,
            "method": "initialize",
            "params": {}
        }));

        let capabilities = response[0]
            .get("result")
            .and_then(|value| value.get("capabilities"))
            .cloned()
            .expect("initialize response should include capabilities");

        assert_eq!(capabilities["inlayHintProvider"], json!(true));
        assert_eq!(capabilities["codeLensProvider"]["resolveProvider"], json!(false));
        assert_eq!(capabilities["semanticTokensProvider"]["full"], json!(true));
        assert_eq!(capabilities["semanticTokensProvider"]["range"], json!(false));
    }

    #[test]
    fn advanced_methods_return_deterministic_shapes() {
        let mut server = LspServer::new(LspServerConfig::default());
        let _ = server.process_message(&json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didOpen",
            "params": {
                "textDocument": {
                    "uri": "file:///tmp/advanced_methods.kujo",
                    "text": "func greet(name) {\n    return name\n}\nlet value := 1\n"
                }
            }
        }));

        let semantic_tokens = server.process_message(&json!({
            "jsonrpc": "2.0",
            "id": 62,
            "method": "textDocument/semanticTokens/full",
            "params": {
                "textDocument": {
                    "uri": "file:///tmp/advanced_methods.kujo"
                }
            }
        }));
        let token_data =
            semantic_tokens[0]["result"]["data"].as_array().cloned().unwrap_or_default();
        assert!(!token_data.is_empty(), "expected semantic token data");
        assert_eq!(token_data.len() % 5, 0, "semantic token payload must encode 5-field tuples");

        let inlay_hints = server.process_message(&json!({
            "jsonrpc": "2.0",
            "id": 63,
            "method": "textDocument/inlayHint",
            "params": {
                "textDocument": {
                    "uri": "file:///tmp/advanced_methods.kujo"
                },
                "range": {
                    "start": {"line": 0, "character": 0},
                    "end": {"line": 4, "character": 0}
                }
            }
        }));
        let hints = inlay_hints[0]["result"].as_array().cloned().unwrap_or_default();
        assert!(hints.iter().any(|hint| hint["label"] == json!(": int")));

        let code_lens = server.process_message(&json!({
            "jsonrpc": "2.0",
            "id": 64,
            "method": "textDocument/codeLens",
            "params": {
                "textDocument": {
                    "uri": "file:///tmp/advanced_methods.kujo"
                }
            }
        }));
        let lenses = code_lens[0]["result"].as_array().cloned().unwrap_or_default();
        assert!(lenses.iter().any(|lens| lens["command"]["command"] == json!("kujo.symbolInfo")));
    }

    #[test]
    fn cancelled_request_returns_cancelled_error() {
        let mut server = LspServer::new(LspServerConfig::default());
        let _ = server.process_message(&json!({
            "jsonrpc": "2.0",
            "method": "$/cancelRequest",
            "params": {
                "id": 99
            }
        }));

        let responses = server.process_message(&json!({
            "jsonrpc": "2.0",
            "id": 99,
            "method": "initialize",
            "params": {}
        }));

        assert_eq!(responses.len(), 1);
        assert_eq!(responses[0]["error"]["code"], -32800);
        assert_eq!(responses[0]["error"]["message"], "Request cancelled");

        let reused_id_response = server.process_message(&json!({
            "jsonrpc": "2.0",
            "id": 99,
            "method": "initialize",
            "params": {}
        }));
        assert!(reused_id_response[0].get("result").is_some());
    }

    #[test]
    fn unopened_document_reads_enforce_a_size_ceiling() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("unopened.kujo");
        let file = fs::File::create(&path).unwrap();
        file.set_len(MAX_LSP_MESSAGE_BYTES as u64).unwrap();
        assert_eq!(read_document_file(&path).unwrap().len(), MAX_LSP_MESSAGE_BYTES);
        file.set_len(MAX_LSP_MESSAGE_BYTES as u64 + 1).unwrap();
        assert!(read_document_file(&path).unwrap_err().contains("document exceeds maximum size"));
        assert!(read_document_file(directory.path()).is_err());
    }

    #[test]
    fn transport_accepts_case_insensitive_content_length_header() {
        let payload = r#"{"jsonrpc":"2.0"}"#;
        let framed = format!("content-length: {}\r\n\r\n{}", payload.len(), payload);
        let mut reader = Cursor::new(framed.into_bytes());

        let decoded = read_lsp_message(&mut reader)
            .expect("lowercase header should be accepted")
            .expect("message should be present");
        assert_eq!(decoded, payload);
    }

    #[test]
    fn pending_cancellations_evict_oldest_ids_and_reclaim_consumed_bytes() {
        use super::{MAX_LSP_MESSAGE_BYTES, MAX_PENDING_CANCELLATIONS};

        let mut server = LspServer::new(LspServerConfig::default());
        for id in 0..=MAX_PENDING_CANCELLATIONS {
            server.remember_cancellation(&json!(id));
        }
        server.remember_cancellation(&json!(MAX_PENDING_CANCELLATIONS));
        assert_eq!(server.cancelled_requests.len(), MAX_PENDING_CANCELLATIONS);
        assert!(!server.take_cancellation(&json!(0)));
        assert!(server.take_cancellation(&json!(1)));
        assert!(!server.take_cancellation(&json!(1)));

        let first = json!("a".repeat(MAX_LSP_MESSAGE_BYTES / 2 + 1));
        let second = json!("b".repeat(MAX_LSP_MESSAGE_BYTES / 2 + 1));
        server.remember_cancellation(&first);
        server.remember_cancellation(&second);
        assert_eq!(server.cancelled_requests.len(), 1);
        assert!(!server.take_cancellation(&first));
        assert!(server.take_cancellation(&second));
        assert_eq!(server.cancelled_request_bytes, 0);
        server.remember_cancellation(&json!({"invalid": "request id"}));
        assert!(server.cancelled_requests.is_empty());
    }

    #[test]
    fn transport_rejects_oversized_content_length_without_allocating() {
        let framed = format!("Content-Length: {}\r\n\r\n", usize::MAX);
        let mut reader = Cursor::new(framed.into_bytes());

        let error = read_lsp_message(&mut reader).expect_err("oversized payload should fail");
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
        assert!(error.to_string().contains("maximum"));
    }

    #[test]
    fn transport_bounds_total_header_bytes_and_accepts_the_exact_limit() {
        use super::MAX_LSP_HEADER_BYTES;
        use std::io::ErrorKind;

        let suffix = "Content-Length: 2\r\n\r\n";
        let prefix = "X-Extra: ";
        let extra_bytes = MAX_LSP_HEADER_BYTES - prefix.len() - "\r\n".len() - suffix.len();
        let framed = format!("{prefix}{}\r\n{suffix}{{}}", "a".repeat(extra_bytes));
        let mut reader = Cursor::new(framed.as_bytes());
        assert_eq!(read_lsp_message(&mut reader).unwrap().as_deref(), Some("{}"));
        assert!(read_lsp_message(&mut reader).unwrap().is_none());

        let oversized_line = "x".repeat(MAX_LSP_HEADER_BYTES + 100);
        let oversized_block = "X-Extra: a\r\n".repeat(MAX_LSP_HEADER_BYTES);
        for input in [oversized_line, oversized_block] {
            let mut reader = Cursor::new(input.as_bytes());
            let error = read_lsp_message(&mut reader).unwrap_err();
            assert_eq!(error.kind(), ErrorKind::InvalidData);
            assert!(error.to_string().contains("headers exceed maximum size"));
            assert_eq!(reader.position(), MAX_LSP_HEADER_BYTES as u64 + 1);
        }
    }

    #[test]
    fn transport_rejects_incomplete_and_duplicate_headers() {
        use std::io::ErrorKind;

        for frame in ["Content-Type: application/json", "Content-Type: application/json\r\n"] {
            let error = read_lsp_message(&mut Cursor::new(frame)).unwrap_err();
            assert_eq!(error.kind(), ErrorKind::UnexpectedEof);
        }
        let repeated = "Content-Length: 2\r\ncontent-length: 3\r\n\r\n{}";
        let error = read_lsp_message(&mut Cursor::new(repeated)).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::InvalidData);
        assert!(error.to_string().contains("Duplicate Content-Length"));
    }

    #[test]
    fn timeout_returns_timeout_error_shape() {
        let mut server =
            LspServer::new(LspServerConfig { deterministic_logging: false, request_timeout_ms: 1 });

        let large_source = (0..50_000)
            .map(|index| format!("let value_{} := {}", index, index))
            .collect::<Vec<String>>()
            .join("\n");

        let _ = server.process_message(&json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didOpen",
            "params": {
                "textDocument": {
                    "uri": "file:///tmp/timeout.kujo",
                    "text": large_source
                }
            }
        }));

        let responses = server.process_message(&json!({
            "jsonrpc": "2.0",
            "id": 7,
            "method": "workspace/symbol",
            "params": {
                "query": "value_"
            }
        }));

        assert_eq!(responses.len(), 1);
        assert_eq!(responses[0]["error"]["code"], -32001);
        assert!(responses[0]["error"]["message"]
            .as_str()
            .map(|message| message.contains("Request timed out"))
            .unwrap_or(false));
    }

    #[test]
    fn non_object_json_message_does_not_panic_or_emit_response() {
        let mut server = LspServer::new(LspServerConfig::default());
        let responses = server.process_message(&json!(["invalid", "shape"]));
        assert!(responses.is_empty());
    }

    #[test]
    fn random_invalid_payload_shapes_do_not_panic() {
        let mut server = LspServer::new(LspServerConfig::default());
        let mut rng = rand::thread_rng();

        for _ in 0..200 {
            let selector = rng.gen_range(0..6);
            let payload = match selector {
                0 => json!(null),
                1 => json!([1, 2, 3, {"unexpected": true}]),
                2 => json!({"jsonrpc": "2.0"}),
                3 => json!({"jsonrpc": "2.0", "method": 42, "params": true}),
                4 => {
                    json!({"jsonrpc": "2.0", "id": {"bad": "shape"}, "method": "textDocument/hover", "params": {}})
                }
                _ => {
                    json!({"jsonrpc": "2.0", "id": rng.gen_range(1..1000), "method": "workspace/unknown", "params": {"junk": rng.gen_range(0..100)}})
                }
            };

            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                server.process_message(&payload)
            }));

            assert!(result.is_ok(), "payload caused panic: {:?}", payload);
        }
    }
}
