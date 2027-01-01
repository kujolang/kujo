// File: src/interpreter/mod.rs
//
// Tree-walking interpreter for the Kujo programming language.
// Executes Kujo programs by traversing the Abstract Syntax Tree (AST).
//
// The interpreter maintains an environment (symbol table) for variables and
// functions, evaluates expressions to produce values, and executes statements
// to perform actions. It supports:
// - Variable binding and mutation
// - Function calls with lexical scoping
// - Enum variants and pattern matching
// - Error handling with try/except/throw
// - Control flow (if/else, loops, match)
// - Binary operations on numbers and strings
//
// Values in Kujo can be numbers, strings, tagged enum variants, functions,
// or error values for exception handling.

// Module structure
mod array_batch_proof;
mod array_batch_publication;
mod array_collection_publication;
pub(crate) mod assignment;
mod async_runtime;
mod binding_map;
mod capabilities;
mod capture_independence;
mod capture_names;
mod control_flow;
#[cfg(feature = "runtime-db")]
pub mod database_handle;
mod dictionary_insertion_proof;
mod dictionary_publication;
mod environment;
mod float_fold;
pub mod generator;
mod generator_lowering;
mod indexed_publication;
pub(crate) mod native_functions;
mod nested_dictionary_collection_proof;
mod nested_publication;
mod nested_spill_proof;
pub mod persistent_queue;
pub mod promise;
pub(crate) mod record_map;
mod row_spill_proof;
pub(crate) mod string_access;
pub mod tasks;
mod test_runner;
#[doc(hidden)]
pub mod tls_socket;
mod value;

// Re-exports for backward compatibility
pub use async_runtime::AsyncRuntime;
pub use capabilities::{NativeCapability, RuntimeCapabilityPolicy};
pub use environment::{BindingKind, Environment};
// Test framework exports - used by CLI test command
#[allow(unused_imports)]
pub use test_runner::{TestCase, TestReport, TestResult, TestRunner};
// Database infrastructure - used by stub database.rs module
#[cfg(feature = "runtime-db")]
pub(crate) use value::connect_postgres_verified_tls;

#[cfg(feature = "runtime-pdf")]
#[doc(hidden)]
#[allow(dead_code)]
pub fn validate_pdf_html_for_fuzz(html: &str) -> Result<(), String> {
    native_functions::pdf::validate_html_for_fuzz(html)
}
pub use value::{
    CallableArity, DenseIntDict, DenseIntDictInt, DenseIntDictIntFull, DictMap,
    HttpResponseStreamParts, HttpUploadRoute, IntDictMap, LeakyFunctionBody,
    SharedHttpResponseStream, Value,
};
#[cfg(feature = "runtime-db")]
#[allow(unused_imports)]
pub use value::{ConnectionPool, DatabaseConnection, RuntimeSafePostgresClient};

// Internal-only imports
use control_flow::ControlFlow;

use crate::ast::{Expr, Stmt};
use crate::builtins;
use crate::errors::KujoError;
#[cfg(not(any(kujo_data, target_family = "wasm")))]
use crate::http_request_utils;
use crate::module::ModuleLoader;
use crate::runtime_limits;

// Infrastructure imports for stub modules (crypto.rs, database.rs, network.rs)
// These will be used when stub modules are fully implemented
#[allow(unused_imports)]
use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
#[allow(unused_imports)]
use md5::Md5;
#[cfg(feature = "runtime-db")]
#[allow(unused_imports)]
use mysql_async::{prelude::*, Conn as MysqlConn, Opts as MysqlOpts};
#[cfg(feature = "runtime-db")]
#[allow(unused_imports)]
use postgres::{Client as PostgresClient, NoTls};
#[cfg(feature = "runtime-db")]
#[allow(unused_imports)]
use rusqlite::Connection as SqliteConnection;
#[allow(unused_imports)]
use sha2::{Digest as Sha2Digest, Sha256};
#[allow(unused_imports)]
use std::collections::{HashMap, VecDeque};
#[allow(unused_imports)]
use std::fs::File;
#[allow(unused_imports)]
use std::io::Read;
use std::io::Write;
#[allow(unused_imports)]
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
#[cfg(feature = "runtime-archive")]
#[allow(unused_imports)]
use zip::{write::FileOptions, ZipArchive, ZipWriter};

pub const DEFAULT_ASYNC_TASK_POOL_SIZE: usize = 256;

pub(crate) const EMPTY_CHANNEL_ON_WASM: &str =
    "Waiting on an empty channel is unavailable on wasm32";

fn lock_or_runtime_error<'a, T>(
    mutex: &'a Mutex<T>,
    context: &str,
) -> Result<std::sync::MutexGuard<'a, T>, Value> {
    mutex
        .lock()
        .map_err(|_| Value::Error(format!("{}: shared runtime state lock poisoned", context)))
}

#[derive(Clone, Debug)]
enum SpawnCapturedValue {
    Tagged { tag: String, fields: Vec<(String, SpawnCapturedValue)> },
    Int(i64),
    Float(f64),
    Str(String),
    Secret(String),
    Bool(bool),
    Null,
    Bytes(Vec<u8>),
    NativeFunction(String),
    Struct { name: String, fields: Vec<(String, SpawnCapturedValue)> },
    Array(Vec<SpawnCapturedValue>),
    Dict(Vec<(String, SpawnCapturedValue)>),
    FixedDict(Vec<(String, SpawnCapturedValue)>),
    IntDict(Vec<(i64, SpawnCapturedValue)>),
    DenseIntDict(Vec<SpawnCapturedValue>),
    DenseIntDictInt(Vec<Option<i64>>),
    DenseIntDictIntFull(Vec<i64>),
    Result { is_ok: bool, value: Box<SpawnCapturedValue> },
    Option { is_some: bool, value: Box<SpawnCapturedValue> },
}

#[cfg(test)]
mod runtime_limit_tests {
    use super::*;

    #[test]
    fn function_context_rejects_depth_at_limit() {
        let mut interpreter = Interpreter::new();
        interpreter.function_depth = runtime_limits::DEFAULT_MAX_INTERPRETER_CALL_DEPTH;

        let result = interpreter.with_function_context("limit_probe", |_interp| ());
        assert!(matches!(
            result,
            Err(Value::Error(message))
                if message.contains(&format!(
                    "Maximum call stack depth of {} exceeded",
                    runtime_limits::DEFAULT_MAX_INTERPRETER_CALL_DEPTH
                ))
        ));
    }

    #[test]
    fn function_context_rejects_call_stack_at_limit() {
        let mut interpreter = Interpreter::new();
        interpreter.call_stack =
            vec!["call".to_string(); runtime_limits::DEFAULT_MAX_INTERPRETER_CALL_DEPTH];

        let result = interpreter.with_function_context("stack_limit_probe", |_interp| ());
        assert!(matches!(
            result,
            Err(Value::Error(message))
                if message.contains(&format!(
                    "Maximum call stack depth of {} exceeded",
                    runtime_limits::DEFAULT_MAX_INTERPRETER_CALL_DEPTH
                ))
        ));
    }

    #[test]
    fn function_context_allows_boundary_minus_one() {
        let mut interpreter = Interpreter::new();
        interpreter.function_depth = runtime_limits::DEFAULT_MAX_INTERPRETER_CALL_DEPTH - 1;

        let result = interpreter.with_function_context("boundary_probe", |_interp| 42);
        assert!(matches!(result, Ok(42)));
        assert_eq!(
            interpreter.function_depth,
            runtime_limits::DEFAULT_MAX_INTERPRETER_CALL_DEPTH - 1
        );
    }
}

impl SpawnCapturedValue {
    fn from_value(value: &Value) -> Option<Self> {
        Self::from_value_bounded(value, 0, &mut 100_000)
    }

    fn from_value_bounded(value: &Value, depth: usize, remaining: &mut usize) -> Option<Self> {
        if depth >= 64 || *remaining == 0 {
            return None;
        }
        *remaining -= 1;
        match value {
            Value::Tagged { tag, fields } => {
                let mut captured_fields = Vec::with_capacity(fields.len());
                for (field_name, field_value) in fields {
                    let captured_value =
                        Self::from_value_bounded(field_value, depth + 1, remaining)?;
                    captured_fields.push((field_name.clone(), captured_value));
                }
                Some(SpawnCapturedValue::Tagged { tag: tag.clone(), fields: captured_fields })
            }
            Value::Int(number) => Some(SpawnCapturedValue::Int(*number)),
            Value::Float(number) => Some(SpawnCapturedValue::Float(*number)),
            Value::Str(text) => Some(SpawnCapturedValue::Str(text.as_ref().clone())),
            Value::Secret(text) => Some(SpawnCapturedValue::Secret(text.as_ref().clone())),
            Value::Bool(boolean) => Some(SpawnCapturedValue::Bool(*boolean)),
            Value::Null => Some(SpawnCapturedValue::Null),
            Value::Bytes(bytes) => Some(SpawnCapturedValue::Bytes(bytes.to_vec())),
            Value::NativeFunction(name) => Some(SpawnCapturedValue::NativeFunction(name.clone())),
            Value::Struct { name, fields } => {
                let mut captured_fields = Vec::with_capacity(fields.len());
                for (field_name, field_value) in fields.iter() {
                    let captured_value =
                        Self::from_value_bounded(field_value, depth + 1, remaining)?;
                    captured_fields.push((field_name.clone(), captured_value));
                }
                Some(SpawnCapturedValue::Struct { name: name.clone(), fields: captured_fields })
            }
            Value::Array(elements) => {
                let mut captured_elements = Vec::with_capacity(elements.len());
                for element in elements.iter() {
                    captured_elements.push(Self::from_value_bounded(
                        element,
                        depth + 1,
                        remaining,
                    )?);
                }
                Some(SpawnCapturedValue::Array(captured_elements))
            }
            Value::Dict(entries) => {
                let mut captured_entries = Vec::with_capacity(entries.len());
                for (key, dict_value) in entries.iter() {
                    captured_entries.push((
                        key.to_string(),
                        Self::from_value_bounded(dict_value, depth + 1, remaining)?,
                    ));
                }
                Some(SpawnCapturedValue::Dict(captured_entries))
            }
            Value::FixedDict { keys, values } => {
                if keys.len() != values.len() {
                    return None;
                }

                let mut captured_entries = Vec::with_capacity(keys.len());
                for (key, dict_value) in keys.iter().zip(values.iter()) {
                    captured_entries.push((
                        key.to_string(),
                        Self::from_value_bounded(dict_value, depth + 1, remaining)?,
                    ));
                }
                Some(SpawnCapturedValue::FixedDict(captured_entries))
            }
            Value::IntDict(entries) => {
                let mut captured_entries = Vec::with_capacity(entries.len());
                for (key, dict_value) in entries.iter() {
                    captured_entries
                        .push((*key, Self::from_value_bounded(dict_value, depth + 1, remaining)?));
                }
                Some(SpawnCapturedValue::IntDict(captured_entries))
            }
            Value::DenseIntDict(values) => {
                let mut captured_values = Vec::with_capacity(values.len());
                for dict_value in values.iter() {
                    captured_values.push(Self::from_value_bounded(
                        dict_value,
                        depth + 1,
                        remaining,
                    )?);
                }
                Some(SpawnCapturedValue::DenseIntDict(captured_values))
            }
            Value::DenseIntDictInt(values) => {
                Some(SpawnCapturedValue::DenseIntDictInt(values.as_ref().clone()))
            }
            Value::DenseIntDictIntFull(values) => {
                Some(SpawnCapturedValue::DenseIntDictIntFull(values.as_ref().clone()))
            }
            Value::Result { is_ok, value } => Some(SpawnCapturedValue::Result {
                is_ok: *is_ok,
                value: Box::new(Self::from_value_bounded(value, depth + 1, remaining)?),
            }),
            Value::Option { is_some, value } => Some(SpawnCapturedValue::Option {
                is_some: *is_some,
                value: Box::new(Self::from_value_bounded(value, depth + 1, remaining)?),
            }),
            _ => None,
        }
    }

    fn into_value(self) -> Value {
        match self {
            SpawnCapturedValue::Tagged { tag, fields } => {
                let mut value_fields = HashMap::with_capacity(fields.len());
                for (field_name, field_value) in fields {
                    value_fields.insert(field_name, field_value.into_value());
                }
                Value::Tagged { tag, fields: value_fields }
            }
            SpawnCapturedValue::Int(number) => Value::Int(number),
            SpawnCapturedValue::Float(number) => Value::Float(number),
            SpawnCapturedValue::Str(text) => Value::Str(Arc::new(text)),
            SpawnCapturedValue::Secret(text) => Value::Secret(Arc::new(text)),
            SpawnCapturedValue::Bool(boolean) => Value::Bool(boolean),
            SpawnCapturedValue::Null => Value::Null,
            SpawnCapturedValue::Bytes(bytes) => Value::bytes(bytes),
            SpawnCapturedValue::NativeFunction(name) => Value::NativeFunction(name),
            SpawnCapturedValue::Struct { name, fields } => {
                let mut value_fields = HashMap::with_capacity(fields.len());
                for (field_name, field_value) in fields {
                    value_fields.insert(field_name, field_value.into_value());
                }
                Value::Struct { name, fields: value_fields.into() }
            }
            SpawnCapturedValue::Array(elements) => {
                Value::Array(Arc::new(elements.into_iter().map(|v| v.into_value()).collect()))
            }
            SpawnCapturedValue::Dict(entries) => {
                let mut map = DictMap::default();
                for (key, dict_value) in entries {
                    map.insert(Arc::from(key), dict_value.into_value());
                }
                Value::Dict(Arc::new(map))
            }
            SpawnCapturedValue::FixedDict(entries) => {
                let mut keys = Vec::with_capacity(entries.len());
                let mut values = Vec::with_capacity(entries.len());
                for (key, dict_value) in entries {
                    keys.push(Arc::<str>::from(key));
                    values.push(dict_value.into_value());
                }
                Value::FixedDict { keys: Arc::new(keys), values: values.into() }
            }
            SpawnCapturedValue::IntDict(entries) => {
                let mut map = IntDictMap::default();
                for (key, dict_value) in entries {
                    map.insert(key, dict_value.into_value());
                }
                Value::IntDict(Arc::new(map))
            }
            SpawnCapturedValue::DenseIntDict(values) => Value::DenseIntDict(Arc::new(
                values.into_iter().map(|dict_value| dict_value.into_value()).collect(),
            )),
            SpawnCapturedValue::DenseIntDictInt(values) => Value::DenseIntDictInt(Arc::new(values)),
            SpawnCapturedValue::DenseIntDictIntFull(values) => {
                Value::DenseIntDictIntFull(Arc::new(values))
            }
            SpawnCapturedValue::Result { is_ok, value } => {
                Value::Result { is_ok, value: Box::new(value.into_value()) }
            }
            SpawnCapturedValue::Option { is_some, value } => {
                Value::Option { is_some, value: Box::new(value.into_value()) }
            }
        }
    }
}

/// Main interpreter that executes Kujo programs
// Captured calls replace globals; ordinary helpers and generators only suspend
// locals. Keeping both transitions makes recursive capture ownership explicit.
#[derive(Clone, Copy, PartialEq, Eq)]
enum CapturedGlobals {
    TaskCapture,
    Snapshot,
    TaskCaller,
    TaskBridge,
    RecursiveCaller,
    RecursiveOwner,
    RecursiveSplitOwner,
}

pub(crate) type TaskCaptureGlobals = Arc<Mutex<Vec<(Arc<Mutex<Environment>>, Environment)>>>;

struct EnvironmentActivation {
    // Pack publication permissions into the existing one-byte flag storage.
    publication_policy: u8,
    nested_spill_hint: nested_spill_proof::SpillPolicy,
    insertion_bound: u16,
    globals: CapturedGlobals,
    capture: Option<(Arc<Mutex<Environment>>, usize)>,
    caller: Environment,
}

impl EnvironmentActivation {
    fn allow_multi_key(&self) -> bool {
        self.publication_policy & 1 != 0
    }

    fn allow_boxed_array(&self) -> bool {
        self.publication_policy & 2 != 0
    }

    fn array_batch_capacity(&self) -> u16 {
        if self.publication_policy & 4 != 0 {
            self.insertion_bound
        } else {
            0
        }
    }
}

enum SuspendedEnvironment {
    Untracked(Environment),
    Tracked,
}

enum GlobalCallEnvironment {
    Untracked(Environment),
    Tracked,
}

pub struct Interpreter {
    #[cfg(not(target_family = "wasm"))]
    host: native_functions::host::Handles,
    #[cfg(feature = "runtime-network")]
    loopback_get: Option<Box<crate::network_policy::LoopbackGet>>,
    environment_activations: Vec<EnvironmentActivation>,
    capture_storage_pool: environment::CaptureStoragePool,

    pub env: Environment,
    pub return_value: Option<Value>,
    control_flow: ControlFlow,
    function_depth: usize,
    generator_resume_depth: usize,
    ownership_scope: Option<usize>,
    ownership_entry: bool,
    ownership_catches: usize,
    loop_depth: usize,
    output: Option<Arc<Mutex<Vec<u8>>>>,
    pub source_file: Option<String>,
    pub source_lines: Vec<String>,
    pub module_loader: ModuleLoader,
    call_stack: Vec<String>,       // Track function calls for stack traces
    error_call_stack: Vec<String>, // Preserve the failing frames before unwinding
    async_task_pool_size: usize,
    capability_policy: RuntimeCapabilityPolicy,
    pub(crate) vm_globals: Option<Arc<Mutex<Environment>>>,
    /// Explicit caller JIT policy for isolated workers and bytecode callbacks.
    /// Each worker compiler separately specializes for its cancellation token.
    pub(crate) vm_jit_requested: bool,
    pub(crate) task_cancellation: Option<Arc<std::sync::atomic::AtomicBool>>,
    pub(crate) task_capture_globals: Option<TaskCaptureGlobals>,
}

// Generate membership and ordered discovery from the same literals.
// Rust can dispatch by length without hashing or allocating on first use.
macro_rules! builtin_catalog {
    ($($name:literal),+ $(,)?) => {
        // Keep one packed string in the image instead of a relocatable
        // pointer per name. Discovery order is the declaration order.
        const BUILTIN_COUNT: usize = [$($name),+].len();

        fn builtin_names() -> impl Iterator<Item = &'static str> {
            concat!($($name, "\0",)+).split_terminator('\0')
        }

        pub fn is_builtin_name(name: &str) -> bool {
            matches!(name, $($name)|+)
        }
    };
}

impl Interpreter {
    pub fn canonical_native_function_name(name: &str) -> &str {
        match name {
            "println" => "print",
            "type_of" => "type",
            "str" => "to_string",
            "time" => "current_timestamp",
            "substr" => "substring",
            "pad_start" => "pad_left",
            "pad_end" => "pad_right",
            "now_utc_seconds" => "now_unix",
            other => other,
        }
    }

    pub fn native_function_capability(name: &str) -> Option<NativeCapability> {
        capabilities::capability_for_native_function(Self::canonical_native_function_name(name))
    }

    #[allow(dead_code)]
    pub fn native_function_capabilities(name: &str) -> Vec<NativeCapability> {
        let canonical_name = Self::canonical_native_function_name(name);
        let mut capabilities = Vec::new();
        if let Some(primary) = capabilities::capability_for_native_function(canonical_name) {
            capabilities.push(primary);
        }
        capabilities.extend_from_slice(capabilities::additional_capabilities_for_native_function(
            canonical_name,
        ));
        capabilities
    }

    pub fn native_function_arity(name: &str) -> Option<CallableArity> {
        Self::native_callable_arity(Self::canonical_native_function_name(name))
    }

    /// Creates a new interpreter with an empty environment
    pub fn new() -> Self {
        Self::with_capability_policy(RuntimeCapabilityPolicy::trusted())
    }

    /// Create the interpreter bridge used by the bytecode VM.
    ///
    /// The VM replaces this interpreter's environment with its shared globals before
    /// execution, so registering a second copy of every builtin here only adds startup
    /// work that is immediately discarded.
    pub(crate) fn new_for_vm() -> Self {
        Self::with_environment(RuntimeCapabilityPolicy::trusted(), Environment::default())
    }

    pub(crate) fn new_for_callback_vm() -> Self {
        Self::with_environment_and_loader(
            RuntimeCapabilityPolicy::trusted(),
            Environment::default(),
            ModuleLoader::transfer_placeholder(),
        )
    }

    pub fn with_capability_policy(capability_policy: RuntimeCapabilityPolicy) -> Self {
        Self::with_module_loader(capability_policy, ModuleLoader::new())
    }

    pub(crate) fn for_import(policy: RuntimeCapabilityPolicy, loader: ModuleLoader) -> Self {
        if std::env::var_os("KUJO_EAGER_RUNTIME").is_some() {
            return Self::with_module_loader(policy, loader);
        }
        let mut interpreter =
            Self::with_environment_and_loader(policy, Environment::for_import(), loader);
        interpreter.register_constants();
        interpreter
    }

    pub(crate) fn with_module_loader(
        capability_policy: RuntimeCapabilityPolicy,
        loader: ModuleLoader,
    ) -> Self {
        let mut interpreter =
            Self::with_environment_and_loader(capability_policy, Environment::default(), loader);
        interpreter.register_builtins();
        interpreter
    }

    fn with_environment(capability_policy: RuntimeCapabilityPolicy, env: Environment) -> Self {
        Self::with_environment_and_loader(capability_policy, env, ModuleLoader::new())
    }

    fn with_environment_and_loader(
        capability_policy: RuntimeCapabilityPolicy,
        env: Environment,
        mut module_loader: ModuleLoader,
    ) -> Self {
        module_loader.set_capability_policy(capability_policy.clone());
        Interpreter {
            #[cfg(feature = "runtime-network")]
            loopback_get: None,
            environment_activations: Vec::new(),
            capture_storage_pool: environment::CaptureStoragePool::default(),
            env,
            return_value: None,
            control_flow: ControlFlow::None,
            function_depth: 0,
            generator_resume_depth: 0,
            ownership_scope: None,
            ownership_entry: false,
            ownership_catches: 0,
            loop_depth: 0,
            output: None,
            source_file: None,
            source_lines: Vec::new(),
            module_loader,
            call_stack: Vec::new(),
            error_call_stack: Vec::new(),
            async_task_pool_size: DEFAULT_ASYNC_TASK_POOL_SIZE,
            capability_policy,
            vm_globals: None,
            vm_jit_requested: false,
            task_cancellation: None,
            #[cfg(not(target_family = "wasm"))]
            host: Default::default(),
            task_capture_globals: None,
        }
    }

    pub fn capability_policy(&self) -> &RuntimeCapabilityPolicy {
        &self.capability_policy
    }

    pub(crate) fn output_buffer(&self) -> Option<Arc<Mutex<Vec<u8>>>> {
        self.output.clone()
    }

    pub fn set_capability_policy(&mut self, capability_policy: RuntimeCapabilityPolicy) {
        #[cfg(feature = "runtime-network")]
        {
            self.loopback_get = None;
        }
        self.module_loader.set_capability_policy(capability_policy.clone());
        self.capability_policy = capability_policy;
    }

    pub fn capability_error(capability: NativeCapability, surface: &str) -> Value {
        Value::Error(format!(
            "Capability denied: {} required for {}; rerun with {}",
            capability.as_str(),
            surface,
            capability.allow_flag()
        ))
    }

    pub fn require_capability(
        &self,
        capability: NativeCapability,
        surface: &str,
    ) -> Result<(), Value> {
        if self.capability_policy.allows(capability) {
            Ok(())
        } else {
            Err(Self::capability_error(capability, surface))
        }
    }

    /// Set the environment (used by VM to share environment)
    pub fn set_env(&mut self, env: Arc<Mutex<Environment>>) {
        self.vm_globals = Some(Arc::clone(&env));
        // We need to extract the environment from the Mutex
        let locked_env = env.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        self.env = locked_env.clone();
    }

    /// Get the current call stack for error reporting
    pub fn get_call_stack(&self) -> Vec<String> {
        if self.error_call_stack.is_empty() {
            self.call_stack.clone()
        } else {
            self.error_call_stack.clone()
        }
    }

    pub fn get_async_task_pool_size(&self) -> usize {
        self.async_task_pool_size
    }

    pub fn set_async_task_pool_size(&mut self, size: usize) -> usize {
        let previous_size = self.async_task_pool_size;
        self.async_task_pool_size = size;
        previous_size
    }

    fn with_function_context<T>(
        &mut self,
        callable_name: &str,
        body: impl FnOnce(&mut Self) -> T,
    ) -> Result<T, Value> {
        let max_depth = runtime_limits::DEFAULT_MAX_INTERPRETER_CALL_DEPTH;
        if self.function_depth >= max_depth || self.call_stack.len() >= max_depth {
            return Err(Value::Error(format!(
                "Maximum call stack depth of {} exceeded while calling {}",
                max_depth, callable_name
            )));
        }

        self.function_depth += 1;
        let saved_scope = self.ownership_scope.replace(self.env.scopes.len() - 1);
        let saved_entry = std::mem::replace(&mut self.ownership_entry, true);
        let saved_catches = std::mem::replace(&mut self.ownership_catches, 0);
        // AST calls recurse on the host stack, including imports from the VM.
        // Grow before executing another body; the language depth guard above
        // remains authoritative on both large CLI and small embedding stacks.
        let result = stacker::maybe_grow(512 * 1024, 2 * 1024 * 1024, || body(self));
        if self.return_value.as_ref().is_some_and(Self::is_error_value)
            && self.error_call_stack.is_empty()
        {
            self.error_call_stack = self.call_stack.clone();
        }
        self.ownership_scope = saved_scope;
        self.ownership_entry = saved_entry;
        self.ownership_catches = saved_catches;
        self.function_depth = self.function_depth.saturating_sub(1);
        Ok(result)
    }

    fn with_loop_context<T>(&mut self, body: impl FnOnce(&mut Self) -> T) -> T {
        self.loop_depth += 1;
        let result = body(self);
        self.loop_depth = self.loop_depth.saturating_sub(1);
        result
    }

    builtin_catalog![
        "utf8_encode",
        "utf8_decode",
        "parse_csv_rows",
        "search_compile",
        "search_scan",
        "search_scan_file",
        "search_scan_files",
        "search_scan_stdin",
        "search_walk",
        "find_open",
        "find_next",
        "find_close",
        "find_visit",
        "find_collect",
        "regex_count",
        "regex_replace_with",
        "sort_by",
        "read_json",
        "read_jsonl",
        "print_json",
        "write_json",
        "write_jsonl",
        "graph_bfs",
        "shortest_path",
        "config_flag",
        "lookup_many",
        "where_eq",
        "sum_field",
        "group_by",
        "count_by",
        "sum_by",
        "index_by",
        "distinct_by",
        "pluck",
        "sort_by_key",
        "top_k",
        "weighted_rank",
        "text_chunks",
        "fit_budget",
        "batches",
        "format_fixed",
        "wrapping_add",
        "wrapping_sub",
        "wrapping_mul",
        // I/O functions
        "print",
        "println",
        "eprint",
        // Math functions
        "abs",
        "sqrt",
        "pow",
        "floor",
        "ceil",
        "round",
        "min",
        "max",
        "sin",
        "cos",
        "tan",
        "log",
        "exp",
        "bit_and",
        "bit_or",
        "bit_xor",
        "bit_not",
        "bit_shl",
        "bit_shr",
        "vec_dot",
        "vec_dot_int",
        "vec_norm",
        "vec_normalize",
        "vec_cosine",
        "vec_top_k",
        "ai_count_tokens",
        "ai_fit_context",
        "ai_text",
        "ai_image_url",
        "ai_message",
        // String functions
        "len",
        "__vm_for_iterable",
        "substring",
        "substr",
        "to_upper",
        "upper",
        "to_lower",
        "lower",
        "capitalize",
        "escape_xml",
        "render_markdown",
        "render_listing_card",
        "render_layout_native",
        "trim",
        "trim_start",
        "trim_end",
        "contains",
        "replace_str",
        "replace",
        "split",
        "join",
        "ssg_render_pages",
        "ssg_build_output_paths",
        "ssg_render_and_write_pages",
        "ssg_read_render_and_write_pages",
        "starts_with",
        "ends_with",
        "pad_left",
        "pad_right",
        "pad_start",
        "pad_end",
        "lines",
        "words",
        "str_reverse",
        "slugify",
        "truncate",
        "to_camel_case",
        "to_snake_case",
        "to_kebab_case",
        "index_of",
        "repeat",
        "char_at",
        "is_empty",
        "count_chars",
        // Array functions
        "push",
        "append",
        "pop",
        "insert",
        "remove",
        "remove_at",
        "clear",
        "slice",
        "concat",
        // Array higher-order functions
        "map",
        "filter",
        "reduce",
        "find",
        // Array utility functions
        "sort",
        "reverse",
        "unique",
        "sum",
        "any",
        "all",
        // Advanced array methods
        "chunk",
        "flatten",
        "zip",
        "enumerate",
        "take",
        "skip",
        "windows",
        // Array generation functions
        "range",
        // String formatting functions
        "format",
        // Dict functions
        "keys",
        "values",
        "items",
        "has_key",
        "get",
        "merge",
        // Advanced dict methods
        "invert",
        "update",
        "get_default",
        // I/O functions
        "input",
        "read_stdin",
        // Type conversion functions
        "parse_int",
        "parse_float",
        "to_int",
        "to_float",
        "to_string",
        "str",
        "secret",
        "reveal",
        "to_bool",
        "bytes",
        "bytes_is_ascii",
        "byte_length",
        "dict",
        "array",
        "error",
        // Type checking functions
        "type",
        "type_of",
        "is_truthy",
        "is_int",
        "is_float",
        "is_string",
        "is_secret",
        "is_bool",
        "is_array",
        "is_dict",
        "is_null",
        "is_function",
        // Assert & Debug functions
        "assert",
        "debug",
        // File I/O functions
        "read_file",
        "read_file_lossy",
        "read_file_beneath",
        "sha256_file_beneath",
        "copy_file_beneath",
        "list_dir_beneath",
        "read_binary_file_beneath",
        "digest_file_beneath",
        "read_binary_prefix_beneath",
        "write_file",
        "write_file_atomic",
        "sync_directory_beneath",
        "write_file_atomic_beneath",
        "append_file",
        "file_exists",
        "read_lines",
        "jsonl_query",
        "list_dir",
        "list_dir_page",
        "create_dir",
        "file_size",
        "delete_file",
        "rename_file",
        "publish_file_noreplace",
        "copy_file",
        // Binary file I/O functions
        "read_binary_file",
        "write_binary_file",
        // IO module functions (advanced binary operations)
        "io_read_bytes",
        "io_write_bytes",
        "io_append_bytes",
        "io_read_at",
        "io_write_at",
        "io_seek_read",
        "io_record_fold",
        "stream_input",
        "stream_output",
        "stream_standard",
        "stream_read",
        "stream_write",
        "stream_seek",
        "stream_flush",
        "stream_close",
        "path_normalize",
        "path_relative",
        "glob_match",
        "tree_list",
        "tree_copy",
        "watch_start",
        "watch_poll",
        "watch_cancel",
        "child_start",
        "child_write",
        "child_eof",
        "child_read",
        "child_wait",
        "child_cancel",
        "terminal_is_tty",
        "terminal_size",
        "terminal_key",
        "io_emit",
        "io_entry",
        "io_file_metadata",
        "io_set_permissions",
        "io_write_private_file",
        "io_private_spool_open",
        "io_private_spool_write",
        "io_private_spool_write_file_range",
        "io_private_spool_finish",
        "io_private_spool_abort",
        "io_truncate",
        "io_copy_range",
        // JSON functions
        "parse_json",
        "http_get_file_response",
        "xml_file_select",
        "http_destination_check",
        "process_usage",
        "rate_limit_wait",
        "regular_file_digest",
        "jsonl_wrap_array",
        "html_tokens",
        "url_normalize",
        "url_components",
        "decode_text_lossy",
        "text_file_read",
        "json_file_read",
        "json_file_write",
        "jsonl_read_chunk",
        "read_records",
        "jsonl_write",
        "jsonl_sort",
        "file_lock",
        "file_unlock",
        "symlink_atomic",
        "exec_process",
        "path_owned",
        "create_temp_dir",
        "publish_directory_noreplace",
        "parse_xml_bounded",
        "to_json",
        "to_json_pretty",
        "json_schema_validate",
        "pdf_render_html",
        "pdf_render_html_to_file",
        // TOML functions
        "parse_toml",
        "to_toml",
        // YAML functions
        "parse_yaml",
        "to_yaml",
        // CSV functions
        "parse_csv",
        "to_csv",
        // Base64 encoding/decoding functions
        "encode_base64",
        "decode_base64",
        "decode_base64_utf8",
        "decode_charset",
        "encode_uri_component",
        "decode_uri_component",
        // Random functions
        "random",
        "random_int",
        "random_choice",
        "uuid_v4",
        "random_id",
        "secure_random_token",
        "set_random_seed",
        "clear_random_seed",
        // Date/Time functions
        "now",
        "now_utc",
        "now_unix",
        "now_utc_seconds",
        "current_timestamp",
        "time",
        "performance_now",
        "time_us",
        "time_ns",
        "format_duration",
        "elapsed",
        "format_date",
        "format_date_tz",
        "parse_date",
        "parse_datetime",
        // System operation functions
        "env",
        "env_or",
        "env_int",
        "env_float",
        "env_bool",
        "env_required",
        "kv_set",
        "kv_get",
        "env_set",
        "env_list",
        "args",
        "arg_parser",
        "exit",
        "sleep",
        "execute",
        "execute_status",
        // OS module functions
        "os_getcwd",
        "os_chdir",
        "os_rmdir",
        "os_environ",
        // Path operation functions
        "join_path",
        "dirname",
        "basename",
        "path_exists",
        "path_is_absolute",
        "path_join",
        "path_absolute",
        "path_is_dir",
        "path_is_file",
        "path_is_symlink",
        "path_extension",
        // Regular expression functions
        "regex_match",
        "regex_find_all",
        "regex_replace",
        "regex_split",
        // HTTP client functions
        "http_get",
        "http_request",
        "http_stream_collect",
        "http_post",
        "http_put",
        "http_delete",
        "http_get_binary",
        "http_download_file",
        "http_upload_file",
        "ai_request_hash",
        "ai_chat",
        "ai_stream_chat",
        "ai_embedding",
        "ai_tool_loop",
        // Concurrent HTTP functions
        "parallel_http",
        // JWT authentication functions
        "jwt_encode",
        "jwt_decode",
        "jwt_verify",
        // OAuth2 helper functions
        "oauth2_auth_url",
        "oauth2_get_token",
        // HTTP streaming functions
        "http_get_stream",
        // HTTP server functions
        "http_server",
        "http_listen",
        "http_response",
        "json_response",
        "html_response",
        "redirect_response",
        "set_header",
        "set_headers",
        // Database functions
        "db_connect",
        "db_connect_postgres_tls",
        "db_connect_readonly",
        "db_execute",
        "db_query",
        "db_close",
        "db_pool",
        "db_pool_postgres_tls",
        "db_pool_acquire",
        "db_pool_release",
        "db_pool_stats",
        "db_pool_close",
        "db_begin",
        "db_begin_immediate",
        "db_commit",
        "db_rollback",
        "db_last_insert_id",
        // Collection constructors and methods
        // Set
        "Set",
        "set_add",
        "set_has",
        "set_remove",
        "set_union",
        "set_intersect",
        "set_difference",
        "set_to_array",
        // Queue
        "Queue",
        "queue_enqueue",
        "queue_dequeue",
        "queue_peek",
        "queue_size",
        "queue_is_empty",
        "queue_to_array",
        // Stack
        "Stack",
        "stack_push",
        "stack_pop",
        "stack_peek",
        "stack_size",
        "stack_is_empty",
        "stack_to_array",
        // Concurrency functions
        "channel",
        "shared_set",
        "shared_get",
        "shared_has",
        "shared_delete",
        "shared_add_int",
        // Async operations
        "async_sleep",
        "async_timeout",
        "async_http_get",
        "async_http_post",
        "async_read_file",
        "async_read_files",
        "async_write_file",
        "async_write_files",
        "spawn_task",
        "await_task",
        "cancel_task",
        "Promise.all",
        "promise_all",
        "await_all",
        "promise_wait",
        "parallel_map",
        "par_map",
        "par_each",
        "set_task_pool_size",
        "get_task_pool_size",
        // Testing assertion functions
        "assert_equal",
        "assert_true",
        "assert_false",
        "assert_contains",
        // Image processing functions
        "load_image",
        "gif_to_webp",
        // Compression & Archive functions
        "zip_create",
        "zip_add_file",
        "zip_add_dir",
        "zip_close",
        "unzip",
        "gzip_compress",
        "gzip_decompress",
        "zip_single_file_read",
        // Hashing & Cryptography functions
        "sha256",
        "hmac_sha256",
        "hmac_sha256_verify",
        "sha256_file",
        "sha256_file_range",
        "decode_file_range_info",
        "decode_text_file_range_info",
        "sha256_canonical_text_file_range",
        "md5",
        "md5_file",
        "hash_password",
        "verify_password",
        // Crypto functions
        "aes_encrypt",
        "aes_decrypt",
        "aes_encrypt_bytes",
        "aes_decrypt_bytes",
        "aes_encrypt_file_stream",
        "aes_decrypt_file_stream",
        "rsa_generate_keypair",
        "rsa_public_key_info",
        "rsa_encrypt",
        "rsa_decrypt",
        "rsa_sign",
        "rsa_verify",
        // Process management functions
        "spawn_process",
        "pipe_commands",
        "pipe_bytes",
        // Network functions
        "ip_cidr_contains",
        "ip_classify",
        "tcp_bind_probe",
        "tcp_listen",
        "tcp_accept",
        "tcp_connect",
        "tcp_connect_bound",
        "tcp_send",
        "tcp_send_file_range",
        "tcp_receive",
        "tcp_close",
        "tcp_set_nonblocking",
        "tcp_info",
        "tcp_set_timeouts",
        "udp_bind",
        "udp_send_to",
        "udp_receive_from",
        "udp_close",
        "dns_lookup_a",
        "dns_lookup_aaaa",
        "dns_lookup_mx",
        "dns_lookup_txt",
        "dns_lookup_ptr",
        "dns_lookup_tlsa",
        "tls_connect",
        "tls_upgrade_client",
        "tls_acceptor",
        "tls_upgrade_server",
        "tls_send",
        "tls_send_file_range",
        "tls_receive",
        "tls_close",
        "tls_info",
    ];

    /// Preserve public discovery order without building an index at startup.
    pub fn get_builtin_names() -> Vec<&'static str> {
        let mut names = Vec::with_capacity(Self::BUILTIN_COUNT);
        names.extend(Self::builtin_names());
        names
    }

    fn preloaded_name(name: &str) -> &str {
        // Historically substr retains its own native identity until dispatch.
        if name == "substr" {
            name
        } else {
            Self::canonical_native_function_name(name)
        }
    }

    fn register_builtins(&mut self) {
        // Only called on a fresh environment, before any user bindings,
        // captures, or immutable declarations can exist.
        let globals = &mut self.env.scopes[0];
        globals.reserve(Self::BUILTIN_COUNT + 3);
        for name in Self::builtin_names() {
            globals.insert(name.into(), Value::NativeFunction(Self::preloaded_name(name).into()));
        }
        self.register_constants();
    }

    fn register_constants(&mut self) {
        let globals = &mut self.env.scopes[0];
        globals.insert("null".into(), Value::Null);
        globals.insert("PI".into(), Value::Float(std::f64::consts::PI));
        globals.insert("E".into(), Value::Float(std::f64::consts::E));
    }

    /// Sets the source file and content for error reporting
    pub fn set_source(&mut self, file: String, content: &str) {
        self.source_file = Some(file);
        self.source_lines = content.lines().map(|s| s.to_string()).collect();
    }

    /// Reports a runtime error with source location
    #[allow(dead_code)]
    fn report_error(&self, error: KujoError) {
        eprintln!("{}", error);
    }

    /// Gets the source line at a given line number (1-indexed)
    #[allow(dead_code)]
    fn get_source_line(&self, line: usize) -> Option<String> {
        if line > 0 && line <= self.source_lines.len() {
            Some(self.source_lines[line - 1].clone())
        } else {
            None
        }
    }

    /// Sets the output sink for print statements (used for testing)
    #[allow(dead_code)]
    pub fn set_output(&mut self, output: Arc<Mutex<Vec<u8>>>) {
        self.output = Some(output);
    }

    fn active_capture_index(&self, captured: &Arc<Mutex<Environment>>) -> Option<usize> {
        self.environment_activations.iter().rposition(|frame| {
            frame.capture.as_ref().is_some_and(|(owner, _)| Arc::ptr_eq(owner, captured))
        })
    }

    // A shared-global transition moves only the global scope. The captured locals
    // remain in the first suspended caller; its globals live up to the next captured
    // transition (or in the current environment if there is no such transition).
    fn capture_global_owner_index(&self, index: usize) -> Option<usize> {
        self.environment_activations.iter().enumerate().skip(index + 1).find_map(
            |(index, frame)| {
                (frame.capture.is_some()
                    && !matches!(
                        frame.globals,
                        CapturedGlobals::TaskCaller | CapturedGlobals::RecursiveCaller
                    ))
                .then_some(index)
            },
        )
    }

    fn active_capture_snapshot(&mut self, index: usize) -> Environment {
        let count = self.environment_activations[index].capture.as_ref().unwrap().1;
        let locals = self
            .environment_activations
            .get(index + 1)
            .map(|frame| &frame.caller)
            .unwrap_or(&self.env);
        let globals = self
            .capture_global_owner_index(index)
            .map(|owner| &self.environment_activations[owner].caller)
            .unwrap_or(&self.env);
        let mut snapshot = locals.capture_prefix_snapshot(count, &mut self.capture_storage_pool);
        if !std::ptr::eq(locals, globals) {
            snapshot.copy_global_scope_from(globals);
        }
        snapshot
    }

    fn restore_active_capture(&mut self, index: usize, completed: &Environment) {
        let count = self.environment_activations[index].capture.as_ref().unwrap().1;
        let globals = self.capture_global_owner_index(index);
        let locals = self
            .environment_activations
            .get_mut(index + 1)
            .map(|frame| &mut frame.caller)
            .unwrap_or(&mut self.env);
        locals.restore_capture_locals(completed, count);
        let globals = match globals {
            Some(owner) => &mut self.environment_activations[owner].caller,
            None => &mut self.env,
        };
        globals.copy_global_scope_from(completed);
    }

    // Shared-global helpers, generators and foreign VM callbacks can change a
    // suspended capture. Keep the full synchronization path for these boundaries.
    fn invalidate_capture_observations(&mut self) {
        self.env.invalidate_capture_observation();
        for frame in &mut self.environment_activations {
            frame.caller.invalidate_capture_observation();
        }
    }

    fn capture_globals_checkpoint(&self) -> (Option<TaskCaptureGlobals>, usize) {
        let previous = self.task_capture_globals.clone();
        let count = previous.as_ref().map_or(0, |globals| {
            globals.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).len()
        });
        (previous, count)
    }

    fn restore_capture_globals_checkpoint(
        &mut self,
        checkpoint: (Option<TaskCaptureGlobals>, usize),
    ) {
        let (previous, count) = checkpoint;
        if let Some(globals) = &previous {
            globals.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).truncate(count);
        }
        self.task_capture_globals = previous;
    }

    // Inspect/copy the saved namespace without cloning a temporary Environment.
    // Callers perform only internal reads/copies: never invoke language code here.
    fn with_task_capture_globals<R>(
        &self,
        owner: &Arc<Mutex<Environment>>,
        read: impl FnOnce(&Environment) -> R,
    ) -> Option<R> {
        self.task_capture_globals.as_ref().and_then(|globals| {
            globals
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .iter()
                .find(|(capture, _)| Arc::ptr_eq(capture, owner))
                .map(|(_, environment)| read(environment))
        })
    }

    fn remember_task_capture_globals(
        &mut self,
        owner: &Arc<Mutex<Environment>>,
        snapshot: &Environment,
    ) {
        let globals =
            self.task_capture_globals.get_or_insert_with(|| Arc::new(Mutex::new(Vec::new())));
        let mut globals = globals.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some((_, environment)) =
            globals.iter_mut().find(|(capture, _)| Arc::ptr_eq(capture, owner))
        {
            environment.copy_global_scope_from(snapshot);
        } else {
            globals.push((owner.clone(), snapshot.global_snapshot()));
        }
    }

    fn copy_task_bridge_globals(&self, environment: &mut Environment, refresh: bool) -> bool {
        if self.task_cancellation.is_none() {
            return false;
        }
        let Some(globals) = &self.vm_globals else { return false };
        let globals = globals.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if !environment.shares_global_source(&globals) {
            return false;
        }
        if refresh {
            environment.copy_global_scope_from(&globals);
        }
        true
    }

    fn publish_task_bridge_globals(&self, owners: &[Arc<Mutex<Environment>>]) {
        if self.task_cancellation.is_none() {
            return;
        }
        let Some(globals) = &self.vm_globals else { return };
        let mut globals = globals.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if self.env.shares_global_source(&globals) {
            globals.copy_global_scope_from(&self.env);
            return;
        }
        // A module call can suspend the caller namespace. Select the newest
        // active capture of that namespace, never the module's same-named bindings.
        for owner in owners {
            let copied = self.with_task_capture_globals(owner, |snapshot| {
                if snapshot.shares_global_source(&globals) {
                    globals.copy_global_scope_from(snapshot);
                    true
                } else {
                    false
                }
            });
            if copied == Some(true) {
                break;
            }
        }
    }

    // A bytecode callback can enter another Interpreter instance. Publish only the
    // newest activation of each shared capture before crossing that boundary, then
    // refresh it afterward, including on an error return. Caller-only scopes remain
    // in their owning activation and separately created captures retain identity.
    fn publish_active_captures_for_bridge(&mut self) -> Vec<Arc<Mutex<Environment>>> {
        self.invalidate_capture_observations();
        let mut owners: Vec<Arc<Mutex<Environment>>> = Vec::new();
        for index in (0..self.environment_activations.len()).rev() {
            let Some((owner, _)) = &self.environment_activations[index].capture else {
                continue;
            };
            if owners.iter().any(|existing| Arc::ptr_eq(existing, owner)) {
                continue;
            }
            let owner = owner.clone();
            let snapshot = self.active_capture_snapshot(index);
            if self.task_cancellation.is_some() {
                self.remember_task_capture_globals(&owner, &snapshot);
                owner
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .merge_task_capture_writes(&snapshot);
            } else if snapshot.has_live_capture() {
                owner
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .copy_global_scope_from(&snapshot);
            } else {
                *owner.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = snapshot;
            }
            owners.push(owner);
        }
        self.publish_task_bridge_globals(&owners);
        owners
    }

    fn refresh_active_captures_after_bridge(&mut self, owners: Vec<Arc<Mutex<Environment>>>) {
        for owner in owners {
            if let Some(index) = self.active_capture_index(&owner) {
                let mut completed =
                    owner.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).clone();
                if !self.copy_task_bridge_globals(&mut completed, true) {
                    self.with_task_capture_globals(&owner, |globals| {
                        completed.copy_global_scope_from(globals);
                    });
                }
                self.restore_active_capture(index, &completed);
            }
        }
        // Global-only task functions have no captured activation to refresh.
        // Callback writes, including writes before a caught error, remain task-local.
        if self.task_cancellation.is_some() {
            if let Some(globals) = &self.vm_globals {
                let globals = globals.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
                if self.env.shares_global_source(&globals) {
                    self.env.copy_global_scope_from(&globals);
                }
            }
        }
    }

    fn enter_captured_function_environment(
        &mut self,
        captured: &Arc<Mutex<Environment>>,
        body: &value::FunctionBodyRef,
        params: &[String],
        args: &[Value],
    ) {
        if self.task_cancellation.is_none() && self.active_capture_index(captured).is_none() {
            if let Some(proof) = body.read_capture_proof(args) {
                let projected =
                    captured.lock().unwrap_or_else(|p| p.into_inner()).project_capture_name_iter(
                        proof.required_parameters.iter(),
                        params,
                        proof.primitive_arguments,
                        &mut self.capture_storage_pool,
                    );
                if let Some(mut environment) = projected {
                    environment.observe_capture_writes(false);
                    let count = environment.scopes.len();
                    let caller = std::mem::replace(&mut self.env, environment);
                    self.environment_activations.push(EnvironmentActivation {
                        publication_policy: 0,
                        nested_spill_hint: Default::default(),
                        insertion_bound: 0,
                        capture: Some((captured.clone(), count)),
                        caller,
                        globals: CapturedGlobals::Snapshot,
                    });
                    return;
                }
            }
        }
        let may_check_nested =
            self.task_cancellation.is_none() && self.active_capture_index(captured).is_none();
        let allow_boxed_array = may_check_nested && body.can_defer_boxed_array();
        self.enter_captured_environment(captured);
        let allow_multi_key = may_check_nested
            && self
                .environment_activations
                .last()
                .is_some_and(|frame| frame.globals == CapturedGlobals::Snapshot)
            && body.can_batch_dictionary_writes(params, args, &self.env);
        let insertion_bound =
            if allow_multi_key { body.dictionary_insertion_bound(params, args) } else { 0 };
        let nested_spill_hint = if may_check_nested
            && self
                .environment_activations
                .last()
                .is_some_and(|frame| frame.globals == CapturedGlobals::Snapshot)
        {
            body.can_batch_nested_dictionary_writes(params, args, &self.env)
        } else {
            Default::default()
        };
        let array_batch_capacity = if may_check_nested
            && self
                .environment_activations
                .last()
                .is_some_and(|frame| frame.globals == CapturedGlobals::Snapshot)
        {
            array_batch_proof::eligible(body, params, args, &self.env)
        } else {
            0
        };
        if let Some(frame) = self.environment_activations.last_mut() {
            frame.nested_spill_hint = nested_spill_hint;
            frame.insertion_bound = if frame.globals == CapturedGlobals::Snapshot {
                // The array proof caps distinct writes by the actual owner length.
                // A dictionary's insertion count can exceed that cap on rewrites.
                if array_batch_capacity > 0 {
                    array_batch_capacity
                } else {
                    insertion_bound
                }
            } else {
                0
            };
            frame.publication_policy = if frame.globals == CapturedGlobals::Snapshot {
                u8::from(allow_multi_key)
                    | (u8::from(allow_boxed_array) << 1)
                    | (u8::from(array_batch_capacity > 0) << 2)
            } else {
                0
            };
        }
    }

    fn enter_captured_environment(&mut self, captured: &Arc<Mutex<Environment>>) {
        let active = self.active_capture_index(captured);
        // Direct synchronous reentry can transfer its private capture prefix.
        // Live captured values stay in their public owner; only private maps
        // move. Caller parameters remain outside the transferred prefix.
        if self.task_cancellation.is_none()
            && active.is_some_and(|index| {
                index + 1 == self.environment_activations.len()
                    && (self.environment_activations[index].capture.as_ref().unwrap().1 == 1
                        || self.env.has_live_capture())
            })
        {
            let count = self.environment_activations[active.unwrap()].capture.as_ref().unwrap().1;
            let mut environment =
                self.env.recursive_prefix_environment(count, &mut self.capture_storage_pool);
            environment.swap_capture_prefix(&mut self.env, count);
            environment.observe_capture_writes(true);
            let caller = std::mem::replace(&mut self.env, environment);
            self.environment_activations.push(EnvironmentActivation {
                publication_policy: 0,
                nested_spill_hint: Default::default(),
                insertion_bound: 0,
                capture: Some((captured.clone(), count)),
                caller,
                globals: CapturedGlobals::RecursiveCaller,
            });
            return;
        }
        // A foreign capture can suspend this namespace between reentries. Move
        // its private prefix when globals and live locals share one suspended
        // frame, or restore split local/global owners independently. The
        // foreign caller stays in place, and the return destination is recoverable
        // from the remaining stack, so ordinary frames need no extra index field.
        // Public owners still retain their published values.
        if self.task_cancellation.is_none() {
            if let Some(index) = active {
                let count = self.environment_activations[index].capture.as_ref().unwrap().1;
                if let Some(owner) = self.capture_global_owner_index(index) {
                    let source = &mut self.environment_activations[owner].caller;
                    if count == 1 || (owner == index + 1 && source.has_live_capture()) {
                        let mut environment = if count == 1 {
                            source.recursive_global_environment(&mut self.capture_storage_pool)
                        } else {
                            source
                                .recursive_prefix_environment(count, &mut self.capture_storage_pool)
                        };
                        environment.swap_capture_prefix(source, count);
                        environment.observe_capture_writes(true);
                        let caller = std::mem::replace(&mut self.env, environment);
                        self.environment_activations.push(EnvironmentActivation {
                            publication_policy: 0,
                            nested_spill_hint: Default::default(),
                            insertion_bound: 0,
                            capture: Some((captured.clone(), count)),
                            caller,
                            globals: CapturedGlobals::RecursiveOwner,
                        });
                        return;
                    }
                    if owner != index + 1
                        && self.environment_activations[index + 1].caller.has_live_capture()
                    {
                        let locals = &mut self.environment_activations[index + 1].caller;
                        let mut environment = locals
                            .recursive_prefix_environment(count, &mut self.capture_storage_pool);
                        environment.transfer_capture_locals_from(locals, count);
                        environment.publish_global_scope_from(
                            &mut self.environment_activations[owner].caller,
                        );
                        environment.observe_capture_writes(true);
                        let caller = std::mem::replace(&mut self.env, environment);
                        self.environment_activations.push(EnvironmentActivation {
                            publication_policy: 0,
                            nested_spill_hint: Default::default(),
                            insertion_bound: 0,
                            capture: Some((captured.clone(), count)),
                            caller,
                            globals: CapturedGlobals::RecursiveSplitOwner,
                        });
                        return;
                    }
                }
            }
        }
        let mut environment = match active {
            Some(index) => self.active_capture_snapshot(index),
            None => {
                Environment::capture_activation_with_pool(captured, &mut self.capture_storage_pool)
            }
        };
        let globals = if self.task_cancellation.is_none() {
            CapturedGlobals::Snapshot
        } else if environment.shares_global_source(&self.env) {
            // Keep the task's live global map moving through captured calls.
            // Copying it on every invocation scales with unrelated global names.
            environment.swap_global_scope(&mut self.env);
            CapturedGlobals::TaskCaller
        } else if self.copy_task_bridge_globals(&mut environment, active.is_none()) {
            // Reentry already has the live activation's globals. A new activation
            // observes the callback VM's newer writes before a saved override.
            CapturedGlobals::TaskBridge
        } else if self
            .with_task_capture_globals(captured, |globals| {
                if active.is_none() {
                    environment.copy_global_scope_from(globals);
                }
            })
            .is_some()
        {
            CapturedGlobals::TaskCapture
        } else {
            CapturedGlobals::Snapshot
        };
        environment.observe_capture_writes(active.is_some());
        // Task aliases may finish independently. Publish only this invocation's
        // writes, never its stale snapshot of another task's captured bindings.
        if self.task_cancellation.is_some() {
            environment.track_capture_writes();
        } else if active.is_none() {
            environment.enable_indexed_publication();
        }
        let count = environment.scopes.len();
        let caller = std::mem::replace(&mut self.env, environment);
        self.environment_activations.push(EnvironmentActivation {
            publication_policy: 0,
            nested_spill_hint: Default::default(),
            insertion_bound: 0,
            capture: Some((captured.clone(), count)),
            caller,
            globals,
        });
    }

    fn leave_captured_environment(&mut self, publish: bool) {
        let frame = self.environment_activations.pop().expect("captured activation exists");
        let (captured, count) = frame.capture.expect("captured activation has an owner");
        let mut completed = std::mem::replace(&mut self.env, frame.caller);
        let changed = !completed.capture_is_unchanged();
        if frame.globals == CapturedGlobals::RecursiveSplitOwner {
            let active = self.active_capture_index(&captured).expect("recursive capture is active");
            let global_index = self
                .capture_global_owner_index(active)
                .expect("split recursive capture has suspended globals");
            self.environment_activations[active + 1]
                .caller
                .transfer_capture_locals_from(&mut completed, count);
            let globals = &mut self.environment_activations[global_index].caller;
            globals.publish_global_scope_from(&mut completed);
            if publish && changed {
                captured.lock().unwrap_or_else(|p| p.into_inner()).copy_global_scope_from(globals);
            }
            self.capture_storage_pool.recycle(completed);
            return;
        }
        if frame.globals == CapturedGlobals::RecursiveOwner {
            let active = self.active_capture_index(&captured).expect("recursive capture is active");
            let index = self
                .capture_global_owner_index(active)
                .expect("foreign recursive capture has a suspended global owner");
            let owner = &mut self.environment_activations[index].caller;
            completed.swap_capture_prefix(owner, count);
            if changed {
                owner.invalidate_capture_observation();
            }
            if publish && changed {
                captured.lock().unwrap_or_else(|p| p.into_inner()).copy_global_scope_from(owner);
            }
            self.capture_storage_pool.recycle(completed);
            return;
        }
        if frame.globals == CapturedGlobals::RecursiveCaller {
            completed.swap_capture_prefix(&mut self.env, count);
            if changed {
                self.env.invalidate_capture_observation();
            }
            if publish && changed {
                captured
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .copy_global_scope_from(&self.env);
            }
            self.capture_storage_pool.recycle(completed);
            return;
        }
        if publish && changed {
            if let Some(index) = self.active_capture_index(&captured) {
                self.restore_active_capture(index, &completed);
            }
        }
        match frame.globals {
            CapturedGlobals::TaskCaller => {
                completed.swap_global_scope(&mut self.env);
                if changed {
                    self.env.invalidate_capture_observation();
                }
            }
            CapturedGlobals::TaskCapture if changed => {
                self.remember_task_capture_globals(&captured, &completed);
            }
            CapturedGlobals::TaskBridge if changed => {
                if let Some(bridge) = &self.vm_globals {
                    bridge
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner())
                        .copy_global_scope_from(&completed);
                }
            }
            _ => {}
        }
        if !publish || !changed {
            self.capture_storage_pool.recycle(completed);
            return;
        }
        {
            let mut owner = captured.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            completed.publish_indexed_to(&mut owner);
            if self.task_cancellation.is_some() {
                owner.merge_task_capture_writes(&completed);
            } else if completed.has_live_capture() {
                owner.publish_global_scope_from(&mut completed);
            } else {
                completed = std::mem::replace(&mut *owner, completed);
            }
        }
        self.capture_storage_pool.recycle(completed);
    }

    fn enter_shared_environment(&mut self, environment: Environment) -> SuspendedEnvironment {
        self.invalidate_capture_observations();
        let mut caller = std::mem::replace(&mut self.env, environment);
        self.env.swap_global_scope(&mut caller);
        if self.environment_activations.is_empty() {
            SuspendedEnvironment::Untracked(caller)
        } else {
            self.environment_activations.push(EnvironmentActivation {
                publication_policy: 0,
                nested_spill_hint: Default::default(),
                insertion_bound: 0,
                capture: None,
                caller,
                globals: CapturedGlobals::Snapshot,
            });
            SuspendedEnvironment::Tracked
        }
    }

    fn leave_shared_environment(&mut self, suspended: SuspendedEnvironment) -> Environment {
        let mut caller = match suspended {
            SuspendedEnvironment::Untracked(caller) => caller,
            SuspendedEnvironment::Tracked => {
                let frame = self.environment_activations.pop().expect("shared activation exists");
                assert!(frame.capture.is_none());
                frame.caller
            }
        };
        self.env.swap_global_scope(&mut caller);
        std::mem::replace(&mut self.env, caller)
    }

    fn enter_global_call_environment(&mut self) -> GlobalCallEnvironment {
        if self.environment_activations.is_empty() {
            return GlobalCallEnvironment::Untracked(self.env.enter_global_function());
        }
        let environment = self.env.generator_environment(false);
        let suspended = self.enter_shared_environment(environment);
        assert!(matches!(suspended, SuspendedEnvironment::Tracked));
        self.env.push_scope();
        GlobalCallEnvironment::Tracked
    }

    fn leave_global_call_environment(&mut self, caller: GlobalCallEnvironment) {
        match caller {
            GlobalCallEnvironment::Untracked(caller) => self.env.leave_global_function(caller),
            GlobalCallEnvironment::Tracked => {
                self.leave_shared_environment(SuspendedEnvironment::Tracked);
            }
        }
    }

    /// Helper function to call a user-defined function with given arguments
    /// Used by higher-order functions like map, filter, reduce
    pub(crate) fn call_user_function(&mut self, func: &Value, args: &[Value]) -> Value {
        self.call_user_function_owned(func, args.to_vec())
    }

    pub(crate) fn call_user_function_owned(&mut self, func: &Value, args: Vec<Value>) -> Value {
        self.call_user_function_owned_named(func, args, None)
    }

    fn take_callback_result(&mut self) -> Value {
        match self.return_value.take() {
            Some(Value::Return(value)) => *value,
            Some(error @ (Value::Error(_) | Value::ErrorObject { .. })) => {
                self.return_value = Some(error.clone());
                error
            }
            _ => Value::Null,
        }
    }

    fn call_user_function_owned_named(
        &mut self,
        func: &Value,
        mut args: Vec<Value>,
        name: Option<&str>,
    ) -> Value {
        self.env.flush_indexed_publication();
        match func {
            Value::BytecodeFunction { .. } => {
                let capture_globals_checkpoint = self.capture_globals_checkpoint();
                let active_captures = self.publish_active_captures_for_bridge();
                let globals = self
                    .vm_globals
                    .clone()
                    .unwrap_or_else(|| Arc::new(Mutex::new(self.env.clone())));
                let result = crate::vm::VM::call_interpreter_callback(
                    func.clone(),
                    args,
                    globals,
                    self.capability_policy.clone(),
                    self.output.clone(),
                    self.task_cancellation.clone(),
                    self.task_capture_globals.clone(),
                    self.vm_jit_requested,
                    &mut self.module_loader,
                )
                .unwrap_or_else(Value::Error);
                self.refresh_active_captures_after_bridge(active_captures);
                self.restore_capture_globals_checkpoint(capture_globals_checkpoint);
                result
            }
            Value::GeneratorDef(params, body, captured) => {
                if let Some(error) =
                    self.validate_function_arity("<anonymous generator>", params, args.len())
                {
                    return error;
                }

                self.create_generator(params, body, captured, &args)
            }
            Value::AsyncFunction(..) => match self.submit_language_task(func.clone(), args) {
                Ok(task) => task.completion.clone(),
                Err(error) => Value::Error(error),
            },
            Value::Function(params, body, captured_env) => {
                let body_ref = body.get();
                if let Some(error) = self.validate_function_arity(
                    name.unwrap_or("<anonymous function>"),
                    params,
                    args.len(),
                ) {
                    return error;
                }

                // Push function name to call stack
                let func_name = name
                    .map(str::to_owned)
                    .unwrap_or_else(|| format!("<function with {} params>", params.len()));
                self.call_stack.push(func_name);

                // Keep the captured owner alive even when the body cannot observe it.
                // Independent bodies use the normal isolated parameter/local scope.
                if let Some(closure_env_ref) = captured_env
                    .as_ref()
                    .filter(|_| !body_ref.can_skip_capture_setup(params, &args))
                {
                    self.enter_captured_function_environment(
                        closure_env_ref,
                        &body_ref,
                        params,
                        &args,
                    );
                    self.env.push_scope();
                    if let Some(name) = &body.lexical_name {
                        self.env.define(
                            name.clone(),
                            Value::Function(
                                params.clone(),
                                body.clone(),
                                Some(closure_env_ref.clone()),
                            ),
                        );
                    }

                    // Bind parameters to arguments
                    for (param, arg) in params.iter().zip(args.drain(..)) {
                        self.env.define(param.clone(), arg);
                    }

                    // Execute function body
                    if let Err(error) = self
                        .with_function_context(name.unwrap_or("<anonymous function>"), |interp| {
                            interp.eval_stmts(&body_ref)
                        })
                    {
                        self.env.pop_scope();
                        self.leave_captured_environment(false);
                        self.call_stack.pop();
                        return error;
                    }

                    let result = self.take_callback_result();

                    // Pop the parameter scope
                    self.env.pop_scope();

                    // Update the captured environment with the modified state
                    self.leave_captured_environment(true);

                    // Pop from call stack
                    self.call_stack.pop();

                    result
                } else {
                    // Top-level function: hide unrelated caller-local scopes
                    let caller_scopes = self.enter_global_call_environment();

                    // Bind parameters to arguments
                    for (param, arg) in params.iter().zip(args.drain(..)) {
                        self.env.define(param.clone(), arg);
                    }

                    // Execute function body
                    if let Err(error) = self
                        .with_function_context(name.unwrap_or("<anonymous function>"), |interp| {
                            interp.eval_stmts(&body_ref)
                        })
                    {
                        self.leave_global_call_environment(caller_scopes);
                        self.call_stack.pop();
                        return error;
                    }

                    let result = self.take_callback_result();

                    // Restore parent environment
                    self.leave_global_call_environment(caller_scopes);

                    // Pop from call stack
                    self.call_stack.pop();

                    result
                }
            }
            _ => Value::Int(0),
        }
    }

    /// Execute one async-function mapper invocation in an isolated interpreter.
    /// `parallel_map` uses this on bounded worker tasks so mapper state cannot
    /// race through a shared interpreter environment.
    pub(crate) fn execute_async_mapper_isolated(
        func: &Value,
        arg: Value,
        base_env: Environment,
        capability_policy: RuntimeCapabilityPolicy,
    ) -> Value {
        let Value::AsyncFunction(params, body, captured_env) = func else {
            return Value::Error("parallel_map async mapper is not an async function".to_string());
        };
        if params.len() != 1 {
            return Value::Error(format!(
                "parallel_map async mapper expects 1 parameter, got {}",
                params.len()
            ));
        }
        // A closure already captures its complete lexical environment. Keep its
        // binding metadata and snapshot isolation instead of flattening copies
        // into the caller and accidentally making immutable bindings mutable.
        let environment = if let Some(env_ref) = captured_env {
            env_ref.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).clone()
        } else {
            base_env
        };
        let mut interpreter = Interpreter::with_environment(capability_policy, environment);
        interpreter.env.push_scope();
        interpreter.env.define(params[0].clone(), arg);
        if let Err(error) = interpreter.with_function_context("<parallel async mapper>", |interp| {
            interp.eval_stmts(&body.get())
        }) {
            return error;
        }
        match interpreter.return_value.take() {
            Some(Value::Return(value)) => *value,
            Some(value @ Value::Error(_)) | Some(value @ Value::ErrorObject { .. }) => value,
            _ => Value::Null,
        }
    }

    // Operator bodies execute in the current activation, but the caller's
    // publication proof says nothing about their selectors or mutation patterns.
    // Suspend that proof while keeping writes private until an actual observation
    // or call boundary requires publication.
    fn with_operator_context<T>(
        &mut self,
        callable_name: &str,
        body: impl FnOnce(&mut Self) -> T,
    ) -> Result<T, Value> {
        let depth = self.environment_activations.len();
        let saved = self.environment_activations.last_mut().map(|frame| {
            (
                std::mem::take(&mut frame.publication_policy),
                std::mem::take(&mut frame.nested_spill_hint),
                std::mem::take(&mut frame.insertion_bound),
            )
        });
        let result = self.with_function_context(callable_name, body);
        debug_assert_eq!(self.environment_activations.len(), depth);
        if let Some((policy, hint, bound)) = saved {
            let frame = &mut self.environment_activations[depth - 1];
            frame.publication_policy = policy;
            frame.nested_spill_hint = hint;
            frame.insertion_bound = bound;
        }
        result
    }

    /// Attempts to call an operator method on a struct value
    /// Returns Some(result) if the struct has the operator method, None otherwise
    fn try_call_operator_method(
        &mut self,
        struct_val: &Value,
        method_name: &str,
        other: &Value,
    ) -> Option<Value> {
        if let Value::Struct { name, fields } = struct_val {
            // Look up the struct definition to find the operator method
            if let Some(Value::StructDef { name: _, field_names: _, methods }) = self.env.get(name)
            {
                if let Some(Value::Function(params, body, _captured_env)) = methods.get(method_name)
                {
                    if let Some(error) =
                        self.validate_struct_method_arity(name, method_name, params, 1)
                    {
                        return Some(error);
                    }

                    // Create new scope for operator method call
                    self.env.push_scope();

                    // Check if method has 'self' as first parameter
                    let has_self_param = params.first().map(|p| p == "self").unwrap_or(false);

                    if has_self_param {
                        // Bind self to the struct instance
                        self.env.define("self".to_string(), struct_val.clone());

                        // Bind the other operand as the second parameter (after self)
                        if let Some(param_name) = params.get(1) {
                            self.env.define(param_name.clone(), other.clone());
                        }
                    } else {
                        // Backward compatibility: bind fields directly into scope
                        for (field_name, field_value) in fields.iter() {
                            self.env.define(field_name.clone(), field_value.clone());
                        }

                        // Bind the other operand as the first parameter
                        if let Some(param_name) = params.first() {
                            self.env.define(param_name.clone(), other.clone());
                        }
                    }

                    // Execute method body
                    if let Err(error) = self
                        .with_operator_context(&format!("{}.{}", name, method_name), |interp| {
                            interp.eval_stmts(&body.get())
                        })
                    {
                        self.env.pop_scope();
                        return Some(error);
                    }

                    let result = match self.return_value.take() {
                        Some(Value::Return(value)) => *value,
                        Some(value @ Value::Error(_)) | Some(value @ Value::ErrorObject { .. }) => {
                            value
                        }
                        _ => Value::Null,
                    };

                    // Restore parent environment
                    self.env.pop_scope();

                    return Some(result);
                }
            }
        }
        None
    }

    /// Attempts to call a unary operator method on a struct value
    /// Returns Some(result) if the struct has the operator method, None otherwise
    fn try_call_unary_operator_method(
        &mut self,
        struct_val: &Value,
        method_name: &str,
    ) -> Option<Value> {
        if let Value::Struct { name, fields } = struct_val {
            // Look up the struct definition to find the operator method
            if let Some(Value::StructDef { name: _, field_names: _, methods }) = self.env.get(name)
            {
                if let Some(Value::Function(params, body, _captured_env)) = methods.get(method_name)
                {
                    if let Some(error) =
                        self.validate_struct_method_arity(name, method_name, params, 0)
                    {
                        return Some(error);
                    }

                    // Create new scope for operator method call
                    self.env.push_scope();

                    // Check if method has 'self' as first (and only) parameter
                    let has_self_param = params.first().map(|p| p == "self").unwrap_or(false);

                    if has_self_param {
                        // Bind self to the struct instance
                        self.env.define("self".to_string(), struct_val.clone());
                    } else {
                        // Backward compatibility: bind fields directly into scope
                        for (field_name, field_value) in fields.iter() {
                            self.env.define(field_name.clone(), field_value.clone());
                        }
                    }

                    // Execute method body
                    if let Err(error) = self
                        .with_operator_context(&format!("{}.{}", name, method_name), |interp| {
                            interp.eval_stmts(&body.get())
                        })
                    {
                        self.env.pop_scope();
                        return Some(error);
                    }

                    let result = match self.return_value.take() {
                        Some(Value::Return(value)) => *value,
                        Some(value @ Value::Error(_)) | Some(value @ Value::ErrorObject { .. }) => {
                            value
                        }
                        _ => Value::Null,
                    };

                    // Restore parent environment
                    self.env.pop_scope();

                    return Some(result);
                }
            }
        }
        None
    }

    /// Matches a route pattern against a URL path, extracting path parameters
    /// Returns Some(HashMap) with extracted params if matched, None if no match
    fn match_route_pattern(pattern: &str, path: &str) -> Option<HashMap<String, String>> {
        let pattern_parts: Vec<&str> = pattern.split('/').collect();
        let path_parts: Vec<&str> = path.split('/').collect();

        // Must have same number of segments
        if pattern_parts.len() != path_parts.len() {
            return None;
        }

        let mut params = HashMap::new();

        for (pattern_part, path_part) in pattern_parts.iter().zip(path_parts.iter()) {
            if let Some(param_name) = pattern_part.strip_prefix(':') {
                // This is a path parameter - extract it
                params.insert(param_name.to_string(), path_part.to_string());
            } else if *pattern_part != *path_part {
                // Static segment doesn't match
                return None;
            }
        }

        Some(params)
    }

    pub(crate) fn http_stream_event_type(event: &Value) -> Option<&str> {
        let Value::Dict(fields) = event else {
            return None;
        };
        let Value::Str(kind) = fields.get("type")? else {
            return None;
        };
        Some(kind.as_str())
    }

    #[cfg(not(target_family = "wasm"))]
    fn respond_incremental_http(
        &mut self,
        request: tiny_http::Request,
        status: u16,
        headers: HashMap<String, String>,
        stream: SharedHttpResponseStream,
        callback: Option<Box<Value>>,
    ) {
        use tiny_http::{Header, Response, StatusCode};

        let Some(parts) = stream.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).take()
        else {
            let _ = request.respond(
                Response::from_string("Internal Server Error: streaming response already consumed")
                    .with_status_code(500),
            );
            return;
        };

        let mut response =
            Response::new(StatusCode(status), Vec::new(), parts.body, parts.content_length, None)
                .with_chunked_threshold(0);
        for (name, value) in headers {
            if matches!(
                name.to_ascii_lowercase().as_str(),
                "connection"
                    | "content-length"
                    | "keep-alive"
                    | "proxy-authenticate"
                    | "proxy-authorization"
                    | "te"
                    | "trailer"
                    | "transfer-encoding"
                    | "upgrade"
            ) {
                continue;
            }
            if let Ok(header) = Header::from_bytes(name.as_bytes(), value.as_bytes()) {
                response.add_header(header);
            }
        }

        let events = parts.events;
        let cancelled = parts.cancelled;
        let response_thread = std::thread::spawn(move || request.respond(response));

        while let Ok(event) = events.recv() {
            let terminal = matches!(
                Self::http_stream_event_type(&event),
                Some("complete" | "error" | "cancelled")
            );
            if let Some(callback) = callback.as_deref() {
                let callback_result = self.call_user_function(callback, &[event]);
                if matches!(
                    callback_result,
                    Value::Bool(false) | Value::Error(_) | Value::ErrorObject { .. }
                ) {
                    cancelled.store(true, Ordering::Release);
                }
            }
            if terminal {
                break;
            }
        }

        let _ = response_thread.join();
    }

    #[cfg(not(target_family = "wasm"))]
    pub(crate) fn routed_upload_request_fields(
        method: &str,
        path: &str,
        raw_path: &str,
        peer_address: &str,
        peer_ip: &str,
        peer_port: i64,
        query_params: &HashMap<String, String>,
        decoded_query_params: &HashMap<String, String>,
        raw_query: &str,
        path_params: &HashMap<String, String>,
        headers: &[tiny_http::Header],
        declared_body_length: Option<usize>,
    ) -> DictMap {
        let mut fields = DictMap::default();
        fields.insert("method".into(), Value::Str(Arc::new(method.to_string())));
        fields.insert("path".into(), Value::Str(Arc::new(path.to_string())));
        fields.insert("raw_path".into(), Value::Str(Arc::new(raw_path.to_string())));
        fields.insert("peer_address".into(), Value::Str(Arc::new(peer_address.to_string())));
        fields.insert("peer_ip".into(), Value::Str(Arc::new(peer_ip.to_string())));
        fields.insert("peer_port".into(), Value::Int(peer_port));
        fields.insert(
            "peer_transport".into(),
            Value::Str(Arc::new(if peer_address.is_empty() {
                "unknown".to_string()
            } else {
                "tcp".to_string()
            })),
        );
        fields.insert(
            "declared_body_bytes".into(),
            declared_body_length.map_or(Value::Null, |value| Value::Int(value as i64)),
        );
        let mut params = DictMap::default();
        for (key, value) in path_params {
            params.insert(Arc::from(key.as_str()), Value::Str(Arc::new(value.clone())));
        }
        fields.insert("params".into(), Value::Dict(Arc::new(params)));
        let mut query = DictMap::default();
        for (key, value) in query_params {
            query.insert(Arc::from(key.as_str()), Value::Str(Arc::new(value.clone())));
        }
        fields.insert("query".into(), Value::Dict(Arc::new(query)));
        let mut decoded_query = DictMap::default();
        for (key, value) in decoded_query_params {
            decoded_query.insert(Arc::from(key.as_str()), Value::Str(Arc::new(value.clone())));
        }
        fields.insert("query_decoded".into(), Value::Dict(Arc::new(decoded_query)));
        fields.insert("query_string".into(), Value::Str(Arc::new(raw_query.to_string())));
        let mut header_fields = DictMap::default();
        for header in headers {
            header_fields.insert(
                header.field.as_str().to_string().into(),
                Value::Str(Arc::new(header.value.as_str().to_string())),
            );
        }
        fields.insert("headers".into(), Value::Dict(Arc::new(header_fields)));
        fields
    }

    /// Starts an HTTP server with registered routes
    #[cfg(any(kujo_data, target_family = "wasm"))]
    #[allow(unused_variables)]
    fn start_http_server(
        &mut self,
        host: &str,
        port: u16,
        routes: Vec<(String, String, Value)>,
        upload_routes: Vec<crate::interpreter::HttpUploadRoute>,
    ) -> Value {
        let build = if cfg!(kujo_data) { "in kujo-data" } else { "on wasm32" };
        Value::Error(format!("HTTP serving is unavailable {build}"))
    }

    #[cfg(not(any(kujo_data, target_family = "wasm")))]
    fn start_http_server(
        &mut self,
        host: &str,
        port: u16,
        routes: Vec<(String, String, Value)>,
        upload_routes: Vec<crate::interpreter::HttpUploadRoute>,
    ) -> Value {
        use tiny_http::{Response, Server};
        if let Err(error) =
            self.require_capability(NativeCapability::NetworkServer, "http_server.listen")
        {
            return error;
        }
        if !upload_routes.is_empty() {
            for capability in
                [NativeCapability::FilesystemWrite, NativeCapability::FilesystemDelete]
            {
                if let Err(error) = self.require_capability(capability, "http_server.route_upload")
                {
                    return error;
                }
            }
        }

        println!("Starting HTTP server on {}:{}...", host, port);

        let server = match Server::http_with_read_timeout(
            format!("{}:{}", host, port),
            http_request_utils::routed_http_read_timeout(),
        ) {
            Ok(s) => s,
            Err(e) => return Value::Error(format!("Failed to start server: {}", e)),
        };

        println!("Server listening on http://{}:{}", host, port);
        println!("Press Ctrl+C to stop");

        let maximum_in_flight = http_request_utils::routed_http_max_in_flight();
        let in_flight = Arc::new(AtomicUsize::new(0));
        http_request_utils::install_routed_http_shutdown_handler();

        // Main server loop
        loop {
            if http_request_utils::routed_http_shutdown_requested() {
                break;
            }
            let mut request = match server
                .recv_timeout(http_request_utils::routed_http_accept_poll_interval())
            {
                Ok(Some(request)) => request,
                Ok(None) => continue,
                Err(error) => return Value::Error(format!("HTTP server receive failed: {error}")),
            };
            let method = request.method().to_string();
            let request_url = request.url().to_string();
            let peer_address = request.remote_addr().map(ToString::to_string).unwrap_or_default();
            let peer_ip =
                request.remote_addr().map(|address| address.ip().to_string()).unwrap_or_default();
            let peer_port =
                request.remote_addr().map(|address| i64::from(address.port())).unwrap_or(0);
            let (url_path, query_params, decoded_query_params, raw_query) =
                http_request_utils::split_http_path_and_query_with_decoded(&request_url);

            let mut matched_upload: Option<(
                crate::interpreter::HttpUploadRoute,
                HashMap<String, String>,
            )> = None;
            for route in &upload_routes {
                if method == route.method && url_path == route.path {
                    matched_upload = Some((route.clone(), HashMap::new()));
                    break;
                }
            }
            if matched_upload.is_none() {
                for route in &upload_routes {
                    if method == route.method && route.path.contains(':') {
                        if let Some(params) = Self::match_route_pattern(&route.path, &url_path) {
                            matched_upload = Some((route.clone(), params));
                            break;
                        }
                    }
                }
            }

            if let Some((upload_route, path_params)) = matched_upload {
                let declared_body_length = request.body_length();
                let mut req_fields = Self::routed_upload_request_fields(
                    &method,
                    &url_path,
                    &request_url,
                    &peer_address,
                    &peer_ip,
                    peer_port,
                    &query_params,
                    &decoded_query_params,
                    &raw_query,
                    &path_params,
                    request.headers(),
                    declared_body_length,
                );
                req_fields
                    .insert("body_mode".into(), Value::Str(Arc::new("preflight".to_string())));
                let authorization = self.call_user_function(
                    &upload_route.authorize,
                    &[Value::Dict(Arc::new(req_fields.clone()))],
                );
                match authorization {
                    Value::Bool(true) => {}
                    Value::Bool(false) => {
                        let _ = request
                            .respond(Response::from_string("Forbidden").with_status_code(403));
                        continue;
                    }
                    Value::HttpResponse { status, body, headers } => {
                        let mut response = Response::from_data(body).with_status_code(status);
                        for (key, value) in headers {
                            if let Ok(header) =
                                tiny_http::Header::from_bytes(key.as_bytes(), value.as_bytes())
                            {
                                response = response.with_header(header);
                            }
                        }
                        let _ = request.respond(response);
                        continue;
                    }
                    _ => {
                        let _ = request.respond(
                            Response::from_string("Internal Server Error").with_status_code(500),
                        );
                        continue;
                    }
                }

                let spool = match http_request_utils::spool_bounded_http_request_body(
                    request.as_reader(),
                    declared_body_length,
                    &upload_route.spool_directory,
                    upload_route.max_body_bytes,
                ) {
                    Ok(spool) => spool,
                    Err(http_request_utils::HttpRequestBodyError::TooLarge) => {
                        let _ = request.respond(
                            Response::from_string("Payload Too Large").with_status_code(413),
                        );
                        continue;
                    }
                    Err(http_request_utils::HttpRequestBodyError::TimedOut) => {
                        let _ = request.respond(
                            Response::from_string("Request Timeout").with_status_code(408),
                        );
                        continue;
                    }
                    Err(http_request_utils::HttpRequestBodyError::ReadFailed) => {
                        let _ = request
                            .respond(Response::from_string("Bad Request").with_status_code(400));
                        continue;
                    }
                    Err(http_request_utils::HttpRequestBodyError::InvalidSpoolPolicy) => {
                        let _ = request.respond(
                            Response::from_string("Internal Server Error").with_status_code(500),
                        );
                        continue;
                    }
                    Err(http_request_utils::HttpRequestBodyError::SpoolFailed) => {
                        let _ = request.respond(
                            Response::from_string("Insufficient Storage").with_status_code(507),
                        );
                        continue;
                    }
                };
                let mut artifact = DictMap::default();
                artifact.insert(
                    "path".into(),
                    Value::Str(Arc::new(spool.path.to_string_lossy().to_string())),
                );
                artifact.insert("bytes".into(), Value::Int(spool.bytes as i64));
                artifact.insert("sha256".into(), Value::Str(Arc::new(spool.sha256.clone())));
                artifact.insert(
                    "schema_version".into(),
                    Value::Str(Arc::new("kujo.http.upload-artifact.v1".to_string())),
                );
                req_fields
                    .insert("body_mode".into(), Value::Str(Arc::new("private_spool".to_string())));
                req_fields.insert("body_artifact".into(), Value::Dict(Arc::new(artifact)));
                let result = self.call_user_function(
                    &upload_route.handler,
                    &[Value::Dict(Arc::new(req_fields))],
                );
                if http_request_utils::cleanup_routed_http_upload(&spool.path).is_err() {
                    let _ = request.respond(
                        Response::from_string("Internal Server Error").with_status_code(500),
                    );
                    continue;
                }
                match result {
                    Value::HttpResponse { status, body, headers } => {
                        let mut response = Response::from_data(body).with_status_code(status);
                        for (key, value) in headers {
                            if let Ok(header) =
                                tiny_http::Header::from_bytes(key.as_bytes(), value.as_bytes())
                            {
                                response = response.with_header(header);
                            }
                        }
                        let _ = request.respond(response);
                    }
                    Value::HttpStreamingResponse { status, headers, stream, callback } => {
                        self.respond_incremental_http(request, status, headers, stream, callback);
                    }
                    _ => {
                        let _ = request.respond(
                            Response::from_string("Internal Server Error").with_status_code(500),
                        );
                    }
                }
                continue;
            }

            // Read body first (before any response handling)
            let declared_body_length = request.body_length();
            let body_bytes = match http_request_utils::read_bounded_http_request_body_bytes(
                request.as_reader(),
                declared_body_length,
            ) {
                Ok(body) => body,
                Err(http_request_utils::HttpRequestBodyError::TooLarge) => {
                    let response = Response::from_string("Payload Too Large").with_status_code(413);
                    let _ = request.respond(response);
                    continue;
                }
                Err(http_request_utils::HttpRequestBodyError::TimedOut) => {
                    let response = Response::from_string("Request Timeout").with_status_code(408);
                    let _ = request.respond(response);
                    continue;
                }
                Err(http_request_utils::HttpRequestBodyError::ReadFailed) => {
                    let response = Response::from_string("Bad Request").with_status_code(400);
                    let _ = request.respond(response);
                    continue;
                }
                Err(
                    http_request_utils::HttpRequestBodyError::InvalidSpoolPolicy
                    | http_request_utils::HttpRequestBodyError::SpoolFailed,
                ) => {
                    let response =
                        Response::from_string("Internal Server Error").with_status_code(500);
                    let _ = request.respond(response);
                    continue;
                }
            };
            let body_content = String::from_utf8_lossy(&body_bytes).to_string();

            // Find matching route (supports path parameters like /:code)
            // Exact matches take priority over parameterized routes
            let mut matched_handler: Option<(&Value, HashMap<String, String>)> = None;

            // First pass: look for exact matches
            for (route_method, route_path, handler) in &routes {
                if method == *route_method && url_path == *route_path {
                    matched_handler = Some((handler, HashMap::new()));
                    break;
                }
            }

            // Second pass: if no exact match, try parameterized routes
            if matched_handler.is_none() {
                for (route_method, route_path, handler) in &routes {
                    if method != *route_method {
                        continue;
                    }
                    // Only try parameterized matching for routes with ':'
                    if route_path.contains(':') {
                        if let Some(path_params) = Self::match_route_pattern(route_path, &url_path)
                        {
                            matched_handler = Some((handler, path_params));
                            break;
                        }
                    }
                }
            }

            if let Some((handler, path_params)) = matched_handler {
                // Create params dict for request object
                let mut params_dict = DictMap::default();
                for (key, value) in &path_params {
                    params_dict
                        .insert(Arc::from(key.as_str()), Value::Str(Arc::new(value.clone())));
                }

                // Create request object as a Dict (not Struct) so has_key() and bracket access work
                let mut req_fields = DictMap::default();
                req_fields.insert("method".into(), Value::Str(Arc::new(method.clone())));
                req_fields.insert("path".into(), Value::Str(Arc::new(url_path.clone())));
                req_fields.insert("raw_path".into(), Value::Str(Arc::new(request_url.clone())));
                req_fields.insert("body".into(), Value::Str(Arc::new(body_content.clone())));
                req_fields.insert("body_bytes".into(), Value::bytes(body_bytes.clone()));
                req_fields.insert("params".into(), Value::Dict(Arc::new(params_dict)));
                req_fields
                    .insert("peer_address".into(), Value::Str(Arc::new(peer_address.clone())));
                req_fields.insert("peer_ip".into(), Value::Str(Arc::new(peer_ip.clone())));
                req_fields.insert("peer_port".into(), Value::Int(peer_port));
                req_fields.insert(
                    "peer_transport".into(),
                    Value::Str(Arc::new(if peer_address.is_empty() {
                        "unknown".to_string()
                    } else {
                        "tcp".to_string()
                    })),
                );

                // Extract query params from URL
                let mut query_dict = DictMap::default();
                for (key, value) in &query_params {
                    query_dict.insert(Arc::from(key.as_str()), Value::Str(Arc::new(value.clone())));
                }
                req_fields.insert("query".into(), Value::Dict(Arc::new(query_dict)));

                let mut decoded_query_dict = DictMap::default();
                for (key, value) in &decoded_query_params {
                    decoded_query_dict
                        .insert(Arc::from(key.as_str()), Value::Str(Arc::new(value.clone())));
                }
                req_fields
                    .insert("query_decoded".into(), Value::Dict(Arc::new(decoded_query_dict)));
                req_fields.insert("query_string".into(), Value::Str(Arc::new(raw_query.clone())));

                // Extract headers from request
                let mut headers_dict = DictMap::default();
                let mut header_values = DictMap::default();
                for header in request.headers() {
                    let header_name = header.field.as_str().to_string();
                    let header_value = header.value.as_str().to_string();
                    let values = header_values
                        .entry(header_name.to_ascii_lowercase().into())
                        .or_insert_with(|| Value::Array(Arc::new(Vec::new())));
                    if let Value::Array(values) = values {
                        Arc::make_mut(values).push(Value::Str(Arc::new(header_value.clone())));
                    }
                    headers_dict.insert(header_name.into(), Value::Str(Arc::new(header_value)));
                }
                req_fields.insert("headers".into(), Value::Dict(Arc::new(headers_dict)));
                req_fields.insert("header_values".into(), Value::Dict(Arc::new(header_values)));

                let req_obj = Value::Dict(Arc::new(req_fields));

                let Some(permit) = http_request_utils::try_acquire_routed_http_permit(
                    &in_flight,
                    maximum_in_flight,
                ) else {
                    let _ = request.respond(
                        Response::from_string("Service Unavailable")
                            .with_status_code(503)
                            .with_header(
                                tiny_http::Header::from_bytes(
                                    b"Retry-After".as_slice(),
                                    b"1".as_slice(),
                                )
                                .expect("static Retry-After header is valid"),
                            ),
                    );
                    continue;
                };
                let handler = handler.clone();
                let capability_policy = self.capability_policy.clone();
                let output = self.output.clone();
                std::thread::spawn(move || {
                    let _permit = permit;
                    let mut worker = Interpreter::with_capability_policy(capability_policy);
                    worker.output = output;
                    let result = worker.call_user_function(&handler, &[req_obj]);
                    match result {
                        Value::HttpResponse { status, body, headers } => {
                            let mut response = Response::from_data(body).with_status_code(status);
                            for (key, value) in headers {
                                if let Ok(header) =
                                    tiny_http::Header::from_bytes(key.as_bytes(), value.as_bytes())
                                {
                                    response = response.with_header(header);
                                }
                            }
                            let _ = request.respond(response);
                        }
                        Value::HttpStreamingResponse { status, headers, stream, callback } => {
                            worker.respond_incremental_http(
                                request, status, headers, stream, callback,
                            );
                        }
                        Value::Null => {
                            let _ =
                                request.respond(Response::from_string("OK").with_status_code(200));
                        }
                        _ => {
                            let _ = request.respond(
                                Response::from_string("Internal Server Error")
                                    .with_status_code(500),
                            );
                        }
                    }
                });
                continue;
            }

            let _ = request.respond(Response::from_string("Not Found").with_status_code(404));
        }

        if !http_request_utils::wait_for_routed_http_handlers(in_flight.as_ref()) {
            return Value::Error("HTTP server shutdown grace period expired".to_string());
        }

        Value::Int(0)
    }
    /// Calls a native built-in function
    fn call_native_function(&mut self, name: &str, args: &[Expr]) -> Value {
        // Evaluate every argument in order even when an earlier one fails.
        // Small calls can borrow a fixed buffer for the duration of dispatch.
        let pair;
        let single;
        let many;
        let arg_values: &[Value] = match args {
            [] => &[],
            [a] => {
                single = [self.eval_expr(a)];
                &single
            }
            [a, b] => {
                pair = [self.eval_expr(a), self.eval_expr(b)];
                &pair
            }
            _ => {
                many = args.iter().map(|arg| self.eval_expr(arg)).collect::<Vec<_>>();
                &many
            }
        };
        if let Some(error) = arg_values.iter().find(|value| Self::is_error_value(value)) {
            return error.clone();
        }

        // Delegate to the implementation that works with Values
        self.call_native_function_impl(name, arg_values)
    }

    /// Implementation of native function calling with pre-evaluated Value arguments
    /// This is used both by call_native_function (after evaluating Expr args)
    /// and by the VM (which already has Value args)
    pub fn call_native_function_impl(&mut self, name: &str, arg_values: &[Value]) -> Value {
        self.env.flush_indexed_publication();
        // Delegate to the native_functions module dispatcher
        native_functions::call_native_function(self, name, arg_values)
    }

    /// Helper method to check if two values are equal (for Set operations)
    fn values_equal(a: &Value, b: &Value) -> bool {
        Value::equals(a, b)
    }

    fn undefined_variable(name: &str) -> Value {
        Value::Error(format!("Undefined variable: {}", name))
    }

    fn is_error_value(value: &Value) -> bool {
        matches!(value, Value::Error(_) | Value::ErrorObject { .. })
    }

    fn set_return_if_error(&mut self, value: &Value) -> bool {
        if Self::is_error_value(value) {
            self.return_value = Some(value.clone());
            true
        } else {
            false
        }
    }

    fn value_type_name(value: &Value) -> &'static str {
        match value {
            Value::Int(_) => "int",
            Value::Float(_) => "float",
            Value::Bool(_) => "bool",
            Value::Str(_) => "string",
            Value::Secret(_) => "secret",
            Value::Array(_) => "array",
            value if value.dictionary_len().is_some() => "dict",
            Value::Struct { .. } => "struct",
            Value::Function(..) => "function",
            Value::NativeFunction(_) => "native_function",
            Value::Null => "null",
            Value::Error(_) | Value::ErrorObject { .. } => "error",
            _ => "value",
        }
    }

    fn invalid_binary_operation(op: &str, left: &Value, right: &Value) -> Value {
        Value::Error(format!(
            "Invalid binary operation: {} {} {}",
            Self::value_type_name(left),
            op,
            Self::value_type_name(right)
        ))
    }

    fn invalid_unary_operation(op: &str, value: &Value) -> Value {
        Value::Error(format!("Invalid unary operation: {} {}", op, Self::value_type_name(value)))
    }

    fn index_value(object: &Value, index: &Value) -> Value {
        if object.dictionary_len().is_some() {
            return match index {
                Value::Str(key) => object.dictionary_get(key).unwrap_or_else(|| {
                    Value::Error(format!("Missing map key: {:?}", key.as_ref()))
                }),
                Value::Int(index) => dictionary_publication::with_integer_key(*index, |key| {
                    object
                        .dictionary_get(key)
                        .unwrap_or_else(|| Value::Error(format!("Missing map key: {index}")))
                }),
                _ => Value::Error("Invalid index operation".into()),
            };
        }
        match (object, index) {
            (Value::Array(arr), Value::Int(i)) => {
                let idx = if *i < 0 { (arr.len() as i64) + *i } else { *i };
                if idx < 0 {
                    Value::Error(format!("Index out of bounds: {}", i))
                } else {
                    arr.get(idx as usize)
                        .cloned()
                        .unwrap_or_else(|| Value::Error(format!("Index out of bounds: {}", i)))
                }
            }
            (Value::Array(arr), Value::Float(i)) => {
                if !i.is_finite() {
                    return Value::Error("Invalid index operation".to_string());
                }
                let idx = *i as i64;
                let resolved = if idx < 0 { (arr.len() as i64) + idx } else { idx };
                if resolved < 0 {
                    Value::Error(format!("Index out of bounds: {}", i))
                } else {
                    arr.get(resolved as usize)
                        .cloned()
                        .unwrap_or_else(|| Value::Error(format!("Index out of bounds: {}", i)))
                }
            }
            (Value::Str(s), Value::Int(i)) => string_access::char_at(s, *i)
                .map(|c| Value::Str(Arc::new(c.to_string())))
                .unwrap_or_else(|| Value::Error(format!("Index out of bounds: {}", i))),
            (Value::Str(s), Value::Float(i)) => {
                if !i.is_finite() {
                    return Value::Error("Invalid index operation".to_string());
                }
                string_access::char_at(s, *i as i64)
                    .map(|c| Value::Str(Arc::new(c.to_string())))
                    .unwrap_or_else(|| Value::Error(format!("Index out of bounds: {}", i)))
            }
            (Value::Bytes(bytes), Value::Int(i)) => {
                let idx = if *i < 0 { (bytes.len() as i64) + *i } else { *i };
                if idx < 0 {
                    Value::Error(format!("Index out of bounds: {}", i))
                } else {
                    bytes
                        .get(idx as usize)
                        .copied()
                        .map(|byte| Value::Int(byte as i64))
                        .unwrap_or_else(|| Value::Error(format!("Index out of bounds: {}", i)))
                }
            }
            (Value::Bytes(bytes), Value::Float(i)) => {
                if !i.is_finite() {
                    return Value::Error("Invalid index operation".to_string());
                }
                let idx = *i as i64;
                let resolved = if idx < 0 { (bytes.len() as i64) + idx } else { idx };
                if resolved < 0 {
                    Value::Error(format!("Index out of bounds: {}", i))
                } else {
                    bytes
                        .get(resolved as usize)
                        .copied()
                        .map(|byte| Value::Int(byte as i64))
                        .unwrap_or_else(|| Value::Error(format!("Index out of bounds: {}", i)))
                }
            }
            (Value::Dict(map), Value::Str(key)) => map
                .get(key.as_str())
                .cloned()
                .unwrap_or_else(|| Value::Error(format!("Missing map key: {:?}", key.as_ref()))),
            (Value::Dict(map), Value::Int(key)) => map
                .get(key.to_string().as_str())
                .cloned()
                .unwrap_or_else(|| Value::Error(format!("Missing map key: {}", key))),
            _ => Value::Error("Invalid index operation".to_string()),
        }
    }

    fn assign_index(&mut self, object: &Expr, index: &Expr, value: &Value) -> Value {
        let index_value = self.eval_expr(index);
        if Self::is_error_value(&index_value) {
            return index_value;
        }

        let container_name = match object {
            Expr::Identifier(name) => name.as_str(),
            _ => return Value::Error("Complex index assignment not yet supported".to_string()),
        };

        // Index evaluation has completed. A visible pending dictionary already
        // proves the target's type and writable binding; rejecting its key does
        // not require materializing the pending updates.
        if self.env.pending_dictionary_visible(container_name)
            && !matches!(index_value, Value::Int(_) | Value::Str(_))
        {
            return Value::Error("Invalid index assignment: unsupported map key type".into());
        }

        let allow_multi_key =
            self.environment_activations.last().is_some_and(|frame| frame.allow_multi_key());
        if self.env.try_defer_index_write_with_policy(
            container_name,
            &index_value,
            value,
            allow_multi_key,
            self.environment_activations.last().map_or(0, |frame| frame.insertion_bound),
            self.environment_activations.last().is_some_and(|frame| frame.allow_boxed_array()),
            self.environment_activations.last().map_or(0, |frame| frame.array_batch_capacity()),
        ) {
            return Value::Null;
        }

        let mut assignment_error: Option<String> = None;
        let index_clone = index_value.clone();
        let value_clone = value.clone();

        let mutate_result =
            self.env.mutate_checked_runtime(container_name, |container| match container {
                Value::Bytes(bytes) => {
                    assignment_error =
                        assignment::write_byte(bytes, &index_clone, &value_clone).err();
                }
                Value::Array(arr) => {
                    let idx = match &index_clone {
                        Value::Int(i) => *i,
                        _ => {
                            assignment_error = Some(
                                "Invalid index assignment: unsupported array index type"
                                    .to_string(),
                            );
                            return;
                        }
                    };

                    let arr_mut = Arc::make_mut(arr);
                    let resolved = if idx < 0 { (arr_mut.len() as i64) + idx } else { idx };
                    if resolved < 0 || resolved as usize >= arr_mut.len() {
                        assignment_error = Some(format!("Index out of bounds: {}", idx));
                        return;
                    }

                    arr_mut[resolved as usize] = value_clone.clone();
                }
                other
                    if other.dictionary_len().is_some()
                        && !matches!(index_clone, Value::Int(_) | Value::Str(_)) =>
                {
                    assignment_error =
                        Some("Invalid index assignment: unsupported map key type".into());
                }
                Value::Dict(dict) => {
                    let key = Self::stringify_value(&index_clone);
                    Arc::make_mut(dict).insert(key.into(), value_clone.clone());
                }
                other if other.dictionary_len().is_some() => {
                    let mut dict: DictMap = Value::map_entries(other)
                        .expect("dictionary entries")
                        .into_iter()
                        .map(|(key, value)| (Arc::from(key), value))
                        .collect();
                    dict.insert(Self::stringify_value(&index_clone).into(), value_clone.clone());
                    *other = Value::Dict(Arc::new(dict));
                }
                _ => {
                    assignment_error = Some("Invalid index assignment".to_string());
                }
            });

        if let Err(error) = mutate_result {
            return Value::Error(error);
        }

        if let Some(error) = assignment_error {
            return Value::Error(error);
        }

        Value::Null
    }

    fn assign_evaluated(&mut self, target: &Expr, val: &Value) -> Value {
        match target {
            Expr::IndexAccess { object, .. } | Expr::FieldAccess { object, .. }
                if !matches!(&**object, Expr::Identifier(_)) =>
            {
                self.assign_path(target, val.clone())
            }
            Expr::Identifier(name) => match self.env.assign_checked(name.clone(), val.clone()) {
                Ok(()) => Value::Null,
                Err(error) => Value::Error(error),
            },
            Expr::IndexAccess { object, index } => {
                self.assign_index(object.as_ref(), index.as_ref(), val)
            }
            Expr::FieldAccess { object, field } => self.assign_member(object.as_ref(), field, val),
            _ => Value::Error("Invalid assignment target".to_string()),
        }
    }

    fn try_append_assignment(&mut self, target: &Expr, rhs: &Expr) -> Option<Value> {
        let Expr::Call { function, args } = rhs else { return None };
        let Expr::Identifier(function) = function.as_ref() else { return None };
        if args.len() != 2 {
            return None;
        }
        let (name, expressions) = assignment::split_target(target).ok()?;
        // Interpreter calls resolve the callable before evaluating arguments.
        let Some(Value::NativeFunction(native)) = self.env.get(function) else { return None };
        if !matches!(native.as_str(), "push" | "append" | "concat") {
            return None;
        }
        let values: Vec<Value> = args.iter().map(|arg| self.eval_expr(arg)).collect();
        if let Some(error) = values.iter().find(|v| Self::is_error_value(v)) {
            return Some(error.clone());
        }
        if native == "concat"
            && (!matches!((&values[0], &values[1]), (Value::Bytes(_), Value::Bytes(_)))
                || (matches!(expressions.as_slice(), [assignment::AccessExpr::Field(_)])
                    && !matches!(self.env.get(name), Some(Value::Struct { .. }))))
        {
            let value = self.call_native_function_impl(&native, &values);
            return Some(if Self::is_error_value(&value) {
                value
            } else {
                self.assign_evaluated(target, &value)
            });
        }
        if !expressions.is_empty() {
            if !matches!(values.first(), Some(Value::Array(_))) && native != "concat" {
                return Some(self.call_native_function_impl(&native, &values));
            }
            let mut path = Vec::new();
            for access in expressions {
                path.push(match access {
                    assignment::AccessExpr::Field(field) => assignment::Access::Field(field.into()),
                    assignment::AccessExpr::Index(index) => {
                        let value = self.eval_expr(index);
                        if Self::is_error_value(&value) {
                            return Some(value);
                        }
                        assignment::Access::Index(value)
                    }
                });
            }
            let mut values = values.into_iter();
            let original = values.next().unwrap();
            let item = values.next().unwrap();
            let mut error = None;
            let result = self.env.mutate_checked_runtime(name, |root| {
                error = if native == "concat" {
                    assignment::concat_bytes_path(root, &path, original, item, None).err()
                } else {
                    assignment::append_path(root, &path, original, item, None).err()
                };
            });
            return Some(match result.err().or(error) {
                Some(error) => Value::Error(error),
                None => Value::Null,
            });
        }
        let target = name;
        let mut values = values.into_iter();
        let mut original = values.next();
        let mut item = values.next();
        let mut appended = false;
        // No callbacks run while borrowing the destination. A callback that
        // reassigned it during argument evaluation forces ordinary call semantics.
        let _ = self.env.mutate_checked_runtime(target, |root| {
            appended = if native == "concat" {
                assignment::concat_bytes_rebinding(root, &mut original, item.as_ref().unwrap())
            } else {
                assignment::append_rebinding(root, &mut original, &mut item)
            };
        });
        if appended {
            return Some(Value::Null);
        }
        let value = self.call_native_function_impl(&native, &[original.unwrap(), item.unwrap()]);
        if Self::is_error_value(&value) {
            return Some(value);
        }
        Some(match self.env.assign_checked(target.to_string(), value) {
            Ok(()) => Value::Null,
            Err(error) => Value::Error(error),
        })
    }

    fn try_string_append_assignment(&mut self, target: &Expr, rhs: &Expr) -> Option<Value> {
        let Expr::Identifier(name) = target else { return None };
        let Expr::BinaryOp { left, op, right } = rhs else { return None };
        if op != "+" || !matches!(left.as_ref(), Expr::Identifier(source) if source == name) {
            return None;
        }
        if matches!(right.as_ref(), Expr::Int(_) | Expr::Float(_) | Expr::Bool(_) | Expr::None) {
            return None;
        }
        if !matches!(self.env.get(name), Some(Value::Str(_))) {
            return None;
        }
        let original = self.eval_expr(left);
        if Self::is_error_value(&original) {
            return Some(original);
        }
        let suffix = self.eval_expr(right);
        if Self::is_error_value(&suffix) {
            return Some(suffix);
        }
        let mut original = Some(original);
        let mut appended = false;
        let _ = self.env.mutate_checked_runtime(name, |root| {
            appended = assignment::concat_string_rebinding(root, &mut original, &suffix);
        });
        if appended {
            return Some(Value::Null);
        }
        let result = self.binary_op_value(original.as_ref().unwrap(), op, &suffix);
        Some(if Self::is_error_value(&result) {
            result
        } else {
            self.assign_evaluated(target, &result)
        })
    }

    fn try_owned_call_assignment(&mut self, target: &Expr, rhs: &Expr) -> Option<Value> {
        let Expr::Identifier(name) = target else { return None };
        let Expr::Call { function, args } = rhs else { return None };
        let Expr::Identifier(function_name) = function.as_ref() else { return None };
        if !matches!(args.first(), Some(Expr::Identifier(source)) if source == name) {
            return None;
        }
        let scope = self.ownership_scope?;
        if self.ownership_catches != 0 {
            return None;
        }
        // Function lookup precedes argument evaluation in the interpreter.
        let callable = self.env.get(function_name)?;
        if !matches!(callable, Value::Function(..)) {
            return None;
        }
        self.call_stack.push(function_name.clone());
        let values: Vec<Value> = args.iter().map(|arg| self.eval_expr(arg)).collect();
        self.call_stack.pop();
        if let Some(error) = values.iter().find(|value| Self::is_error_value(value)) {
            return Some(error.clone());
        }
        self.env.release_rebound_local(name, scope, &values[0]);
        let result = self.call_user_function_owned_named(&callable, values, Some(function_name));
        if Self::is_error_value(&result) {
            return Some(result);
        }
        Some(match self.env.assign_checked(name.clone(), result) {
            Ok(()) => Value::Null,
            Err(error) => Value::Error(error),
        })
    }

    fn try_nested_publication_read(&self, object: &Expr, index: &Expr) -> Option<Value> {
        use nested_publication::RowKey;
        let root = match object {
            Expr::FieldAccess { object, .. } | Expr::IndexAccess { object, .. } => object,
            _ => return None,
        };
        let mut root = root.as_ref();
        while let Expr::FieldAccess { object, .. } | Expr::IndexAccess { object, .. } = root {
            root = object;
        }
        let Expr::Identifier(name) = root else { return None };
        if !self.env.pending_nested_visible(name) {
            return None;
        }
        // Only lookup/literal indices (including checked integer negation)
        // can bypass the ordinary root snapshot.
        // Calls and other expressions retain their original evaluation order.
        if let Expr::String(key) = index {
            return self.read_nested_at(object, name, RowKey::String(key));
        }
        let index = match index {
            Expr::Int(index) => *index,
            Expr::Identifier(index) if index == name => return None,
            Expr::Identifier(index) => match self.env.get(index) {
                Some(Value::Int(index)) => index,
                Some(Value::Str(key)) => {
                    return self.read_nested_at(object, name, RowKey::String(&key))
                }
                _ => return None,
            },
            Expr::UnaryOp { op, operand } if op == "-" => {
                let value = match operand.as_ref() {
                    Expr::Int(value) => *value,
                    // The pending root is a collection, never an integer.
                    // Looking it up here would materialize an extra snapshot
                    // before the ordinary unary evaluator handles that value.
                    Expr::Identifier(index_name) if index_name == name => return None,
                    Expr::Identifier(index_name) => match self.env.get(index_name) {
                        Some(Value::Int(value)) => value,
                        _ => return None,
                    },
                    _ => return None,
                };
                // Overflow and non-integer/operator cases must retain the
                // ordinary evaluator's diagnostics and evaluation order.
                value.checked_neg()?
            }
            _ => return None,
        };
        self.read_nested_at(object, name, RowKey::Integer(index))
    }

    fn pure_nested_selector<'a>(
        &'a self,
        expr: &'a Expr,
        root: &str,
    ) -> Option<nested_publication::RowKey<'a>> {
        use nested_publication::RowKey;
        match expr {
            Expr::Int(value) => Some(RowKey::Integer(*value)),
            Expr::String(value) => Some(RowKey::String(value)),
            Expr::Identifier(name) if name != root => {
                match self.env.nested_spill_proof_value(name)? {
                    Value::Int(value) => Some(RowKey::Integer(*value)),
                    Value::Str(value) => Some(RowKey::String(value)),
                    _ => None,
                }
            }
            Expr::UnaryOp { op, operand } if op == "-" => {
                let RowKey::Integer(value) = self.pure_nested_selector(operand, root)? else {
                    return None;
                };
                Some(RowKey::Integer(value.checked_neg()?))
            }
            _ => None,
        }
    }

    fn read_nested_at(
        &self,
        object: &Expr,
        name: &str,
        leaf: nested_publication::RowKey<'_>,
    ) -> Option<Value> {
        use nested_publication::RowKey;
        let parent = match object {
            Expr::FieldAccess { object, .. } | Expr::IndexAccess { object, .. } => object.as_ref(),
            _ => return None,
        };
        if !matches!(parent, Expr::Identifier(_)) {
            return self.env.nested_publication_read_expression(name, object, leaf, |expr| {
                self.pure_nested_selector(expr, name)
            });
        }
        let read = |owner| match leaf {
            RowKey::Integer(index) => self.env.nested_publication_read(name, owner, index),
            RowKey::String(key) => self.env.nested_dictionary_publication_read(name, owner, key),
            RowKey::Field(_) => None,
        };
        match object {
            Expr::FieldAccess { field, .. } => read(RowKey::Field(field)),
            Expr::IndexAccess { index: key, .. } => match key.as_ref() {
                Expr::String(key) => read(RowKey::String(key)),
                Expr::Int(key) => read(RowKey::Integer(*key)),
                Expr::UnaryOp { op, operand } if op == "-" => {
                    let key = match operand.as_ref() {
                        Expr::Int(key) => *key,
                        Expr::Identifier(key) if key == name => return None,
                        Expr::Identifier(key) => match self.env.get(key) {
                            Some(Value::Int(key)) => key,
                            _ => return None,
                        },
                        _ => return None,
                    };
                    read(RowKey::Integer(key.checked_neg()?))
                }
                // A pending collection cannot be a scalar row selector.
                // Leave its materialization to the ordinary evaluator.
                Expr::Identifier(key) if key == name => None,
                Expr::Identifier(key) => match self.env.get(key) {
                    Some(Value::Str(key)) => read(RowKey::String(&key)),
                    Some(Value::Int(key)) => read(RowKey::Integer(key)),
                    _ => None,
                },
                _ => None,
            },
            _ => None,
        }
    }

    fn assign_path(&mut self, target: &Expr, mut value: Value) -> Value {
        use assignment::{split_target, Access, AccessExpr};
        let (name, expressions) = match split_target(target) {
            Ok(path) => path,
            Err(error) => return Value::Error(error),
        };
        let mut path = Vec::with_capacity(expressions.len());
        for expression in expressions {
            path.push(match expression {
                AccessExpr::Index(index) => {
                    let index = self.eval_expr(index);
                    if Self::is_error_value(&index) {
                        return index;
                    }
                    Access::Index(index)
                }
                AccessExpr::Field(field) => Access::Field(field.to_string()),
            });
        }
        let allow_spill = self
            .environment_activations
            .last()
            .map_or_else(Default::default, |frame| frame.nested_spill_hint);
        let path = match self.env.try_defer_nested_write_with_batching(
            name,
            path,
            &mut value,
            allow_spill,
        ) {
            Ok(()) => return Value::Null,
            Err(path) => path,
        };
        let mut error = None;
        let result = self.env.mutate_checked_runtime(name, |root| {
            error = assignment::update_in_place(root, &path, value).err();
        });
        match result.err().or(error) {
            Some(error) => Value::Error(error),
            None => Value::Null,
        }
    }

    fn assign_member(&mut self, object: &Expr, field: &str, value: &Value) -> Value {
        let field_name = field.to_string();
        let value_clone = value.clone();

        match object {
            Expr::Identifier(name) => {
                let mut assignment_error: Option<String> = None;
                let mutate_result = self.env.mutate_checked_runtime(name.as_str(), |obj_value| {
                    if let Value::Struct { name: _, fields } = obj_value {
                        Arc::make_mut(fields).insert(field_name.clone(), value_clone.clone());
                    } else {
                        assignment_error = Some("Cannot set field on non-struct value".to_string());
                    }
                });

                if let Err(error) = mutate_result {
                    return Value::Error(error);
                }

                if let Some(error) = assignment_error {
                    return Value::Error(error);
                }

                Value::Null
            }
            _ => Value::Error("Complex field assignment not yet supported".to_string()),
        }
    }

    fn unary_op_value(&self, op: &str, value: &Value) -> Value {
        match (op, value) {
            ("-", Value::Int(n)) => match n.checked_neg() {
                Some(result) => Value::Int(result),
                None => Value::Error(format!("Integer overflow: -({})", n)),
            },
            ("-", Value::Float(n)) => Value::Float(-n),
            ("!", Value::Bool(b)) => Value::Bool(!b),
            _ => Self::invalid_unary_operation(op, value),
        }
    }

    fn binary_op_value(&self, left: &Value, op: &str, right: &Value) -> Value {
        if op == "&&" {
            return Value::Bool(left.is_truthy() && right.is_truthy());
        }
        if op == "||" {
            return Value::Bool(left.is_truthy() || right.is_truthy());
        }
        if op == "==" {
            return Value::Bool(Value::equals(left, right));
        }
        if op == "!=" {
            return Value::Bool(!Value::equals(left, right));
        }
        if matches!(op, "<" | ">" | "<=" | ">=") {
            return match Value::compare_order(left, op, right) {
                Ok(result) => Value::Bool(result),
                Err(error) => Value::Error(error),
            };
        }

        match (left, right) {
            (Value::Int(a), Value::Int(b)) => match op {
                "+" | "-" | "*" | "/" | "%" => match Value::checked_int_arithmetic(*a, op, *b) {
                    Ok(result) => Value::Int(result),
                    Err(error) => Value::Error(error),
                },
                _ => Self::invalid_binary_operation(op, left, right),
            },
            (Value::Float(a), Value::Float(b)) => match op {
                "+" | "-" | "*" | "/" | "%" => match Value::checked_float_arithmetic(*a, op, *b) {
                    Ok(result) => Value::Float(result),
                    Err(error) => Value::Error(error),
                },
                _ => Self::invalid_binary_operation(op, left, right),
            },
            (Value::Int(a), Value::Float(b)) => {
                let a_float = *a as f64;
                match op {
                    "+" | "-" | "*" | "/" | "%" => {
                        match Value::checked_float_arithmetic(a_float, op, *b) {
                            Ok(result) => Value::Float(result),
                            Err(error) => Value::Error(error),
                        }
                    }
                    _ => Self::invalid_binary_operation(op, left, right),
                }
            }
            (Value::Float(a), Value::Int(b)) => {
                let b_float = *b as f64;
                match op {
                    "+" | "-" | "*" | "/" | "%" => {
                        match Value::checked_float_arithmetic(*a, op, b_float) {
                            Ok(result) => Value::Float(result),
                            Err(error) => Value::Error(error),
                        }
                    }
                    _ => Self::invalid_binary_operation(op, left, right),
                }
            }
            (Value::Str(a), Value::Str(b)) => match op {
                "+" => {
                    let mut result = a.clone();
                    let result_str = Arc::make_mut(&mut result);
                    result_str.push_str(b.as_ref());
                    Value::Str(result)
                }
                _ => Self::invalid_binary_operation(op, left, right),
            },
            _ => Self::invalid_binary_operation(op, left, right),
        }
    }

    fn validate_callable_arity(
        &self,
        arity: &CallableArity,
        received_args: usize,
    ) -> Option<Value> {
        arity.validate(received_args).err().map(Value::Error)
    }

    fn validate_function_arity(
        &self,
        name: &str,
        params: &[String],
        received_args: usize,
    ) -> Option<Value> {
        if received_args == params.len() {
            return None;
        }
        self.validate_callable_arity(&CallableArity::exact(name, params.to_vec()), received_args)
    }

    fn validate_struct_method_arity(
        &self,
        struct_name: &str,
        method_name: &str,
        params: &[String],
        received_args: usize,
    ) -> Option<Value> {
        let has_self = params.first().is_some_and(|name| name == "self");
        let external_params = &params[usize::from(has_self)..];
        if received_args == external_params.len() {
            return None;
        }
        let arity =
            CallableArity::exact(format!("{struct_name}.{method_name}"), external_params.to_vec());
        self.validate_callable_arity(&arity, received_args)
    }

    fn create_struct_generator_method(
        &self,
        receiver: Value,
        struct_name: &str,
        fields: &HashMap<String, Value>,
        method_name: &str,
        params: &[String],
        body: &LeakyFunctionBody,
        captured: &Option<Arc<Mutex<Environment>>>,
        args: &[Value],
    ) -> Value {
        if let Some(error) =
            self.validate_struct_method_arity(struct_name, method_name, params, args.len())
        {
            return error;
        }

        if params.first().is_some_and(|param| param == "self") {
            let mut bound_args = Vec::with_capacity(args.len() + 1);
            bound_args.push(receiver);
            bound_args.extend(args.iter().cloned());
            return self.create_generator(params, body, captured, &bound_args);
        }

        // Legacy methods without an explicit `self` parameter see receiver fields
        // as lexical bindings. Snapshot them into the owned continuation at method
        // invocation so later resumer scopes cannot affect generator behavior.
        let mut method_environment = captured.as_ref().map_or_else(
            || self.env.generator_environment(false),
            |environment| {
                environment
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .generator_environment(true)
            },
        );
        method_environment.push_scope();
        for (field_name, field_value) in fields {
            method_environment.define(field_name.clone(), field_value.clone());
        }
        let method_capture = Some(Arc::new(Mutex::new(method_environment)));
        self.create_generator(params, body, &method_capture, args)
    }

    pub(crate) fn native_callable_arity(name: &str) -> Option<CallableArity> {
        if let Some((_, params, _)) = native_functions::authoring::HELP.iter().find(|h| h.0 == name)
        {
            return Some(CallableArity::exact(
                name,
                params.split(',').map(str::to_owned).collect(),
            ));
        }
        if let Some((_, n)) = native_functions::web_data::BUILTINS
            .iter()
            .chain(native_functions::os_builtins::PLATFORM)
            .chain(native_functions::os_builtins::HOST)
            .chain(native_functions::os_builtins::FIND)
            .chain(native_functions::os_builtins::SEARCH)
            .find(|(key, _)| *key == name)
        {
            return Some(CallableArity::exact(name, (0..*n).map(|i| format!("arg{i}")).collect()));
        }
        let metadata = match name {
            "utf8_encode" | "utf8_decode" => CallableArity::exact(name, vec!["value".into()]),
            "sort_by" => CallableArity::exact(name, vec!["items".into(), "comparator".into()]),
            "regex_count" => CallableArity::exact(name, vec!["text".into(), "pattern".into()]),
            "regex_replace_with" => {
                CallableArity::exact(name, vec!["text".into(), "pattern".into(), "callback".into()])
            }
            "parse_csv_rows" => CallableArity::exact(name, vec!["text".into()]),
            "format_fixed" => CallableArity::exact(name, vec!["value".into(), "precision".into()]),
            "wrapping_add" | "wrapping_sub" | "wrapping_mul" => {
                CallableArity::exact(name, vec!["left".into(), "right".into()])
            }
            "__vm_for_iterable" => {
                CallableArity::exact("__vm_for_iterable", vec!["value".to_string()])
            }
            "dict" => CallableArity::exact("dict", vec![]),
            "error" => CallableArity::exact("error", vec!["message".to_string()]),
            "secret" => CallableArity::exact("secret", vec!["value".to_string()]),
            "reveal" => CallableArity::exact("reveal", vec!["secret".to_string()]),
            "is_secret" => CallableArity::exact("is_secret", vec!["value".to_string()]),
            "collect" => CallableArity::exact("collect", vec!["iterable".to_string()]),
            "len" => CallableArity::exact("len", vec!["value".to_string()]),
            "byte_length" => CallableArity::exact("byte_length", vec!["value".to_string()]),
            "bit_not" => CallableArity::exact("bit_not", vec!["value".to_string()]),
            "bit_and" | "bit_or" | "bit_xor" | "bit_shl" | "bit_shr" => {
                CallableArity::exact(name, vec!["left".to_string(), "right".to_string()])
            }
            "db_connect_postgres_tls" => CallableArity::exact(
                "db_connect_postgres_tls",
                vec!["connection_string".to_string(), "ca_pem".to_string()],
            ),
            "db_pool_postgres_tls" => CallableArity::exact(
                "db_pool_postgres_tls",
                vec!["connection_string".to_string(), "ca_pem".to_string(), "options".to_string()],
            ),
            "secure_random_token" => {
                CallableArity::exact("secure_random_token", vec!["byte_length".to_string()])
            }
            "pdf_render_html" => CallableArity::exact(
                "pdf_render_html",
                vec!["html".into(), "options".into(), "assets".into()],
            ),
            "pdf_render_html_to_file" => CallableArity::exact(
                "pdf_render_html_to_file",
                vec!["html".into(), "options".into(), "assets".into(), "destination".into()],
            ),
            "format_date_tz" => CallableArity::exact(
                "format_date_tz",
                vec!["timestamp".into(), "format".into(), "timezone".into()],
            ),
            "parse_datetime" => CallableArity::exact("parse_datetime", vec!["value".to_string()]),
            "to_upper" | "upper" => CallableArity::exact(name, vec!["value".to_string()]),
            "to_lower" | "lower" => CallableArity::exact(name, vec!["value".to_string()]),
            "capitalize" => CallableArity::exact("capitalize", vec!["value".to_string()]),
            "trim" => CallableArity::exact("trim", vec!["value".to_string()]),
            "trim_start" => CallableArity::exact("trim_start", vec!["value".to_string()]),
            "trim_end" => CallableArity::exact("trim_end", vec!["value".to_string()]),
            "pad_left" | "pad_start" => CallableArity::exact(
                "pad_left",
                vec!["value".to_string(), "width".to_string(), "pad_char".to_string()],
            ),
            "pad_right" | "pad_end" => CallableArity::exact(
                "pad_right",
                vec!["value".to_string(), "width".to_string(), "pad_char".to_string()],
            ),
            "split" => {
                CallableArity::exact("split", vec!["value".to_string(), "delimiter".to_string()])
            }
            "join" => {
                CallableArity::exact("join", vec!["values".to_string(), "separator".to_string()])
            }
            "concat" => {
                CallableArity::exact("concat", vec!["left".to_string(), "right".to_string()])
            }
            "contains" => {
                CallableArity::exact("contains", vec!["value".to_string(), "needle".to_string()])
            }
            "starts_with" => {
                CallableArity::exact("starts_with", vec!["value".to_string(), "prefix".to_string()])
            }
            "ends_with" => {
                CallableArity::exact("ends_with", vec!["value".to_string(), "suffix".to_string()])
            }
            "index_of" => {
                CallableArity::exact("index_of", vec!["value".to_string(), "needle".to_string()])
            }
            "bytes_is_ascii" => CallableArity::exact("bytes_is_ascii", vec!["value".to_string()]),
            "replace" => CallableArity::exact(
                "replace",
                vec!["value".to_string(), "from".to_string(), "to".to_string()],
            ),
            "substring" => CallableArity::exact(
                "substring",
                vec!["value".to_string(), "start".to_string(), "end".to_string()],
            ),
            "repeat" => {
                CallableArity::exact("repeat", vec!["value".to_string(), "count".to_string()])
            }
            "read_stdin" => CallableArity::exact("read_stdin", vec!["max_bytes".to_string()]),
            "pipe_bytes" => {
                CallableArity::range("pipe_bytes", 1, 2, vec!["commands".into(), "options".into()])
            }
            "input" => CallableArity::range("input", 0, 1, vec!["prompt".to_string()]),
            "exit" => CallableArity::range("exit", 0, 1, vec!["code".to_string()]),
            "type" | "type_of" => CallableArity::exact("type", vec!["value".to_string()]),
            "is_truthy" => CallableArity::exact("is_truthy", vec!["value".to_string()]),
            "read_file_lossy" => CallableArity::exact("read_file_lossy", vec!["path".to_string()]),
            "list_dir_beneath" => CallableArity::exact(
                name,
                vec![
                    "root".into(),
                    "relative_directory".into(),
                    "after".into(),
                    "suffix".into(),
                    "limit".into(),
                    "max_entries".into(),
                ],
            ),
            "copy_file_beneath" => CallableArity::exact(
                name,
                vec![
                    "source_root".into(),
                    "source_path".into(),
                    "target_root".into(),
                    "target_path".into(),
                    "max_bytes".into(),
                ],
            ),
            "read_file_beneath"
            | "read_binary_file_beneath"
            | "read_binary_prefix_beneath"
            | "sha256_file_beneath"
            | "digest_file_beneath" => CallableArity::exact(
                name,
                vec!["root".to_string(), "relative_path".to_string(), "max_bytes".to_string()],
            ),
            "decode_base64_utf8" => {
                CallableArity::exact("decode_base64_utf8", vec!["text".to_string()])
            }
            "decode_charset" => CallableArity::exact(
                "decode_charset",
                vec![
                    "bytes_data".to_string(),
                    "charset".to_string(),
                    "max_output_bytes".to_string(),
                ],
            ),
            "ip_cidr_contains" => CallableArity::exact(
                "ip_cidr_contains",
                vec!["address".to_string(), "cidr".to_string()],
            ),
            "ip_classify" => CallableArity::exact("ip_classify", vec!["address".to_string()]),
            "gzip_compress" => {
                CallableArity::exact("gzip_compress", vec!["bytes_data".to_string()])
            }
            "gzip_decompress" => CallableArity::exact(
                "gzip_decompress",
                vec!["bytes_data".to_string(), "max_output_bytes".to_string()],
            ),
            "zip_single_file_read" => CallableArity::exact(
                "zip_single_file_read",
                vec!["bytes_data".to_string(), "max_output_bytes".to_string()],
            ),
            "tcp_bind_probe" => CallableArity::exact("tcp_bind_probe", vec!["address".to_string()]),
            "jsonl_query" => {
                CallableArity::exact("jsonl_query", vec!["path".to_string(), "options".to_string()])
            }
            "sync_directory_beneath" => CallableArity::exact(
                "sync_directory_beneath",
                vec!["root".into(), "relative_directory".into()],
            ),
            "write_file_atomic_beneath" => CallableArity::range(
                "write_file_atomic_beneath",
                3,
                4,
                vec![
                    "root".into(),
                    "relative_path".into(),
                    "content_or_bytes".into(),
                    "overwrite".into(),
                ],
            ),
            "write_file_atomic" => CallableArity::range(
                "write_file_atomic",
                2,
                3,
                vec!["path".to_string(), "content_or_bytes".to_string(), "overwrite".to_string()],
            ),
            "list_dir_page" => CallableArity::exact(
                "list_dir_page",
                vec!["path".into(), "after".into(), "limit".into(), "suffix".into()],
            ),
            "publish_file_noreplace" => CallableArity::exact(
                "publish_file_noreplace",
                vec!["source_path".to_string(), "destination_path".to_string()],
            ),
            "Promise.all" => CallableArity::range(
                "Promise.all",
                1,
                2,
                vec!["promises".to_string(), "concurrency".to_string()],
            ),
            "promise_all" | "await_all" => CallableArity::range(
                "Promise.all",
                1,
                2,
                vec!["promises".to_string(), "concurrency".to_string()],
            ),
            "promise_wait" => CallableArity::exact("promise_wait", vec!["promise".to_string()]),
            "parallel_map" | "par_map" => CallableArity::range(
                name,
                2,
                3,
                vec!["items".to_string(), "mapper".to_string(), "concurrency".to_string()],
            ),
            "par_each" => CallableArity::range(
                "par_each",
                2,
                3,
                vec!["items".to_string(), "mapper".to_string(), "concurrency".to_string()],
            ),
            "http_stream_collect" => {
                CallableArity::exact(name, vec!["response".into(), "callback".into()])
            }
            "http_request" => CallableArity::range(
                "http_request",
                1,
                3,
                vec![
                    "request_or_url".to_string(),
                    "options".to_string(),
                    "on_stream_event".to_string(),
                ],
            ),
            "ai_request_hash" => CallableArity::exact(
                "ai_request_hash",
                vec!["prompt_or_messages".to_string(), "options".to_string()],
            ),
            "ai_chat" => CallableArity::exact(
                "ai_chat",
                vec!["prompt_or_messages".to_string(), "options".to_string()],
            ),
            "ai_stream_chat" => CallableArity::range(
                "ai_stream_chat",
                2,
                3,
                vec![
                    "prompt_or_messages".to_string(),
                    "options".to_string(),
                    "on_chunk".to_string(),
                ],
            ),
            "ai_embedding" => CallableArity::exact(
                "ai_embedding",
                vec!["input".to_string(), "options".to_string()],
            ),
            "ai_tool_loop" => CallableArity::exact(
                "ai_tool_loop",
                vec!["prompt_or_messages".to_string(), "options".to_string()],
            ),
            "vec_dot" | "vec_dot_int" | "vec_cosine" => {
                CallableArity::exact(name, vec!["a".to_string(), "b".to_string()])
            }
            "vec_norm" | "vec_normalize" => CallableArity::exact(name, vec!["a".to_string()]),
            "vec_top_k" => CallableArity::exact(
                "vec_top_k",
                vec!["query".to_string(), "matrix".to_string(), "k".to_string()],
            ),
            "ai_count_tokens" => CallableArity::range(
                "ai_count_tokens",
                1,
                2,
                vec!["text_or_messages".to_string(), "options".to_string()],
            ),
            "ai_fit_context" => CallableArity::range(
                "ai_fit_context",
                2,
                3,
                vec!["messages".to_string(), "max_tokens".to_string(), "options".to_string()],
            ),
            "ai_text" => CallableArity::exact("ai_text", vec!["content".to_string()]),
            "ai_image_url" => CallableArity::range(
                "ai_image_url",
                1,
                2,
                vec!["url".to_string(), "detail".to_string()],
            ),
            "ai_message" => CallableArity::exact(
                "ai_message",
                vec!["role".to_string(), "content_or_blocks".to_string()],
            ),
            "json_schema_validate" => CallableArity::exact(
                "json_schema_validate",
                vec!["value".to_string(), "schema".to_string()],
            ),
            "parse_xml_bounded" => CallableArity::exact(
                "parse_xml_bounded",
                vec!["xml".to_string(), "options".to_string()],
            ),
            "print" | "eprint" | "debug" | "array" => CallableArity::variadic(name, 0, vec![]),
            "hmac_sha256" => CallableArity::exact(
                "hmac_sha256",
                vec!["secret".to_string(), "message".to_string()],
            ),
            "hmac_sha256_verify" => CallableArity::exact(
                "hmac_sha256_verify",
                vec!["secret".to_string(), "message".to_string(), "expected_hex".to_string()],
            ),
            "sha256_file" => CallableArity::exact("sha256_file", vec!["path".to_string()]),
            "sha256_file_range" => CallableArity::exact(
                "sha256_file_range",
                vec!["path".to_string(), "offset".to_string(), "count".to_string()],
            ),
            "decode_file_range_info" => CallableArity::exact(
                "decode_file_range_info",
                vec![
                    "path".to_string(),
                    "offset".to_string(),
                    "count".to_string(),
                    "encoding".to_string(),
                    "max_output_bytes".to_string(),
                    "prefix_bytes".to_string(),
                ],
            ),
            "decode_text_file_range_info" => CallableArity::exact(
                "decode_text_file_range_info",
                vec![
                    "path".to_string(),
                    "offset".to_string(),
                    "count".to_string(),
                    "transfer_encoding".to_string(),
                    "charset".to_string(),
                    "max_output_bytes".to_string(),
                    "prefix_bytes".to_string(),
                ],
            ),
            "sha256_canonical_text_file_range" => CallableArity::exact(
                "sha256_canonical_text_file_range",
                vec![
                    "path".to_string(),
                    "offset".to_string(),
                    "count".to_string(),
                    "mode".to_string(),
                ],
            ),
            "rsa_public_key_info" => {
                CallableArity::exact("rsa_public_key_info", vec!["key".to_string()])
            }
            "path_is_symlink" => CallableArity::exact("path_is_symlink", vec!["path".to_string()]),
            "io_set_permissions" => CallableArity::exact(
                "io_set_permissions",
                vec!["path".to_string(), "mode".to_string()],
            ),
            "io_write_private_file" => CallableArity::exact(
                "io_write_private_file",
                vec!["path".to_string(), "content".to_string(), "mode".to_string()],
            ),
            "io_private_spool_open" => CallableArity::exact(
                "io_private_spool_open",
                vec!["path".to_string(), "max_bytes".to_string(), "mode".to_string()],
            ),
            "io_private_spool_write" => CallableArity::exact(
                "io_private_spool_write",
                vec!["spool".to_string(), "content".to_string()],
            ),
            "io_private_spool_write_file_range" => CallableArity::exact(
                "io_private_spool_write_file_range",
                vec![
                    "spool".to_string(),
                    "path".to_string(),
                    "offset".to_string(),
                    "count".to_string(),
                    "mode".to_string(),
                ],
            ),
            "io_private_spool_finish" => {
                CallableArity::exact("io_private_spool_finish", vec!["spool".to_string()])
            }
            "io_private_spool_abort" => {
                CallableArity::exact("io_private_spool_abort", vec!["spool".to_string()])
            }
            "http_download_file" => CallableArity::exact(
                "http_download_file",
                vec!["url".to_string(), "output_path".to_string(), "options".to_string()],
            ),
            "http_upload_file" => CallableArity::exact(
                "http_upload_file",
                vec!["url".to_string(), "input_path".to_string(), "options".to_string()],
            ),
            "tcp_send_file_range" | "tls_send_file_range" => CallableArity::exact(
                name,
                vec![
                    "stream".to_string(),
                    "path".to_string(),
                    "offset".to_string(),
                    "count".to_string(),
                ],
            ),
            "aes_encrypt_file_stream" => CallableArity::exact(
                "aes_encrypt_file_stream",
                vec![
                    "input_path".to_string(),
                    "output_path".to_string(),
                    "key".to_string(),
                    "chunk_size".to_string(),
                ],
            ),
            "aes_decrypt_file_stream" => CallableArity::exact(
                "aes_decrypt_file_stream",
                vec!["input_path".to_string(), "output_path".to_string(), "key".to_string()],
            ),
            _ => return None,
        };

        Some(metadata)
    }

    /// Binds a pattern to a value, defining variables as needed
    fn bind_pattern(
        &mut self,
        pattern: &crate::ast::Pattern,
        value: Value,
        binding: BindingKind,
    ) -> Result<(), String> {
        use crate::ast::Pattern;

        match pattern {
            Pattern::Identifier(name) => {
                self.env.define_with_kind_checked(name.clone(), value, binding)?;
            }
            Pattern::Ignore => {
                // Do nothing - value is discarded
            }
            Pattern::Array { elements, rest } => {
                // Extract array elements
                if let Value::Array(arr) = value {
                    let mut i = 0;
                    let arr_len = arr.len();

                    // Bind each pattern element
                    for pattern_elem in elements {
                        if i < arr_len {
                            self.bind_pattern(pattern_elem, arr[i].clone(), binding)?;
                            i += 1;
                        } else {
                            // Not enough elements - bind to null
                            self.bind_pattern(pattern_elem, Value::Null, binding)?;
                        }
                    }

                    // Bind rest elements if present
                    if let Some(rest_name) = rest {
                        let rest_values: Vec<Value> =
                            if i < arr_len { arr[i..].to_vec() } else { vec![] };
                        self.env.define_with_kind_checked(
                            rest_name.clone(),
                            Value::Array(Arc::new(rest_values)),
                            binding,
                        )?;
                    }
                } else {
                    // Not an array - bind all patterns to null
                    for pattern_elem in elements {
                        self.bind_pattern(pattern_elem, Value::Null, binding)?;
                    }
                    if let Some(rest_name) = rest {
                        self.env.define_with_kind_checked(
                            rest_name.clone(),
                            Value::Array(Arc::new(vec![])),
                            binding,
                        )?;
                    }
                }
            }
            Pattern::Dict { keys, rest } => {
                for key in keys {
                    let item = value.dictionary_get(key).unwrap_or(Value::Null);
                    self.env.define_with_kind_checked(key.clone(), item, binding)?;
                }
                if let Some(rest_name) = rest {
                    let rest_dict = Value::map_entries(&value)
                        .unwrap_or_default()
                        .into_iter()
                        .filter(|(key, _)| !keys.contains(key))
                        .map(|(key, value)| (Arc::from(key), value))
                        .collect();
                    self.env.define_with_kind_checked(
                        rest_name.clone(),
                        Value::Dict(Arc::new(rest_dict)),
                        binding,
                    )?;
                }
            }
        }

        Ok(())
    }

    // A fresh module loader owns this AST. Move the declaration bodies into
    // the same hoisted bindings as eval_stmts, retaining statement positions
    // so adjacent-statement optimizations see the original boundaries.
    pub(crate) fn eval_owned_module(&mut self, mut program: Vec<Stmt>) {
        if self.env.scopes.len() != 1
            || self.task_cancellation.is_some()
            || self.function_depth != 0
        {
            return self.eval_stmts(&program);
        }
        for stmt in &mut program {
            let inner = match stmt {
                Stmt::Export { stmt } => stmt.as_mut(),
                other => other,
            };
            if let Stmt::FuncDef { name, params, body, is_generator, is_async, .. } = inner {
                if *is_generator || *is_async {
                    self.eval_stmt(inner);
                    if self.return_value.is_some() || self.control_flow != ControlFlow::None {
                        break;
                    }
                } else {
                    let function = Value::Function(
                        std::mem::take(params),
                        LeakyFunctionBody::named(name, std::mem::take(body)),
                        None,
                    );
                    self.env.define(name.clone(), function);
                }
            }
        }
        self.eval_statements(&program, true);
    }

    /// Evaluates a list of statements sequentially, stopping on return/error
    pub fn eval_stmts(&mut self, stmts: &[Stmt]) {
        self.eval_statements(stmts, false);
    }

    fn eval_statements(&mut self, stmts: &[Stmt], already_hoisted: bool) {
        let entry = std::mem::take(&mut self.ownership_entry);
        let initial_alias = if entry { assignment::initial_parameter_alias(stmts) } else { None };

        if self.function_depth == 0 {
            self.error_call_stack.clear();
        }
        if self.task_is_cancelled() {
            self.return_value = Some(Value::Error("Task was cancelled".to_owned()));
            return;
        }
        let is_hoistable = |stmt: &Stmt| match stmt {
            Stmt::FuncDef { .. } => true,
            Stmt::Export { stmt } => matches!(stmt.as_ref(), Stmt::FuncDef { .. }),
            _ => false,
        };

        // Only hoist at module scope. Nested-scope hoisting captures lexical state
        // too early (before local bindings exist) and breaks closure behavior.
        let should_hoist = self.env.scopes.len() == 1;

        if should_hoist && !already_hoisted {
            for stmt in stmts {
                if is_hoistable(stmt) {
                    self.eval_stmt(stmt);
                    if self.return_value.is_some() || self.control_flow != ControlFlow::None {
                        break;
                    }
                }
            }
        }

        let mut skip_next = false;
        for (index, stmt) in stmts.iter().enumerate() {
            if skip_next {
                skip_next = false;
                continue;
            }
            if should_hoist && is_hoistable(stmt) {
                continue;
            }
            let mut handled = false;
            if index == 0 {
                if let Some(source) = initial_alias {
                    if let Stmt::Let { pattern, mutable, .. } = stmt {
                        if let Some(scope) = self.env.scopes.last_mut() {
                            if let Some(value) = scope.get_mut(source) {
                                let value = std::mem::replace(value, Value::Null);
                                let kind = if *mutable {
                                    BindingKind::Mutable
                                } else {
                                    BindingKind::LetImmutable
                                };
                                if let Err(error) = self.bind_pattern(pattern, value, kind) {
                                    self.return_value = Some(Value::Error(error));
                                }
                                handled = true;
                            }
                        }
                    }
                }
            }

            if let Some((root, pair_name, Expr::Identifier(function), args, mutable)) =
                assignment::pop_rebind_pair(stmt, stmts.get(index + 1))
            {
                if !handled
                    && !self.env.scopes.last().is_some_and(|scope| scope.contains_key(pair_name))
                {
                    if let Some(Value::NativeFunction(native)) = self.env.get(function) {
                        if (native == "pop" && args.len() == 1)
                            || (native == "remove" && args.len() == 2)
                        {
                            let mut values: Vec<Value> =
                                args.iter().map(|arg| self.eval_expr(arg)).collect();
                            if let Some(error) = values.iter().find(|v| Self::is_error_value(v)) {
                                self.return_value = Some(error.clone());
                            } else {
                                let key = if values.len() == 2 { values.pop() } else { None };
                                let mut original = values.pop();
                                let (_, expressions) = assignment::split_target(&args[0])
                                    .expect("matched collection target");
                                let path: Vec<_> = expressions
                                    .into_iter()
                                    .map(|access| match access {
                                        assignment::AccessExpr::Field(field) => {
                                            assignment::Access::Field(field.into())
                                        }
                                        assignment::AccessExpr::Index(index) => {
                                            assignment::Access::Index(self.eval_expr(index))
                                        }
                                    })
                                    .collect();
                                let mut pair = None;
                                let _ = self.env.mutate_checked_runtime(root, |value| {
                                    pair = assignment::collection_rebinding_path(
                                        value,
                                        &path,
                                        &mut original,
                                        key.as_ref(),
                                    );
                                });
                                skip_next = pair.is_some();
                                let pair = pair.unwrap_or_else(|| {
                                    let mut values = vec![original.unwrap()];
                                    if let Some(key) = key {
                                        values.push(key);
                                    }
                                    self.call_native_function_impl(&native, &values)
                                });
                                if Self::is_error_value(&pair) {
                                    self.return_value = Some(pair);
                                } else {
                                    let kind = if mutable {
                                        BindingKind::Mutable
                                    } else {
                                        BindingKind::LetImmutable
                                    };
                                    if let Err(error) = self.env.define_with_kind_checked(
                                        pair_name.into(),
                                        pair,
                                        kind,
                                    ) {
                                        self.return_value = Some(Value::Error(error));
                                    }
                                }
                            }
                            handled = true;
                        }
                    }
                }
            }
            if !handled {
                self.eval_stmt(stmt);
            }
            if self.return_value.is_some() || self.control_flow != ControlFlow::None {
                break;
            }
        }
    }

    fn eval_scoped_stmts(&mut self, stmts: &[Stmt]) {
        self.env.push_scope();
        self.eval_stmts(stmts);
        self.env.pop_scope();
    }

    /// Public wrapper for evaluating a single statement (for REPL use)
    /// Returns an error if execution fails
    pub fn eval_stmt_repl(&mut self, stmt: &Stmt) -> Result<(), Box<KujoError>> {
        self.eval_stmt(stmt);

        match self.return_value.take() {
            Some(Value::Error(message) | Value::ErrorObject { message, .. }) => Err(Box::new(
                KujoError::runtime_error(message, crate::errors::SourceLocation::unknown())
                    .with_call_stack(self.call_stack.clone()),
            )),
            _ => Ok(()),
        }
    }

    /// Public wrapper for evaluating an expression (for REPL use)
    /// Returns the evaluated value or an error
    pub fn eval_expr_repl(&mut self, expr: &Expr) -> Result<Value, Box<KujoError>> {
        let value = self.eval_expr(expr);

        // An expression may also have set the interpreter's pending error.
        let pending = self.return_value.take().filter(Self::is_error_value);
        match pending.unwrap_or(value) {
            Value::Error(msg) => Err(Box::new(
                KujoError::runtime_error(msg, crate::errors::SourceLocation::unknown())
                    .with_call_stack(self.call_stack.clone()),
            )),
            Value::ErrorObject { message, .. } => Err(Box::new(
                KujoError::runtime_error(message, crate::errors::SourceLocation::unknown())
                    .with_call_stack(self.call_stack.clone()),
            )),
            value => Ok(value),
        }
    }

    /// Helper to write output to either the output buffer or stdout
    fn write_output(&self, msg: &str) {
        if let Some(out) = &self.output {
            let mut buffer = out.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            let _ = writeln!(buffer, "{}", msg); // already includes newline
        } else {
            println!("{}", msg);
        }
    }

    /// Evaluates a single statement
    fn eval_stmt(&mut self, stmt: &Stmt) {
        if !matches!(
            stmt,
            Stmt::Assign { .. }
                | Stmt::Let { .. }
                | Stmt::Const { .. }
                | Stmt::Return(_)
                | Stmt::If { .. }
                | Stmt::While { .. }
                | Stmt::Loop { .. }
                | Stmt::Block(_)
                | Stmt::ExprStmt(_)
                | Stmt::Break
                | Stmt::Continue
        ) {
            self.env.flush_indexed_publication();
        }
        if self.task_is_cancelled() {
            self.return_value = Some(Value::Error("Task was cancelled".to_owned()));
            return;
        }
        match stmt {
            Stmt::If { condition, then_branch, else_branch } => {
                let cond_val = self.eval_expr(condition);
                if self.set_return_if_error(&cond_val) {
                    return;
                }
                if cond_val.is_truthy() {
                    self.eval_scoped_stmts(then_branch);
                } else if let Some(else_branch) = else_branch {
                    self.eval_scoped_stmts(else_branch);
                }
            }
            Stmt::Block(stmts) => {
                // Create new scope for block
                // Push new scope
                self.env.push_scope();

                self.eval_stmts(stmts);

                // Restore parent environment
                self.env.pop_scope();
            }
            Stmt::Let { pattern, value, mutable, type_annotation: _ } => {
                let val = self.eval_expr(value);
                self.set_return_if_error(&val);
                let binding =
                    if *mutable { BindingKind::Mutable } else { BindingKind::LetImmutable };
                if let Err(error) = self.bind_pattern(pattern, val, binding) {
                    self.return_value = Some(Value::Error(error));
                    return;
                }
            }
            Stmt::Const { name, value, type_annotation: _ } => {
                let val = self.eval_expr(value);
                self.set_return_if_error(&val);
                if let Err(error) =
                    self.env.define_with_kind_checked(name.clone(), val, BindingKind::Const)
                {
                    self.return_value = Some(Value::Error(error));
                    return;
                }
            }
            Stmt::Assign { target, value } => {
                if let Some(result) = self.try_owned_call_assignment(target, value) {
                    self.set_return_if_error(&result);
                    return;
                }

                if let Some(result) = self.try_append_assignment(target, value) {
                    self.set_return_if_error(&result);
                    return;
                }
                if let Some(result) = self.try_string_append_assignment(target, value) {
                    self.set_return_if_error(&result);
                    return;
                }
                let val = self.eval_expr(value);
                if self.set_return_if_error(&val) {
                    return;
                }

                let assignment_result = self.assign_evaluated(target, &val);

                if self.set_return_if_error(&assignment_result) {
                    return;
                }

                // If expression evaluation resulted in an error, propagate it
                self.set_return_if_error(&val);
            }
            Stmt::FuncDef {
                name,
                params,
                param_types: _,
                return_type: _,
                body,
                is_generator,
                is_async,
            } => {
                if *is_async && *is_generator {
                    self.return_value =
                        Some(Value::Error("Async generators are not supported".to_owned()));
                    return;
                }
                // Named functions defined in nested scopes should capture lexical state
                // so interpreter behavior matches compiler/VM closure semantics.
                let captured_env = if self.env.scopes.len() > 1 {
                    Some(Arc::new(Mutex::new(if *is_generator {
                        self.env.generator_environment(true)
                    } else {
                        self.env.capture_for_callable(params, body, Some(name))
                    })))
                } else {
                    None
                };

                // If it's a generator, create a generator value instead
                if *is_generator {
                    let gen = Value::GeneratorDef(
                        params.clone(),
                        LeakyFunctionBody::named(name, body.clone()),
                        captured_env,
                    );
                    self.env.define(name.clone(), gen);
                } else if *is_async {
                    // Async functions are marked with a flag
                    // When called, they return a Promise and execute in background
                    let func = Value::AsyncFunction(
                        params.clone(),
                        LeakyFunctionBody::named(name, body.clone()),
                        captured_env,
                    );
                    self.env.define(name.clone(), func);
                } else {
                    let func = Value::Function(
                        params.clone(),
                        LeakyFunctionBody::named(name, body.clone()),
                        captured_env,
                    );
                    self.env.define(name.clone(), func);
                }
            }
            Stmt::EnumDef { name, variants } => {
                for variant in variants {
                    let tag = format!("{}::{}", name, variant);
                    // Store constructor function in env
                    let func = Value::Function(
                        vec!["$0".to_string()],
                        LeakyFunctionBody::new(vec![Stmt::Return(Some(Expr::Tag(
                            tag.clone(),
                            vec![Expr::Identifier("$0".to_string())],
                        )))]),
                        None, // Enum constructors don't need closure
                    );
                    self.env.define(tag.clone(), func);
                }
            }
            Stmt::Import { module, symbols } => {
                // Load the module
                match symbols {
                    None => {
                        // Import entire module: import math
                        // Load all exports into the current namespace
                        match self.module_loader.get_all_exports(module) {
                            Ok(exports) => {
                                let binding = crate::vm::VM::module_binding_name(module);
                                let namespace = (!exports.contains_key(&binding)).then(|| {
                                    crate::vm::VM::module_namespace_value(module, &exports)
                                });
                                for (name, value) in exports {
                                    self.env.define(name, value);
                                }
                                if let Some(namespace) = namespace {
                                    self.env.define(binding, namespace);
                                }
                            }
                            Err(err) => {
                                self.return_value = Some(Value::Error(err.message));
                                return;
                            }
                        }
                    }
                    Some(symbol_list) => {
                        if let [name] = symbol_list.as_slice() {
                            match self.module_loader.get_symbol(module, name) {
                                Ok(value) => self.env.define(name.clone(), value),
                                Err(err) => self.return_value = Some(Value::Error(err.message)),
                            }
                        } else if !symbol_list.is_empty() {
                            let names: Vec<_> = symbol_list.iter().map(String::as_str).collect();
                            match self.module_loader.get_symbols(module, &names) {
                                Ok(values) => {
                                    for (name, value) in symbol_list.iter().zip(values) {
                                        self.env.define(name.clone(), value);
                                    }
                                }
                                Err(err) => self.return_value = Some(Value::Error(err.message)),
                            }
                        }
                    }
                }
            }
            Stmt::Export { stmt } => {
                // Export is metadata for module system - execute the inner statement
                self.eval_stmt(stmt);
            }
            Stmt::Match { value, cases, default } => {
                let val = self.eval_expr(value);
                if self.set_return_if_error(&val) {
                    return;
                }

                // Clone cases and default to avoid borrow issues during evaluation
                let cases_clone = cases.clone();
                let default_clone = default.clone();

                // Handle Result and Option types specially by extracting data first
                let (is_result_or_option, short_tag, full_tag, extracted_value) = match &val {
                    Value::Result { is_ok, value } => {
                        let tag = if *is_ok { "Ok" } else { "Err" };
                        (true, tag.to_string(), format!("Result::{}", tag), Some((**value).clone()))
                    }
                    Value::Option { is_some, value } => {
                        let tag = if *is_some { "Some" } else { "None" };
                        let val = if *is_some { Some((**value).clone()) } else { None };
                        (true, tag.to_string(), format!("Option::{}", tag), val)
                    }
                    _ => (false, String::new(), String::new(), None),
                };

                if is_result_or_option {
                    // Match against Result or Option
                    for (pattern, body) in cases_clone.iter() {
                        if let Some(open_paren) = pattern.find('(') {
                            let (enum_tag, param_var) = pattern.split_at(open_paren);
                            let param_var = param_var.trim_matches(&['(', ')'][..]);
                            let enum_tag = enum_tag.trim();
                            if short_tag == enum_tag || full_tag == enum_tag {
                                if let Some(val) = extracted_value {
                                    self.env.define(param_var.to_string(), val);
                                }
                                self.eval_stmts(body);
                                return;
                            }
                        } else {
                            let pattern = pattern.as_str().trim();
                            if pattern == short_tag || pattern == full_tag {
                                self.eval_stmts(body);
                                return;
                            }
                        }
                    }

                    if let Some(default_body) = default_clone {
                        self.eval_stmts(&default_body);
                    }
                    return;
                }

                // Handle other value types (existing code)
                let empty_map = HashMap::new();
                let (tag, fields): (String, &HashMap<String, Value>) = match &val {
                    Value::Tagged { tag, fields } => (tag.clone(), fields),
                    Value::Enum(e) => (e.clone(), &empty_map),
                    Value::Str(s) => (s.as_ref().clone(), &empty_map),
                    Value::Float(n) => (n.to_string(), &empty_map),
                    _ => {
                        if let Some(default_body) = default_clone {
                            self.eval_stmts(&default_body);
                        }
                        return;
                    }
                };

                for (pattern, body) in &cases_clone {
                    if let Some(open_paren) = pattern.find('(') {
                        let (enum_tag, param_var) = pattern.split_at(open_paren);
                        let param_var = param_var.trim_matches(&['(', ')'][..]);
                        if tag == enum_tag.trim() {
                            for i in 0.. {
                                let key = format!("${}", i);
                                if let Some(val) = fields.get(&key) {
                                    let param_name = if i == 0 {
                                        param_var.to_string()
                                    } else {
                                        format!("{}_{}", param_var, i)
                                    };
                                    self.env.define(param_name, val.clone());
                                } else {
                                    break;
                                }
                            }

                            self.eval_stmts(body);
                            return;
                        }
                    } else if pattern.as_str() == tag {
                        self.eval_stmts(body);
                        return;
                    }
                }

                if let Some(default_body) = default_clone {
                    self.eval_stmts(&default_body);
                }
            }
            Stmt::Loop { condition, body } => {
                self.with_loop_context(|interp| {
                    loop {
                        if let Some(condition) = condition.as_ref() {
                            let condition_value = interp.eval_expr(condition);
                            if interp.set_return_if_error(&condition_value) {
                                return;
                            }
                            if !condition_value.is_truthy() {
                                break;
                            }
                        }

                        interp.eval_scoped_stmts(body);

                        // Handle control flow
                        if interp.control_flow == ControlFlow::Break {
                            interp.control_flow = ControlFlow::None;
                            break;
                        } else if interp.control_flow == ControlFlow::Continue {
                            interp.control_flow = ControlFlow::None;
                            continue;
                        }

                        if interp.return_value.is_some() {
                            break;
                        }
                    }
                });
            }
            Stmt::For { var, iterable, body } => {
                self.with_loop_context(|interp| {
                    let mut iterable_value = interp.eval_expr(iterable);
                    if interp.set_return_if_error(&iterable_value) {
                        return;
                    }

                    // If we got a GeneratorDef, call it to get a Generator instance
                    // This handles cases like: for x in generator_func() { ... }
                    if let Value::GeneratorDef(..) = &iterable_value {
                        iterable_value = interp.call_user_function(&iterable_value, &[]);
                    }

                    // Check if this is a generator and handle it separately (needs to be mut)
                    if matches!(&iterable_value, Value::Generator { .. }) {
                        let mut gen_value = iterable_value;
                        loop {
                            let next_option = interp.generator_next(&mut gen_value);
                            match next_option {
                                Value::Option { is_some: true, value } => {
                                    // Got a value from generator
                                    interp.env.push_scope();
                                    interp.env.define(var.clone(), *value);

                                    interp.eval_stmts(body);

                                    interp.env.pop_scope();

                                    // Handle control flow
                                    if interp.control_flow == ControlFlow::Break {
                                        interp.control_flow = ControlFlow::None;
                                        break;
                                    } else if interp.control_flow == ControlFlow::Continue {
                                        interp.control_flow = ControlFlow::None;
                                        continue;
                                    }

                                    if interp.return_value.is_some() {
                                        break;
                                    }
                                }
                                Value::Option { is_some: false, .. } => {
                                    // Generator exhausted
                                    break;
                                }
                                error @ (Value::Error(_) | Value::ErrorObject { .. }) => {
                                    interp.return_value = Some(error);
                                    break;
                                }
                                _ => {
                                    eprintln!("Unexpected value from generator iteration");
                                    break;
                                }
                            }
                        }
                        return;
                    }

                    match &iterable_value {
                        Value::Int(n) => {
                            // Numeric range: for i in 5 { ... } iterates 0..5
                            for i in 0..*n {
                                // Create new scope for loop iteration
                                // Push new scope
                                interp.env.push_scope();
                                interp.env.define(var.clone(), Value::Int(i));

                                interp.eval_stmts(body);

                                // Restore parent environment
                                interp.env.pop_scope();

                                // Handle control flow
                                if interp.control_flow == ControlFlow::Break {
                                    interp.control_flow = ControlFlow::None;
                                    break;
                                } else if interp.control_flow == ControlFlow::Continue {
                                    interp.control_flow = ControlFlow::None;
                                    continue;
                                }

                                if interp.return_value.is_some() {
                                    break;
                                }
                            }
                        }
                        Value::Float(n) => {
                            // Numeric range: for i in 5.0 { ... } iterates 0..5
                            for i in 0..*n as i64 {
                                // Create new scope for loop iteration
                                // Push new scope
                                interp.env.push_scope();
                                interp.env.define(var.clone(), Value::Int(i));

                                interp.eval_stmts(body);

                                // Restore parent environment
                                interp.env.pop_scope();

                                // Handle control flow
                                if interp.control_flow == ControlFlow::Break {
                                    interp.control_flow = ControlFlow::None;
                                    break;
                                } else if interp.control_flow == ControlFlow::Continue {
                                    interp.control_flow = ControlFlow::None;
                                    continue;
                                }

                                if interp.return_value.is_some() {
                                    break;
                                }
                            }
                        }
                        Value::Bytes(bytes) => {
                            // The retained Arc is the loop's snapshot. Writes to
                            // another binding detach without copying on reads.
                            for byte in bytes.iter() {
                                interp.env.push_scope();
                                interp.env.define(var.clone(), Value::Int(i64::from(*byte)));
                                interp.eval_stmts(body);
                                interp.env.pop_scope();
                                if interp.control_flow == ControlFlow::Break {
                                    interp.control_flow = ControlFlow::None;
                                    break;
                                } else if interp.control_flow == ControlFlow::Continue {
                                    interp.control_flow = ControlFlow::None;
                                    continue;
                                }
                                if interp.return_value.is_some() {
                                    break;
                                }
                            }
                        }
                        Value::Array(arr) => {
                            if interp.indexed_product_sum(body, Some((var, arr)), None).is_some() {
                                return;
                            }
                            // Array iteration: for item in [1, 2, 3] { ... }
                            let arr_clone = arr.as_ref().clone();
                            for item in arr_clone {
                                // Create new scope for loop iteration
                                // Push new scope
                                interp.env.push_scope();
                                interp.env.define(var.clone(), item);

                                interp.eval_stmts(body);

                                // Restore parent environment
                                interp.env.pop_scope();

                                // Handle control flow
                                if interp.control_flow == ControlFlow::Break {
                                    interp.control_flow = ControlFlow::None;
                                    break;
                                } else if interp.control_flow == ControlFlow::Continue {
                                    interp.control_flow = ControlFlow::None;
                                    continue;
                                }

                                if interp.return_value.is_some() {
                                    break;
                                }
                            }
                        }
                        dict if dict.dictionary_len().is_some() => {
                            // Dictionary iteration: for key in {"a": 1, "b": 2} { ... }
                            // Iterate over keys
                            let keys = dict.dictionary_keys().expect("dictionary keys");
                            for key in keys {
                                // Create new scope for loop iteration
                                // Push new scope
                                interp.env.push_scope();
                                interp.env.define(var.clone(), Value::Str(Arc::new(key)));

                                interp.eval_stmts(body);

                                // Restore parent environment
                                interp.env.pop_scope();

                                // Handle control flow
                                if interp.control_flow == ControlFlow::Break {
                                    interp.control_flow = ControlFlow::None;
                                    break;
                                } else if interp.control_flow == ControlFlow::Continue {
                                    interp.control_flow = ControlFlow::None;
                                    continue;
                                }

                                if interp.return_value.is_some() {
                                    break;
                                }
                            }
                        }
                        Value::Str(s) => {
                            // String iteration: for char in "hello" { ... }
                            let chars: Vec<char> = s.chars().collect();
                            for ch in chars {
                                // Create new scope for loop iteration
                                // Push new scope
                                interp.env.push_scope();
                                interp
                                    .env
                                    .define(var.clone(), Value::Str(Arc::new(ch.to_string())));

                                interp.eval_stmts(body);

                                // Restore parent environment
                                interp.env.pop_scope();

                                // Handle control flow
                                if interp.control_flow == ControlFlow::Break {
                                    interp.control_flow = ControlFlow::None;
                                    break;
                                } else if interp.control_flow == ControlFlow::Continue {
                                    interp.control_flow = ControlFlow::None;
                                    continue;
                                }

                                if interp.return_value.is_some() {
                                    break;
                                }
                            }
                        }
                        _ => {
                            eprintln!("Cannot iterate over non-iterable type");
                        }
                    }
                });
            }
            Stmt::While { condition, body } => {
                self.with_loop_context(|interp| {
                    if interp.indexed_product_sum(body, None, Some(condition)).is_some() {
                        return;
                    }
                    // While loop: execute body while condition is truthy
                    loop {
                        let cond_val = interp.eval_expr(condition);
                        if interp.set_return_if_error(&cond_val) {
                            return;
                        }
                        if !cond_val.is_truthy() {
                            break;
                        }

                        interp.eval_scoped_stmts(body);

                        // Handle control flow
                        if interp.control_flow == ControlFlow::Break {
                            interp.control_flow = ControlFlow::None;
                            break;
                        } else if interp.control_flow == ControlFlow::Continue {
                            interp.control_flow = ControlFlow::None;
                            continue;
                        }

                        if interp.return_value.is_some() {
                            break;
                        }
                    }
                });
            }
            Stmt::Break => {
                if self.loop_depth == 0 {
                    self.return_value =
                        Some(Value::Error("break can only be used inside a loop".to_string()));
                } else {
                    self.control_flow = ControlFlow::Break;
                }
            }
            Stmt::Continue => {
                if self.loop_depth == 0 {
                    self.return_value =
                        Some(Value::Error("continue can only be used inside a loop".to_string()));
                } else {
                    self.control_flow = ControlFlow::Continue;
                }
            }
            Stmt::Return(expr) => {
                let value = expr.as_ref().map(|e| self.eval_expr(e)).unwrap_or(Value::Null);
                if Self::is_error_value(&value) {
                    self.return_value = Some(value);
                } else {
                    self.return_value = Some(Value::Return(Box::new(value)));
                }
            }
            Stmt::TryExcept { try_block, except_var, except_block } => {
                // Save current environment and create child scope for try block
                // Push new scope
                self.env.push_scope();

                self.ownership_catches += 1;
                self.eval_stmts(try_block);
                self.ownership_catches -= 1;

                // Check if an error occurred (support both old Error and new ErrorObject)
                let error_occurred = matches!(
                    self.return_value,
                    Some(Value::Error(_)) | Some(Value::ErrorObject { .. })
                );

                if error_occurred {
                    let error_value = self.return_value.clone().unwrap();

                    // Pop try scope and create new scope for except block
                    self.env.pop_scope();
                    self.env.push_scope();

                    // Create error object with properties accessible via field access
                    match error_value {
                        Value::Error(msg) => {
                            // Legacy simple error - convert to struct-like object
                            let mut fields = HashMap::new();
                            fields.insert("message".to_string(), Value::Str(Arc::new(msg)));
                            fields.insert("stack".to_string(), Value::Array(Arc::new(Vec::new())));
                            fields.insert("line".to_string(), Value::Int(0));

                            self.env.define(
                                except_var.clone(),
                                Value::Struct { name: "Error".to_string(), fields: fields.into() },
                            );
                        }
                        Value::ErrorObject { message, stack, line, cause } => {
                            // New error object with full info
                            let mut fields = HashMap::new();
                            fields.insert("message".to_string(), Value::Str(Arc::new(message)));
                            fields.insert(
                                "stack".to_string(),
                                Value::Array(Arc::new(
                                    stack.iter().map(|s| Value::Str(Arc::new(s.clone()))).collect(),
                                )),
                            );
                            fields.insert("line".to_string(), Value::Int(line.unwrap_or(0) as i64));
                            if let Some(cause_val) = cause {
                                fields.insert("cause".to_string(), *cause_val);
                            }

                            self.env.define(
                                except_var.clone(),
                                Value::Struct { name: "Error".to_string(), fields: fields.into() },
                            );
                        }
                        _ => unreachable!(),
                    }

                    // Clear error and execute except block
                    self.error_call_stack.clear();
                    self.return_value = None;
                    self.eval_stmts(except_block);
                }

                // Restore parent environment
                self.env.pop_scope();
            }
            Stmt::ExprStmt(expr) => {
                match expr {
                    // built-in print
                    Expr::Tag(name, args) if name == "print" => {
                        let mut output = String::new();
                        for (index, arg) in args.iter().enumerate() {
                            let value = self.eval_expr(arg);
                            if self.set_return_if_error(&value) {
                                return;
                            }
                            if index != 0 {
                                output.push(' ');
                            }
                            Self::append_value_text(&mut output, &value);
                        }
                        self.write_output(&output);
                    }

                    // built-in throw
                    Expr::Tag(name, args) if name == "throw" => {
                        if let Some(arg) = args.first() {
                            let val = self.eval_expr(arg);
                            match val {
                                Value::Str(s) => {
                                    // Simple string error - create ErrorObject
                                    self.return_value = Some(Value::ErrorObject {
                                        message: s.as_ref().clone(),
                                        stack: self.call_stack.clone(),
                                        line: None,
                                        cause: None,
                                    });
                                }
                                Value::Struct { name, fields } => {
                                    // Custom error struct - wrap it in ErrorObject
                                    let message =
                                        if let Some(Value::Str(msg)) = fields.get("message") {
                                            msg.as_ref().clone()
                                        } else {
                                            format!("{} error", name)
                                        };

                                    let cause = fields.get("cause").cloned();

                                    self.return_value = Some(Value::ErrorObject {
                                        message,
                                        stack: self.call_stack.clone(),
                                        line: None,
                                        cause: cause.map(Box::new),
                                    });
                                }
                                Value::ErrorObject { .. } => {
                                    // Already an error object, propagate it
                                    self.return_value = Some(val);
                                }
                                _ => {
                                    self.return_value = Some(Value::ErrorObject {
                                        message: "error".to_string(),
                                        stack: self.call_stack.clone(),
                                        line: None,
                                        cause: None,
                                    });
                                }
                            }
                        }
                    }

                    // enum constructors or user functions (tags)
                    Expr::Tag(_, _) => {
                        let result = self.eval_expr(expr);
                        self.set_return_if_error(&result);
                    }

                    // everything else (including Call expressions and yield)
                    _ => {
                        let result = self.eval_expr(expr);
                        // Check if this is a yield (signaled by Return value)
                        if matches!(result, Value::Return(_)) {
                            self.return_value = Some(result);
                        } else {
                            self.set_return_if_error(&result);
                        }
                    }
                }
            }
            Stmt::Spawn { body } => {
                if self.module_loader.embedded_root.is_some() {
                    self.return_value =
                        Some(Value::Error("KUJO_CAPABILITY: embedded spawn disabled".into()));
                } else if let Err(error) = self.spawn_detached_body(body) {
                    self.return_value = Some(Value::Error(error));
                }
            }
            Stmt::Test { .. }
            | Stmt::TestSetup { .. }
            | Stmt::TestTeardown { .. }
            | Stmt::TestGroup { .. } => {
                // Test statements are collected and executed by the test runner
                // When running normally (not in test mode), they are no-ops
                // This allows test files to be syntax-checked without running tests
            }
            Stmt::StructDef { name, fields, methods } => {
                // Extract field names
                let field_names: Vec<String> =
                    fields.iter().map(|(name, _type)| name.clone()).collect();

                // Store methods
                let mut method_map = HashMap::new();
                for method_stmt in methods {
                    if let Stmt::FuncDef {
                        name: method_name,
                        params,
                        param_types: _,
                        return_type: _,
                        body,
                        is_generator,
                        is_async,
                    } = method_stmt
                    {
                        if *is_async && *is_generator {
                            self.return_value =
                                Some(Value::Error("Async generators are not supported".to_owned()));
                            return;
                        }

                        if *is_generator {
                            let qualified_name = format!("{}.{}", name, method_name);
                            let generator = Value::GeneratorDef(
                                params.clone(),
                                LeakyFunctionBody::named(&qualified_name, body.clone()),
                                Some(Arc::new(Mutex::new(self.env.generator_environment(true)))),
                            );
                            method_map.insert(method_name.clone(), generator);
                        } else {
                            let func = Value::Function(
                                params.clone(),
                                LeakyFunctionBody::new(body.clone()),
                                Some(Arc::new(Mutex::new(self.env.detached_snapshot()))),
                            );
                            method_map.insert(method_name.clone(), func);
                        }
                    }
                }

                // Store struct definition
                let struct_def =
                    Value::StructDef { name: name.clone(), field_names, methods: method_map };
                self.env.define(name.clone(), struct_def);
            }
        }
    }

    /// Evaluates an expression to produce a value
    fn eval_expr(&mut self, expr: &Expr) -> Value {
        // Unknown operations can expose values or enter user/native code. Keep
        // the journal confined to ordinary evaluation between boundaries.
        // Collection and struct literals only assemble their evaluated operands. Each
        // operand still applies its own publication boundary, including captured
        // value reads and calls; the literal itself must not disable admission
        // before a collection-valued assignment can record its write.
        if !matches!(
            expr,
            Expr::Identifier(_)
                | Expr::Int(_)
                | Expr::Float(_)
                | Expr::String(_)
                | Expr::Bool(_)
                | Expr::None
                | Expr::UnaryOp { .. }
                | Expr::BinaryOp { .. }
                | Expr::IndexAccess { .. }
                | Expr::ArrayLiteral(_)
                | Expr::DictLiteral(_)
                | Expr::StructInstance { .. }
        ) {
            if matches!(expr, Expr::FieldAccess { object, .. } if matches!(object.as_ref(), Expr::Identifier(_)))
            {
                self.env.flush_indexed_for_field_read();
            } else {
                self.env.flush_indexed_publication();
            }
        }
        if let Expr::Identifier(name) = expr {
            self.env.flush_indexed_name(name);
        }
        let result = match expr {
            Expr::Int(n) => Value::Int(*n),
            Expr::Float(n) => Value::Float(*n),
            Expr::String(s) => Value::Str(Arc::new(s.clone())),
            Expr::Bool(b) => Value::Bool(*b),
            Expr::InterpolatedString(parts) => {
                use crate::ast::InterpolatedStringPart;
                let mut result = String::new();
                for part in parts {
                    match part {
                        InterpolatedStringPart::Text(text) => {
                            result.push_str(text);
                        }
                        InterpolatedStringPart::Expr(expr) => {
                            let val = self.eval_expr(expr);
                            if Self::is_error_value(&val) {
                                return val;
                            }
                            Self::append_value_text(&mut result, &val);
                        }
                    }
                }
                Value::Str(Arc::new(result))
            }
            Expr::Identifier(name) => {
                if name == "null" {
                    Value::Null
                } else {
                    self.env.get(name).unwrap_or_else(|| Self::undefined_variable(name))
                }
            }
            Expr::Function {
                params,
                param_types: _,
                return_type: _,
                body,
                is_generator,
                is_async,
            } => {
                if *is_async && *is_generator {
                    return Value::Error("Async generators are not supported".to_owned());
                }
                // Anonymous function expression - return as a value with captured environment
                if *is_generator {
                    Value::GeneratorDef(
                        params.clone(),
                        LeakyFunctionBody::new(body.clone()),
                        Some(Arc::new(Mutex::new(self.env.generator_environment(true)))),
                    )
                } else if *is_async {
                    Value::AsyncFunction(
                        params.clone(),
                        LeakyFunctionBody::new(body.clone()),
                        Some(Arc::new(Mutex::new(
                            self.env.capture_for_callable(params, body, None),
                        ))),
                    )
                } else {
                    Value::Function(
                        params.clone(),
                        LeakyFunctionBody::new(body.clone()),
                        Some(Arc::new(Mutex::new(
                            self.env.capture_for_callable(params, body, None),
                        ))),
                    )
                }
            }
            Expr::UnaryOp { op, operand } => {
                let val = self.eval_expr(operand);
                if Self::is_error_value(&val) {
                    return val;
                }

                // Check if the operand is a struct with an unary operator method
                if let Some(method_name) = crate::ast::operator_methods::unary_op_method(op) {
                    if let Some(result) = self.try_call_unary_operator_method(&val, method_name) {
                        return result;
                    }
                }

                self.unary_op_value(op.as_str(), &val)
            }
            Expr::BinaryOp { left, op, right } => {
                // Handle special operators that need custom evaluation
                match op.as_str() {
                    "&&" => {
                        let l = self.eval_expr(left);
                        if Self::is_error_value(&l) {
                            return l;
                        }
                        if !l.is_truthy() {
                            return Value::Bool(false);
                        }

                        let r = self.eval_expr(right);
                        if Self::is_error_value(&r) {
                            return r;
                        }
                        return Value::Bool(r.is_truthy());
                    }
                    "||" => {
                        let l = self.eval_expr(left);
                        if Self::is_error_value(&l) {
                            return l;
                        }
                        if l.is_truthy() {
                            return Value::Bool(true);
                        }

                        let r = self.eval_expr(right);
                        if Self::is_error_value(&r) {
                            return r;
                        }
                        return Value::Bool(r.is_truthy());
                    }
                    // Null coalescing: return left if not null, otherwise right
                    "??" => {
                        let l = self.eval_expr(left);
                        if Self::is_error_value(&l) {
                            return l;
                        }
                        if matches!(l, Value::Null) {
                            return self.eval_expr(right);
                        }
                        return l;
                    }
                    // Optional chaining: return null if left is null, otherwise access field
                    "?." => {
                        let l = self.eval_expr(left);
                        if Self::is_error_value(&l) {
                            return l;
                        }
                        if matches!(l, Value::Null) {
                            return Value::Null;
                        }
                        // Right side is a String containing the field name
                        if let Expr::String(field_name) = right.as_ref() {
                            // Handle different value types
                            match l {
                                Value::Struct { name: _, fields } => {
                                    return fields.get(field_name).cloned().unwrap_or(Value::Null);
                                }
                                map if map.dictionary_len().is_some() => {
                                    return map.dictionary_get(field_name).unwrap_or(Value::Null);
                                }
                                _ => return Value::Null,
                            }
                        }
                        return Value::Null;
                    }
                    // Pipe operator: pass left value as first argument to right function
                    "|>" => {
                        let value = self.eval_expr(left);
                        if Self::is_error_value(&value) {
                            return value;
                        }
                        let func = self.eval_expr(right);
                        if Self::is_error_value(&func) {
                            return func;
                        }

                        // Call the function with the value as the first argument
                        if matches!(func, Value::Function(..)) {
                            return self.call_user_function(&func, &[value]);
                        } else if let Value::NativeFunction(ref name) = func {
                            // Handle built-in functions
                            // Create a simple expression for the value and call the native function
                            let arg_expr = match value {
                                Value::Int(n) => Expr::Int(n),
                                Value::Float(n) => Expr::Float(n),
                                Value::Str(s) => Expr::String(s.as_ref().clone()),
                                Value::Bool(b) => Expr::Bool(b),
                                _ => {
                                    return Value::Error(
                                        "Cannot pipe this value type to native function"
                                            .to_string(),
                                    )
                                }
                            };
                            return self.call_native_function(name, &[arg_expr]);
                        }

                        return Value::Error(
                            "Pipe operator requires a function on the right side".to_string(),
                        );
                    }
                    _ => {}
                }

                let l = self.eval_expr(left);
                if Self::is_error_value(&l) {
                    return l;
                }
                let r = self.eval_expr(right);
                if Self::is_error_value(&r) {
                    return r;
                }

                // Check if left operand is a struct with an operator method
                if let Some(method_name) = crate::ast::operator_methods::binary_op_method(op) {
                    if let Some(result) = self.try_call_operator_method(&l, method_name, &r) {
                        return result;
                    }
                }

                self.binary_op_value(&l, op.as_str(), &r)
            }
            Expr::Call { function, args } => {
                // Special handling for method calls: obj.method(args)
                if let Expr::FieldAccess { object, field } = function.as_ref() {
                    let obj_val = self.eval_expr(object);
                    if Self::is_error_value(&obj_val) {
                        return obj_val;
                    }

                    if let Value::Struct { name, fields } = &obj_val {
                        if name.starts_with("__module_namespace_") {
                            let Some(callable) = fields.get(field).cloned() else {
                                return Value::Error(format!("Module has no export '{field}'"));
                            };
                            let mut values = Vec::with_capacity(args.len() + 1);
                            if matches!(&callable, Value::Function(params, ..) | Value::AsyncFunction(params, ..) | Value::GeneratorDef(params, ..) if params.first().is_some_and(|name| name == "__module_receiver"))
                            {
                                values.push(obj_val.clone());
                            }
                            for argument in args {
                                let value = self.eval_expr(argument);
                                if Self::is_error_value(&value) {
                                    return value;
                                }
                                values.push(value);
                            }
                            return self.call_user_function(&callable, &values);
                        }
                    }

                    // Handle HttpServer methods

                    if let Value::HttpServer { host, port, routes, upload_routes } = &obj_val {
                        match field.as_str() {
                            "route" => {
                                // server.route(method, path, handler)
                                if args.len() == 3 {
                                    let method_val = self.eval_expr(&args[0]);
                                    let path_val = self.eval_expr(&args[1]);
                                    let handler_val = self.eval_expr(&args[2]);

                                    if let (
                                        Value::Str(method),
                                        Value::Str(path),
                                        Value::Function(_, _, _),
                                    ) = (&method_val, &path_val, &handler_val)
                                    {
                                        let mut new_routes = routes.clone();
                                        new_routes.push((
                                            method.as_ref().clone(),
                                            path.as_ref().clone(),
                                            handler_val,
                                        ));
                                        return Value::HttpServer {
                                            host: host.clone(),
                                            port: *port,
                                            routes: new_routes,
                                            upload_routes: upload_routes.clone(),
                                        };
                                    }
                                }
                                return Value::Error(
                                    "route() requires (method, path, handler_function)".to_string(),
                                );
                            }
                            "route_upload" => {
                                if args.len() == 6 {
                                    let method_val = self.eval_expr(&args[0]);
                                    let path_val = self.eval_expr(&args[1]);
                                    let directory_val = self.eval_expr(&args[2]);
                                    let maximum_val = self.eval_expr(&args[3]);
                                    let authorize_val = self.eval_expr(&args[4]);
                                    let handler_val = self.eval_expr(&args[5]);
                                    if let (
                                        Value::Str(method),
                                        Value::Str(path),
                                        Value::Str(directory),
                                        Value::Int(maximum),
                                        Value::Function(_, _, _),
                                        Value::Function(_, _, _),
                                    ) = (
                                        &method_val,
                                        &path_val,
                                        &directory_val,
                                        &maximum_val,
                                        &authorize_val,
                                        &handler_val,
                                    ) {
                                        if *maximum > 0
                                            && (*maximum as u64)
                                                <= runtime_limits::MAX_ROUTED_HTTP_UPLOAD_BYTES
                                        {
                                            let mut next = upload_routes.clone();
                                            next.push(crate::interpreter::HttpUploadRoute {
                                                method: method.as_ref().clone(),
                                                path: path.as_ref().clone(),
                                                spool_directory: directory.as_ref().clone(),
                                                max_body_bytes: *maximum as u64,
                                                authorize: authorize_val,
                                                handler: handler_val,
                                            });
                                            return Value::HttpServer {
                                                host: host.clone(),
                                                port: *port,
                                                routes: routes.clone(),
                                                upload_routes: next,
                                            };
                                        }
                                    }
                                }
                                return Value::Error(
                                    "route_upload() requires (method, path, spool_directory, max_body_bytes, authorize_function, handler_function) with max_body_bytes between 1 and 67108864".to_string(),
                                );
                            }
                            "listen" | "start" => {
                                if !args.is_empty() {
                                    return Value::Error(format!(
                                        "HttpServer.{} expects 0 arguments, got {}",
                                        field,
                                        args.len()
                                    ));
                                }
                                if let Err(error) = self.require_capability(
                                    NativeCapability::NetworkServer,
                                    "http_server.listen",
                                ) {
                                    return error;
                                }
                                // server.listen() / server.start() - start the HTTP server
                                return self.start_http_server(
                                    host,
                                    *port,
                                    routes.clone(),
                                    upload_routes.clone(),
                                );
                            }
                            _ => {}
                        }
                    }

                    #[cfg(feature = "runtime-image")]
                    if let Value::Image { .. } = &obj_val {
                        if field == "save" {
                            if let Err(error) =
                                self.require_capability(NativeCapability::FilesystemWrite, "save")
                            {
                                return error;
                            }
                        }
                        let arg_values: Vec<Value> =
                            args.iter().map(|arg| self.eval_expr(arg)).collect();
                        if let Some(result) =
                            Self::call_image_method_impl(&obj_val, field, &arg_values)
                        {
                            return result;
                        }
                    }

                    // Handle Channel methods
                    if let Value::Channel(chan) = &obj_val {
                        match field.as_str() {
                            "send" => {
                                // chan.send(value) - send value to channel
                                if args.len() != 1 {
                                    return Value::Error(format!(
                                        "Channel.send expects 1 arguments, got {}",
                                        args.len()
                                    ));
                                }

                                let value = self.eval_expr(&args[0]);
                                return self.channel_send(chan, value);
                            }
                            "receive" => {
                                if !args.is_empty() {
                                    return Value::Error(format!(
                                        "Channel.receive expects 0 arguments, got {}",
                                        args.len()
                                    ));
                                }
                                return self.channel_receive_blocking(chan);
                            }
                            _ => return Value::Error(format!("Channel has no method '{}'", field)),
                        }
                    }

                    if let Value::Struct { name, fields } = &obj_val {
                        if name == "ArgParser" {
                            let values: Vec<Value> =
                                args.iter().map(|arg| self.eval_expr(arg)).collect();
                            if let Some(error) =
                                values.iter().find(|value| Self::is_error_value(value))
                            {
                                return error.clone();
                            }
                            return Self::call_arg_parser_method(fields, field, &values);
                        }
                    }

                    if let Value::Struct { name, fields } = &obj_val {
                        // Look up the struct definition to find the method
                        if let Some(Value::StructDef { name: _, field_names: _, methods }) =
                            self.env.get(name)
                        {
                            if let Some(Value::Function(params, body, _captured_env)) =
                                methods.get(field)
                            {
                                let evaluated_args: Vec<Value> =
                                    args.iter().map(|arg| self.eval_expr(arg)).collect();
                                if let Some(error) =
                                    evaluated_args.iter().find(|value| Self::is_error_value(value))
                                {
                                    return error.clone();
                                }

                                if let Some(error) = self.validate_struct_method_arity(
                                    name,
                                    field,
                                    params,
                                    evaluated_args.len(),
                                ) {
                                    return error;
                                }

                                // Create new scope for method call
                                // Push new scope
                                self.env.push_scope();

                                // Check if method has 'self' as first parameter
                                let has_self_param =
                                    params.first().map(|p| p == "self").unwrap_or(false);

                                if has_self_param {
                                    // Bind self to the struct instance
                                    self.env.define("self".to_string(), obj_val.clone());

                                    // Bind remaining method parameters (skip first 'self' param)
                                    for (i, param) in params.iter().skip(1).enumerate() {
                                        if let Some(arg) = evaluated_args.get(i) {
                                            self.env.define(param.clone(), arg.clone());
                                        }
                                    }
                                } else {
                                    // Backward compatibility: bind fields directly into scope
                                    for (field_name, field_value) in fields.iter() {
                                        self.env.define(field_name.clone(), field_value.clone());
                                    }

                                    // Bind method parameters
                                    for (i, param) in params.iter().enumerate() {
                                        if let Some(arg) = evaluated_args.get(i) {
                                            self.env.define(param.clone(), arg.clone());
                                        }
                                    }
                                }

                                // Execute method body
                                if let Err(error) = self.with_function_context(
                                    &format!("{}.{}", name, field),
                                    |interp| interp.eval_stmts(&body.get()),
                                ) {
                                    self.env.pop_scope();
                                    return error;
                                }
                                let result = if let Some(Value::Return(val)) =
                                    self.return_value.clone()
                                {
                                    self.return_value = None; // Clear return value
                                    *val
                                } else if let Some(Value::Error(msg)) = self.return_value.clone() {
                                    // Propagate error - don't clear
                                    Value::Error(msg)
                                } else {
                                    // No explicit return - clear any lingering state
                                    self.return_value = None;
                                    Value::Null
                                };

                                // Restore parent environment
                                self.env.pop_scope();

                                return result;
                            }

                            if let Some(Value::GeneratorDef(params, body, captured)) =
                                methods.get(field)
                            {
                                let evaluated_args: Vec<Value> =
                                    args.iter().map(|arg| self.eval_expr(arg)).collect();
                                if let Some(error) =
                                    evaluated_args.iter().find(|value| Self::is_error_value(value))
                                {
                                    return error.clone();
                                }

                                return self.create_struct_generator_method(
                                    obj_val.clone(),
                                    name,
                                    fields,
                                    field,
                                    params,
                                    body,
                                    captured,
                                    &evaluated_args,
                                );
                            }
                        }
                    }
                }
                // Regular function call
                let func_val = self.eval_expr(function);
                if Self::is_error_value(&func_val) {
                    return func_val;
                }
                let callable_name = match function.as_ref() {
                    Expr::Identifier(name) => name.as_str(),
                    _ => "<anonymous function>",
                };
                let call_result = match func_val {
                    callback @ Value::BytecodeFunction { .. } => {
                        let mut values = Vec::with_capacity(args.len());
                        for arg in args {
                            let value = self.eval_expr(arg);
                            if Self::is_error_value(&value) {
                                return value;
                            }
                            values.push(value);
                        }
                        let result = self.call_user_function(&callback, &values);
                        if Self::is_error_value(&result) {
                            self.return_value = Some(result.clone());
                        }
                        result
                    }
                    Value::NativeFunction(name) => {
                        // Handle native function calls
                        let res = self.call_native_function(&name, args);
                        // Check if result is an error and set return_value to trigger try/except handling
                        match res {
                            Value::ErrorObject { .. } => {
                                self.return_value = Some(res.clone());
                                res
                            }
                            Value::Error(_) => {
                                self.return_value = Some(res.clone());
                                res
                            }
                            _ => res,
                        }
                    }
                    Value::Function(params, body, captured_env) => {
                        let body_ref = body.get();
                        // Push to call stack
                        self.call_stack.push(callable_name.to_owned());

                        // Evaluate call arguments in the caller scope before any environment switch.
                        let evaluated_args: Vec<Value> =
                            args.iter().map(|arg| self.eval_expr(arg)).collect();
                        if let Some(error) =
                            evaluated_args.iter().find(|value| Self::is_error_value(value))
                        {
                            self.call_stack.pop();
                            return error.clone();
                        }

                        if let Some(error) = self.validate_function_arity(callable_name, &params, evaluated_args.len()) {
                            self.call_stack.pop();
                            return error;
                        }

                        // Handle closure with captured environment
                        if let Some(closure_env_ref) = captured_env
                            .as_ref()
                            .filter(|_| !body_ref.can_skip_capture_setup(&params, &evaluated_args))
                        {
                            self.enter_captured_function_environment(
                                closure_env_ref,
                                &body_ref,
                                &params,
                                &evaluated_args,
                            );
                            self.env.push_scope();
                            if let Some(name) = &body.lexical_name {
                                self.env.define(
                                    name.clone(),
                                    Value::Function(
                                        params.clone(),
                                        body.clone(),
                                        Some(closure_env_ref.clone()),
                                    ),
                                );
                            }

                            for (param, arg) in params.iter().zip(evaluated_args) {
                                self.env.define(param.clone(), arg);
                            }

                            if let Err(error) = self
                                .with_function_context(callable_name, |interp| {
                                    interp.eval_stmts(&body_ref)
                                })
                            {
                                self.env.pop_scope();
                                self.leave_captured_environment(false);
                                self.call_stack.pop();
                                return error;
                            }

                            let result = if let Some(Value::Return(val)) = self.return_value.clone()
                            {
                                self.return_value = None;
                                *val
                            } else if let Some(Value::Error(msg)) = self.return_value.clone() {
                                Value::Error(msg)
                            } else if let Some(Value::ErrorObject { .. }) =
                                self.return_value.clone()
                            {
                                self.return_value.clone().unwrap()
                            } else {
                                self.return_value = None;
                                Value::Null
                            };

                            self.env.pop_scope();
                            // Update the captured environment
                            self.leave_captured_environment(true);
                            self.call_stack.pop();

                            result
                        } else {
                            // Top-level function: hide unrelated caller-local scopes
                            let caller_scopes = self.enter_global_call_environment();

                            for (param, arg) in params.iter().zip(evaluated_args) {
                                self.env.define(param.clone(), arg);
                            }

                            if let Err(error) = self
                                .with_function_context(callable_name, |interp| {
                                    interp.eval_stmts(&body_ref)
                                })
                            {
                                self.leave_global_call_environment(caller_scopes);
                                self.call_stack.pop();
                                return error;
                            }

                            let result = if let Some(Value::Return(val)) = self.return_value.clone()
                            {
                                self.return_value = None;
                                *val
                            } else if let Some(Value::Error(msg)) = self.return_value.clone() {
                                Value::Error(msg)
                            } else if let Some(Value::ErrorObject { .. }) =
                                self.return_value.clone()
                            {
                                self.return_value.clone().unwrap()
                            } else {
                                self.return_value = None;
                                Value::Null
                            };

                            self.leave_global_call_environment(caller_scopes);
                            self.call_stack.pop();

                            result
                        }
                    }
                    Value::AsyncFunction(params, body, captured_env) => {
                        let values: Vec<Value> =
                            args.iter().map(|arg| self.eval_expr(arg)).collect();
                        if let Some(error) = values.iter().find(|value| Self::is_error_value(value))
                        {
                            return error.clone();
                        }
                        self.call_user_function(
                            &Value::AsyncFunction(params, body, captured_env),
                            &values,
                        )
                    }
                    Value::GeneratorDef(ref params, ref body, ref captured) => {
                        // Calling a generator function creates a Generator instance
                        let args_vec: Vec<Value> =
                            args.iter().map(|arg| self.eval_expr(arg)).collect();
                        if let Some(error) =
                            args_vec.iter().find(|value| Self::is_error_value(value))
                        {
                            return error.clone();
                        }

                        if let Some(error) = self.validate_function_arity(callable_name, params, args_vec.len()) {
                            return error;
                        }

                        self.create_generator(params, body, captured, &args_vec)
                    }
                    _ => Value::Error(format!(
                        "Cannot call non-function '{}'. Pass a function, closure, or imported callable value instead.",
                        callable_name
                    )),
                };
                call_result
            }
            Expr::Tag(name, args) => {
                // Enum constructors like `Result::Ok(...)` are represented as tags.
                // Treat namespaced tags as direct tagged-value construction to avoid
                // recursively invoking the generated constructor function binding.
                if name.contains("::") {
                    let mut fields = HashMap::new();
                    for (i, arg) in args.iter().enumerate() {
                        let value = self.eval_expr(arg);
                        if Self::is_error_value(&value) {
                            return value;
                        }
                        fields.insert(format!("${}", i), value);
                    }
                    return Value::Tagged { tag: name.clone(), fields };
                }

                // First check if this is a native or user function
                if let Some(func_val) = self.env.get(name) {
                    match func_val {
                        Value::NativeFunction(_) => {
                            // Call native function
                            return self.call_native_function(name, args);
                        }
                        Value::Function(params, body, captured_env) => {
                            let body_ref = body.get();
                            // Push function name to call stack
                            self.call_stack.push(name.clone());

                            let evaluated_args: Vec<Value> =
                                args.iter().map(|arg| self.eval_expr(arg)).collect();
                            if let Some(error) =
                                evaluated_args.iter().find(|value| Self::is_error_value(value))
                            {
                                self.call_stack.pop();
                                return error.clone();
                            }

                            if let Some(error) =
                                self.validate_function_arity(name, &params, evaluated_args.len())
                            {
                                self.call_stack.pop();
                                return error;
                            }

                            // Handle closure with captured environment
                            if let Some(closure_env_ref) = captured_env.as_ref().filter(|_| {
                                !body_ref.can_skip_capture_setup(&params, &evaluated_args)
                            }) {
                                self.enter_captured_function_environment(
                                    closure_env_ref,
                                    &body_ref,
                                    &params,
                                    &evaluated_args,
                                );
                                self.env.push_scope();
                                if let Some(name) = &body.lexical_name {
                                    self.env.define(
                                        name.clone(),
                                        Value::Function(
                                            params.clone(),
                                            body.clone(),
                                            Some(closure_env_ref.clone()),
                                        ),
                                    );
                                }

                                for (i, param) in params.iter().enumerate() {
                                    if let Some(arg) = evaluated_args.get(i) {
                                        if Self::is_error_value(arg) {
                                            self.env.pop_scope();
                                            self.leave_captured_environment(false);
                                            self.call_stack.pop();
                                            return arg.clone();
                                        }
                                        self.env.define(param.clone(), arg.clone());
                                    }
                                }

                                if let Err(error) = self
                                    .with_function_context(name.as_str(), |interp| {
                                        interp.eval_stmts(&body_ref)
                                    })
                                {
                                    self.env.pop_scope();
                                    self.leave_captured_environment(false);
                                    self.call_stack.pop();
                                    return error;
                                }

                                let result = if let Some(Value::Return(val)) =
                                    self.return_value.clone()
                                {
                                    self.return_value = None;
                                    *val
                                } else if let Some(Value::Error(msg)) = self.return_value.clone() {
                                    Value::Error(msg)
                                } else if let Some(Value::ErrorObject { .. }) =
                                    self.return_value.clone()
                                {
                                    self.return_value.clone().unwrap()
                                } else {
                                    self.return_value = None;
                                    Value::Null
                                };

                                self.env.pop_scope();
                                // Update the captured environment
                                self.leave_captured_environment(true);
                                self.call_stack.pop();

                                return result;
                            } else {
                                // Top-level function: hide unrelated caller-local scopes
                                let caller_scopes = self.enter_global_call_environment();

                                for (i, param) in params.iter().enumerate() {
                                    if let Some(arg) = evaluated_args.get(i) {
                                        if Self::is_error_value(arg) {
                                            self.leave_global_call_environment(caller_scopes);
                                            self.call_stack.pop();
                                            return arg.clone();
                                        }
                                        self.env.define(param.clone(), arg.clone());
                                    }
                                }

                                if let Err(error) = self
                                    .with_function_context(name.as_str(), |interp| {
                                        interp.eval_stmts(&body_ref)
                                    })
                                {
                                    self.leave_global_call_environment(caller_scopes);
                                    self.call_stack.pop();
                                    return error;
                                }

                                let result = if let Some(Value::Return(val)) =
                                    self.return_value.clone()
                                {
                                    self.return_value = None;
                                    *val
                                } else if let Some(Value::Error(msg)) = self.return_value.clone() {
                                    Value::Error(msg)
                                } else if let Some(Value::ErrorObject { .. }) =
                                    self.return_value.clone()
                                {
                                    self.return_value.clone().unwrap()
                                } else {
                                    self.return_value = None;
                                    Value::Null
                                };

                                self.leave_global_call_environment(caller_scopes);
                                self.call_stack.pop();

                                return result;
                            }
                        }
                        Value::GeneratorDef(ref params, ref body, ref captured) => {
                            // Calling a generator function creates a Generator instance
                            let args_vec: Vec<Value> =
                                args.iter().map(|arg| self.eval_expr(arg)).collect();
                            if let Some(error) =
                                args_vec.iter().find(|value| Self::is_error_value(value))
                            {
                                return error.clone();
                            }

                            if let Some(error) =
                                self.validate_function_arity(name, params, args_vec.len())
                            {
                                return error;
                            }

                            return self.create_generator(params, body, captured, &args_vec);
                        }
                        _ => {}
                    }
                }

                // Otherwise, treat as enum constructor
                let mut fields = HashMap::new();
                for (i, arg) in args.iter().enumerate() {
                    let value = self.eval_expr(arg);
                    if Self::is_error_value(&value) {
                        return value;
                    }
                    fields.insert(format!("${}", i), value);
                }
                Value::Tagged { tag: name.clone(), fields }
            }
            Expr::StructInstance { name, fields } => {
                // Create a struct instance
                let mut field_values = HashMap::new();
                for (field_name, field_expr) in fields {
                    let value = self.eval_expr(field_expr);
                    if Self::is_error_value(&value) {
                        return value;
                    }
                    field_values.insert(field_name.clone(), value);
                }
                Value::Struct { name: name.clone(), fields: field_values.into() }
            }
            Expr::FieldAccess { object, field } => {
                let obj_val = self.eval_expr(object);
                match obj_val {
                    Value::Struct { name: _, fields } => {
                        // Access field from struct instance
                        fields
                            .get(field)
                            .cloned()
                            .unwrap_or_else(|| Value::Error(format!("Field not found: {}", field)))
                    }
                    #[cfg(feature = "runtime-image")]
                    Value::Image { data, format } => {
                        // Access image properties
                        match field.as_str() {
                            "width" => {
                                let img =
                                    data.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
                                Value::Float(img.width() as f64)
                            }
                            "height" => {
                                let img =
                                    data.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
                                Value::Float(img.height() as f64)
                            }
                            "format" => Value::Str(Arc::new(format)),
                            _ => Value::Error(format!("Image has no field '{}'", field)),
                        }
                    }
                    Value::Error(_) | Value::ErrorObject { .. } => obj_val,
                    _ => Value::Error(format!(
                        "Cannot access field or method '{}' on non-struct value",
                        field
                    )),
                }
            }
            Expr::ArrayLiteral(elements) => {
                use crate::ast::ArrayElement;
                let mut values = Vec::new();

                for elem in elements {
                    match elem {
                        ArrayElement::Single(expr) => {
                            let value = self.eval_expr(expr);
                            if Self::is_error_value(&value) {
                                return value;
                            }
                            values.push(value);
                        }
                        ArrayElement::Spread(expr) => {
                            // Evaluate spread expression and merge its elements
                            let spread_val = self.eval_expr(expr);
                            if Self::is_error_value(&spread_val) {
                                return spread_val;
                            }
                            if let Value::Array(arr) = spread_val {
                                values.extend(arr.iter().cloned());
                            }
                            // If not an array, ignore the spread
                        }
                    }
                }

                Value::Array(Arc::new(values))
            }
            Expr::DictLiteral(pairs) => {
                use crate::ast::DictElement;
                let mut map = DictMap::default();

                for elem in pairs {
                    match elem {
                        DictElement::Pair(key_expr, val_expr) => {
                            // Literal keys cannot execute code. Copy them straight into
                            // dictionary storage without two temporary Strings.
                            if let Expr::String(key) = key_expr {
                                let value = self.eval_expr(val_expr);
                                if Self::is_error_value(&value) {
                                    return value;
                                }
                                map.insert(Arc::from(key.as_str()), value);
                                continue;
                            }
                            let key = match self.eval_expr(key_expr) {
                                error if Self::is_error_value(&error) => return error,
                                Value::Str(s) => s.as_ref().clone(),
                                Value::Int(n) => n.to_string(),
                                Value::Float(n) => n.to_string(),
                                _ => continue,
                            };
                            let value = self.eval_expr(val_expr);
                            if Self::is_error_value(&value) {
                                return value;
                            }
                            map.insert(Arc::from(key), value);
                        }
                        DictElement::Spread(expr) => {
                            // Evaluate spread expression and merge its entries
                            let spread_val = self.eval_expr(expr);
                            if Self::is_error_value(&spread_val) {
                                return spread_val;
                            }
                            if let Some(entries) = Value::map_entries(&spread_val) {
                                for (k, v) in entries {
                                    map.insert(Arc::from(k), v);
                                }
                            }
                            // If not a dict, ignore the spread
                        }
                    }
                }

                Value::Dict(Arc::new(map))
            }
            Expr::IndexAccess { object, index } => {
                if let Some(value) = self.try_nested_publication_read(object, index) {
                    return value;
                }
                // Only a literal or identifier index may bypass the ordinary
                // object snapshot: neither can replace the object while read.
                if let Expr::Identifier(name) = object.as_ref() {
                    let pending = if self.env.pending_visible(name) {
                        match index.as_ref() {
                            Expr::Int(index) => self.env.indexed_publication_read(name, *index),
                            Expr::String(key) => self.env.dictionary_publication_read(name, key),
                            // A pending root is a collection, never a scalar
                            // index. Let ordinary evaluation materialize it once
                            // instead of taking a speculative snapshot here.
                            Expr::Identifier(index) if index == name => None,
                            Expr::Identifier(index) => match self.env.get(index) {
                                Some(Value::Int(index)) => {
                                    self.env.indexed_publication_read(name, index)
                                }
                                Some(Value::Str(key)) => {
                                    self.env.dictionary_publication_read(name, &key)
                                }
                                _ => None,
                            },
                            _ => None,
                        }
                    } else {
                        None
                    };
                    if let Some(value) = pending {
                        return value;
                    }
                    // The admitted body contains only primitive operations here:
                    // no operator callback or call can replace the root while
                    // evaluating this selector. Outside this proof, retain the
                    // ordinary object-before-index snapshot order below.
                    if self
                        .environment_activations
                        .last()
                        .is_some_and(|frame| frame.allow_multi_key())
                        && self.env.pending_dictionary_visible(name)
                    {
                        let index = self.eval_expr(index);
                        if Self::is_error_value(&index) {
                            return index;
                        }
                        return match index {
                            Value::Int(index) => self
                                .env
                                .indexed_publication_read(name, index)
                                .expect("visible pending dictionary"),
                            Value::Str(key) => self
                                .env
                                .dictionary_publication_read(name, &key)
                                .expect("visible pending dictionary"),
                            _ => Value::Error("Invalid index operation".into()),
                        };
                    }
                }
                let obj_val = self.eval_expr(object);
                if Self::is_error_value(&obj_val) {
                    return obj_val;
                }
                if let (Value::Dict(dict), Expr::String(key)) = (&obj_val, index.as_ref()) {
                    return dict
                        .get(key.as_str())
                        .cloned()
                        .unwrap_or_else(|| Value::Error(format!("Missing map key: {key:?}")));
                }
                let idx_val = self.eval_expr(index);
                if Self::is_error_value(&idx_val) {
                    return idx_val;
                }

                Self::index_value(&obj_val, &idx_val)
            }
            Expr::Ok(value_expr) => {
                let value = self.eval_expr(value_expr);
                Value::Result { is_ok: true, value: Box::new(value) }
            }
            Expr::Err(error_expr) => {
                let error = self.eval_expr(error_expr);
                Value::Result { is_ok: false, value: Box::new(error) }
            }
            Expr::Some(value_expr) => {
                let value = self.eval_expr(value_expr);
                Value::Option { is_some: true, value: Box::new(value) }
            }
            Expr::None => Value::Option { is_some: false, value: Box::new(Value::Null) },
            Expr::Try(expr) => {
                let value = self.eval_expr(expr);
                match value {
                    Value::Result { is_ok, value } => {
                        if is_ok {
                            // Return the Ok value
                            *value
                        } else {
                            // Early return with the Err value wrapped in Result
                            self.return_value = Some(Value::Return(Box::new(Value::Result {
                                is_ok: false,
                                value,
                            })));
                            Value::Null // This will be ignored due to early return
                        }
                    }
                    _ => {
                        // ? operator only works on Result values
                        Value::Error(
                            "Try operator (?) can only be used on Result values".to_string(),
                        )
                    }
                }
            }
            Expr::Yield(value_expr) => {
                // Yield expression - should only be used inside generators
                // For now, return the yielded value wrapped in a special marker
                // The generator execution logic will handle this properly
                let yielded =
                    if let Some(expr) = value_expr { self.eval_expr(expr) } else { Value::Null };
                // Use a Return value to signal yield - generators will intercept this
                Value::Return(Box::new(yielded))
            }
            Expr::Await(promise_expr) => {
                // Await expression - wait for a promise to resolve using tokio runtime
                let promise_value = self.eval_expr(promise_expr);

                // If it's a promise, wait for it to resolve
                match promise_value {
                    Value::Promise { receiver, is_polled, cached_result, .. } => {
                        // Check if we've already polled this promise
                        {
                            let polled = match lock_or_runtime_error(
                                is_polled.as_ref(),
                                "await.promise.is_polled",
                            ) {
                                Ok(guard) => guard,
                                Err(error) => return error,
                            };
                            let cached = match lock_or_runtime_error(
                                cached_result.as_ref(),
                                "await.promise.cached_result",
                            ) {
                                Ok(guard) => guard,
                                Err(error) => return error,
                            };

                            if *polled {
                                // Use cached result
                                return match cached.as_ref() {
                                    Some(Ok(val)) => val.clone(),
                                    Some(Err(err)) => {
                                        Value::Error(format!("Promise rejected: {}", err))
                                    }
                                    None => Value::Error(
                                        "Promise polled but no result cached".to_string(),
                                    ),
                                };
                            }
                            // Locks dropped here
                        }

                        // Poll the promise using tokio runtime
                        // We need to take ownership of the receiver to await it
                        let result = {
                            let recv_guard = match lock_or_runtime_error(
                                receiver.as_ref(),
                                "await.promise.receiver",
                            ) {
                                Ok(guard) => guard,
                                Err(error) => return error,
                            };
                            // Clone an independent waiter; completion remains shared

                            let actual_rx = recv_guard.clone();
                            drop(recv_guard); // Release lock before blocking

                            // Block on the receiver using tokio runtime
                            match AsyncRuntime::block_on(
                                actual_rx.wait(self.task_cancellation.as_deref()),
                            ) {
                                Some(result) => result,
                                None => return Value::Error("Task was cancelled".to_string()),
                            }
                        };

                        // Now update the cache with the result
                        let mut polled = match lock_or_runtime_error(
                            is_polled.as_ref(),
                            "await.promise.is_polled",
                        ) {
                            Ok(guard) => guard,
                            Err(error) => return error,
                        };
                        let mut cached = match lock_or_runtime_error(
                            cached_result.as_ref(),
                            "await.promise.cached_result",
                        ) {
                            Ok(guard) => guard,
                            Err(error) => return error,
                        };

                        match result {
                            Ok(Ok(value)) => {
                                // Cache the successful result
                                *cached = Some(Ok(value.clone()));
                                *polled = true;
                                value
                            }
                            Ok(Err(error)) => {
                                // Cache the error
                                *cached = Some(Err(error.clone()));
                                *polled = true;
                                Value::Error(format!("Promise rejected: {}", error))
                            }
                            Err(_) => {
                                // Channel closed without sending - this shouldn't happen
                                *cached = Some(Err("Promise never resolved".to_string()));
                                *polled = true;
                                Value::Error("Promise never resolved (channel closed)".to_string())
                            }
                        }
                    }
                    _ => {
                        // Not a promise - just return the value
                        promise_value
                    }
                }
            }
            Expr::MethodCall { object, method, args } => {
                // Method call on an expression - used for iterator chaining
                let obj_value = self.eval_expr(object);
                if Self::is_error_value(&obj_value) {
                    return obj_value;
                }
                let arg_values: Vec<Value> = args.iter().map(|arg| self.eval_expr(arg)).collect();
                if let Some(error) = arg_values.iter().find(|value| Self::is_error_value(value)) {
                    return error.clone();
                }

                // Call the method on the object
                self.call_method(obj_value, method, arg_values)
            }
            Expr::Spread(_) => {
                // Spread expressions should only appear inside array/dict literals
                // If we reach here, it's a syntax error, but we'll return an error value
                Value::Error(
                    "Spread operator (...) can only be used inside array or dict literals"
                        .to_string(),
                )
            }
        };
        // The VM checks every value it builds. Native stacks have room for the
        // deeper literals this engine accepts, a wasm32 host does not.
        #[cfg(target_family = "wasm")]
        if matches!(
            expr,
            Expr::ArrayLiteral(_) | Expr::DictLiteral(_) | Expr::StructInstance { .. }
        ) {
            if let Err(message) =
                crate::vm::VM::ensure_value_nesting_depth(&result, "evaluating a literal")
            {
                return Value::Error(message);
            }
        }
        result
    }

    #[cfg(feature = "runtime-image")]
    pub(crate) fn call_image_method_impl(
        obj: &Value,
        method: &str,
        args: &[Value],
    ) -> Option<Value> {
        use image::{GenericImage, GenericImageView};
        let (data, format) = match obj {
            Value::Image { data, format } => (data, format),
            _ => return None,
        };

        let as_f32 = |value: &Value| -> Option<f32> {
            match value {
                Value::Int(n) => Some(*n as f32),
                Value::Float(n) => Some(*n as f32),
                _ => None,
            }
        };
        let as_f64 = |value: &Value| -> Option<f64> {
            match value {
                Value::Int(n) => Some(*n as f64),
                Value::Float(n) => Some(*n),
                _ => None,
            }
        };

        let coordinate = |method: &str, name: &str, value: &Value| -> Result<u32, Value> {
            match value {
                Value::Int(n) if *n >= 0 && *n <= u32::MAX as i64 => Ok(*n as u32),
                _ => Err(Value::Error(format!(
                    "{} requires {} to be a non-negative integer",
                    method, name
                ))),
            }
        };
        let channel = |value: &Value| -> Option<u8> {
            match value {
                Value::Int(n) if (0..=255).contains(n) => Some(*n as u8),
                _ => None,
            }
        };

        let result = match method {
            "width" => {
                if !args.is_empty() {
                    Value::Error("width expects no arguments".to_string())
                } else {
                    let img = match lock_or_runtime_error(data.as_ref(), "image.width") {
                        Ok(guard) => guard,
                        Err(error) => return Some(error),
                    };
                    Value::Int(img.width() as i64)
                }
            }
            "height" => {
                if !args.is_empty() {
                    Value::Error("height expects no arguments".to_string())
                } else {
                    let img = match lock_or_runtime_error(data.as_ref(), "image.height") {
                        Ok(guard) => guard,
                        Err(error) => return Some(error),
                    };
                    Value::Int(img.height() as i64)
                }
            }
            "format" => {
                if !args.is_empty() {
                    Value::Error("format expects no arguments".to_string())
                } else {
                    Value::Str(Arc::new(format.clone()))
                }
            }
            "get_pixel" => {
                if args.len() != 2 {
                    Value::Error("get_pixel requires x and y arguments".to_string())
                } else {
                    let x = match coordinate("get_pixel", "x", &args[0]) {
                        Ok(value) => value,
                        Err(error) => return Some(error),
                    };
                    let y = match coordinate("get_pixel", "y", &args[1]) {
                        Ok(value) => value,
                        Err(error) => return Some(error),
                    };
                    let img = match lock_or_runtime_error(data.as_ref(), "image.get_pixel") {
                        Ok(guard) => guard,
                        Err(error) => return Some(error),
                    };
                    if x >= img.width() || y >= img.height() {
                        Value::Error(format!(
                            "get_pixel coordinates ({}, {}) are outside image bounds {}x{}",
                            x,
                            y,
                            img.width(),
                            img.height()
                        ))
                    } else {
                        let pixel = img.get_pixel(x, y);
                        Value::Array(Arc::new(
                            pixel.0.into_iter().map(|value| Value::Int(value as i64)).collect(),
                        ))
                    }
                }
            }
            "set_pixel" => {
                if args.len() != 5 && args.len() != 6 {
                    Value::Error(
                        "set_pixel requires x, y, r, g, b, and optional a arguments".to_string(),
                    )
                } else {
                    let x = match coordinate("set_pixel", "x", &args[0]) {
                        Ok(value) => value,
                        Err(error) => return Some(error),
                    };
                    let y = match coordinate("set_pixel", "y", &args[1]) {
                        Ok(value) => value,
                        Err(error) => return Some(error),
                    };
                    let channels: Option<Vec<u8>> = args[2..].iter().map(channel).collect();
                    let channels = match channels {
                        Some(values) => values,
                        None => {
                            return Some(Value::Error(
                                "set_pixel color channels must be integers from 0 to 255"
                                    .to_string(),
                            ))
                        }
                    };
                    let mut img = match lock_or_runtime_error(data.as_ref(), "image.set_pixel") {
                        Ok(guard) => guard,
                        Err(error) => return Some(error),
                    };
                    if x >= img.width() || y >= img.height() {
                        Value::Error(format!(
                            "set_pixel coordinates ({}, {}) are outside image bounds {}x{}",
                            x,
                            y,
                            img.width(),
                            img.height()
                        ))
                    } else {
                        let alpha = if channels.len() == 4 {
                            channels[3]
                        } else {
                            img.get_pixel(x, y).0[3]
                        };
                        img.put_pixel(
                            x,
                            y,
                            image::Rgba([channels[0], channels[1], channels[2], alpha]),
                        );
                        Value::Bool(true)
                    }
                }
            }
            "resize" => {
                if args.len() < 2 {
                    Value::Error("resize requires at least width and height arguments".to_string())
                } else if let (Some(w), Some(h)) = (as_f32(&args[0]), as_f32(&args[1])) {
                    let img = match lock_or_runtime_error(data.as_ref(), "image.resize") {
                        Ok(guard) => guard,
                        Err(error) => return Some(error),
                    };
                    let resized = if args.len() >= 3 {
                        if let Value::Str(mode) = &args[2] {
                            if mode.as_ref() == "fit" {
                                img.resize(
                                    w as u32,
                                    h as u32,
                                    image::imageops::FilterType::Lanczos3,
                                )
                            } else {
                                img.resize_exact(
                                    w as u32,
                                    h as u32,
                                    image::imageops::FilterType::Lanczos3,
                                )
                            }
                        } else {
                            img.resize_exact(
                                w as u32,
                                h as u32,
                                image::imageops::FilterType::Lanczos3,
                            )
                        }
                    } else {
                        img.resize_exact(w as u32, h as u32, image::imageops::FilterType::Lanczos3)
                    };
                    Value::Image { data: Arc::new(Mutex::new(resized)), format: format.clone() }
                } else {
                    Value::Error("resize requires numeric width and height".to_string())
                }
            }
            "crop" => {
                if args.len() < 4 {
                    Value::Error("crop requires x, y, width, and height arguments".to_string())
                } else if let (Some(x), Some(y), Some(w), Some(h)) =
                    (as_f32(&args[0]), as_f32(&args[1]), as_f32(&args[2]), as_f32(&args[3]))
                {
                    let img = match lock_or_runtime_error(data.as_ref(), "image.crop") {
                        Ok(guard) => guard,
                        Err(error) => return Some(error),
                    };
                    let cropped = img.crop_imm(x as u32, y as u32, w as u32, h as u32);
                    Value::Image { data: Arc::new(Mutex::new(cropped)), format: format.clone() }
                } else {
                    Value::Error("crop requires numeric x, y, width, and height".to_string())
                }
            }
            "rotate" => {
                if args.is_empty() {
                    Value::Error("rotate requires a degrees argument".to_string())
                } else if let Some(degrees) = as_f32(&args[0]) {
                    let img = match lock_or_runtime_error(data.as_ref(), "image.rotate") {
                        Ok(guard) => guard,
                        Err(error) => return Some(error),
                    };
                    let rotated = match degrees as i32 {
                        90 => img.rotate90(),
                        180 => img.rotate180(),
                        270 => img.rotate270(),
                        _ => {
                            return Some(Value::Error(
                                "rotate only supports 90, 180, or 270 degrees".to_string(),
                            ))
                        }
                    };
                    Value::Image { data: Arc::new(Mutex::new(rotated)), format: format.clone() }
                } else {
                    Value::Error("rotate requires a numeric degrees argument".to_string())
                }
            }
            "flip" => {
                if args.is_empty() {
                    Value::Error(
                        "flip requires a direction argument ('horizontal' or 'vertical')"
                            .to_string(),
                    )
                } else if let Value::Str(direction) = &args[0] {
                    let img = match lock_or_runtime_error(data.as_ref(), "image.flip") {
                        Ok(guard) => guard,
                        Err(error) => return Some(error),
                    };
                    let flipped = match direction.as_str() {
                        "horizontal" => img.fliph(),
                        "vertical" => img.flipv(),
                        _ => {
                            return Some(Value::Error(
                                "flip direction must be 'horizontal' or 'vertical'".to_string(),
                            ))
                        }
                    };
                    Value::Image { data: Arc::new(Mutex::new(flipped)), format: format.clone() }
                } else {
                    Value::Error("flip requires a string direction argument".to_string())
                }
            }
            "save" => {
                if args.is_empty() {
                    Value::Error("save requires a path argument".to_string())
                } else if let Value::Str(path) = &args[0] {
                    let img = match lock_or_runtime_error(data.as_ref(), "image.save") {
                        Ok(guard) => guard,
                        Err(error) => return Some(error),
                    };
                    match img.save(path.as_ref()) {
                        Ok(_) => Value::Bool(true),
                        Err(e) => Value::Error(format!("Failed to save image: {}", e)),
                    }
                } else {
                    Value::Error("save requires a string path argument".to_string())
                }
            }
            "to_grayscale" => {
                let img = match lock_or_runtime_error(data.as_ref(), "image.to_grayscale") {
                    Ok(guard) => guard,
                    Err(error) => return Some(error),
                };
                let gray = img.grayscale();
                Value::Image { data: Arc::new(Mutex::new(gray)), format: format.clone() }
            }
            "blur" => {
                if args.is_empty() {
                    Value::Error("blur requires a sigma argument".to_string())
                } else if let Some(sigma) = as_f32(&args[0]) {
                    let img = match lock_or_runtime_error(data.as_ref(), "image.blur") {
                        Ok(guard) => guard,
                        Err(error) => return Some(error),
                    };
                    let blurred = img.blur(sigma);
                    Value::Image { data: Arc::new(Mutex::new(blurred)), format: format.clone() }
                } else {
                    Value::Error("blur requires a numeric sigma argument".to_string())
                }
            }
            "adjust_brightness" => {
                if args.is_empty() {
                    Value::Error("adjust_brightness requires a factor argument".to_string())
                } else if let Some(factor) = as_f64(&args[0]) {
                    let img = match lock_or_runtime_error(data.as_ref(), "image.adjust_brightness")
                    {
                        Ok(guard) => guard,
                        Err(error) => return Some(error),
                    };
                    let adjusted = img.brighten((factor * 50.0) as i32);
                    Value::Image { data: Arc::new(Mutex::new(adjusted)), format: format.clone() }
                } else {
                    Value::Error("adjust_brightness requires a numeric factor argument".to_string())
                }
            }
            "adjust_contrast" => {
                if args.is_empty() {
                    Value::Error("adjust_contrast requires a factor argument".to_string())
                } else if let Some(factor) = as_f32(&args[0]) {
                    let img = match lock_or_runtime_error(data.as_ref(), "image.adjust_contrast") {
                        Ok(guard) => guard,
                        Err(error) => return Some(error),
                    };
                    let adjusted = img.adjust_contrast(factor);
                    Value::Image { data: Arc::new(Mutex::new(adjusted)), format: format.clone() }
                } else {
                    Value::Error("adjust_contrast requires a numeric factor argument".to_string())
                }
            }
            _ => Value::Error(format!("Image has no method '{}'", method)),
        };

        Some(result)
    }

    #[cfg(not(feature = "runtime-image"))]
    pub(crate) fn call_image_method_impl(
        obj: &Value,
        method: &str,
        args: &[Value],
    ) -> Option<Value> {
        let _ = (obj, method, args);
        None
    }

    pub(crate) fn channel_send(
        &self,
        chan: &Arc<Mutex<(std::sync::mpsc::SyncSender<Value>, std::sync::mpsc::Receiver<Value>)>>,
        value: Value,
    ) -> Value {
        let chan_lock = match lock_or_runtime_error(chan.as_ref(), "channel.send") {
            Ok(guard) => guard,
            Err(error) => return error,
        };
        let sender = chan_lock.0.clone();
        drop(chan_lock);
        if cfg!(target_family = "wasm") {
            return match sender.try_send(value) {
                Ok(()) => Value::Bool(true),
                Err(_) => Value::Error("Waiting on a full channel is unavailable on wasm32".into()),
            };
        }
        let Some(cancellation) = self.task_cancellation.as_deref() else {
            return match sender.send(value) {
                Ok(()) => Value::Bool(true),
                Err(_) => Value::Error("Failed to send to channel".to_string()),
            };
        };
        let mut value = value;
        loop {
            if cancellation.load(std::sync::atomic::Ordering::Acquire) {
                return Value::Error("Task was cancelled".to_string());
            }
            match sender.try_send(value) {
                Ok(()) => return Value::Bool(true),
                Err(std::sync::mpsc::TrySendError::Full(pending)) => {
                    value = pending;
                    std::thread::sleep(std::time::Duration::from_millis(2));
                }
                Err(std::sync::mpsc::TrySendError::Disconnected(_)) => {
                    return Value::Error("Failed to send to channel".to_string());
                }
            }
        }
    }

    fn channel_receive_blocking(
        &self,
        chan: &Arc<Mutex<(std::sync::mpsc::SyncSender<Value>, std::sync::mpsc::Receiver<Value>)>>,
    ) -> Value {
        loop {
            if self.task_is_cancelled() {
                return Value::Error("Task was cancelled".to_owned());
            }
            let receive_result = {
                let chan_lock = match lock_or_runtime_error(chan.as_ref(), "channel.receive") {
                    Ok(guard) => guard,
                    Err(error) => return error,
                };
                let (_, receiver) = &*chan_lock;
                receiver.try_recv()
            };

            match receive_result {
                Ok(value) => return value,
                Err(std::sync::mpsc::TryRecvError::Empty) if cfg!(target_family = "wasm") => {
                    return Value::Error(EMPTY_CHANNEL_ON_WASM.into());
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    return Value::Error("Channel disconnected".to_string());
                }
            }
        }
    }

    /// Call a method on a value (used for iterator chaining and other method calls)
    fn call_arg_parser_method(
        fields: &HashMap<String, Value>,
        method: &str,
        args: &[Value],
    ) -> Value {
        match method {
            "add_argument" => {
                if args.is_empty() {
                    return Value::Error(
                        "add_argument requires at least a long argument name".to_string(),
                    );
                }
                // parser.add_argument(long, short, type, required, help, default)
                // Extract arguments
                let mut long_name = String::new();
                let mut short_name: Option<String> = None;
                let mut arg_type = String::from("string");
                let mut required = false;
                let mut help = String::new();
                let mut default: Option<String> = None;

                // First argument is always the long name
                if !args.is_empty() {
                    if let Value::Str(s) = args[0].clone() {
                        long_name = s.as_ref().clone();
                    }
                }

                // Process remaining keyword-style arguments
                // In Kujo, these come as alternating key-value pairs
                let mut i = 1;
                while i < args.len() {
                    if let Value::Str(key) = args[i].clone() {
                        if i + 1 < args.len() {
                            let value = args[i + 1].clone();
                            match key.as_str() {
                                "short" => {
                                    if let Value::Str(s) = value {
                                        short_name = Some(s.as_ref().clone());
                                    }
                                }
                                "type" => {
                                    if let Value::Str(s) = value {
                                        arg_type = s.as_ref().clone();
                                    }
                                }
                                "required" => {
                                    if let Value::Bool(b) = value {
                                        required = b;
                                    }
                                }
                                "help" => {
                                    if let Value::Str(s) = value {
                                        help = s.as_ref().clone();
                                    }
                                }
                                "default" => {
                                    if let Value::Str(s) = value {
                                        default = Some(s.as_ref().clone());
                                    }
                                }
                                _ => {}
                            }
                            i += 2;
                        } else {
                            i += 1;
                        }
                    } else {
                        i += 1;
                    }
                }

                // Create argument definition
                let mut arg_def = DictMap::default();
                arg_def.insert("long".into(), Value::Str(Arc::new(long_name)));
                if let Some(short) = short_name {
                    arg_def.insert("short".into(), Value::Str(Arc::new(short)));
                }
                arg_def.insert("type".into(), Value::Str(Arc::new(arg_type)));
                arg_def.insert("required".into(), Value::Bool(required));
                arg_def.insert("help".into(), Value::Str(Arc::new(help)));
                if let Some(def) = default {
                    arg_def.insert("default".into(), Value::Str(Arc::new(def)));
                }

                // Add to the parser's argument list
                let mut new_fields = fields.clone();
                if let Some(Value::Array(arg_list)) = new_fields.get("_args").cloned() {
                    let mut arg_list_vec =
                        Arc::try_unwrap(arg_list).unwrap_or_else(|arc| (*arc).clone());
                    arg_list_vec.push(Value::Dict(Arc::new(arg_def)));
                    new_fields.insert("_args".to_string(), Value::Array(Arc::new(arg_list_vec)));
                }

                Value::Struct { name: "ArgParser".to_string(), fields: new_fields.into() }
            }
            "parse" => {
                // parser.parse() - parse command-line arguments
                // Convert stored argument definitions to ArgumentDef structs
                let mut arg_defs = Vec::new();

                if let Some(Value::Array(arg_list)) = fields.get("_args") {
                    for arg_val in arg_list.iter() {
                        if let Some(entries) = Value::map_entries(arg_val) {
                            let arg_dict: HashMap<String, Value> = entries.into_iter().collect();
                            let long_name = match arg_dict.get("long") {
                                Some(Value::Str(s)) => s.as_ref().clone(),
                                _ => continue,
                            };

                            let short_name = match arg_dict.get("short") {
                                Some(Value::Str(s)) => Some(s.as_ref().clone()),
                                _ => None,
                            };

                            let arg_type = match arg_dict.get("type") {
                                Some(Value::Str(s)) => s.as_ref().clone(),
                                _ => "string".to_string(),
                            };

                            let required = match arg_dict.get("required") {
                                Some(Value::Bool(b)) => *b,
                                _ => false,
                            };

                            let help = match arg_dict.get("help") {
                                Some(Value::Str(s)) => s.as_ref().clone(),
                                _ => String::new(),
                            };

                            let default = match arg_dict.get("default") {
                                Some(Value::Str(s)) => Some(s.as_ref().clone()),
                                _ => None,
                            };

                            arg_defs.push(builtins::ArgumentDef {
                                long_name,
                                short_name,
                                arg_type,
                                required,
                                help,
                                default,
                            });
                        }
                    }
                }

                // Get command-line arguments
                let cli_args = builtins::get_args();

                // Parse arguments
                match builtins::parse_arguments(&arg_defs, &cli_args) {
                    Ok(parsed) => Value::Dict(Arc::new(parsed)),
                    Err(msg) => Value::ErrorObject {
                        message: msg,
                        stack: Vec::new(),
                        line: None,
                        cause: None,
                    },
                }
            }
            "help" => {
                // parser.help() - generate help text
                let mut arg_defs = Vec::new();

                if let Some(Value::Array(arg_list)) = fields.get("_args") {
                    for arg_val in arg_list.iter() {
                        if let Some(entries) = Value::map_entries(arg_val) {
                            let arg_dict: HashMap<String, Value> = entries.into_iter().collect();
                            let long_name = match arg_dict.get("long") {
                                Some(Value::Str(s)) => s.as_ref().clone(),
                                _ => continue,
                            };

                            let short_name = match arg_dict.get("short") {
                                Some(Value::Str(s)) => Some(s.as_ref().clone()),
                                _ => None,
                            };

                            let arg_type = match arg_dict.get("type") {
                                Some(Value::Str(s)) => s.as_ref().clone(),
                                _ => "string".to_string(),
                            };

                            let required = match arg_dict.get("required") {
                                Some(Value::Bool(b)) => *b,
                                _ => false,
                            };

                            let help = match arg_dict.get("help") {
                                Some(Value::Str(s)) => s.as_ref().clone(),
                                _ => String::new(),
                            };

                            let default = match arg_dict.get("default") {
                                Some(Value::Str(s)) => Some(s.as_ref().clone()),
                                _ => None,
                            };

                            arg_defs.push(builtins::ArgumentDef {
                                long_name,
                                short_name,
                                arg_type,
                                required,
                                help,
                                default,
                            });
                        }
                    }
                }

                let app_name = match fields.get("_app_name") {
                    Some(Value::Str(s)) => s.as_ref().clone(),
                    _ => "program".to_string(),
                };

                let description = match fields.get("_description") {
                    Some(Value::Str(s)) => s.as_ref().clone(),
                    _ => String::new(),
                };

                let help_text = builtins::generate_help(&arg_defs, &app_name, &description);
                Value::Str(Arc::new(help_text))
            }
            _ => Value::Error(format!("ArgParser has no method '{}'", method)),
        }
    }

    fn call_method(&mut self, obj: Value, method: &str, args: Vec<Value>) -> Value {
        if let Value::Struct { name, fields } = &obj {
            if name == "ArgParser" {
                return Self::call_arg_parser_method(fields, method, &args);
            }
        }
        if let Value::Struct { name, fields } = &obj {
            if name.starts_with("__module_namespace_") {
                let Some(callable) = fields.get(method).cloned() else {
                    return Value::Error(format!("Module has no export '{method}'"));
                };
                let mut values = args;
                if matches!(&callable, Value::Function(params, ..) | Value::AsyncFunction(params, ..) | Value::GeneratorDef(params, ..) if params.first().is_some_and(|name| name == "__module_receiver"))
                {
                    values.insert(0, obj.clone());
                }
                return self.call_user_function(&callable, &values);
            }
        }

        if method == "save" {
            #[cfg(feature = "runtime-image")]
            if matches!(&obj, Value::Image { .. }) {
                if let Err(error) =
                    self.require_capability(NativeCapability::FilesystemWrite, "save")
                {
                    return error;
                }
            }
        }

        if let Some(result) = Self::call_image_method_impl(&obj, method, &args) {
            return result;
        }

        if let Value::HttpServer { host, port, routes, upload_routes } = &obj {
            return match method {
                "route" => {
                    if args.len() != 3 {
                        Value::Error(
                            "route() requires (method, path, handler_function)".to_string(),
                        )
                    } else if let (Value::Str(http_method), Value::Str(path), handler) =
                        (&args[0], &args[1], &args[2])
                    {
                        if matches!(handler, Value::Function(_, _, _) | Value::NativeFunction(_)) {
                            let mut new_routes = routes.clone();
                            new_routes.push((
                                http_method.as_ref().clone(),
                                path.as_ref().clone(),
                                handler.clone(),
                            ));
                            Value::HttpServer {
                                host: host.clone(),
                                port: *port,
                                routes: new_routes,
                                upload_routes: upload_routes.clone(),
                            }
                        } else {
                            Value::Error(
                                "route() requires (method, path, handler_function)".to_string(),
                            )
                        }
                    } else {
                        Value::Error(
                            "route() requires (method, path, handler_function)".to_string(),
                        )
                    }
                }
                "route_upload" => {
                    if args.len() != 6 {
                        return Value::Error(
                            "route_upload() requires (method, path, spool_directory, max_body_bytes, authorize_function, handler_function)".to_string(),
                        );
                    }
                    match (&args[0], &args[1], &args[2], &args[3], &args[4], &args[5]) {
                        (
                            Value::Str(http_method),
                            Value::Str(path),
                            Value::Str(directory),
                            Value::Int(maximum),
                            authorize,
                            handler,
                        ) if *maximum > 0
                            && (*maximum as u64)
                                <= runtime_limits::MAX_ROUTED_HTTP_UPLOAD_BYTES
                            && matches!(authorize, Value::Function(_, _, _) | Value::NativeFunction(_))
                            && matches!(handler, Value::Function(_, _, _) | Value::NativeFunction(_)) =>
                        {
                            let mut next = upload_routes.clone();
                            next.push(crate::interpreter::HttpUploadRoute {
                                method: http_method.as_ref().clone(),
                                path: path.as_ref().clone(),
                                spool_directory: directory.as_ref().clone(),
                                max_body_bytes: *maximum as u64,
                                authorize: authorize.clone(),
                                handler: handler.clone(),
                            });
                            Value::HttpServer {
                                host: host.clone(),
                                port: *port,
                                routes: routes.clone(),
                                upload_routes: next,
                            }
                        }
                        _ => Value::Error(
                            "route_upload() requires valid strings, bounded max_body_bytes, and callable authorize/handler functions".to_string(),
                        ),
                    }
                }
                "listen" | "start" => {
                    if !args.is_empty() {
                        Value::Error(format!(
                            "HttpServer.{} expects 0 arguments, got {}",
                            method,
                            args.len()
                        ))
                    } else if let Err(error) = self
                        .require_capability(NativeCapability::NetworkServer, "http_server.listen")
                    {
                        error
                    } else {
                        self.start_http_server(host, *port, routes.clone(), upload_routes.clone())
                    }
                }
                _ => Value::Error(format!("Unknown method: {}", method)),
            };
        }

        if let Value::Channel(chan) = &obj {
            return match method {
                "send" => {
                    if args.len() != 1 {
                        return Value::Error(format!(
                            "Channel.send expects 1 arguments, got {}",
                            args.len()
                        ));
                    }

                    self.channel_send(chan, args[0].clone())
                }
                "receive" => {
                    if !args.is_empty() {
                        return Value::Error(format!(
                            "Channel.receive expects 0 arguments, got {}",
                            args.len()
                        ));
                    }

                    self.channel_receive_blocking(chan)
                }
                _ => Value::Error(format!("Channel has no method '{}'", method)),
            };
        }

        match method {
            // Iterator methods
            "filter" if args.len() == 1 => {
                // Create an iterator with a filter function
                match &obj {
                    Value::Iterator { .. } => Value::Iterator {
                        // Preserve evaluation order by layering a new iterator stage.
                        source: Box::new(obj.clone()),
                        index: 0,
                        transformer: None,
                        filter_fn: Some(Box::new(args[0].clone())),
                        take_count: None,
                    },
                    Value::Array(_) => {
                        // Convert array to iterator with filter
                        Value::Iterator {
                            source: Box::new(obj),
                            index: 0,
                            transformer: None,
                            filter_fn: Some(Box::new(args[0].clone())),
                            take_count: None,
                        }
                    }
                    _ => Value::Error(
                        "filter() can only be called on iterators or arrays".to_string(),
                    ),
                }
            }
            "map" if args.len() == 1 => {
                // Create an iterator with a transformer function
                match &obj {
                    Value::Iterator { .. } => Value::Iterator {
                        // Preserve evaluation order by layering a new iterator stage.
                        source: Box::new(obj.clone()),
                        index: 0,
                        transformer: Some(Box::new(args[0].clone())),
                        filter_fn: None,
                        take_count: None,
                    },
                    Value::Array(_) => {
                        // Convert array to iterator with map
                        Value::Iterator {
                            source: Box::new(obj),
                            index: 0,
                            transformer: Some(Box::new(args[0].clone())),
                            filter_fn: None,
                            take_count: None,
                        }
                    }
                    _ => {
                        Value::Error("map() can only be called on iterators or arrays".to_string())
                    }
                }
            }
            "take" if args.len() == 1 => {
                // Limit the number of items
                if let Value::Int(n) = args[0] {
                    match &obj {
                        Value::Iterator {
                            source,
                            index,
                            transformer,
                            filter_fn,
                            take_count: _,
                        } => Value::Iterator {
                            source: source.clone(),
                            index: *index,
                            transformer: transformer.clone(),
                            filter_fn: filter_fn.clone(),
                            take_count: Some(n as usize),
                        },
                        Value::Array(_) => Value::Iterator {
                            source: Box::new(obj),
                            index: 0,
                            transformer: None,
                            filter_fn: None,
                            take_count: Some(n as usize),
                        },
                        _ => Value::Error(
                            "take() can only be called on iterators or arrays".to_string(),
                        ),
                    }
                } else {
                    Value::Error("take() requires an integer argument".to_string())
                }
            }
            "collect" if args.is_empty() => {
                // Collect iterator into an array
                self.collect_iterator(obj)
            }
            "next" if args.is_empty() => {
                // Get next value from iterator
                self.iterator_next(obj)
            }
            _ => {
                // Check if it's a struct method
                match obj {
                    Value::Struct { name, fields } => {
                        if let Some(Value::StructDef { name: _, field_names: _, methods }) =
                            self.env.get(&name)
                        {
                            if let Some(Value::Function(params, body, _captured_env)) =
                                methods.get(method)
                            {
                                if let Some(error) = self.validate_struct_method_arity(
                                    &name,
                                    method,
                                    params,
                                    args.len(),
                                ) {
                                    return error;
                                }

                                self.env.push_scope();

                                let has_self_param =
                                    params.first().map(|param| param == "self").unwrap_or(false);

                                if has_self_param {
                                    self.env.define(
                                        "self".to_string(),
                                        Value::Struct {
                                            name: name.clone(),
                                            fields: fields.clone(),
                                        },
                                    );

                                    for (index, param) in params.iter().skip(1).enumerate() {
                                        if let Some(arg) = args.get(index) {
                                            self.env.define(param.clone(), arg.clone());
                                        }
                                    }
                                } else {
                                    for (field_name, field_value) in fields.iter() {
                                        self.env.define(field_name.clone(), field_value.clone());
                                    }

                                    for (index, param) in params.iter().enumerate() {
                                        if let Some(arg) = args.get(index) {
                                            self.env.define(param.clone(), arg.clone());
                                        }
                                    }
                                }

                                if let Err(error) = self.with_function_context(
                                    &format!("{}.{}", name, method),
                                    |interp| interp.eval_stmts(&body.get()),
                                ) {
                                    self.env.pop_scope();
                                    return error;
                                }

                                let result =
                                    if let Some(Value::Return(value)) = self.return_value.clone() {
                                        self.return_value = None;
                                        *value
                                    } else if let Some(Value::Error(message)) =
                                        self.return_value.clone()
                                    {
                                        Value::Error(message)
                                    } else {
                                        self.return_value = None;
                                        Value::Null
                                    };

                                self.env.pop_scope();

                                return result;
                            }

                            if let Some(Value::GeneratorDef(params, body, captured)) =
                                methods.get(method)
                            {
                                let receiver =
                                    Value::Struct { name: name.clone(), fields: fields.clone() };
                                return self.create_struct_generator_method(
                                    receiver, &name, &fields, method, params, body, captured, &args,
                                );
                            }
                        }

                        Value::Error(format!("Unknown method: {}", method))
                    }
                    _ => Value::Error(format!("Unknown method: {}", method)),
                }
            }
        }
    }

    /// Collect all values from an iterator into an array
    fn collect_iterator(&mut self, mut iterator: Value) -> Value {
        let mut result = Vec::new();

        loop {
            match &mut iterator {
                Value::Iterator { source, index, transformer, filter_fn, take_count } => {
                    // Check if we've reached the take limit
                    if let Some(limit) = take_count {
                        if result.len() >= *limit {
                            return Value::Array(Arc::new(result));
                        }
                    }

                    // Get next item from source
                    match source.as_mut() {
                        Value::Array(items) => {
                            // Find next item that passes filter
                            loop {
                                if *index >= items.len() {
                                    // No more items
                                    return Value::Array(Arc::new(result));
                                }

                                let mut item = items[*index].clone();
                                *index += 1;

                                // Apply filter if present
                                if let Some(filter) = filter_fn {
                                    let args_vec = vec![item.clone()];
                                    let filter_result =
                                        self.call_user_function(filter.as_ref(), &args_vec);
                                    match filter_result {
                                        Value::Bool(true) => {
                                            // Item passes filter - continue processing
                                        }
                                        _ => {
                                            // Item filtered out, try next
                                            continue;
                                        }
                                    }
                                }

                                // Apply transformer if present
                                if let Some(trans) = transformer {
                                    let args_vec = vec![item];
                                    item = self.call_user_function(trans.as_ref(), &args_vec);
                                }

                                result.push(item);

                                // Check take limit after adding
                                if let Some(limit) = take_count {
                                    if result.len() >= *limit {
                                        return Value::Array(Arc::new(result));
                                    }
                                }

                                break; // Found one item, continue outer loop
                            }
                        }
                        Value::Generator { .. } => {
                            // Get next value from generator
                            let next_option = self.generator_next(source);
                            match next_option {
                                Value::Option { is_some: true, value } => {
                                    let mut item = *value;

                                    // Apply filter if present
                                    if let Some(filter) = filter_fn {
                                        let args_vec = vec![item.clone()];
                                        let filter_result =
                                            self.call_user_function(filter.as_ref(), &args_vec);
                                        match filter_result {
                                            Value::Bool(false) => {
                                                // Item filtered out, try next iteration of outer loop
                                                continue;
                                            }
                                            _ => {}
                                        }
                                    }

                                    // Apply transformer if present
                                    if let Some(trans) = transformer {
                                        let args_vec = vec![item];
                                        item = self.call_user_function(trans.as_ref(), &args_vec);
                                    }

                                    result.push(item);

                                    // Check take limit after adding
                                    if let Some(limit) = take_count {
                                        if result.len() >= *limit {
                                            return Value::Array(Arc::new(result));
                                        }
                                    }
                                    // Continue to next iteration of outer loop
                                }
                                Value::Option { is_some: false, .. } => {
                                    // Generator exhausted
                                    return Value::Array(Arc::new(result));
                                }
                                error @ (Value::Error(_) | Value::ErrorObject { .. }) => {
                                    return error;
                                }
                                _ => {
                                    return Value::Error(
                                        "Unexpected value from generator".to_string(),
                                    );
                                }
                            }
                        }
                        Value::Iterator { .. } => {
                            // Materialize nested iterator state once, then continue processing.
                            let materialized = self.collect_iterator((**source).clone());
                            match materialized {
                                Value::Array(items) => {
                                    *source = Box::new(Value::Array(items));
                                    *index = 0;
                                    continue;
                                }
                                Value::Error(msg) => return Value::Error(msg),
                                _ => {
                                    return Value::Error(
                                        "Invalid nested iterator source".to_string(),
                                    );
                                }
                            }
                        }
                        _ => {
                            return Value::Error("Invalid iterator source".to_string());
                        }
                    }
                }
                _ => {
                    return Value::Error("collect() can only be called on iterators".to_string());
                }
            }
        }
    }

    fn generator_next(&mut self, generator: &mut Value) -> Value {
        self.resume_generator(generator)
    }

    /// Get the next value from an iterator
    fn iterator_next(&mut self, mut iterator: Value) -> Value {
        match &mut iterator {
            Value::Iterator { source, index, transformer, filter_fn, take_count } => {
                loop {
                    // Check if we've reached the take limit
                    if let Some(limit) = take_count {
                        if *index >= *limit {
                            return Value::Option { is_some: false, value: Box::new(Value::Null) };
                        }
                    }

                    // Get next item from source
                    match source.as_mut() {
                        Value::Array(items) => {
                            // Find next item that passes filter
                            while *index < items.len() {
                                let mut item = items[*index].clone();
                                *index += 1;

                                // Apply filter if present
                                if let Some(filter) = filter_fn {
                                    let args_vec = vec![item.clone()];
                                    let filter_result =
                                        self.call_user_function(filter.as_ref(), &args_vec);
                                    match filter_result {
                                        Value::Bool(true) => {}
                                        _ => continue,
                                    }
                                }

                                // Apply transformer if present
                                if let Some(trans) = transformer {
                                    let args_vec = vec![item];
                                    item = self.call_user_function(trans.as_ref(), &args_vec);
                                }

                                return Value::Option { is_some: true, value: Box::new(item) };
                            }
                            // No more items
                            return Value::Option { is_some: false, value: Box::new(Value::Null) };
                        }
                        Value::Generator { .. } => {
                            // Delegate to generator_next
                            let result = self.generator_next(source);

                            // Apply transformer if present and we got a value
                            match result {
                                Value::Option { is_some: true, value } => {
                                    let mut item = *value;

                                    // Apply filter if present
                                    if let Some(filter) = filter_fn {
                                        let args_vec = vec![item.clone()];
                                        let filter_result =
                                            self.call_user_function(filter.as_ref(), &args_vec);
                                        match filter_result {
                                            Value::Bool(false) => {
                                                // Filtered generator items should continue to the next yield.
                                                continue;
                                            }
                                            _ => {}
                                        }
                                    }

                                    // Apply transformer if present
                                    if let Some(trans) = transformer {
                                        let args_vec = vec![item];
                                        item = self.call_user_function(trans.as_ref(), &args_vec);
                                    }

                                    *index += 1;
                                    return Value::Option { is_some: true, value: Box::new(item) };
                                }
                                Value::Option { is_some: false, .. } => {
                                    return Value::Option {
                                        is_some: false,
                                        value: Box::new(Value::Null),
                                    };
                                }
                                other => return other,
                            }
                        }
                        Value::Iterator { .. } => {
                            // Materialize nested iterator state once, then continue processing.
                            let materialized = self.collect_iterator((**source).clone());
                            match materialized {
                                Value::Array(items) => {
                                    *source = Box::new(Value::Array(items));
                                    *index = 0;
                                    continue;
                                }
                                Value::Error(msg) => return Value::Error(msg),
                                _ => {
                                    return Value::Error(
                                        "Invalid nested iterator source".to_string(),
                                    )
                                }
                            }
                        }
                        _ => return Value::Error("Invalid iterator source".to_string()),
                    }
                }
            }
            _ => Value::Error("next() can only be called on iterators".to_string()),
        }
    }

    /// Converts a runtime value to a string for display
    fn stringify_value(value: &Value) -> String {
        let mut text = String::new();
        Self::append_value_text(&mut text, value);
        text
    }

    fn append_value_text(text: &mut String, value: &Value) {
        Self::write_value_text(text, value).expect("writing to a String cannot fail");
    }

    fn write_value_text(text: &mut String, value: &Value) -> std::fmt::Result {
        use std::fmt::Write as _;

        match value {
            Value::Str(s) => text.push_str(s),
            Value::Secret(_) => text.push_str("***"),
            Value::Int(n) => text.push_str(itoa::Buffer::new().format(*n)),
            Value::Float(n) => write!(text, "{n}")?,
            Value::Bool(b) => text.push_str(if *b { "true" } else { "false" }),
            Value::Null => text.push_str("null"),
            Value::Tagged { tag, fields } => {
                text.push_str(tag);
                if !fields.is_empty() {
                    text.push('(');
                    // Positional tag fields must print in constructor order.
                    let values = (0..fields.len()).filter_map(|i| fields.get(&format!("${i}")));
                    Self::write_value_list(text, values, ",")?;
                    text.push(')');
                }
            }
            Value::Struct { name, fields } => {
                write!(text, "{name} {{ ")?;
                let mut entries: Vec<_> = fields.iter().collect();
                entries.sort_unstable_by(|(left, _), (right, _)| left.cmp(right));
                Self::write_value_fields(text, entries, false)?;
                text.push_str(" }");
            }
            Value::Array(elements) => {
                text.push('[');
                Self::write_value_list(text, elements.iter(), ", ")?;
                text.push(']');
            }
            Value::Dict(map) => {
                text.push('{');
                let mut entries: Vec<_> = map.iter().collect();
                entries.sort_unstable_by(|(left, _), (right, _)| left.cmp(right));
                Self::write_value_fields(text, entries, true)?;
                text.push('}');
            }
            Value::FixedDict { keys, values } => {
                text.push('{');
                let mut entries: Vec<_> = keys.iter().zip(values.iter()).collect();
                entries.sort_by(|(left, _), (right, _)| left.cmp(right));
                Self::write_value_fields(text, entries, true)?;
                text.push('}');
            }
            Value::IntDict(dict) => {
                text.push('{');
                let mut entries: Vec<_> = dict.iter().collect();
                entries.sort_unstable_by_key(|(key, _)| **key);
                Self::write_value_fields(text, entries, true)?;
                text.push('}');
            }
            Value::DenseIntDict(values) => {
                text.push('{');
                Self::write_value_fields(text, values.iter().enumerate(), true)?;
                text.push('}');
            }
            Value::DenseIntDictInt(values) => {
                text.push('{');
                let entries = values.iter().map(|value| value.map_or(Value::Null, Value::Int));
                Self::write_value_fields(text, entries.enumerate(), true)?;
                text.push('}');
            }
            Value::DenseIntDictIntFull(values) => {
                text.push('{');
                let entries = values.iter().copied().map(Value::Int);
                Self::write_value_fields(text, entries.enumerate(), true)?;
                text.push('}');
            }
            Value::Return(inner) => Self::write_value_text(text, inner)?,
            Value::Error(message) | Value::ErrorObject { message, .. } => {
                write!(text, "Error: {message}")?;
            }
            Value::NativeFunction(name) => write!(text, "<native function: {name}>")?,
            Value::Result { is_ok, value } => {
                text.push_str(if *is_ok { "Ok(" } else { "Err(" });
                Self::write_value_text(text, value)?;
                text.push(')');
            }
            Value::Option { is_some, value } => {
                if *is_some {
                    text.push_str("Some(");
                    Self::write_value_text(text, value)?;
                    text.push(')');
                } else {
                    text.push_str("None");
                }
            }
            Value::GeneratorDef(params, ..) => {
                write!(text, "<generator function with {} params>", params.len())?;
            }
            Value::Generator { params, state } => {
                if state.lock().unwrap_or_else(|p| p.into_inner()).exhausted {
                    write!(text, "<exhausted generator ({} params)>", params.len())?;
                } else {
                    write!(text, "<generator ({} params)>", params.len())?;
                }
            }
            Value::Iterator { .. } => text.push_str("<iterator>"),
            _ => text.push_str("<unknown>"),
        }
        Ok(())
    }

    fn write_value_list<'a>(
        text: &mut String,
        values: impl IntoIterator<Item = &'a Value>,
        separator: &str,
    ) -> std::fmt::Result {
        for (index, value) in values.into_iter().enumerate() {
            if index != 0 {
                text.push_str(separator);
            }
            Self::write_value_text(text, value)?;
        }
        Ok(())
    }

    fn write_value_fields<K: std::fmt::Display, V: std::borrow::Borrow<Value>>(
        text: &mut String,
        entries: impl IntoIterator<Item = (K, V)>,
        quote_keys: bool,
    ) -> std::fmt::Result {
        use std::fmt::Write as _;

        for (index, (key, value)) in entries.into_iter().enumerate() {
            if index != 0 {
                text.push_str(", ");
            }
            if quote_keys {
                write!(text, "\"{key}\": ")?;
            } else {
                write!(text, "{key}: ")?;
            }
            Self::write_value_text(text, value.borrow())?;
        }
        Ok(())
    }

    /// Cleanup method to rollback any active transactions before interpreter is dropped
    /// This prevents hanging when SQLite connections are dropped while in transaction
    pub fn cleanup(&mut self) {
        #[cfg(feature = "runtime-db")]
        {
            // Get all variables from the environment
            let var_names = self.env.explicit_binding_names();

            for var_name in var_names {
                if let Some(Value::Database { connection, db_type, in_transaction, .. }) =
                    self.env.get(&var_name)
                {
                    // Check if in transaction
                    let is_in_trans = {
                        match in_transaction.lock() {
                            Ok(in_trans) => *in_trans,
                            Err(_) => false,
                        }
                    };

                    if is_in_trans {
                        // Rollback the transaction
                        match (connection, db_type.as_str()) {
                            (DatabaseConnection::Sqlite(conn_arc), "sqlite") => {
                                if let Ok(conn) = conn_arc.lock() {
                                    let _ = conn.execute("ROLLBACK", []);
                                }
                            }
                            (DatabaseConnection::Postgres(client_arc), "postgres") => {
                                async_runtime::AsyncRuntime::run_runtime_safe_blocking(|| {
                                    if let Ok(mut client) = client_arc.lock() {
                                        let _ = client.execute("ROLLBACK", &[]);
                                    }
                                });
                            }
                            (DatabaseConnection::Mysql(conn_arc), "mysql") => {
                                if let Ok(mut conn) = conn_arc.lock() {
                                    let conn = &mut *conn;
                                    let _ = async_runtime::AsyncRuntime::block_on(async {
                                        conn.query_drop("ROLLBACK").await
                                    });
                                }
                            }
                            _ => {}
                        }

                        // Update transaction flag
                        if let Ok(mut in_trans) = in_transaction.lock() {
                            *in_trans = false;
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod task_capture_global_lifetime_tests {
    use super::*;

    #[test]
    fn bridge_global_reads_borrow_values_and_copies_remain_snapshots() {
        let mut interpreter = Interpreter::new();
        let owner = Arc::new(Mutex::new(Environment::new()));
        let missing = Arc::new(Mutex::new(Environment::new()));
        let values = Arc::new(vec![Value::Int(1)]);
        let mut snapshot = Environment::new();
        snapshot.define("items".into(), Value::Array(values.clone()));
        interpreter.remember_task_capture_globals(&owner, &snapshot);
        let owners = Arc::strong_count(&values);
        let mut destination = Environment::new();
        assert_eq!(
            interpreter.with_task_capture_globals(&owner, |globals| {
                assert_eq!(Arc::strong_count(&values), owners);
                assert!(globals.shares_global_source(&snapshot));
                destination.copy_global_scope_from(globals);
                true
            }),
            Some(true)
        );
        let mut called = false;
        assert_eq!(
            interpreter.with_task_capture_globals(&missing, |_| {
                called = true;
            }),
            None
        );
        assert!(!called);
        let Some(Value::Array(mut changed)) = destination.get("items") else {
            panic!("array snapshot expected");
        };
        Arc::make_mut(&mut changed)[0] = Value::Int(9);
        destination.assign_checked("items".into(), Value::Array(changed)).unwrap();
        assert!(matches!(
            interpreter.with_task_capture_globals(&owner, |globals| globals.get("items")),
            Some(Some(Value::Array(items))) if matches!(items[0], Value::Int(1))
        ));
    }

    #[test]
    fn bridge_checkpoints_release_owners_and_keep_nested_updates() {
        let mut interpreter = Interpreter::new();
        let owner = Arc::new(Mutex::new(Environment::new()));
        let other = Arc::new(Mutex::new(Environment::new()));
        let mut snapshot = Environment::new();
        snapshot.define("value".into(), Value::Int(1));
        let outer = interpreter.capture_globals_checkpoint();
        interpreter.remember_task_capture_globals(&owner, &snapshot);
        assert_eq!(Arc::strong_count(&owner), 2);
        let inner = interpreter.capture_globals_checkpoint();
        interpreter.remember_task_capture_globals(&other, &snapshot);
        snapshot.assign_checked("value".into(), Value::Int(9)).unwrap();
        interpreter.remember_task_capture_globals(&owner, &snapshot);
        interpreter.restore_capture_globals_checkpoint(inner);
        assert_eq!(Arc::strong_count(&other), 1);
        assert!(matches!(
            interpreter.with_task_capture_globals(&owner, |globals| globals.get("value")),
            Some(Some(Value::Int(9)))
        ));
        interpreter.restore_capture_globals_checkpoint(outer);
        assert!(interpreter.task_capture_globals.is_none());
        assert_eq!(Arc::strong_count(&owner), 1);
    }
}

#[cfg(test)]
mod helper_ownership_tests {
    use super::*;

    #[test]
    fn helper_rebinding_reuses_unique_argument_buffer() {
        let source = r#"
            func edit(a, i) { mut b := a b[i] = 7 return b }
            func work(x) {
                mut i := 0
                while i < 64 { x = edit(x, i) i += 1 }
                return x
            }
        "#;
        let statements =
            crate::parser::Parser::new(crate::lexer::tokenize(source).unwrap()).parse();
        let mut interpreter = Interpreter::new();
        interpreter.eval_stmts(&statements);
        let function = interpreter.env.get("work").unwrap();
        let values = Arc::new(vec![Value::Int(0); 10_000]);
        let buffer = values.as_ptr();
        let Value::Array(result) =
            interpreter.call_user_function_owned(&function, vec![Value::Array(values)])
        else {
            panic!()
        };
        assert_eq!(result.as_ptr(), buffer, "helper copied uniquely owned array");
        assert!(result[..64].iter().all(|v| matches!(v, Value::Int(7))));
    }
}

#[cfg(test)]
mod boundary_dictionary_tests {
    use super::*;

    #[test]
    fn interpreter_consumes_all_dictionary_representations_without_materialization() {
        let cases = vec![
            Value::dict(
                [("0".into(), Value::Int(7)), ("1".into(), Value::Int(8))].into_iter().collect(),
            ),
            Value::FixedDict {
                keys: Arc::new(vec!["0".into(), "1".into()]),
                values: vec![Value::Int(7), Value::Int(8)].into(),
            },
            Value::IntDict(Arc::new(
                [(0, Value::Int(7)), (1, Value::Int(8))].into_iter().collect(),
            )),
            Value::DenseIntDict(Arc::new(vec![Value::Int(7), Value::Int(8)])),
            Value::DenseIntDictInt(Arc::new(vec![Some(7), Some(8)])),
            Value::DenseIntDictIntFull(Arc::new(vec![7, 8])),
        ];
        let source = r#"
            assert_equal(d[0], 7)
            assert_equal(d["1"], 8)
            let nested := [d]
            assert_equal(nested[0][0], 7)
            mut count := 0
            for key in d { count += 1 }
            assert_equal(count, 2)
            assert_equal({...d}, {"0": 7, "1": 8})
            let {...rest} := d
            assert_equal(rest, {"0": 7, "1": 8})
            mut copy := d
            copy[0] = 99
            assert_equal(copy[0], 99)
            assert_equal(d[0], 7)
            mut caught := false
            try { let missing := d["01"] } except e { caught = true }
            assert(caught)
        "#;
        let parsed = crate::parser::Parser::new(crate::lexer::tokenize(source).unwrap())
            .parse_with_diagnostics();
        assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
        for value in cases {
            let mut interpreter = Interpreter::new();
            interpreter.env.define("d".into(), value);
            interpreter.eval_stmts(&parsed.stmts);
            assert!(interpreter.return_value.is_none(), "{:?}", interpreter.return_value);
        }
    }

    #[test]
    fn dictionary_lookup_preserves_null_and_canonical_keys() {
        let value = Value::DenseIntDictInt(Arc::new(vec![None, Some(7)]));
        assert!(matches!(value.dictionary_get("0"), Some(Value::Null)));
        for missing in ["-1", "01", "+1", "-0", "2"] {
            assert!(value.dictionary_get(missing).is_none(), "{missing}");
        }
        for empty in [
            Value::FixedDict { keys: Arc::new(vec![]), values: vec![].into() },
            Value::IntDict(Arc::new(Default::default())),
            Value::DenseIntDict(Arc::new(vec![])),
            Value::DenseIntDictInt(Arc::new(vec![])),
            Value::DenseIntDictIntFull(Arc::new(vec![])),
        ] {
            assert!(!empty.is_truthy());
        }
    }

    #[test]
    fn dictionary_index_lookup_keeps_numeric_limits_and_lazy_error_diagnostics() {
        let map = Value::Dict(Arc::new(
            [
                (Arc::from("null"), Value::Null),
                (Arc::from("-9223372036854775808"), Value::Int(1)),
                (Arc::from("9223372036854775807"), Value::Int(2)),
                (Arc::from("01"), Value::Int(3)),
            ]
            .into_iter()
            .collect(),
        ));
        assert!(matches!(Interpreter::index_value(&map, &Value::str_ref("null")), Value::Null));
        for (index, expected) in [(i64::MIN, 1), (i64::MAX, 2)] {
            assert!(
                matches!(Interpreter::index_value(&map, &Value::Int(index)), Value::Int(v) if v == expected)
            );
        }
        assert!(matches!(Interpreter::index_value(&map, &Value::str_ref("01")), Value::Int(3)));
        assert!(
            matches!(Interpreter::index_value(&map, &Value::Int(1)), Value::Error(e) if e == "Missing map key: 1")
        );
        assert!(
            matches!(Interpreter::index_value(&map, &Value::str_ref("missing\n\"key")), Value::Error(e) if e == "Missing map key: \"missing\\n\\\"key\"")
        );
        assert!(
            matches!(Interpreter::index_value(&map, &Value::Float(1.0)), Value::Error(e) if e == "Invalid index operation")
        );
    }
}

#[cfg(test)]
mod sparse_activation_layout_tests {
    use super::{CapturedGlobals, Environment, EnvironmentActivation};
    use std::sync::{Arc, Mutex};
    #[test]
    fn batching_flag_preserves_activation_layout() {
        #[allow(dead_code)]
        struct Previous {
            globals: CapturedGlobals,
            capture: Option<(Arc<Mutex<Environment>>, usize)>,
            caller: Environment,
        }
        assert_eq!(std::mem::size_of::<Previous>(), std::mem::size_of::<EnvironmentActivation>());
        assert_eq!(std::mem::align_of::<Previous>(), std::mem::align_of::<EnvironmentActivation>());
    }
}

#[cfg(test)]
#[test]
fn nested_spill_policy_keeps_activation_layout() {
    #[allow(dead_code)]
    struct Previous {
        allow_multi_key: bool,
        globals: CapturedGlobals,
        capture: Option<(Arc<Mutex<Environment>>, usize)>,
        caller: Environment,
    }
    assert_eq!(std::mem::size_of::<Previous>(), std::mem::size_of::<EnvironmentActivation>());
    assert_eq!(std::mem::align_of::<Previous>(), std::mem::align_of::<EnvironmentActivation>());
}

#[cfg(test)]
#[test]
fn collection_literal_assignment_reuses_unaliased_captured_dictionary() {
    for literal in ["[42]", "{\"value\": 42}"] {
        let mut owner = Environment::new();
        owner.set(
            "state".into(),
            Value::dict([(Arc::from("0"), Value::Int(0))].into_iter().collect()),
        );
        let original = match &owner.scopes[0]["state"] {
            Value::Dict(map) => Arc::as_ptr(map),
            _ => unreachable!(),
        };
        let owner = Arc::new(Mutex::new(owner));
        let mut interpreter = Interpreter::new();
        interpreter.env = Environment::capture_activation(&owner);
        interpreter.env.enable_indexed_publication();
        let source = format!("state[0] = {literal}");
        let statements =
            crate::parser::Parser::new(crate::lexer::tokenize(&source).unwrap()).parse();
        assert_eq!(statements.len(), 1);
        interpreter.eval_stmt(&statements[0]);
        assert!(interpreter.return_value.is_none());
        let mut owner = owner.lock().unwrap();
        interpreter.env.publish_indexed_to(&mut owner);
        let Value::Dict(map) = &owner.scopes[0]["state"] else { unreachable!() };
        assert_eq!(Arc::as_ptr(map), original, "literal {literal} detached an unaliased owner");
        match &map["0"] {
            Value::Array(items) => assert!(matches!(items[0], Value::Int(42))),
            Value::Dict(items) => assert!(matches!(items["value"], Value::Int(42))),
            other => panic!("unexpected replacement: {other:?}"),
        }
    }
}

#[cfg(test)]
#[test]
fn captured_array_batch_capacity_keeps_owner_bound_when_dictionary_proof_also_matches() {
    let source =
        "state[0]=[n] state[1]=[n] state[0]=[n] state[1]=[n] state[0]=[n] state[1]=[n] return n";
    for (owner, expected_array, expected_bound) in [
        (Value::array(vec![Value::Null; 2]), 2, 2),
        // Repeated writes need only two distinct array destinations, even when
        // the dictionary proof independently admits all six writes.
        (Value::array(vec![Value::Null; 3]), 2, 2),
        (Value::array(vec![Value::Null; 64]), 2, 2),
        (
            Value::dict(
                [(Arc::from("0"), Value::Null), (Arc::from("1"), Value::Null)]
                    .into_iter()
                    .collect(),
            ),
            0,
            6,
        ),
    ] {
        let parsed = crate::parser::Parser::new(crate::lexer::tokenize(source).unwrap())
            .parse_with_diagnostics();
        assert!(parsed.diagnostics.is_empty());
        let body = LeakyFunctionBody::new(parsed.stmts);
        let mut captured = Environment::new();
        captured.define("state".into(), owner);
        let captured = Arc::new(Mutex::new(captured));
        let mut interpreter = Interpreter::new();
        interpreter.enter_captured_function_environment(
            &captured,
            &body.get(),
            &["n".into()],
            &[Value::Int(1)],
        );
        let frame = interpreter.environment_activations.last().unwrap();
        assert_eq!(frame.array_batch_capacity(), expected_array);
        assert_eq!(frame.insertion_bound, expected_bound);
    }
}
