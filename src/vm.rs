use crate::benchmarks::profiler::runtime::{self as measurement, Metric};
// File: src/vm.rs
//
// Virtual Machine for executing Kujo bytecode.
// Stack-based VM with support for function calls, closures, and all Kujo features.

mod borrowed_fold;
mod integer_leaf;
mod integer_sort;
pub(crate) mod local_ops;
mod packed;
mod string_map;
use crate::ast::Pattern;
use crate::bytecode::{BytecodeBindingKind, BytecodeChunk, CaptureSource, Constant, OpCode};
use crate::http_request_utils;
use crate::interpreter::{
    BindingKind, DenseIntDict, DenseIntDictInt, DictMap, Environment, IntDictMap, Interpreter,
    NativeCapability, RuntimeCapabilityPolicy, Value,
};
use crate::jit::{
    invoke_compiled_fn, invoke_compiled_fn_with_arg, CompiledFn, CompiledFnInfo, JitCompiler,
    UnsupportedJitSurface,
};
use crate::runtime_limits;
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::OnceLock;
use std::sync::{Arc, Mutex};

/// JIT compilation threshold for functions
/// A function will be JIT-compiled after being called this many times
const JIT_FUNCTION_THRESHOLD: usize = 100;
mod tiering;
static HTTP_HANDLER_SEQUENCE: AtomicU64 = AtomicU64::new(1);

/// Stable identifier for a suspendable VM execution context.
pub type VmContextId = u64;

const VM_SUSPEND_ERROR_PREFIX: &str = "__VM_SUSPENDED_CONTEXT__:";

/// Result of cooperative VM execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VmExecutionResult {
    Completed,
    Suspended { context_id: VmContextId },
}

/// Result of a single scheduler round over registered execution contexts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VmSchedulerRoundResult {
    /// Number of contexts that completed during this round.
    pub completed_contexts: usize,
    /// Number of contexts that remain pending after this round.
    pub pending_contexts: usize,
}

/// Upvalue: heap-allocated captured variable for closures
#[derive(Debug, Clone)]
/// Upvalue - captured variable for closures
/// Infrastructure for closure variable capture
struct Upvalue {
    /// The captured value
    value: Arc<Mutex<Value>>,

    /// Whether the upvalue is still on the stack (false) or has been closed (true)
    #[allow(dead_code)] // Exposed for regression assertions around closure state.
    is_closed: bool,
}

/// Virtual Machine for executing bytecode
pub struct VM {
    pub(crate) disposable_cli: bool,
    /// Value stack for computation
    stack: Vec<Value>,

    /// Call frames for function calls
    pub(crate) call_frames: Vec<CallFrame>,

    /// Global environment (must be Mutex for interior mutability)
    globals: Arc<Mutex<Environment>>,

    /// Current instruction pointer
    ip: usize,

    /// Current bytecode chunk
    chunk: BytecodeChunk,

    /// Interpreter instance for calling native functions
    interpreter: Interpreter,
    /// Callback VMs resolve bytecode globals directly; defer the interpreter
    /// snapshot until an interpreter-dependent path actually needs it.
    interpreter_env_pending: bool,
    /// Conservative by default; pure leaf callbacks can skip bridge state transfers.
    callback_needs_interpreter_state: bool,

    /// Upvalues (captured variables) - indexed by upvalue ID
    /// These are heap-allocated shared references to captured variables
    upvalues: Vec<Upvalue>,

    /// Exception handler stack for try/catch blocks
    /// Tracks nested try blocks and their catch handlers
    exception_handlers: Vec<ExceptionHandlerFrame>,

    /// JIT compiler for hot code paths
    jit_compiler: Option<Box<JitCompiler>>,

    /// JIT enabled flag (can be disabled for debugging)
    jit_enabled: bool,
    warmup: Option<Box<tiering::Warmup>>,
    grouped_indices: Mutex<borrowed_fold::IndexView>,
    text_columns: Mutex<borrowed_fold::Columns>,
    // Weak identities cache only successful nested-write depth validation. Every
    // Arc::make_mut dissociates weak identities, so other mutation paths invalidate it.
    path_depth_valid: crate::interpreter::assignment::DepthCache,

    /// Function call stack for error reporting (tracks function names)
    function_call_stack: Vec<String>,

    /// Function call counts for JIT compilation threshold
    /// Maps code identity to number of times it has been called
    function_call_counts: HashMap<u64, usize>,

    /// Cache of JIT-compiled functions
    /// Maps immutable code identity to compiled native code
    compiled_functions: HashMap<u64, CompiledFn>,

    /// Enhanced cache with direct-arg variants for recursive functions
    /// Maps immutable code identity to CompiledFnInfo (includes both standard and direct-arg)
    compiled_fn_info: HashMap<u64, CompiledFnInfo>,

    /// Cache of var_names for JIT-compiled functions
    /// This avoids re-computing hash mappings on every call
    jit_var_names_cache: HashMap<u64, Arc<HashMap<u64, String>>>,

    /// Current recursion depth (for optimization and debugging)
    recursion_depth: usize,
    // Active native host frames; deliberately separate from restorable VM frames.
    native_call_depth: usize,
    /// Inactive native root stores. Active recursive calls exclusively own their
    /// store; this pool retains capacity only after the invocation has unwound.
    #[cfg(feature = "runtime-jit")]
    native_root_pool: Vec<crate::native_owned::NativeCallRoots>,
    /// Empty buffers only; active calls own their argument storage exclusively.
    #[cfg(feature = "runtime-jit")]
    native_argument_pool: Vec<Vec<Value>>,
    frame_slot_pool: Vec<FrameSlotStorage>,

    /// Maximum recursion depth observed (for profiling)
    max_recursion_depth: usize,

    /// Inline cache for function calls at specific call sites
    /// Key: (chunk_id, instruction_pointer) uniquely identifies a call site
    /// Value: Cached function pointer and metadata for fast dispatch
    inline_cache: HashMap<CallSiteId, InlineCacheEntry>,

    /// Cache of integer keys converted to strings for dict operations
    int_key_cache: HashMap<i64, Arc<str>>,

    /// Object stack for JIT non-int values (strings, dicts)
    jit_obj_stack: Vec<Value>,

    /// Tokio runtime handle for spawning async tasks
    /// This allows the VM to spawn truly concurrent async tasks
    runtime_handle: Option<tokio::runtime::Handle>,
    task_async_entry: bool,

    /// Saved execution contexts used for cooperative VM context switching.
    execution_contexts: HashMap<VmContextId, VmExecutionSnapshot>,

    /// Currently active execution context ID, if any.
    active_execution_context: Option<VmContextId>,

    /// Monotonic context ID generator.
    next_execution_context_id: VmContextId,

    /// Enables cooperative suspend/resume semantics for Await.
    cooperative_suspend_enabled: bool,

    /// Skip reset branch on the next execute() call (used for resume paths).
    skip_execute_reset_once: bool,

    generator_mode: bool,
    generator_yielded: Option<Value>,
    generator_resume_depth: usize,
}

/// Unique identifier for a call site (location in bytecode where a Call occurs)
/// Used as key for inline cache lookups
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct CallSiteId {
    /// Unique identifier for the chunk/function containing this call site
    /// Code identity distinguishes same-name and anonymous callers
    chunk_id: u64,
    /// Instruction pointer within the chunk where the Call opcode is
    ip: usize,
}

static HASHMAP_PROFILE_ENABLED: OnceLock<bool> = OnceLock::new();
static HASHMAP_GET_INTDICT: AtomicU64 = AtomicU64::new(0);
static HASHMAP_GET_DENSE: AtomicU64 = AtomicU64::new(0);
static HASHMAP_GET_DENSE_INT: AtomicU64 = AtomicU64::new(0);
static HASHMAP_GET_DICT_INTKEY: AtomicU64 = AtomicU64::new(0);
static HASHMAP_SET_INTDICT: AtomicU64 = AtomicU64::new(0);
static HASHMAP_SET_DENSE: AtomicU64 = AtomicU64::new(0);
static HASHMAP_SET_DENSE_INT: AtomicU64 = AtomicU64::new(0);
static HASHMAP_SET_DICT_INTKEY: AtomicU64 = AtomicU64::new(0);

fn hashmap_profile_enabled() -> bool {
    *HASHMAP_PROFILE_ENABLED.get_or_init(|| std::env::var("KUJO_HASHMAP_PROFILE").is_ok())
}

fn hashmap_profile_bump(counter: &AtomicU64) {
    if hashmap_profile_enabled() {
        counter.fetch_add(1, Ordering::Relaxed);
    }
}

pub(crate) fn hashmap_profile_bump_get_intdict() {
    hashmap_profile_bump(&HASHMAP_GET_INTDICT);
}

pub(crate) fn hashmap_profile_bump_get_dense() {
    hashmap_profile_bump(&HASHMAP_GET_DENSE);
}

pub(crate) fn hashmap_profile_bump_get_dense_int() {
    hashmap_profile_bump(&HASHMAP_GET_DENSE_INT);
}

pub(crate) fn hashmap_profile_bump_get_dict_intkey() {
    hashmap_profile_bump(&HASHMAP_GET_DICT_INTKEY);
}

pub(crate) fn hashmap_profile_bump_set_intdict() {
    hashmap_profile_bump(&HASHMAP_SET_INTDICT);
}

pub(crate) fn hashmap_profile_bump_set_dense() {
    hashmap_profile_bump(&HASHMAP_SET_DENSE);
}

pub(crate) fn hashmap_profile_bump_set_dense_int() {
    hashmap_profile_bump(&HASHMAP_SET_DENSE_INT);
}

pub(crate) fn hashmap_profile_bump_set_dict_intkey() {
    hashmap_profile_bump(&HASHMAP_SET_DICT_INTKEY);
}

fn hashmap_profile_print() {
    if !hashmap_profile_enabled() {
        return;
    }

    eprintln!("=== HASHMAP PROFILE ===");
    eprintln!("GET IntDict: {}", HASHMAP_GET_INTDICT.load(Ordering::Relaxed));
    eprintln!("GET DenseIntDict: {}", HASHMAP_GET_DENSE.load(Ordering::Relaxed));
    eprintln!("GET DenseIntDictInt: {}", HASHMAP_GET_DENSE_INT.load(Ordering::Relaxed));
    eprintln!("GET Dict(IntKey): {}", HASHMAP_GET_DICT_INTKEY.load(Ordering::Relaxed));
    eprintln!("SET IntDict: {}", HASHMAP_SET_INTDICT.load(Ordering::Relaxed));
    eprintln!("SET DenseIntDict: {}", HASHMAP_SET_DENSE.load(Ordering::Relaxed));
    eprintln!("SET DenseIntDictInt: {}", HASHMAP_SET_DENSE_INT.load(Ordering::Relaxed));
    eprintln!("SET Dict(IntKey): {}", HASHMAP_SET_DICT_INTKEY.load(Ordering::Relaxed));
}

struct HashMapProfileGuard {
    enabled: bool,
}

impl HashMapProfileGuard {
    fn new() -> Self {
        Self { enabled: hashmap_profile_enabled() }
    }
}

impl Drop for HashMapProfileGuard {
    fn drop(&mut self) {
        if self.enabled {
            hashmap_profile_print();
        }
    }
}

impl CallSiteId {
    fn new(chunk_id: u64, ip: usize) -> Self {
        Self { chunk_id, ip }
    }
}

/// Cached information for a call site to enable fast function dispatch
#[derive(Clone)]
struct InlineCacheEntry {
    /// The expected immutable code identity at this call site
    /// Used to validate cache hit (guard against function reassignment)
    expected_code_id: u64,

    /// Cached JIT-compiled function pointer (if available)
    /// None if function is not JIT-compiled yet
    compiled_fn: Option<CompiledFn>,

    /// Cached var_names HashMap for this function (avoids rebuilding on every call)
    var_names: HashMap<u64, String>,

    /// Cache hit count (for profiling and debugging)
    hit_count: usize,

    /// Cache miss count (for profiling - indicates polymorphic call sites)
    miss_count: usize,
}

impl InlineCacheEntry {
    fn new(code_id: u64, compiled_fn: Option<CompiledFn>, var_names: HashMap<u64, String>) -> Self {
        Self { expected_code_id: code_id, compiled_fn, var_names, hit_count: 0, miss_count: 0 }
    }
}

/// Exception handler frame for active try blocks
#[derive(Debug, Clone)]
struct ExceptionHandlerFrame {
    /// Instruction pointer for catch block
    catch_ip: usize,

    /// Stack size when entering try block (for unwinding)
    stack_offset: usize,

    /// Call frame depth when entering try block (for unwinding)
    frame_offset: usize,

    /// Environment scope depth owned by the caller of this try block.
    scope_depth: usize,
}

/// Snapshot of VM execution state for suspend/resume workflows.
///
/// This is the foundational data structure for async VM context switching.
/// It captures all mutable execution state required to pause and later resume
/// bytecode execution from the same instruction pointer and stack state.
#[derive(Debug, Clone)]
pub struct VmExecutionSnapshot {
    ip: usize,
    stack: Vec<Value>,
    call_frames: Vec<CallFrame>,
    chunk: BytecodeChunk,
    upvalues: Vec<Upvalue>,
    exception_handlers: Vec<ExceptionHandlerFrame>,
    function_call_stack: Vec<String>,
    function_call_counts: HashMap<u64, usize>,
    recursion_depth: usize,
    max_recursion_depth: usize,
    int_key_cache: HashMap<i64, Arc<str>>,
    jit_obj_stack: Vec<Value>,
    globals: Arc<Mutex<Environment>>,
}

/// Owned continuation of one generator instance. No caller frame or strong
/// global-environment owner is retained, so storing a generator in globals does
/// not introduce a generator -> globals -> generator ownership cycle.
#[derive(Debug, Clone)]
struct GeneratorContinuation {
    ip: usize,
    stack: Vec<Value>,
    frames: Vec<CallFrame>,
    chunk: BytecodeChunk,
    upvalues: Vec<Upvalue>,
    handlers: Vec<ExceptionHandlerFrame>,
    function_stack: Vec<String>,
    scopes: Environment,
}

#[derive(Debug, Clone)]
pub struct GeneratorState {
    continuation: Option<GeneratorContinuation>,
    pub ip: usize,
    pub is_exhausted: bool,
    running: bool,
    failure: Option<String>,
    policy: RuntimeCapabilityPolicy,
    globals: std::sync::Weak<Mutex<Environment>>,
}

type CapturedSlot = (Arc<Mutex<Value>>, BytecodeBindingKind);

#[derive(Default)]
struct FrameSlotStorage {
    values: Vec<Value>,
    kinds: Vec<BytecodeBindingKind>,
    initialized: Vec<bool>,
}

enum FrameArguments {
    Prepared(Vec<Value>),
    /// Suffix of the caller stack after removing the function.
    StackWindow(usize),
}

/// Temporary accumulator for a straight-line sequence of primitive operations.
/// Never stored in a frame or shared with a native call.
#[derive(Clone, Copy)]
enum LocalNumber {
    Int(i64),
    Float(f64),
}

impl LocalNumber {
    fn read(value: &Value) -> Option<Self> {
        match value {
            Value::Int(i) => Some(Self::Int(*i)),
            Value::Float(f) => Some(Self::Float(*f)),
            _ => None,
        }
    }

    fn as_float(self) -> f64 {
        match self {
            Self::Int(i) => i as f64,
            Self::Float(f) => f,
        }
    }

    fn value(self) -> Value {
        match self {
            Self::Int(i) => Value::Int(i),
            Self::Float(f) => Value::Float(f),
        }
    }
}

/// Call frame for function calls
#[derive(Debug, Clone)]
pub(crate) struct CallFrame {
    packed: packed::Packed,

    /// Return address (instruction pointer)
    return_ip: usize,

    /// Stack offset for this frame
    stack_offset: usize,

    /// Local environment for this frame (parameters and local variables)
    locals: HashMap<String, Value>,

    /// Binding mutability metadata for local named variables.
    locals_binding_kinds: HashMap<String, BytecodeBindingKind>,

    /// Local slot storage for fast variable access
    pub(crate) local_slots: Vec<Value>,

    /// Binding mutability metadata for local slots.
    local_slot_binding_kinds: Vec<BytecodeBindingKind>,

    /// Tracks whether a slot has been initialized at least once.
    local_slot_initialized: Vec<bool>,

    /// Captured variables (upvalues) with shared mutable state
    captured: HashMap<String, Arc<Mutex<Value>>>,

    /// Binding mutability metadata for captured variables.
    captured_binding_kinds: HashMap<String, BytecodeBindingKind>,

    /// Indexed aliases of this frame's cells, initialized only for capture access.
    captured_slots: Vec<Option<CapturedSlot>>,

    /// Previous chunk (for returning)
    prev_chunk: Option<BytecodeChunk>,
}

#[cfg(test)]
thread_local! {
    // One-shot, per-test-thread failure at the fallible backend boundary.
    static REJECT_NEXT_COMPILER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(feature = "runtime-jit")]
impl Drop for VM {
    fn drop(&mut self) {
        if let Some(compiler) = self.jit_compiler.take() {
            // SAFETY: this VM exclusively owns the compiler and all its native
            // pointer caches. Execution borrows the VM synchronously, so native
            // calls have returned before destruction. Snapshots, generators and
            // returned Values retain bytecode, not these private native pointers.
            // Dropping the remaining caches never invokes their function pointers.
            unsafe { compiler.free_vm_owned_memory() };
        }
    }
}

#[allow(dead_code)] // These VM helpers are retained for scheduler/JIT/debug follow-through paths.
impl VM {
    fn requires_closure_vm(chunk: &BytecodeChunk) -> bool {
        chunk.call_metadata().requires_closure_vm
    }

    fn capture_slot(&mut self, index: usize) -> Result<Option<CapturedSlot>, String> {
        if index >= self.chunk.upvalues.len() {
            return Err(format!("Invalid capture index: {}", index));
        }
        let frame = self.call_frames.last_mut().ok_or("Capture access requires call frame")?;
        if frame.captured_slots.is_empty() {
            frame.captured_slots = self
                .chunk
                .upvalues
                .iter()
                .map(|name| {
                    frame.captured.get(name).map(|cell| {
                        (
                            Arc::clone(cell),
                            frame
                                .captured_binding_kinds
                                .get(name)
                                .copied()
                                .unwrap_or(BytecodeBindingKind::Mutable),
                        )
                    })
                })
                .collect();
        }
        frame
            .captured_slots
            .get(index)
            .cloned()
            .ok_or_else(|| format!("Invalid frame capture index: {}", index))
    }

    fn load_capture(&mut self, index: usize) -> Result<(), String> {
        let value = if let Some((cell, _)) = self.capture_slot(index)? {
            cell.lock().map_err(|_| "Poisoned capture cell")?.clone()
        } else {
            // A runtime-created named binding can resolve to an existing global
            // instead; preserve that v1 assignment contract without guessing slots.
            let name = &self.chunk.upvalues[index];
            self.resolve_global_value(name).ok_or_else(|| Self::undefined_variable_message(name))?
        };
        self.stack.push(value);
        Ok(())
    }

    fn store_capture(&mut self, index: usize) -> Result<(), String> {
        let value = self.stack.last().ok_or("Stack underflow")?.clone();
        if let Some((cell, kind)) = self.capture_slot(index)? {
            if !matches!(kind, BytecodeBindingKind::Mutable) {
                return Err(Self::local_reassignment_error(kind, &self.chunk.upvalues[index]));
            }
            *cell.lock().map_err(|_| "Poisoned capture cell")? = value;
        } else {
            self.globals
                .lock()
                .unwrap()
                .assign_checked(self.chunk.upvalues[index].clone(), value)?;
        }
        Ok(())
    }

    fn env_binding_kind(kind: BytecodeBindingKind) -> BindingKind {
        match kind {
            BytecodeBindingKind::Mutable => BindingKind::Mutable,
            BytecodeBindingKind::LetImmutable => BindingKind::LetImmutable,
            BytecodeBindingKind::Const => BindingKind::Const,
        }
    }

    pub(crate) fn local_reassignment_error(kind: BytecodeBindingKind, name: &str) -> String {
        match kind {
            BytecodeBindingKind::Mutable => unreachable!("mutable bindings allow reassignment"),
            BytecodeBindingKind::LetImmutable => {
                format!("Cannot reassign immutable let binding: {}", name)
            }
            BytecodeBindingKind::Const => format!("Cannot reassign const binding: {}", name),
        }
    }

    #[cfg(feature = "runtime-jit")]
    pub(crate) fn native_local_initialization(
        &mut self,
        slot: i64,
        mark: bool,
    ) -> Result<bool, String> {
        let initialized = usize::try_from(slot)
            .ok()
            .and_then(|slot| self.call_frames.last_mut()?.local_slot_initialized.get_mut(slot))
            .ok_or_else(|| format!("Invalid local initialization slot: {slot}"))?;
        let previous = *initialized;
        if mark {
            *initialized = true;
        }
        Ok(previous)
    }

    pub(crate) fn local_mutation_error(kind: BytecodeBindingKind, name: &str) -> String {
        match kind {
            BytecodeBindingKind::Mutable => unreachable!("mutable bindings allow mutation"),
            BytecodeBindingKind::LetImmutable => {
                format!("Cannot mutate immutable let binding: {}", name)
            }
            BytecodeBindingKind::Const => format!("Cannot mutate const binding: {}", name),
        }
    }

    fn undefined_variable_message(name: &str) -> String {
        format!("Undefined variable: {}", name)
    }

    fn resolve_global_value(&self, name: &str) -> Option<Value> {
        if let Some(value) = self.globals.lock().unwrap().get(name) {
            return Some(value);
        }
        Interpreter::is_builtin_name(name).then(|| Value::NativeFunction(name.to_owned()))
    }

    fn value_error_message(value: &Value) -> Option<String> {
        match value {
            Value::Error(message) => Some(message.clone()),
            Value::ErrorObject { message, .. } => Some(message.clone()),
            _ => None,
        }
    }

    fn non_callable_error_message(context: &str) -> String {
        format!(
            "Cannot call non-function; {}. Pass a function, closure, or imported callable value instead.",
            context
        )
    }

    fn throw_runtime_value(&mut self, error_value: Value) -> Result<(), String> {
        let throw_stack = self.function_call_stack.clone();

        let normalized_error = match error_value {
            Value::ErrorObject { message, mut stack, line, cause } => {
                if stack.is_empty() && !throw_stack.is_empty() {
                    stack = throw_stack;
                }
                Value::ErrorObject { message, stack, line, cause }
            }
            Value::Str(message) => Value::ErrorObject {
                message: message.as_ref().clone(),
                stack: throw_stack,
                line: None,
                cause: None,
            },
            Value::Error(message) => {
                Value::ErrorObject { message, stack: throw_stack, line: None, cause: None }
            }
            Value::Struct { name, fields } => {
                let message = match fields.get("message") {
                    Some(Value::Str(msg)) => msg.as_ref().clone(),
                    _ => format!("{name} error"),
                };
                let cause = fields.get("cause").cloned().map(Box::new);
                Value::ErrorObject { message, stack: throw_stack, line: None, cause }
            }
            other => Value::ErrorObject {
                message: format!("{:?}", other),
                stack: throw_stack,
                line: None,
                cause: None,
            },
        };

        if let Some(handler) = self.exception_handlers.pop() {
            while self.call_frames.len() > handler.frame_offset {
                if let Some(frame) = self.pop_call_frame() {
                    self.function_call_stack.pop();
                    if self.recursion_depth > 0 {
                        self.recursion_depth -= 1;
                    }
                    if self.call_frames.len() == handler.frame_offset {
                        if let Some(prev_chunk) = frame.prev_chunk {
                            self.set_chunk(prev_chunk);
                        }
                    }
                }
            }

            {
                let mut globals = self.globals.lock().unwrap();
                while globals.scopes.len() > handler.scope_depth {
                    globals.pop_scope();
                }
            }
            self.stack.truncate(handler.stack_offset);
            self.stack.push(normalized_error);
            self.ip = handler.catch_ip;
            Ok(())
        } else {
            let error_msg = match normalized_error {
                Value::ErrorObject { message, .. } => message,
                Value::Error(message) => message,
                Value::Str(value) => value.as_ref().clone(),
                Value::Secret(_) => "***".to_string(),
                other => format!("Uncaught exception: {:?}", other),
            };
            Err(error_msg)
        }
    }

    pub fn new() -> Self {
        Self::with_interpreter(Interpreter::new_for_vm())
    }

    /// Start a script with constants in the VM's original global scope.
    /// Native functions resolve lazily. Embedded VMs still start empty.
    pub fn new_for_script() -> Self {
        let mut vm = Self::new();
        let globals = Arc::get_mut(&mut vm.globals)
            .expect("fresh VM owns its globals")
            .get_mut()
            .expect("fresh globals are unpoisoned");
        for (name, value) in crate::builtins::math_constants() {
            globals.set(name, value);
        }
        globals.set("null".to_string(), Value::Null);
        vm.interpreter.set_env(Arc::clone(&vm.globals));
        vm
    }

    fn with_interpreter(interpreter: Interpreter) -> Self {
        let vm = Self {
            disposable_cli: false,
            stack: Vec::new(),
            call_frames: Vec::new(),
            globals: Arc::new(Mutex::new(Environment::new())),
            ip: 0,
            chunk: BytecodeChunk::new(),
            interpreter,
            interpreter_env_pending: false,
            callback_needs_interpreter_state: true,
            upvalues: Vec::new(),
            exception_handlers: Vec::new(),
            jit_compiler: None,
            jit_enabled: false,
            warmup: None,
            grouped_indices: Default::default(),
            text_columns: Default::default(),
            path_depth_valid: Default::default(),
            function_call_stack: Vec::new(),
            function_call_counts: HashMap::new(),
            compiled_functions: HashMap::new(),
            compiled_fn_info: HashMap::new(),
            jit_var_names_cache: HashMap::new(),
            recursion_depth: 0,
            native_call_depth: 0,
            #[cfg(feature = "runtime-jit")]
            native_root_pool: Vec::new(),
            #[cfg(feature = "runtime-jit")]
            native_argument_pool: Vec::new(),
            frame_slot_pool: Vec::new(),
            max_recursion_depth: 0,
            inline_cache: HashMap::new(),
            int_key_cache: HashMap::new(),
            jit_obj_stack: Vec::new(),
            runtime_handle: tokio::runtime::Handle::try_current().ok(),
            task_async_entry: false,
            execution_contexts: HashMap::new(),
            active_execution_context: None,
            next_execution_context_id: 1,
            cooperative_suspend_enabled: true,
            skip_execute_reset_once: false,
            generator_mode: false,
            generator_yielded: None,
            generator_resume_depth: 0,
        };

        vm
    }

    pub fn set_capability_policy(&mut self, capability_policy: RuntimeCapabilityPolicy) {
        self.interpreter.set_capability_policy(capability_policy);
    }

    fn set_chunk(&mut self, chunk: BytecodeChunk) {
        self.chunk = chunk;
    }

    /// Capture a full execution snapshot for later restoration.
    ///
    /// This enables suspendable VM execution by preserving instruction pointer,
    /// stacks, frames, and runtime metadata needed to continue execution
    /// without restarting from the beginning.
    pub fn save_execution_state(&self) -> VmExecutionSnapshot {
        VmExecutionSnapshot {
            ip: self.ip,
            stack: self.stack.clone(),
            call_frames: self.call_frames.clone(),
            chunk: self.chunk.clone(),
            upvalues: self.upvalues.clone(),
            exception_handlers: self.exception_handlers.clone(),
            function_call_stack: self.function_call_stack.clone(),
            function_call_counts: self.function_call_counts.clone(),
            recursion_depth: self.recursion_depth,
            max_recursion_depth: self.max_recursion_depth,
            int_key_cache: self.int_key_cache.clone(),
            jit_obj_stack: self.jit_obj_stack.clone(),
            globals: Arc::clone(&self.globals),
        }
    }

    /// Restore a previously saved execution snapshot.
    ///
    /// This rewinds the VM to the exact saved execution state so that
    /// bytecode execution can resume from the captured instruction pointer.
    pub fn restore_execution_state(&mut self, snapshot: VmExecutionSnapshot) {
        self.ip = snapshot.ip;
        self.stack = snapshot.stack;
        self.call_frames = snapshot.call_frames;
        self.chunk = snapshot.chunk;
        self.upvalues = snapshot.upvalues;
        self.exception_handlers = snapshot.exception_handlers;
        self.function_call_stack = snapshot.function_call_stack;
        self.function_call_counts = snapshot.function_call_counts;
        self.recursion_depth = snapshot.recursion_depth;
        self.max_recursion_depth = snapshot.max_recursion_depth;
        self.int_key_cache = snapshot.int_key_cache;
        self.jit_obj_stack = snapshot.jit_obj_stack;
        self.globals = snapshot.globals;
        self.interpreter.set_env(Arc::clone(&self.globals));
        self.interpreter_env_pending = false;
    }

    fn allocate_execution_context_id(&mut self) -> VmContextId {
        let id = self.next_execution_context_id;
        self.next_execution_context_id = self.next_execution_context_id.saturating_add(1);
        id
    }

    fn suspend_error(context_id: VmContextId) -> String {
        format!("{}{}", VM_SUSPEND_ERROR_PREFIX, context_id)
    }

    fn parse_suspend_error(error: &str) -> Option<VmContextId> {
        error
            .strip_prefix(VM_SUSPEND_ERROR_PREFIX)
            .and_then(|value| value.parse::<VmContextId>().ok())
    }

    /// Register an execution context from an existing snapshot.
    pub fn create_execution_context(&mut self, snapshot: VmExecutionSnapshot) -> VmContextId {
        let context_id = self.allocate_execution_context_id();
        self.execution_contexts.insert(context_id, snapshot);
        context_id
    }

    /// Register an execution context by snapshotting current VM state.
    pub fn create_execution_context_from_current(&mut self) -> VmContextId {
        let snapshot = self.save_execution_state();
        let context_id = self.create_execution_context(snapshot);

        if self.active_execution_context.is_none() {
            self.active_execution_context = Some(context_id);
        }

        context_id
    }

    /// Returns the currently active execution context ID.
    pub fn active_execution_context_id(&self) -> Option<VmContextId> {
        self.active_execution_context
    }

    /// Returns true if an execution context with the given ID exists.
    pub fn has_execution_context(&self, context_id: VmContextId) -> bool {
        self.execution_contexts.contains_key(&context_id)
    }

    /// List all registered execution context IDs in sorted order.
    pub fn list_execution_context_ids(&self) -> Vec<VmContextId> {
        let mut ids: Vec<VmContextId> = self.execution_contexts.keys().cloned().collect();
        ids.sort_unstable();
        ids
    }

    /// Switch VM execution to a previously registered context.
    ///
    /// Saves the currently active context (if any), restores target context state,
    /// and marks target as active.
    pub fn switch_execution_context(
        &mut self,
        target_context_id: VmContextId,
    ) -> Result<(), String> {
        let target_snapshot = self
            .execution_contexts
            .get(&target_context_id)
            .cloned()
            .ok_or_else(|| format!("Execution context {} not found", target_context_id))?;

        if let Some(active_context_id) = self.active_execution_context {
            if active_context_id != target_context_id {
                let current_snapshot = self.save_execution_state();
                self.execution_contexts.insert(active_context_id, current_snapshot);
            }
        }

        self.restore_execution_state(target_snapshot);
        self.active_execution_context = Some(target_context_id);
        Ok(())
    }

    /// Remove a non-active execution context.
    pub fn remove_execution_context(&mut self, context_id: VmContextId) -> Result<(), String> {
        if self.active_execution_context == Some(context_id) {
            return Err(format!("Cannot remove active execution context {}", context_id));
        }

        if self.execution_contexts.remove(&context_id).is_none() {
            return Err(format!("Execution context {} not found", context_id));
        }

        Ok(())
    }

    /// Set the global environment (for accessing built-in functions)
    pub fn set_globals(&mut self, env: Arc<Mutex<Environment>>) {
        self.globals = env.clone();
        // Also set the interpreter's environment so it can resolve native functions
        self.interpreter.set_env(env);
        self.interpreter_env_pending = false;
    }

    fn set_callback_globals(&mut self, env: Arc<Mutex<Environment>>) {
        self.globals = Arc::clone(&env);
        self.interpreter.vm_globals = Some(env);
        self.interpreter_env_pending = true;
    }

    fn ensure_interpreter_environment(&mut self) {
        if self.interpreter_env_pending {
            self.interpreter.set_env(Arc::clone(&self.globals));
            self.interpreter_env_pending = false;
        }
    }

    #[cfg(feature = "runtime-network")]
    pub(crate) fn install_bundle(&mut self, bundle: std::collections::BTreeMap<String, String>) {
        self.interpreter.module_loader.bundled = Some(bundle);
    }

    /// Adds a module search path used by VM import helpers.
    pub fn add_module_search_path<P: AsRef<Path>>(&mut self, path: P) {
        self.interpreter.module_loader.add_search_path(path);
    }

    /// Set cancellation before the fresh VM can create a native-code cache.
    pub(crate) fn with_task_policy(
        jit_requested: bool,
        cancellation: Option<Arc<std::sync::atomic::AtomicBool>>,
    ) -> Self {
        let mut vm = Self::new();
        vm.interpreter.task_cancellation = cancellation;
        vm.set_jit_enabled(jit_requested);
        vm
    }

    // Both callback entrypoints transfer the caller's loader before execution
    // that can import (pure reusable callbacks never need a loader).
    // Avoid discovering search roots for a loader that will only park that transfer.
    fn with_callback_policy(
        jit_requested: bool,
        cancellation: Option<Arc<std::sync::atomic::AtomicBool>>,
    ) -> Self {
        let mut vm = Self::with_interpreter(Interpreter::new_for_callback_vm());
        vm.interpreter.task_cancellation = cancellation;
        vm.set_jit_enabled(jit_requested);
        vm
    }

    /// Enable or disable JIT compilation
    pub fn set_jit_enabled(&mut self, enabled: bool) {
        self.warmup = None;
        self.jit_enabled = enabled;
        self.interpreter.vm_jit_requested = enabled;
        if let Some(compiler) = self.jit_compiler.as_mut() {
            compiler.set_enabled(enabled);
            #[cfg(feature = "runtime-jit")]
            compiler.set_admission_limits(false);
        }
    }

    /// Keep the VM in charge of cold scripts, loops and functions.
    pub fn enable_auto_jit(&mut self) {
        self.set_jit_enabled(true);
        self.warmup = Some(Box::default());
        #[cfg(feature = "runtime-jit")]
        if let Some(compiler) = self.jit_compiler.as_mut() {
            compiler.set_admission_limits(true);
        }
    }

    fn track_native_site(&self, code: u64) -> bool {
        self.warmup.is_none()
            || self.function_call_counts.len() < 512
            || self.function_call_counts.contains_key(&code)
    }

    fn promote_function(&self, calls: usize, chunk: &BytecodeChunk) -> bool {
        if self.warmup.is_some() {
            tiering::Warmup::promote(calls, chunk.instructions.len())
        } else {
            calls == JIT_FUNCTION_THRESHOLD || (calls == 1 && chunk.call_metadata().has_loop)
        }
    }

    /// Initialize Cranelift only when execution first reaches a JIT candidate.
    ///
    /// Most short scripts never execute hot, supported bytecode. Deferring this
    /// setup keeps opting into JIT effectively free for those programs while
    /// preserving the same compiler and fallback behavior for hot code.
    fn ensure_jit_compiler(&mut self) -> bool {
        if !self.jit_enabled {
            return false;
        }
        if self.jit_compiler.is_some() {
            return true;
        }
        let create =
            || JitCompiler::new_with_cancellation(self.interpreter.task_cancellation.is_some());
        #[cfg(test)]
        let create = || {
            if REJECT_NEXT_COMPILER.with(|flag| flag.replace(false)) {
                return Err("injected backend initialization failure".to_owned());
            }
            create()
        };
        match create() {
            Ok(compiler) => {
                self.jit_compiler = Some(Box::new(compiler));
                #[cfg(feature = "runtime-jit")]
                if self.warmup.is_some() {
                    self.jit_compiler.as_mut().unwrap().set_admission_limits(true);
                }
                true
            }
            Err(error) => {
                eprintln!("Warning: Failed to initialize JIT compiler: {}", error);
                eprintln!("Falling back to VM mode");
                self.jit_enabled = false;
                false
            }
        }
    }

    /// Returns whether JIT is currently enabled for this VM.
    pub fn jit_enabled(&self) -> bool {
        self.jit_enabled
    }

    /// Get JIT compilation statistics
    pub fn jit_stats(&self) -> crate::jit::JitStats {
        self.jit_compiler.as_deref().map_or(
            crate::jit::JitStats {
                total_functions: 0,
                compiled_functions: 0,
                enabled: self.jit_enabled,
            },
            JitCompiler::stats,
        )
    }

    /// Validate whether a bytecode chunk (including nested function chunks) is JIT-compatible.
    pub fn validate_jit_supported_surfaces(&self, chunk: &BytecodeChunk) -> Result<(), String> {
        self.first_unsupported_jit_surface(chunk)
            .map_or(Ok(()), |unsupported| Err(unsupported.describe()))
    }

    fn first_unsupported_jit_surface(
        &self,
        chunk: &BytecodeChunk,
    ) -> Option<UnsupportedJitSurface> {
        if let Some(compiler) = self.jit_compiler.as_ref() {
            compiler.first_unsupported_surface(chunk)
        } else {
            JitCompiler::new().ok().and_then(|compiler| compiler.first_unsupported_surface(chunk))
        }
    }

    /// Attempt to JIT-compile a bytecode function immediately.
    ///
    /// Returns `Ok(true)` when compilation succeeds, `Ok(false)` when compilation is skipped
    /// (e.g. JIT disabled or non-bytecode input), and `Err` on hard failures.
    pub fn jit_compile_bytecode_function(&mut self, function: &Value) -> Result<bool, String> {
        if !self.jit_enabled {
            return Ok(false);
        }

        let (chunk, func_name) = match function {
            Value::BytecodeFunction { chunk, .. } => {
                let name = chunk.name.as_deref().unwrap_or("<anonymous>").to_string();
                (chunk, name)
            }
            _ => return Ok(false),
        };

        if std::env::var("DISABLE_FUNCTION_JIT").is_ok() || chunk.call_metadata().has_map_fusion {
            return Ok(false);
        }

        if Self::requires_closure_vm(chunk) {
            return Ok(false);
        }

        if self.compiled_functions.contains_key(&chunk.code_identity()) {
            return Ok(true);
        }

        if !self.ensure_jit_compiler() {
            return Ok(false);
        }

        let info = self
            .jit_compiler
            .as_mut()
            .expect("JIT compiler initialized when JIT is enabled")
            .compile_function_for_vm(chunk, func_name.as_str())
            .map_err(|e| format!("Failed to JIT-compile function '{}': {}", func_name, e))?;

        self.compiled_functions.insert(chunk.code_identity(), info.fn_ptr);
        self.compiled_fn_info.insert(chunk.code_identity(), info);

        Ok(true)
    }

    /// Get the VM's function call stack for error reporting
    pub fn get_call_stack(&self) -> Vec<String> {
        self.function_call_stack.clone()
    }

    /// Get or cache the string form of an integer dict key
    pub(crate) fn int_key_string(&mut self, key: i64) -> Arc<str> {
        if let Some(value) = self.int_key_cache.get(&key) {
            return Arc::clone(value);
        }

        let value: Arc<str> = Arc::from(key.to_string());
        self.int_key_cache.insert(key, Arc::clone(&value));
        value
    }

    fn index_key_description(index: &Value) -> String {
        match index {
            Value::Str(key) => format!("{:?}", key.as_ref()),
            Value::Int(key) => key.to_string(),
            other => Self::value_to_string(other),
        }
    }

    fn missing_map_key_error(index: &Value) -> String {
        format!("Missing map key: {}", Self::index_key_description(index))
    }

    fn mutate_binding<R>(
        &mut self,
        binding: &crate::bytecode::MutationBinding,
        operation: impl FnOnce(&mut Value) -> Result<R, String>,
    ) -> Result<R, String> {
        use crate::bytecode::MutationBinding;
        match binding {
            MutationBinding::Local(slot) => {
                let frame = self.call_frames.last_mut().ok_or("Mutation requires call frame")?;
                let kind = frame
                    .local_slot_binding_kinds
                    .get(*slot)
                    .copied()
                    .unwrap_or(BytecodeBindingKind::Mutable);
                if kind != BytecodeBindingKind::Mutable {
                    let name =
                        self.chunk.local_names.get(*slot).map(String::as_str).unwrap_or("<local>");
                    return Err(Self::local_mutation_error(kind, name));
                }
                operation(frame.local_slots.get_mut(*slot).ok_or("Invalid local slot")?)
            }
            MutationBinding::Named(name) => {
                if let Some(frame) = self.call_frames.last_mut() {
                    if let Some(cell) = frame.captured.get(name) {
                        let kind = frame
                            .captured_binding_kinds
                            .get(name)
                            .copied()
                            .unwrap_or(BytecodeBindingKind::Mutable);
                        if kind != BytecodeBindingKind::Mutable {
                            return Err(Self::local_mutation_error(kind, name));
                        }
                        return operation(&mut *cell.lock().map_err(|_| "Capture lock poisoned")?);
                    }
                    if let Some(value) = frame.locals.get_mut(name) {
                        let kind = frame
                            .locals_binding_kinds
                            .get(name)
                            .copied()
                            .unwrap_or(BytecodeBindingKind::Mutable);
                        if kind != BytecodeBindingKind::Mutable {
                            return Err(Self::local_mutation_error(kind, name));
                        }
                        return operation(value);
                    }
                }
                let mut result = None;
                self.globals.lock().unwrap().mutate_checked(name, |value| {
                    result = Some(operation(value));
                })?;
                result.expect("mutable binding callback")
            }
        }
    }

    pub(crate) fn value_nesting_depth(value: &Value) -> usize {
        Value::nesting_depth(value)
    }

    #[cfg(test)]
    fn walk_value_nesting_depth(value: &Value, visit: impl FnMut()) -> usize {
        Value::walk_nesting_depth(value, visit)
    }

    /// Resolve fields and legacy method markers without changing the VM stack.
    /// Callers supply their own global lookup so native code can use an already
    /// borrowed environment without recursively locking it.
    pub(crate) fn get_field_value(
        object: &Value,
        field: &str,
        mut lookup_method: impl FnMut(&str) -> Option<Value>,
    ) -> Result<(Value, Option<Value>), String> {
        let mut receiver = None;
        let value = match object {
            Value::Struct { name, fields } => {
                if name == "ArgParser" {
                    match field {
                        "add_argument" | "parse" | "help" => {
                            receiver = Some(object.clone());
                            Value::NativeFunction(format!("__arg_parser_method_{}", field))
                        }
                        _ => {
                            if let Some(value) = fields.get(field) {
                                value.clone()
                            } else {
                                let method_name = format!("{}.{}", name, field);
                                let global = lookup_method(&method_name);
                                global.ok_or_else(|| format!("Field not found: {}", field))?.clone()
                            }
                        }
                    }
                } else if let Some(value) = fields.get(field) {
                    value.clone()
                } else {
                    let method_name = format!("{}.{}", name, field);
                    let global = lookup_method(&method_name);
                    global.ok_or_else(|| format!("Field not found: {}", field))?.clone()
                }
            }
            Value::Dict(dict) => dict.get(field).cloned().unwrap_or(Value::Null),
            Value::FixedDict { keys, values } => {
                let idx = keys.iter().position(|k| k.as_ref() == field);
                idx.and_then(|i| values.get(i).cloned()).unwrap_or(Value::Null)
            }
            Value::IntDict(dict) => match field.parse::<i64>() {
                Ok(int_key) => dict.get(&int_key).cloned().unwrap_or(Value::Null),
                Err(_) => Value::Null,
            },
            Value::DenseIntDict(values) => match field.parse::<i64>() {
                Ok(int_key) => {
                    if int_key < 0 {
                        Value::Null
                    } else {
                        values.get(int_key as usize).cloned().unwrap_or(Value::Null)
                    }
                }
                Err(_) => Value::Null,
            },
            Value::Channel(_) => {
                // For channels, we need to push the channel back on the stack
                // and return a marker that this is a method call
                // The Call opcode will handle the actual method invocation
                receiver = Some(object.clone());
                Value::NativeFunction(format!("__channel_method_{}", field))
            }
            #[cfg(feature = "runtime-image")]
            Value::Image { .. } => {
                // Mirror channel method marker behavior for image method dispatch.
                receiver = Some(object.clone());
                Value::NativeFunction(format!("__image_method_{}", field))
            }
            Value::HttpServer { .. } => match field {
                "route" | "route_upload" | "listen" | "start" => {
                    // Mirror method marker behavior used by channel/image dispatch.
                    receiver = Some(object.clone());
                    Value::NativeFunction(format!("__http_server_method_{}", field))
                }
                _ => return Err(format!("HttpServer has no method '{}'", field)),
            },
            _ => {
                return Err(format!(
                    "Cannot access field or method '{}' on non-struct value",
                    field
                ))
            }
        };
        Ok((value, receiver))
    }

    pub(crate) fn ensure_value_nesting_depth(value: &Value, context: &str) -> Result<(), String> {
        let max_depth = runtime_limits::DEFAULT_MAX_VALUE_NESTING_DEPTH;
        let depth = Self::value_nesting_depth(value);
        if depth > max_depth {
            Err(format!("Maximum data nesting depth of {} exceeded while {}", max_depth, context))
        } else {
            Ok(())
        }
    }

    pub(crate) fn set_field_value(
        object: Value,
        value: Value,
        field: String,
    ) -> Result<(Value, &'static str), String> {
        Ok(match object {
            Value::Struct { name, mut fields } => {
                Arc::make_mut(&mut fields).insert(field, value);
                (Value::Struct { name, fields }, "building struct value")
            }
            Value::Dict(dict) => {
                let mut dict_clone = dict;
                let dict_mut = Arc::make_mut(&mut dict_clone);
                dict_mut.insert(Arc::from(field), value);
                (Value::Dict(dict_clone), "updating dictionary entry")
            }
            Value::FixedDict { keys, mut values } => {
                if let Some(idx) = keys.iter().position(|k| k.as_ref() == field.as_str()) {
                    Arc::make_mut(&mut values)[idx] = value;
                    (Value::FixedDict { keys, values }, "updating fixed dictionary entry")
                } else {
                    let mut dict = DictMap::default();
                    for (k, v) in keys.iter().cloned().zip(
                        Arc::try_unwrap(values)
                            .unwrap_or_else(|shared| (*shared).clone())
                            .into_iter(),
                    ) {
                        dict.insert(k, v);
                    }
                    dict.insert(Arc::from(field), value);
                    (Value::Dict(Arc::new(dict)), "updating dictionary entry")
                }
            }
            Value::IntDict(dict) => {
                let mut dict_clone = DictMap::default();
                for (k, v) in dict.iter() {
                    dict_clone.insert(k.to_string().into(), v.clone());
                }
                dict_clone.insert(Arc::from(field), value);
                (Value::Dict(Arc::new(dict_clone)), "updating dictionary entry")
            }
            Value::DenseIntDict(values) => match field.parse::<i64>() {
                Ok(int_key) => {
                    if int_key < 0 {
                        let mut int_dict = Self::dense_int_dict_to_int_dict(&values);
                        int_dict.insert(int_key, value);
                        (Value::IntDict(Arc::new(int_dict)), "updating integer dictionary entry")
                    } else {
                        let mut values = values;
                        let values_mut = Arc::make_mut(&mut values);
                        let index = int_key as usize;
                        if index >= values_mut.len() {
                            values_mut.resize(index + 1, Value::Null);
                        }
                        values_mut[index] = value;
                        (Value::DenseIntDict(values), "updating dense integer dictionary entry")
                    }
                }
                Err(_) => {
                    let mut dict = Self::dense_int_dict_to_dict(&values);
                    dict.insert(Arc::from(field), value);
                    (Value::Dict(Arc::new(dict)), "updating dictionary entry")
                }
            },
            _ => return Err("Cannot set field on non-struct".to_string()),
        })
    }

    fn push_checked_value(&mut self, value: Value, context: &str) -> Result<bool, String> {
        if let Err(message) = Self::ensure_value_nesting_depth(&value, context) {
            if self.exception_handlers.is_empty() {
                return Err(message);
            }

            self.throw_runtime_value(Value::Error(message))?;
            return Ok(false);
        }

        self.stack.push(value);
        Ok(true)
    }

    fn push_arithmetic_result(&mut self, result: Result<Value, String>) -> Result<(), String> {
        match result {
            Ok(value) => {
                self.stack.push(value);
                Ok(())
            }
            Err(error) => self.throw_runtime_value(Value::Error(error)),
        }
    }

    /// Shared value-semantic indexed write for VM and native callee bindings.
    pub(crate) fn set_indexed_value(
        object: &mut Value,
        index: Value,
        value: Value,
    ) -> Result<(), String> {
        if let Value::Bytes(bytes) = object {
            return crate::interpreter::assignment::write_byte(bytes, &index, &value);
        }
        Self::prepare_dictionary_write(object, &index);
        match index {
            Value::Int(i) => match object {
                Value::Array(arr) => {
                    let idx = if i < 0 { (arr.len() as i64 + i) as usize } else { i as usize };
                    if idx < arr.len() {
                        local_ops::write_element(arr, idx, value);
                    } else {
                        return Err(format!("Index out of bounds: {}", i));
                    }
                }
                Value::Dict(dict) => {
                    hashmap_profile_bump(&HASHMAP_SET_DICT_INTKEY);
                    if dict.is_empty() {
                        if i >= 0 {
                            match value {
                                Value::Int(int_value) => {
                                    if i == 0 {
                                        *object =
                                            Value::DenseIntDictIntFull(Arc::new(vec![int_value]));
                                    } else {
                                        let mut values =
                                            Self::dense_int_dict_int_with_len((i as usize) + 1);
                                        values[i as usize] = Some(int_value);
                                        *object = Value::DenseIntDictInt(Arc::new(values));
                                    }
                                }
                                Value::Null => {
                                    let values =
                                        Self::dense_int_dict_int_with_len((i as usize) + 1);
                                    *object = Value::DenseIntDictInt(Arc::new(values));
                                }
                                other => {
                                    let mut values = vec![Value::Null; (i as usize) + 1];
                                    values[i as usize] = other;
                                    *object = Value::DenseIntDict(Arc::new(values));
                                }
                            }
                        } else {
                            let mut int_dict = IntDictMap::default();
                            int_dict.reserve(1024);
                            int_dict.insert(i, value);
                            *object = Value::IntDict(Arc::new(int_dict));
                        }
                    } else {
                        let dict_mut = Arc::make_mut(dict);
                        dict_mut.insert(Arc::from(i.to_string().as_str()), value);
                    }
                }
                Value::FixedDict { keys, values } => {
                    if keys.is_empty() && values.is_empty() {
                        if i >= 0 {
                            match value {
                                Value::Int(int_value) => {
                                    if i == 0 {
                                        *object =
                                            Value::DenseIntDictIntFull(Arc::new(vec![int_value]));
                                    } else {
                                        let mut values =
                                            Self::dense_int_dict_int_with_len((i as usize) + 1);
                                        values[i as usize] = Some(int_value);
                                        *object = Value::DenseIntDictInt(Arc::new(values));
                                    }
                                }
                                Value::Null => {
                                    let values =
                                        Self::dense_int_dict_int_with_len((i as usize) + 1);
                                    *object = Value::DenseIntDictInt(Arc::new(values));
                                }
                                other => {
                                    let mut values = vec![Value::Null; (i as usize) + 1];
                                    values[i as usize] = other;
                                    *object = Value::DenseIntDict(Arc::new(values));
                                }
                            }
                        } else {
                            let mut int_dict = IntDictMap::default();
                            int_dict.reserve(1024);
                            int_dict.insert(i, value);
                            *object = Value::IntDict(Arc::new(int_dict));
                        }
                    } else {
                        let key = i.to_string();
                        if let Some(idx) = keys.iter().position(|k| k.as_ref() == key.as_str()) {
                            // Detach shared fixed-dictionary storage before mutation.
                            Arc::make_mut(values)[idx] = value;
                        } else {
                            let mut dict = DictMap::default();
                            for (k, v) in keys.iter().cloned().zip(values.iter().cloned()) {
                                dict.insert(k, v);
                            }
                            dict.insert(Arc::from(key.as_str()), value);
                            *object = Value::Dict(Arc::new(dict));
                        }
                    }
                }
                Value::IntDict(dict) => {
                    hashmap_profile_bump(&HASHMAP_SET_INTDICT);
                    let dict_mut = Arc::make_mut(dict);
                    dict_mut.insert(i, value);
                }
                Value::DenseIntDict(values) => {
                    hashmap_profile_bump(&HASHMAP_SET_DENSE);
                    if i < 0 {
                        let mut int_dict = Self::dense_int_dict_to_int_dict(values);
                        int_dict.insert(i, value);
                        *object = Value::IntDict(Arc::new(int_dict));
                    } else {
                        let values_mut = Arc::make_mut(values);
                        let index = i as usize;
                        if index >= values_mut.len() {
                            values_mut.resize(index + 1, Value::Null);
                        }
                        values_mut[index] = value;
                    }
                }
                Value::DenseIntDictInt(values) => {
                    hashmap_profile_bump(&HASHMAP_SET_DENSE_INT);
                    if i < 0 {
                        let mut int_dict = Self::dense_int_dict_int_to_int_dict(values);
                        int_dict.insert(i, value);
                        *object = Value::IntDict(Arc::new(int_dict));
                    } else {
                        let index = i as usize;
                        match value {
                            Value::Int(int_value) => {
                                let values_mut = Arc::make_mut(values);
                                let len = values_mut.len();
                                if index == len {
                                    values_mut.push(Some(int_value));
                                } else if index < len {
                                    values_mut[index] = Some(int_value);
                                } else {
                                    values_mut.resize(index + 1, None);
                                    values_mut[index] = Some(int_value);
                                }
                            }
                            Value::Null => {
                                let values_mut = Arc::make_mut(values);
                                let len = values_mut.len();
                                if index == len {
                                    values_mut.push(None);
                                } else if index < len {
                                    values_mut[index] = None;
                                } else {
                                    values_mut.resize(index + 1, None);
                                    values_mut[index] = None;
                                }
                            }
                            other => {
                                let mut dense_values =
                                    Self::dense_int_dict_int_to_dense_int_dict(values);
                                if index >= dense_values.len() {
                                    dense_values.resize(index + 1, Value::Null);
                                }
                                dense_values[index] = other;
                                *object = Value::DenseIntDict(Arc::new(dense_values));
                            }
                        }
                    }
                }
                Value::DenseIntDictIntFull(values) => {
                    hashmap_profile_bump(&HASHMAP_SET_DENSE_INT);
                    if i < 0 {
                        let mut int_dict = Self::dense_int_dict_int_full_to_int_dict(values);
                        int_dict.insert(i, value);
                        *object = Value::IntDict(Arc::new(int_dict));
                    } else {
                        let index = i as usize;
                        match value {
                            Value::Int(int_value) => {
                                let values_mut = Arc::make_mut(values);
                                let len = values_mut.len();
                                if index == len {
                                    values_mut.push(int_value);
                                } else if index < len {
                                    values_mut[index] = int_value;
                                } else {
                                    let mut sparse =
                                        Self::dense_int_dict_int_full_to_sparse(values);
                                    sparse.resize(index + 1, None);
                                    sparse[index] = Some(int_value);
                                    *object = Value::DenseIntDictInt(Arc::new(sparse));
                                }
                            }
                            Value::Null => {
                                let mut sparse = Self::dense_int_dict_int_full_to_sparse(values);
                                if index >= sparse.len() {
                                    sparse.resize(index + 1, None);
                                }
                                sparse[index] = None;
                                *object = Value::DenseIntDictInt(Arc::new(sparse));
                            }
                            other => {
                                let mut dense_values =
                                    Self::dense_int_dict_int_full_to_dense(values);
                                if index >= dense_values.len() {
                                    dense_values.resize(index + 1, Value::Null);
                                }
                                dense_values[index] = other;
                                *object = Value::DenseIntDict(Arc::new(dense_values));
                            }
                        }
                    }
                }
                _ => {
                    return Err("Invalid index assignment".to_string());
                }
            },

            Value::Str(key) => match object {
                Value::Dict(dict) => {
                    let dict_mut = Arc::make_mut(dict);
                    dict_mut.insert(Arc::from(key.as_str()), value);
                }
                Value::FixedDict { keys, values } => {
                    if let Some(idx) = keys.iter().position(|k| k.as_ref() == key.as_str()) {
                        Arc::make_mut(values)[idx] = value;
                    } else {
                        let mut dict = DictMap::default();
                        for (k, v) in keys.iter().cloned().zip(values.iter().cloned()) {
                            dict.insert(k, v);
                        }
                        dict.insert(Arc::from(key.as_str()), value);
                        *object = Value::Dict(Arc::new(dict));
                    }
                }
                Value::IntDict(dict) => {
                    let mut dict_clone = DictMap::default();
                    for (k, v) in dict.iter() {
                        dict_clone.insert(k.to_string().into(), v.clone());
                    }
                    dict_clone.insert(Arc::from(key.as_str()), value);
                    *object = Value::Dict(Arc::new(dict_clone));
                }
                Value::DenseIntDict(values) => match Value::dict_index(&key) {
                    Ok(int_key) => {
                        if int_key < 0 {
                            let mut int_dict = Self::dense_int_dict_to_int_dict(values);
                            int_dict.insert(int_key, value);
                            *object = Value::IntDict(Arc::new(int_dict));
                        } else {
                            let values_mut = Arc::make_mut(values);
                            let index = int_key as usize;
                            if index >= values_mut.len() {
                                values_mut.resize(index + 1, Value::Null);
                            }
                            values_mut[index] = value;
                        }
                    }
                    Err(_) => {
                        let mut dict = Self::dense_int_dict_to_dict(values);
                        dict.insert(Arc::from(key.as_str()), value);
                        *object = Value::Dict(Arc::new(dict));
                    }
                },
                Value::DenseIntDictInt(values) => match Value::dict_index(&key) {
                    Ok(int_key) => {
                        if int_key < 0 {
                            let mut int_dict = Self::dense_int_dict_int_to_int_dict(values);
                            int_dict.insert(int_key, value);
                            *object = Value::IntDict(Arc::new(int_dict));
                        } else {
                            let index = int_key as usize;
                            match value {
                                Value::Int(int_value) => {
                                    let values_mut = Arc::make_mut(values);
                                    if index >= values_mut.len() {
                                        values_mut.resize(index + 1, None);
                                    }
                                    values_mut[index] = Some(int_value);
                                }
                                Value::Null => {
                                    let values_mut = Arc::make_mut(values);
                                    if index >= values_mut.len() {
                                        values_mut.resize(index + 1, None);
                                    }
                                    values_mut[index] = None;
                                }
                                other => {
                                    let mut dense_values =
                                        Self::dense_int_dict_int_to_dense_int_dict(values);
                                    if index >= dense_values.len() {
                                        dense_values.resize(index + 1, Value::Null);
                                    }
                                    dense_values[index] = other;
                                    *object = Value::DenseIntDict(Arc::new(dense_values));
                                }
                            }
                        }
                    }
                    Err(_) => {
                        let mut dict = Self::dense_int_dict_int_to_dict(values);
                        dict.insert(Arc::from(key.as_str()), value);
                        *object = Value::Dict(Arc::new(dict));
                    }
                },
                Value::DenseIntDictIntFull(values) => match Value::dict_index(&key) {
                    Ok(int_key) => {
                        if int_key < 0 {
                            let mut int_dict = Self::dense_int_dict_int_full_to_int_dict(values);
                            int_dict.insert(int_key, value);
                            *object = Value::IntDict(Arc::new(int_dict));
                        } else {
                            let index = int_key as usize;
                            match value {
                                Value::Int(int_value) => {
                                    let values_mut = Arc::make_mut(values);
                                    let len = values_mut.len();
                                    if index == len {
                                        values_mut.push(int_value);
                                    } else if index < len {
                                        values_mut[index] = int_value;
                                    } else {
                                        let mut sparse =
                                            Self::dense_int_dict_int_full_to_sparse(values);
                                        sparse.resize(index + 1, None);
                                        sparse[index] = Some(int_value);
                                        *object = Value::DenseIntDictInt(Arc::new(sparse));
                                    }
                                }
                                Value::Null => {
                                    let mut sparse =
                                        Self::dense_int_dict_int_full_to_sparse(values);
                                    if index >= sparse.len() {
                                        sparse.resize(index + 1, None);
                                    }
                                    sparse[index] = None;
                                    *object = Value::DenseIntDictInt(Arc::new(sparse));
                                }
                                other => {
                                    let mut dense_values =
                                        Self::dense_int_dict_int_full_to_dense(values);
                                    if index >= dense_values.len() {
                                        dense_values.resize(index + 1, Value::Null);
                                    }
                                    dense_values[index] = other;
                                    *object = Value::DenseIntDict(Arc::new(dense_values));
                                }
                            }
                        }
                    }
                    Err(_) => {
                        let mut dict = DictMap::default();
                        for (index, value) in values.iter().enumerate() {
                            dict.insert(Arc::from(index.to_string().as_str()), Value::Int(*value));
                        }
                        dict.insert(Arc::from(key.as_str()), value);
                        *object = Value::Dict(Arc::new(dict));
                    }
                },
                _ => {
                    return Err("Invalid index assignment".to_string());
                }
            },
            _ => {
                return Err("Invalid index assignment".to_string());
            }
        }
        Ok(())
    }

    /// Generic indexed replacement shared by VM and native stack operations.
    /// Keep representation transitions and nesting-error contexts identical. The
    /// key callback is the VM's integer-string cache, never user code.
    pub(crate) fn index_set_result(
        mut object: Value,
        index: Value,
        value: Value,
        mut int_key_string: impl FnMut(i64) -> Arc<str>,
    ) -> Result<Value, String> {
        Self::prepare_dictionary_write(&mut object, &index);
        let checked = |value: Value, context: &str| {
            Self::ensure_value_nesting_depth(&value, context)?;
            Ok(value)
        };
        match (object, index) {
            (Value::Bytes(mut bytes), index) => {
                if let Err(error) =
                    crate::interpreter::assignment::write_byte(&mut bytes, &index, &value)
                {
                    return Err(error);
                }
                return Ok(Value::Bytes(bytes));
            }
            (Value::Array(arr), Value::Int(i)) => {
                let mut arr_clone = arr;
                let arr_mut = Arc::make_mut(&mut arr_clone);
                let idx = if i < 0 { (arr_mut.len() as i64 + i) as usize } else { i as usize };

                if idx < arr_mut.len() {
                    arr_mut[idx] = value;
                    return checked(Value::Array(arr_clone), "updating array element");
                } else {
                    return Err(format!("Index out of bounds: {}", i));
                }
            }
            (Value::Dict(dict), Value::Str(key)) => {
                let mut dict_clone = dict;
                let dict_mut = Arc::make_mut(&mut dict_clone);
                dict_mut.insert(Arc::from(key.as_str()), value);
                return checked(Value::Dict(dict_clone), "updating dictionary entry");
            }
            (Value::FixedDict { keys, mut values }, Value::Str(key)) => {
                if let Some(idx) = keys.iter().position(|k| k.as_ref() == key.as_str()) {
                    Arc::make_mut(&mut values)[idx] = value;
                    return checked(
                        Value::FixedDict { keys, values },
                        "updating fixed dictionary entry",
                    );
                } else {
                    let mut dict = DictMap::default();
                    for (k, v) in keys.iter().cloned().zip(
                        Arc::try_unwrap(values)
                            .unwrap_or_else(|shared| (*shared).clone())
                            .into_iter(),
                    ) {
                        dict.insert(k, v);
                    }
                    dict.insert(Arc::from(key.as_str()), value);
                    return checked(Value::Dict(Arc::new(dict)), "updating dictionary entry");
                }
            }
            (Value::Dict(dict), Value::Int(i)) => {
                hashmap_profile_bump(&HASHMAP_SET_DICT_INTKEY);
                if dict.is_empty() {
                    if i >= 0 {
                        match value {
                            Value::Int(int_value) => {
                                if i == 0 {
                                    return checked(
                                        Value::DenseIntDictIntFull(Arc::new(vec![int_value])),
                                        "updating integer dictionary entry",
                                    );
                                } else {
                                    let mut values =
                                        Self::dense_int_dict_int_with_len((i as usize) + 1);
                                    values[i as usize] = Some(int_value);
                                    return checked(
                                        Value::DenseIntDictInt(Arc::new(values)),
                                        "updating integer dictionary entry",
                                    );
                                }
                            }
                            Value::Null => {
                                let values = Self::dense_int_dict_int_with_len((i as usize) + 1);
                                return checked(
                                    Value::DenseIntDictInt(Arc::new(values)),
                                    "updating integer dictionary entry",
                                );
                            }
                            other => {
                                let mut values = vec![Value::Null; (i as usize) + 1];
                                values[i as usize] = other;
                                return checked(
                                    Value::DenseIntDict(Arc::new(values)),
                                    "updating integer dictionary entry",
                                );
                            }
                        }
                    } else {
                        let mut int_dict = IntDictMap::default();
                        int_dict.reserve(1024);
                        int_dict.insert(i, value);
                        return checked(
                            Value::IntDict(Arc::new(int_dict)),
                            "updating integer dictionary entry",
                        );
                    }
                } else {
                    let mut dict_clone = dict;
                    let dict_mut = Arc::make_mut(&mut dict_clone);
                    // Support integer keys by converting to string
                    let key = int_key_string(i);
                    dict_mut.insert(Arc::clone(&key), value);
                    return checked(Value::Dict(dict_clone), "updating dictionary entry");
                }
            }
            (Value::FixedDict { keys, values }, Value::Int(i)) => {
                if keys.is_empty() && values.is_empty() {
                    if i >= 0 {
                        match value {
                            Value::Int(int_value) => {
                                if i == 0 {
                                    return checked(
                                        Value::DenseIntDictIntFull(Arc::new(vec![int_value])),
                                        "updating integer dictionary entry",
                                    );
                                } else {
                                    let mut values =
                                        Self::dense_int_dict_int_with_len((i as usize) + 1);
                                    values[i as usize] = Some(int_value);
                                    return checked(
                                        Value::DenseIntDictInt(Arc::new(values)),
                                        "updating integer dictionary entry",
                                    );
                                }
                            }
                            Value::Null => {
                                let values = Self::dense_int_dict_int_with_len((i as usize) + 1);
                                return checked(
                                    Value::DenseIntDictInt(Arc::new(values)),
                                    "updating integer dictionary entry",
                                );
                            }
                            other => {
                                let mut values = vec![Value::Null; (i as usize) + 1];
                                values[i as usize] = other;
                                return checked(
                                    Value::DenseIntDict(Arc::new(values)),
                                    "updating integer dictionary entry",
                                );
                            }
                        }
                    } else {
                        let mut int_dict = IntDictMap::default();
                        int_dict.reserve(1024);
                        int_dict.insert(i, value);
                        return checked(
                            Value::IntDict(Arc::new(int_dict)),
                            "updating integer dictionary entry",
                        );
                    }
                } else {
                    let key = int_key_string(i);
                    if let Some(idx) = keys.iter().position(|k| k.as_ref() == key.as_ref()) {
                        let mut values = values;
                        Arc::make_mut(&mut values)[idx] = value;
                        return checked(
                            Value::FixedDict { keys, values },
                            "updating fixed dictionary entry",
                        );
                    } else {
                        let mut dict = DictMap::default();
                        for (k, v) in keys.iter().cloned().zip(
                            Arc::try_unwrap(values)
                                .unwrap_or_else(|shared| (*shared).clone())
                                .into_iter(),
                        ) {
                            dict.insert(k, v);
                        }
                        dict.insert(Arc::clone(&key), value);
                        return checked(Value::Dict(Arc::new(dict)), "updating dictionary entry");
                    }
                }
            }
            (Value::IntDict(dict), Value::Int(i)) => {
                hashmap_profile_bump(&HASHMAP_SET_INTDICT);
                let mut dict_clone = dict;
                let dict_mut = Arc::make_mut(&mut dict_clone);
                dict_mut.insert(i, value);
                return checked(Value::IntDict(dict_clone), "updating integer dictionary entry");
            }
            (Value::DenseIntDict(mut values), Value::Int(i)) => {
                hashmap_profile_bump(&HASHMAP_SET_DENSE);
                if i < 0 {
                    let mut int_dict = Self::dense_int_dict_to_int_dict(&values);
                    int_dict.insert(i, value);
                    return checked(
                        Value::IntDict(Arc::new(int_dict)),
                        "updating integer dictionary entry",
                    );
                } else {
                    let values_mut = Arc::make_mut(&mut values);
                    let index = i as usize;
                    if index >= values_mut.len() {
                        values_mut.resize(index + 1, Value::Null);
                    }
                    values_mut[index] = value;
                    return checked(
                        Value::DenseIntDict(values),
                        "updating dense integer dictionary entry",
                    );
                }
            }
            (Value::DenseIntDictInt(mut values), Value::Int(i)) => {
                hashmap_profile_bump(&HASHMAP_SET_DENSE_INT);
                if i < 0 {
                    let mut int_dict = Self::dense_int_dict_int_to_int_dict(&values);
                    int_dict.insert(i, value);
                    return checked(
                        Value::IntDict(Arc::new(int_dict)),
                        "updating integer dictionary entry",
                    );
                } else {
                    let index = i as usize;
                    match value {
                        Value::Int(int_value) => {
                            let values_mut = Arc::make_mut(&mut values);
                            let len = values_mut.len();
                            if index == len {
                                values_mut.push(Some(int_value));
                            } else if index < len {
                                values_mut[index] = Some(int_value);
                            } else {
                                values_mut.resize(index + 1, None);
                                values_mut[index] = Some(int_value);
                            }
                            return checked(
                                Value::DenseIntDictInt(values),
                                "updating dense integer dictionary entry",
                            );
                        }
                        Value::Null => {
                            let values_mut = Arc::make_mut(&mut values);
                            let len = values_mut.len();
                            if index == len {
                                values_mut.push(None);
                            } else if index < len {
                                values_mut[index] = None;
                            } else {
                                values_mut.resize(index + 1, None);
                                values_mut[index] = None;
                            }
                            return checked(
                                Value::DenseIntDictInt(values),
                                "updating dense integer dictionary entry",
                            );
                        }
                        other => {
                            let mut dense_values =
                                Self::dense_int_dict_int_to_dense_int_dict(&values);
                            if index >= dense_values.len() {
                                dense_values.resize(index + 1, Value::Null);
                            }
                            dense_values[index] = other;
                            return checked(
                                Value::DenseIntDict(Arc::new(dense_values)),
                                "updating dense integer dictionary entry",
                            );
                        }
                    }
                }
            }
            (Value::DenseIntDictIntFull(mut values), Value::Int(i)) => {
                hashmap_profile_bump(&HASHMAP_SET_DENSE_INT);
                if i < 0 {
                    let mut int_dict = Self::dense_int_dict_int_full_to_int_dict(&values);
                    int_dict.insert(i, value);
                    return checked(
                        Value::IntDict(Arc::new(int_dict)),
                        "updating integer dictionary entry",
                    );
                } else {
                    let index = i as usize;
                    match value {
                        Value::Int(int_value) => {
                            let values_mut = Arc::make_mut(&mut values);
                            let len = values_mut.len();
                            if index == len {
                                values_mut.push(int_value);
                                return checked(
                                    Value::DenseIntDictIntFull(values),
                                    "updating dense integer dictionary entry",
                                );
                            } else if index < len {
                                values_mut[index] = int_value;
                                return checked(
                                    Value::DenseIntDictIntFull(values),
                                    "updating dense integer dictionary entry",
                                );
                            } else {
                                let mut sparse = Self::dense_int_dict_int_full_to_sparse(&values);
                                sparse.resize(index + 1, None);
                                sparse[index] = Some(int_value);
                                return checked(
                                    Value::DenseIntDictInt(Arc::new(sparse)),
                                    "updating integer dictionary entry",
                                );
                            }
                        }
                        Value::Null => {
                            let mut sparse = Self::dense_int_dict_int_full_to_sparse(&values);
                            if index >= sparse.len() {
                                sparse.resize(index + 1, None);
                            }
                            sparse[index] = None;
                            return checked(
                                Value::DenseIntDictInt(Arc::new(sparse)),
                                "updating integer dictionary entry",
                            );
                        }
                        other => {
                            let mut dense_values = Self::dense_int_dict_int_full_to_dense(&values);
                            if index >= dense_values.len() {
                                dense_values.resize(index + 1, Value::Null);
                            }
                            dense_values[index] = other;
                            return checked(
                                Value::DenseIntDict(Arc::new(dense_values)),
                                "updating integer dictionary entry",
                            );
                        }
                    }
                }
            }
            (Value::IntDict(dict), Value::Str(key)) => {
                let mut dict_clone = DictMap::default();
                for (k, v) in dict.iter() {
                    dict_clone.insert(k.to_string().into(), v.clone());
                }
                dict_clone.insert(Arc::from(key.as_str()), value);
                return checked(Value::Dict(Arc::new(dict_clone)), "updating dictionary entry");
            }
            (Value::DenseIntDict(values), Value::Str(key)) => match Value::dict_index(&key) {
                Ok(int_key) => {
                    if int_key < 0 {
                        let mut int_dict = Self::dense_int_dict_to_int_dict(&values);
                        int_dict.insert(int_key, value);
                        return checked(
                            Value::IntDict(Arc::new(int_dict)),
                            "updating integer dictionary entry",
                        );
                    } else {
                        let mut values = values;
                        let values_mut = Arc::make_mut(&mut values);
                        let index = int_key as usize;
                        if index >= values_mut.len() {
                            values_mut.resize(index + 1, Value::Null);
                        }
                        values_mut[index] = value;
                        return checked(
                            Value::DenseIntDict(values),
                            "updating dense integer dictionary entry",
                        );
                    }
                }
                Err(_) => {
                    let mut dict = Self::dense_int_dict_to_dict(&values);
                    dict.insert(Arc::from(key.as_str()), value);
                    return checked(Value::Dict(Arc::new(dict)), "updating dictionary entry");
                }
            },
            (Value::DenseIntDictInt(values), Value::Str(key)) => match Value::dict_index(&key) {
                Ok(int_key) => {
                    if int_key < 0 {
                        let mut int_dict = Self::dense_int_dict_int_to_int_dict(&values);
                        int_dict.insert(int_key, value);
                        return checked(
                            Value::IntDict(Arc::new(int_dict)),
                            "updating integer dictionary entry",
                        );
                    } else {
                        let index = int_key as usize;
                        match value {
                            Value::Int(int_value) => {
                                let mut values = values;
                                let values_mut = Arc::make_mut(&mut values);
                                let len = values_mut.len();
                                if index == len {
                                    values_mut.push(Some(int_value));
                                } else if index < len {
                                    values_mut[index] = Some(int_value);
                                } else {
                                    values_mut.resize(index + 1, None);
                                    values_mut[index] = Some(int_value);
                                }
                                return checked(
                                    Value::DenseIntDictInt(values),
                                    "updating dense integer dictionary entry",
                                );
                            }
                            Value::Null => {
                                let mut values = values;
                                let values_mut = Arc::make_mut(&mut values);
                                let len = values_mut.len();
                                if index == len {
                                    values_mut.push(None);
                                } else if index < len {
                                    values_mut[index] = None;
                                } else {
                                    values_mut.resize(index + 1, None);
                                    values_mut[index] = None;
                                }
                                return checked(
                                    Value::DenseIntDictInt(values),
                                    "updating dense integer dictionary entry",
                                );
                            }
                            other => {
                                let mut dense_values =
                                    Self::dense_int_dict_int_to_dense_int_dict(&values);
                                if index >= dense_values.len() {
                                    dense_values.resize(index + 1, Value::Null);
                                }
                                dense_values[index] = other;
                                return checked(
                                    Value::DenseIntDict(Arc::new(dense_values)),
                                    "updating integer dictionary entry",
                                );
                            }
                        }
                    }
                }
                Err(_) => {
                    let mut dict = Self::dense_int_dict_int_to_dict(&values);
                    dict.insert(Arc::from(key.as_str()), value);
                    return checked(Value::Dict(Arc::new(dict)), "updating dictionary entry");
                }
            },
            (Value::DenseIntDictIntFull(values), Value::Str(key)) => {
                match Value::dict_index(&key) {
                    Ok(int_key) => {
                        if int_key < 0 {
                            let mut int_dict = Self::dense_int_dict_int_full_to_int_dict(&values);
                            int_dict.insert(int_key, value);
                            return checked(
                                Value::IntDict(Arc::new(int_dict)),
                                "updating integer dictionary entry",
                            );
                        } else {
                            let index = int_key as usize;
                            match value {
                                Value::Int(int_value) => {
                                    let mut values = values;
                                    let values_mut = Arc::make_mut(&mut values);
                                    let len = values_mut.len();
                                    if index == len {
                                        values_mut.push(int_value);
                                        return checked(
                                            Value::DenseIntDictIntFull(values),
                                            "updating integer dictionary entry",
                                        );
                                    } else if index < len {
                                        values_mut[index] = int_value;
                                        return checked(
                                            Value::DenseIntDictIntFull(values),
                                            "updating integer dictionary entry",
                                        );
                                    } else {
                                        let mut sparse =
                                            Self::dense_int_dict_int_full_to_sparse(&values);
                                        sparse.resize(index + 1, None);
                                        sparse[index] = Some(int_value);
                                        return checked(
                                            Value::DenseIntDictInt(Arc::new(sparse)),
                                            "updating integer dictionary entry",
                                        );
                                    }
                                }
                                Value::Null => {
                                    let mut sparse =
                                        Self::dense_int_dict_int_full_to_sparse(&values);
                                    if index >= sparse.len() {
                                        sparse.resize(index + 1, None);
                                    }
                                    sparse[index] = None;
                                    return checked(
                                        Value::DenseIntDictInt(Arc::new(sparse)),
                                        "updating integer dictionary entry",
                                    );
                                }
                                other => {
                                    let mut dense_values =
                                        Self::dense_int_dict_int_full_to_dense(&values);
                                    if index >= dense_values.len() {
                                        dense_values.resize(index + 1, Value::Null);
                                    }
                                    dense_values[index] = other;
                                    return checked(
                                        Value::DenseIntDict(Arc::new(dense_values)),
                                        "updating integer dictionary entry",
                                    );
                                }
                            }
                        }
                    }
                    Err(_) => {
                        let mut dict = DictMap::default();
                        for (index, value) in values.iter().enumerate() {
                            dict.insert(Arc::from(index.to_string().as_str()), Value::Int(*value));
                        }
                        dict.insert(Arc::from(key.as_str()), value);
                        return checked(Value::Dict(Arc::new(dict)), "updating dictionary entry");
                    }
                }
            }
            _ => {
                return Err("Invalid index assignment".to_string());
            }
        }
    }

    pub(crate) fn get_indexed_value(object: &Value, index: &Value) -> Result<Value, String> {
        match (object, index) {
            (Value::Array(_) | Value::Str(_) | Value::Bytes(_), Value::Float(i)) => {
                if !i.is_finite() {
                    return Err("Invalid index operation".to_string());
                }
                // Match the interpreter's legacy read-index conversion. Writes
                // and dictionary indexing still require integer/string indices.
                Self::get_indexed_value(object, &Value::Int(*i as i64))
                    .map_err(|_| format!("Index out of bounds: {}", i))
            }
            (Value::Array(arr), Value::Int(i)) => {
                let idx = if *i < 0 { (arr.len() as i64 + i) as usize } else { *i as usize };
                arr.get(idx).cloned().ok_or_else(|| format!("Index out of bounds: {}", i))
            }
            (Value::Str(s), Value::Int(i)) => crate::interpreter::string_access::char_at(s, *i)
                .map(|c| Value::Str(Arc::new(c.to_string())))
                .ok_or_else(|| format!("Index out of bounds: {}", i)),
            (Value::Bytes(bytes), Value::Int(i)) => {
                let resolved = if *i < 0 { bytes.len() as i64 + i } else { *i };
                if resolved < 0 {
                    Err(format!("Index out of bounds: {}", i))
                } else {
                    bytes
                        .get(resolved as usize)
                        .copied()
                        .map(|byte| Value::Int(byte as i64))
                        .ok_or_else(|| format!("Index out of bounds: {}", i))
                }
            }
            (Value::Dict(dict), Value::Str(key)) => {
                dict.get(key.as_str()).cloned().ok_or_else(|| Self::missing_map_key_error(index))
            }
            (Value::FixedDict { keys, values }, Value::Str(key)) => {
                let idx = keys.iter().position(|k| k.as_ref() == key.as_str());
                idx.and_then(|i| values.get(i).cloned())
                    .ok_or_else(|| Self::missing_map_key_error(index))
            }
            (Value::Dict(dict), Value::Int(i)) => {
                hashmap_profile_bump(&HASHMAP_GET_DICT_INTKEY);
                let key = i.to_string();
                dict.get(key.as_str()).cloned().ok_or_else(|| Self::missing_map_key_error(index))
            }
            (Value::FixedDict { keys, values }, Value::Int(i)) => {
                let key = i.to_string();
                let idx = keys.iter().position(|k| k.as_ref() == key.as_str());
                idx.and_then(|i| values.get(i).cloned())
                    .ok_or_else(|| Self::missing_map_key_error(index))
            }
            (Value::IntDict(dict), Value::Int(i)) => {
                hashmap_profile_bump(&HASHMAP_GET_INTDICT);
                dict.get(i).cloned().ok_or_else(|| Self::missing_map_key_error(index))
            }
            (Value::DenseIntDict(values), Value::Int(i)) => {
                hashmap_profile_bump(&HASHMAP_GET_DENSE);
                if *i < 0 {
                    Err(Self::missing_map_key_error(index))
                } else {
                    values
                        .get(*i as usize)
                        .cloned()
                        .ok_or_else(|| Self::missing_map_key_error(index))
                }
            }
            (Value::DenseIntDictInt(values), Value::Int(i)) => {
                hashmap_profile_bump(&HASHMAP_GET_DENSE_INT);
                if *i < 0 {
                    Err(Self::missing_map_key_error(index))
                } else {
                    match values.get(*i as usize) {
                        Some(value) => Ok(value.map(Value::Int).unwrap_or(Value::Null)),
                        _ => Err(Self::missing_map_key_error(index)),
                    }
                }
            }
            (Value::DenseIntDictIntFull(values), Value::Int(i)) => {
                hashmap_profile_bump(&HASHMAP_GET_DENSE_INT);
                if *i < 0 {
                    Err(Self::missing_map_key_error(index))
                } else {
                    values
                        .get(*i as usize)
                        .map(|value| Value::Int(*value))
                        .ok_or_else(|| Self::missing_map_key_error(index))
                }
            }
            (Value::IntDict(dict), Value::Str(key)) => match Value::dict_index(key) {
                Ok(int_key) => {
                    dict.get(&int_key).cloned().ok_or_else(|| Self::missing_map_key_error(index))
                }
                Err(_) => Err(Self::missing_map_key_error(index)),
            },
            (Value::DenseIntDict(values), Value::Str(key)) => match Value::dict_index(key) {
                Ok(int_key) if int_key >= 0 => values
                    .get(int_key as usize)
                    .cloned()
                    .ok_or_else(|| Self::missing_map_key_error(index)),
                Ok(_) => Err(Self::missing_map_key_error(index)),
                Err(_) => Err(Self::missing_map_key_error(index)),
            },
            (Value::DenseIntDictInt(values), Value::Str(key)) => match Value::dict_index(key) {
                Ok(int_key) if int_key >= 0 => match values.get(int_key as usize) {
                    Some(value) => Ok(value.map(Value::Int).unwrap_or(Value::Null)),
                    _ => Err(Self::missing_map_key_error(index)),
                },
                Ok(_) => Err(Self::missing_map_key_error(index)),
                Err(_) => Err(Self::missing_map_key_error(index)),
            },
            (Value::DenseIntDictIntFull(values), Value::Str(key)) => match Value::dict_index(key) {
                Ok(int_key) if int_key >= 0 => values
                    .get(int_key as usize)
                    .map(|value| Value::Int(*value))
                    .ok_or_else(|| Self::missing_map_key_error(index)),
                Ok(_) => Err(Self::missing_map_key_error(index)),
                Err(_) => Err(Self::missing_map_key_error(index)),
            },
            _ => Err("Invalid index operation".to_string()),
        }
    }

    fn dense_int_dict_to_int_dict(values: &[Value]) -> IntDictMap {
        let mut dict = IntDictMap::default();
        dict.reserve(values.len());
        for (index, value) in values.iter().enumerate() {
            dict.insert(index as i64, value.clone());
        }
        dict
    }

    fn dense_int_dict_int_to_int_dict(values: &[Option<i64>]) -> IntDictMap {
        let mut dict = IntDictMap::default();
        dict.reserve(values.len());
        for (index, value) in values.iter().enumerate() {
            dict.insert(index as i64, (*value).map(Value::Int).unwrap_or(Value::Null));
        }
        dict
    }

    fn dense_int_dict_int_full_to_int_dict(values: &[i64]) -> IntDictMap {
        let mut dict = IntDictMap::default();
        dict.reserve(values.len());
        for (index, value) in values.iter().enumerate() {
            dict.insert(index as i64, Value::Int(*value));
        }
        dict
    }

    // Dense storage is valid only for contiguous keys. Preserve sparse writes
    // (including huge keys) in a map before any resize or fused loop executes.
    fn prepare_dictionary_write(object: &mut Value, index: &Value) {
        let key = match index {
            Value::Int(key) => *key,
            Value::Str(key) => match Value::dict_index(key) {
                Ok(key) => key,
                Err(_) => return,
            },
            _ => return,
        };
        let len = match object {
            Value::Dict(map) if map.is_empty() && matches!(index, Value::Int(_)) => 0,
            Value::FixedDict { keys, .. } if keys.is_empty() && matches!(index, Value::Int(_)) => 0,
            Value::DenseIntDict(values) => values.len(),
            Value::DenseIntDictInt(values) => values.len(),
            Value::DenseIntDictIntFull(values) => values.len(),
            _ => return,
        };
        if key < 0 || usize::try_from(key).map_or(true, |key| key > len) {
            let entries = Value::map_entries(object).expect("dictionary checked");
            let map = entries
                .into_iter()
                .map(|(key, value)| (Value::dict_index(&key).expect("dense key"), value))
                .collect();
            *object = Value::IntDict(Arc::new(map));
        }
    }

    fn dense_int_dict_int_full_to_sparse(values: &[i64]) -> DenseIntDictInt {
        let mut sparse = Vec::with_capacity(values.len());
        for value in values.iter() {
            sparse.push(Some(*value));
        }
        sparse
    }

    fn dense_int_dict_int_full_to_dense(values: &[i64]) -> DenseIntDict {
        let mut dense = Vec::with_capacity(values.len());
        for value in values.iter() {
            dense.push(Value::Int(*value));
        }
        dense
    }

    fn dense_int_dict_to_dict(values: &[Value]) -> DictMap {
        let mut dict = DictMap::default();
        dict.reserve(values.len());
        for (index, value) in values.iter().enumerate() {
            dict.insert(Arc::from(index.to_string().as_str()), value.clone());
        }
        dict
    }

    fn dense_int_dict_int_to_dict(values: &[Option<i64>]) -> DictMap {
        let mut dict = DictMap::default();
        dict.reserve(values.len());
        for (index, value) in values.iter().enumerate() {
            dict.insert(
                Arc::from(index.to_string().as_str()),
                (*value).map(Value::Int).unwrap_or(Value::Null),
            );
        }
        dict
    }

    fn dense_int_dict_int_to_dense_int_dict(values: &[Option<i64>]) -> Vec<Value> {
        let mut dict = Vec::with_capacity(values.len());
        for value in values.iter() {
            dict.push((*value).map(Value::Int).unwrap_or(Value::Null));
        }
        dict
    }

    fn dense_int_dict_int_with_len(len: usize) -> Vec<Option<i64>> {
        // The first null value does not predict a large dense dictionary.
        // Subsequent contiguous writes use amortized Vec growth.
        vec![None; len]
    }

    /// Execute bytecode cooperatively until completion or Await suspension.
    pub fn execute_until_suspend(
        &mut self,
        chunk: BytecodeChunk,
    ) -> Result<VmExecutionResult, String> {
        self.cooperative_suspend_enabled = true;
        self.active_execution_context = None;

        let result = self.execute(chunk);
        self.cooperative_suspend_enabled = false;

        match result {
            Ok(value) => {
                if let Some(error) = Self::value_error_message(&value) {
                    Err(error)
                } else {
                    Ok(VmExecutionResult::Completed)
                }
            }
            Err(error) => {
                if let Some(context_id) = Self::parse_suspend_error(&error) {
                    Ok(VmExecutionResult::Suspended { context_id })
                } else {
                    Err(error)
                }
            }
        }
    }

    /// Resume a previously suspended execution context.
    pub fn resume_execution_context(
        &mut self,
        context_id: VmContextId,
    ) -> Result<VmExecutionResult, String> {
        self.switch_execution_context(context_id)?;
        self.cooperative_suspend_enabled = true;
        self.skip_execute_reset_once = true;

        let result = self.execute(BytecodeChunk::new());
        self.cooperative_suspend_enabled = false;

        match result {
            Ok(value) => {
                if let Some(error) = Self::value_error_message(&value) {
                    return Err(error);
                }
                self.execution_contexts.remove(&context_id);
                if self.active_execution_context == Some(context_id) {
                    self.active_execution_context = None;
                }
                Ok(VmExecutionResult::Completed)
            }
            Err(error) => {
                if let Some(suspended_context_id) = Self::parse_suspend_error(&error) {
                    Ok(VmExecutionResult::Suspended { context_id: suspended_context_id })
                } else {
                    Err(error)
                }
            }
        }
    }

    /// Returns the number of pending cooperative execution contexts.
    pub fn pending_execution_context_count(&self) -> usize {
        self.execution_contexts.len()
    }

    /// Run one cooperative round over all currently registered execution contexts.
    ///
    /// Each pending context is resumed once in deterministic ID order.
    /// Completed contexts are removed automatically.
    pub fn run_scheduler_round(&mut self) -> Result<VmSchedulerRoundResult, String> {
        measurement::add(Metric::SchedulerRounds, 1);
        let context_ids = self.list_execution_context_ids();
        let mut completed_contexts = 0;

        for context_id in context_ids {
            if !self.has_execution_context(context_id) {
                continue;
            }

            match self.resume_execution_context(context_id)? {
                VmExecutionResult::Completed => {
                    completed_contexts += 1;
                }
                VmExecutionResult::Suspended { .. } => {}
            }
        }

        Ok(VmSchedulerRoundResult {
            completed_contexts,
            pending_contexts: self.pending_execution_context_count(),
        })
    }

    /// Run the cooperative scheduler until all contexts complete or a round limit is hit.
    ///
    /// Returns an error when pending contexts remain after `max_rounds`.
    pub fn run_scheduler_until_complete(&mut self, max_rounds: usize) -> Result<(), String> {
        if 0 == max_rounds {
            return Err("Scheduler max_rounds must be greater than 0".to_string());
        }

        for _ in 0..max_rounds {
            if 0 == self.pending_execution_context_count() {
                return Ok(());
            }

            let round_result = self.run_scheduler_round()?;

            if 0 == round_result.pending_contexts {
                return Ok(());
            }

            if 0 == round_result.completed_contexts {
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
        }

        Err(format!(
            "Scheduler did not complete all contexts within {} rounds ({} pending)",
            max_rounds,
            self.pending_execution_context_count()
        ))
    }

    /// Run the cooperative scheduler until all contexts complete or a timeout is reached.
    ///
    /// Returns an error when pending contexts remain after the timeout budget elapses.
    pub fn run_scheduler_until_complete_with_timeout(
        &mut self,
        timeout: std::time::Duration,
    ) -> Result<(), String> {
        if timeout.is_zero() {
            return Err("Scheduler timeout must be greater than 0ms".to_string());
        }

        let start = std::time::Instant::now();
        let mut rounds: usize = 0;

        loop {
            if 0 == self.pending_execution_context_count() {
                return Ok(());
            }

            if start.elapsed() >= timeout {
                return Err(format!(
                    "Scheduler timed out after {}ms ({} rounds, {} pending)",
                    timeout.as_millis(),
                    rounds,
                    self.pending_execution_context_count()
                ));
            }

            let round_result = self.run_scheduler_round()?;
            rounds += 1;

            if 0 == round_result.pending_contexts {
                return Ok(());
            }

            if 0 == round_result.completed_contexts {
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
        }
    }

    /// Run the cooperative scheduler until all contexts complete without a
    /// wall-clock deadline. Callers must supply external supervision because
    /// a pending context can otherwise keep the process alive indefinitely.
    pub fn run_scheduler_until_complete_unbounded(&mut self) -> Result<(), String> {
        loop {
            if 0 == self.pending_execution_context_count() {
                return Ok(());
            }

            let round_result = self.run_scheduler_round()?;
            if 0 == round_result.pending_contexts {
                return Ok(());
            }
            if 0 == round_result.completed_contexts {
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
        }
    }

    /// Execute a bytecode chunk
    pub fn execute(&mut self, chunk: BytecodeChunk) -> Result<Value, String> {
        // Nested generator/callback entry can arrive on a small embedding stack.
        // Keep the large dispatch frame behind the growth check.
        stacker::maybe_grow(512 * 1024, 2 * 1024 * 1024, || self.execute_dispatch(chunk, true))
    }

    /// Internal wrappers start with arguments and a callable already on the VM
    /// stack. They are not standalone scripts: script translation starts with
    /// an empty virtual stack. Callees still use the ordinary JIT hot-call policy.
    fn execute_preloaded_callback(&mut self) -> Result<Value, String> {
        stacker::maybe_grow(512 * 1024, 2 * 1024 * 1024, || {
            self.execute_dispatch(self.chunk.clone(), false)
        })
    }

    /// Read named operands while borrowing immutable opcode metadata. Resolution
    /// and value cloning remain unchanged; no reference survives this operation.
    fn read_local_field(&self, slot: usize, field: &str) -> Result<(Value, Option<Value>), String> {
        let frame = self.call_frames.last().ok_or("FieldGetLocal requires call frame")?;
        let object =
            frame.local_slots.get(slot).ok_or_else(|| format!("Invalid local slot: {}", slot))?;
        Self::get_field_value(object, field, |name| self.globals.lock().unwrap().get(name))
    }

    // These builtins inspect their arguments without calling back into the
    // VM or borrowing a receiver. They still use the shared native dispatcher.
    fn borrows_native_arguments(name: &str) -> bool {
        matches!(
            name,
            "trim"
                | "split"
                | "join"
                | "len"
                | "byte_length"
                | "to_int"
                | "to_float"
                | "to_string"
                | "str"
                | "slice"
                | "type"
                | "has_key"
                | "contains"
                | "parse_json"
                | "to_json"
                | "push"
                | "append"
        )
    }

    // Resolve on every invocation so that shadowing in a frame, closure
    // or global scope remains observable.
    fn borrowed_native_name<'a>(&self, load: &'a OpCode) -> Option<&'a str> {
        let name = match load {
            OpCode::LoadVar(n) | OpCode::LoadGlobal(n) => n,
            _ => return None,
        };
        if !Self::borrows_native_arguments(name) && name != "__vm_for_iterable" {
            return None;
        }
        if matches!(load, OpCode::LoadVar(_))
            && self.call_frames.last().is_some_and(|frame| {
                frame.captured.contains_key(name) || frame.locals.contains_key(name)
            })
        {
            return None;
        }
        let env = self.globals.lock().unwrap();
        if !env.module_native_is_unshadowed(name)
            && (env.contains_binding(name) || !Interpreter::is_builtin_name(name))
        {
            return None;
        }
        Some(name)
    }

    // A single local argument can be borrowed directly without cloning
    // its contents onto the VM stack.
    fn try_named_native_call(&mut self, local: Option<usize>) -> Result<bool, String> {
        let load_ip = self.ip + usize::from(local.is_some());
        let [load, OpCode::Call(argc), ..] = &self.chunk.instructions[load_ip..] else {
            return Ok(false);
        };
        let Some(name) = self.borrowed_native_name(load) else { return Ok(false) };
        // The terminal JSON projection needs ownership of the input. Leave
        // candidate global stores to Call, which validates the full suffix.
        if name == "parse_json"
            && self.disposable_cli
            && !self.jit_enabled
            && self.call_frames.is_empty()
            && *argc == 1
            && matches!(
                self.chunk.instructions.get(load_ip + 2),
                Some(OpCode::StoreGlobal(_) | OpCode::DefineGlobal(_, _))
            )
        {
            return Ok(false);
        }
        let (start, args) = match local {
            Some(slot) if *argc == 1 => {
                let Some(value) = self.call_frames.last().and_then(|f| f.local_slots.get(slot))
                else {
                    return Ok(false);
                };
                (self.stack.len(), std::slice::from_ref(value))
            }
            Some(_) => return Ok(false),
            None => {
                let Some(start) = self.stack.len().checked_sub(*argc) else { return Ok(false) };
                (start, &self.stack[start..])
            }
        };
        // The regular bridge handles bytecode generators specially.
        if name == "__vm_for_iterable" && !matches!(args, [Value::Array(_)]) {
            return Ok(false);
        }
        self.ip = load_ip + 2;
        measurement::add(Metric::Calls, 1);
        let value = self.interpreter.call_native_function_impl(name, args);
        self.stack.truncate(start);
        self.push_borrowed_native_result(value)?;
        Ok(true)
    }

    fn push_borrowed_native_result(&mut self, value: Value) -> Result<(), String> {
        match value {
            Value::Error(message) | Value::ErrorObject { message, .. } => {
                self.throw_runtime_value(Value::Error(message))?
            }
            other => self.stack.push(other),
        }
        Ok(())
    }

    // Literal array positions and record fields need no temporary index
    // Value. Misses, conversions and negative indices retain normal dispatch
    // so the failed access is reported before any following call.
    fn try_literal_index(&mut self, constant: usize, slot: usize) -> Result<bool, String> {
        let Some(object) = self.call_frames.last().and_then(|f| f.local_slots.get(slot)) else {
            return Ok(false);
        };
        let item = match (object, self.chunk.constants.get(constant)) {
            (Value::Array(items), Some(Constant::Int(i))) => {
                usize::try_from(*i).ok().and_then(|index| items.get(index))
            }
            (Value::Dict(map), Some(Constant::String(key))) => map.get(key.as_str()),
            (Value::FixedDict { keys, values }, Some(Constant::String(key))) => keys
                .iter()
                .position(|k| k.as_ref() == key.as_str())
                .and_then(|index| values.get(index)),
            _ => None,
        };
        let Some(item) = item else { return Ok(false) };
        self.ip += 2;
        if let [load, OpCode::Call(1), ..] = &self.chunk.instructions[self.ip..] {
            if let Some(name) =
                self.borrowed_native_name(load).filter(|name| *name != "__vm_for_iterable")
            {
                self.ip += 2;
                measurement::add(Metric::Calls, 1);
                let result =
                    self.interpreter.call_native_function_impl(name, std::slice::from_ref(item));
                self.push_borrowed_native_result(result)?;
                return Ok(true);
            }
        }
        self.stack.push(item.clone());
        Ok(true)
    }

    // Borrow the array and its index directly from the frame. All malformed
    // operands, generators and byte sequences keep normal ForNext dispatch.
    fn try_array_step(&mut self) -> bool {
        let [OpCode::LoadLocal(a), OpCode::LoadLocal(i), OpCode::ForNext(end), ..] =
            &self.chunk.instructions[self.ip..]
        else {
            return false;
        };
        let Some(frame) = self.call_frames.last() else { return false };
        let (Some(Value::Array(items)), Some(Value::Int(index))) =
            (frame.local_slots.get(*a), frame.local_slots.get(*i))
        else {
            return false;
        };
        if *index < 0 {
            return false;
        }
        if let Some(value) = items.get(*index as usize) {
            self.stack.push(value.clone());
            self.ip += 3;
        } else {
            self.ip = *end;
        }
        true
    }

    // Keep the common checked counter update first. Only borrow a second
    // operand when it is a plain slot or constant, with no intervening effects.
    fn try_local_int_consumer(&mut self, left: i64) -> bool {
        let rest = &self.chunk.instructions[self.ip..];
        match rest {
            [OpCode::IndexGetInPlace(_) | OpCode::IndexSetInPlace(_), ..] => {
                self.try_local_array_index(left)
            }
            [rhs, op @ (OpCode::LessThan | OpCode::Equal), OpCode::JumpIfFalse(target), ..] => {
                let right = match rhs {
                    OpCode::LoadLocal(slot) => {
                        let frame = self.call_frames.last().expect("validated LoadLocal frame");
                        let Some(Value::Int(n)) = frame.local_slots.get(*slot) else {
                            return false;
                        };
                        *n
                    }
                    OpCode::LoadConst(index) => {
                        let Some(Constant::Int(n)) = self.chunk.constants.get(*index) else {
                            return false;
                        };
                        *n
                    }
                    _ => return false,
                };
                let condition =
                    if matches!(op, OpCode::LessThan) { left < right } else { left == right };
                // A short-circuit expression can retain the result on one edge.
                let next = if condition { self.ip + 3 } else { *target };
                if !matches!(self.chunk.instructions.get(next), Some(OpCode::Pop)) {
                    return false;
                }
                self.ip = next + 1;
                true
            }
            _ => false,
        }
    }

    // LoadLocal has already validated the integer index and advanced ip.
    // Leave the stack and locals untouched on a miss so the ordinary opcode
    // owns negative indexing, coercion, binding errors and catch locations.
    fn try_local_array_index(&mut self, index: i64) -> bool {
        let Ok(index) = usize::try_from(index) else { return false };
        let frame = self.call_frames.last_mut().expect("validated LoadLocal frame");
        match &self.chunk.instructions[self.ip..] {
            [OpCode::IndexGetInPlace(slot), ..] => {
                let Some(Value::Array(items)) = frame.local_slots.get(*slot) else {
                    return false;
                };
                let Some(value) = items.get(index) else { return false };
                self.stack.push(value.clone());
                self.ip += 1;
            }
            [OpCode::IndexSetInPlace(slot), OpCode::Pop, ..] => {
                if frame.local_slot_binding_kinds.get(*slot) != Some(&BytecodeBindingKind::Mutable)
                {
                    return false;
                }
                let Some(Value::Array(items)) = frame.local_slots.get_mut(*slot) else {
                    return false;
                };
                if index >= items.len() {
                    return false;
                }
                // Keep the RHS alive across detachment, including a[i] = a.
                let Some(value) = self.stack.pop() else { return false };
                local_ops::write_element(items, index, value);
                self.ip += 2;
            }
            _ => return false,
        }
        true
    }

    // Complete a discarded local integer update without moving its operands
    // through the stack. Failures must reach the ordinary arithmetic/store
    // instructions so catches see the original value and source location.
    #[inline]
    fn try_local_int_update(&mut self, slot: usize, index: usize, subtract: bool) -> bool {
        let Some(Constant::Int(right)) = self.chunk.constants.get(index) else { return false };
        let Some(frame) = self.call_frames.last_mut() else { return false };
        let Some(Value::Int(left)) = frame.local_slots.get_mut(slot) else { return false };
        if frame.local_slot_binding_kinds.get(slot) != Some(&BytecodeBindingKind::Mutable)
            || frame.local_slot_initialized.get(slot) != Some(&true)
        {
            return false;
        }
        let result = if subtract { left.checked_sub(*right) } else { left.checked_add(*right) };
        let Some(result) = result else { return false };
        *left = result;
        self.ip += 5;
        true
    }

    // These representations store the exact length returned by native len.
    // Strings need character counting and other inputs use normal dispatch.
    fn sequence_len(value: &Value) -> Option<i64> {
        match value {
            Value::Bytes(bytes) => Some(bytes.len() as i64),
            Value::Array(items) => Some(items.len() as i64),
            _ => None,
        }
    }

    #[cfg(feature = "runtime-jit")]
    // SAFETY:
    // - Preconditions: vm is live and aligned with exclusive access to the
    //   interpreter environment. The input borrows a separate native root.
    // - Postconditions: only a successful builtin call flushes publication.
    pub(crate) unsafe fn jit_sequence_len(vm: *mut Self, value: &Value) -> Option<i64> {
        let len = Self::sequence_len(value)?;
        // SAFETY:
        // - Preconditions: the caller grants exclusive access to the environment.
        // - Postconditions: no other VM field is borrowed and no reference escapes.
        let env = unsafe { &mut *std::ptr::addr_of_mut!((*vm).interpreter.env) };
        env.flush_indexed_publication();
        Some(len)
    }

    /// The compiler emits this sequence for a statement such as a[i] = x.
    /// Take a snapshot of the index before mutating the receiver, including
    /// when the two slots alias. Leave immutable or malformed cases to the
    /// original instruction for its exact diagnostic.
    fn try_local_index_store(&mut self, index_slot: usize) -> Result<bool, String> {
        let [OpCode::IndexSetInPlace(dest), OpCode::Pop, ..] =
            &self.chunk.instructions[self.ip + 1..]
        else {
            return Ok(false);
        };
        let Some(frame) = self.call_frames.last_mut() else { return Ok(false) };
        if frame.local_slot_binding_kinds.get(*dest) != Some(&BytecodeBindingKind::Mutable) {
            return Ok(false);
        }
        let Some(index) = frame.local_slots.get(index_slot).cloned() else { return Ok(false) };
        if *dest >= frame.local_slots.len() {
            return Ok(false);
        }
        let Some(value) = self.stack.pop() else { return Ok(false) };
        self.ip += 2;
        match frame.write_index(*dest, index, value) {
            Ok(()) => self.ip += 1,
            Err(error) => self.throw_runtime_value(Value::Error(error))?,
        }
        Ok(true)
    }

    /// Evaluate a prefix of `load local; (load operand; binary op)+` in a
    /// scalar accumulator. Each pair is pure and has zero net stack effect.
    /// On unsupported types or arithmetic failure leave the pair untouched
    /// for ordinary dispatch, including its precise error/handler state.
    #[inline]
    fn try_local_numeric(&mut self, slot: usize) -> bool {
        if let [OpCode::LoadConst(index), op @ (OpCode::Add | OpCode::Sub), OpCode::StoreLocal(dest), OpCode::Pop, ..] =
            &self.chunk.instructions[self.ip + 1..]
        {
            if *dest == slot {
                return self.try_local_int_update(slot, *index, matches!(op, OpCode::Sub));
            }
        }
        self.try_numeric_chain(slot)
    }

    fn try_numeric_chain(&mut self, slot: usize) -> bool {
        let Some(frame) = self.call_frames.last_mut() else { return false };
        let Some(mut left) = frame.local_slots.get(slot).and_then(LocalNumber::read) else {
            return false;
        };
        let code = &self.chunk.instructions;
        let mut next = self.ip + 1;
        while let [load, op, ..] = &code[next..] {
            let right = match load {
                OpCode::LoadLocal(slot) => frame.local_slots.get(*slot).and_then(LocalNumber::read),
                OpCode::LoadConst(index) => match self.chunk.constants.get(*index) {
                    Some(Constant::Int(i)) => Some(LocalNumber::Int(*i)),
                    Some(Constant::Float(f)) => Some(LocalNumber::Float(*f)),
                    _ => None,
                },
                _ => None,
            };
            let Some(right) = right else { break };
            let operator = match op {
                OpCode::Add => "+",
                OpCode::Sub => "-",
                OpCode::Mul => "*",
                OpCode::Div => "/",
                OpCode::Mod => "%",
                OpCode::LessThan
                | OpCode::GreaterThan
                | OpCode::LessEqual
                | OpCode::GreaterEqual => {
                    let symbol = match op {
                        OpCode::LessThan => "<",
                        OpCode::GreaterThan => ">",
                        OpCode::LessEqual => "<=",
                        _ => ">=",
                    };
                    let condition = match (left, right) {
                        (LocalNumber::Int(a), LocalNumber::Int(b)) => match op {
                            OpCode::LessThan => a < b,
                            OpCode::GreaterThan => a > b,
                            OpCode::LessEqual => a <= b,
                            _ => a >= b,
                        },
                        _ => {
                            let Ok(condition) =
                                Value::compare_order(&left.value(), symbol, &right.value())
                            else {
                                break;
                            };
                            condition
                        }
                    };
                    self.ip = next + 2;
                    // On fallthrough the compiler discards the condition. A
                    // taken branch retains it, including short-circuit uses.
                    if condition
                        && matches!(&code[self.ip..], [OpCode::JumpIfFalse(_), OpCode::Pop, ..])
                    {
                        self.ip += 2;
                    } else {
                        self.stack.push(Value::Bool(condition));
                    }
                    return true;
                }
                _ => break,
            };
            left = match (left, right) {
                (LocalNumber::Int(a), LocalNumber::Int(b)) => {
                    // A failed check falls through to ordinary dispatch for
                    // the source diagnostic, without formatting a discarded error.
                    let result = match op {
                        OpCode::Add => a.checked_add(b),
                        OpCode::Sub => a.checked_sub(b),
                        OpCode::Mul => a.checked_mul(b),
                        OpCode::Div => a.checked_div(b),
                        OpCode::Mod => a.checked_rem(b),
                        _ => None,
                    };
                    let Some(result) = result else { break };
                    LocalNumber::Int(result)
                }
                _ => {
                    let Ok(result) = Value::checked_float_arithmetic(
                        left.as_float(),
                        operator,
                        right.as_float(),
                    ) else {
                        break;
                    };
                    LocalNumber::Float(result)
                }
            };
            next += 2;
        }
        if next == self.ip + 1 {
            return false;
        }
        self.ip = next;
        // Only bypass the general store for an initialized, mutable slot.
        if let [OpCode::StoreLocal(dest), OpCode::Pop, ..] = &code[next..] {
            if frame.local_slot_initialized.get(*dest) == Some(&true)
                && frame.local_slot_binding_kinds.get(*dest) == Some(&BytecodeBindingKind::Mutable)
            {
                if let Some(target) = frame.local_slots.get_mut(*dest) {
                    *target = left.value();
                    self.ip += 2;
                    return true;
                }
            }
        }
        self.stack.push(left.value());
        true
    }

    fn execute_named_load(&mut self, debug_vm: bool) -> Result<(), String> {
        let instruction = &self.chunk.instructions[self.ip];
        self.ip += 1;
        match instruction {
            OpCode::LoadVar(name) => {
                // Look in current call frame first - check captured variables (Arc<Mutex<Value>>) first, then locals
                let value = if let Some(frame) = self.call_frames.last() {
                    if debug_vm {
                        eprintln!("LoadVar('{}'):  checking frame captured ({} entries) and locals ({} entries)",
                        name, frame.captured.len(), frame.locals.len());
                    }

                    // Check captured variables first (these are shared mutable references)
                    if let Some(captured_ref) = frame.captured.get(name) {
                        if debug_vm {
                            eprintln!("LoadVar('{}'): found in captured", name);
                        }
                        Some(captured_ref.lock().unwrap().clone())
                    } else {
                        // Fall back to locals
                        frame.locals.get(name).cloned()
                    }
                } else {
                    if debug_vm {
                        eprintln!("LoadVar('{}'): no call frame", name);
                    }
                    None
                };

                let value = value
                    .or_else(|| {
                        let global_val = self.resolve_global_value(name);
                        if debug_vm {
                            eprintln!(
                                "LoadVar('{}'): checking globals -> {:?}",
                                name,
                                global_val.is_some()
                            );
                        }
                        global_val
                    })
                    .ok_or_else(|| {
                        if debug_vm {
                            eprintln!(
                                "LoadVar('{}'): FAILED - not in captured, locals or globals",
                                name
                            );
                            eprintln!(
                                "  Current frame captured: {:?}",
                                self.call_frames
                                    .last()
                                    .map(|f| f.captured.keys().collect::<Vec<_>>())
                            );
                            eprintln!(
                                "  Current frame locals: {:?}",
                                self.call_frames
                                    .last()
                                    .map(|f| f.locals.keys().collect::<Vec<_>>())
                            );
                        }
                        Self::undefined_variable_message(name)
                    })?;

                self.stack.push(value);
            }

            OpCode::LoadGlobal(name) => {
                let value = self
                    .resolve_global_value(name)
                    .ok_or_else(|| Self::undefined_variable_message(name))?;
                self.stack.push(value);
            }

            _ => unreachable!("expected named load opcode"),
        }
        Ok(())
    }

    /// Consume a resolved write's operands without copying its opcode metadata.
    /// Short paths live on this call's stack; arbitrary deeper paths keep the
    /// existing owned storage. No values survive the operation in a reuse pool.
    fn execute_path_update(&mut self) -> Result<(), String> {
        use crate::interpreter::assignment::{self, Access};
        let instruction = &self.chunk.instructions[self.ip];
        self.ip += 1;
        let (binding, root, shape) = match instruction {
            OpCode::UpdateBindingPath(binding, shape) => (Some(binding.clone()), None, shape),
            OpCode::UpdatePath(shape) => {
                (None, Some(self.stack.pop().ok_or("Stack underflow")?), shape)
            }
            _ => unreachable!("expected assignment path opcode"),
        };
        let mut storage = assignment::ResolvedPath::new(shape.len());
        let path = storage.as_mut_slice();
        for (slot, access) in path.iter_mut().rev().zip(shape.iter().rev()) {
            *slot = match access {
                Some(field) => Access::Field(field.clone()),
                None => Access::Index(self.stack.pop().ok_or("Stack underflow")?),
            };
        }
        let value = self.stack.pop().ok_or("Stack underflow")?;
        if let Some(binding) = binding {
            let mut validated = std::mem::take(&mut self.path_depth_valid);
            let result = self.mutate_binding(&binding, |root| {
                assignment::update_checked(root, path, value, &mut validated)
            });
            self.path_depth_valid = validated;
            if let Err(error) = result {
                self.throw_runtime_value(Value::Error(error))?;
            } else {
                self.stack.push(Value::Null);
            }
        } else {
            match assignment::update(root.expect("owned path root"), path, value) {
                Ok(updated) => {
                    self.push_checked_value(updated, "updating nested assignment")?;
                }
                Err(error) => self.throw_runtime_value(Value::Error(error))?,
            }
        }
        Ok(())
    }

    fn execute_dispatch(
        &mut self,
        chunk: BytecodeChunk,
        standalone_script: bool,
    ) -> Result<Value, String> {
        measurement::add(Metric::VmEntries, 1);
        let _measurement = measurement::Span::new(Metric::VmWallNs);
        let _hashmap_profile_guard = HashMapProfileGuard::new();
        if self.skip_execute_reset_once {
            self.skip_execute_reset_once = false;
        } else {
            self.set_chunk(chunk);
            self.ip = 0;
            self.stack.clear();
        }

        // Try to JIT-compile the entire script for maximum performance
        let allow_script_jit = standalone_script
            && self.jit_enabled
            && self.warmup.is_none()
            && std::env::var("DISABLE_SCRIPT_JIT").is_err();
        if allow_script_jit {
            let mut script_jit_safe = true;

            for constant in &self.chunk.constants {
                if matches!(constant, Constant::String(_)) {
                    script_jit_safe = false;
                    break;
                }
            }

            if script_jit_safe {
                for instruction in &self.chunk.instructions {
                    if matches!(
                        instruction,
                        OpCode::MakeDict(_)
                            | OpCode::MakeDictWithKeys(_)
                            | OpCode::Add
                            | OpCode::Sub
                            | OpCode::Mul
                            | OpCode::Div
                            | OpCode::Mod
                            | OpCode::Negate
                            | OpCode::Not
                            | OpCode::IndexGet
                            | OpCode::IndexSet
                            | OpCode::UpdatePath(_)
                            | OpCode::UpdateBindingPath(_, _)
                            | OpCode::TryAppendAssign(_, _)
                            | OpCode::TryStringAppendAssign(_, _)
                            | OpCode::GuardAppendPath(_)
                            | OpCode::AppendBindingPath(_, _)
                            | OpCode::TryPopRebind(_, _, _, _, _)
                            | OpCode::IndexGetInPlace(_)
                            | OpCode::IndexSetInPlace(_)
                            | OpCode::LoadVar(_)
                            | OpCode::LoadGlobal(_)
                            | OpCode::DefineGlobal(_, _)
                            | OpCode::EnsureMutableGlobalForMutation(_)
                            | OpCode::SumIntMapUntilLocalInPlace(_, _, _, _)
                            | OpCode::FillIntMapWithDoubleUntilLocalInPlace(_, _, _)
                    ) {
                        script_jit_safe = false;
                        break;
                    }
                }
            }

            // Attempt to compile the entire script
            if script_jit_safe && self.ensure_jit_compiler() {
                match self
                    .jit_compiler
                    .as_mut()
                    .expect("JIT compiler initialized when JIT is enabled")
                    .compile_script(&self.chunk, "__main__")
                {
                    Ok(compiled_fn) => {
                        if std::env::var("DEBUG_JIT").is_ok() {
                            eprintln!("JIT: Successfully compiled top-level script - EXECUTING!");
                        }

                        // Execute the JIT-compiled script
                        let vm_ptr: *mut std::ffi::c_void = self as *mut _ as *mut std::ffi::c_void;
                        let stack_ptr: *mut Vec<Value> = &mut self.stack;

                        let mut globals_guard = self.globals.lock().unwrap();
                        let globals_ptr: *mut HashMap<String, Value> = &mut globals_guard.scopes[0];

                        // For top-level scripts, globals = locals
                        let locals_ptr: *mut HashMap<String, Value> = globals_ptr;

                        let mut vm_context = crate::jit::VMContext::new_with_vm(
                            stack_ptr,
                            locals_ptr,
                            globals_ptr,
                            vm_ptr,
                        );
                        vm_context.task_cancellation = self
                            .interpreter
                            .task_cancellation
                            .as_ref()
                            .map_or(std::ptr::null(), Arc::as_ptr);
                        vm_context.local_slots_ptr = match self.call_frames.last_mut() {
                            Some(frame) => &mut frame.local_slots as *mut Vec<Value>,
                            None => std::ptr::null_mut(),
                        };
                        vm_context.obj_stack_ptr = &mut self.jit_obj_stack as *mut Vec<Value>;

                        let cache_key = self.chunk.code_identity();
                        if !self.jit_var_names_cache.contains_key(&cache_key) {
                            let mut cached_var_names = HashMap::new();
                            Self::register_jit_local_names(&self.chunk, &mut cached_var_names);

                            for instr in &self.chunk.instructions {
                                match instr {
                                    OpCode::LoadVar(name)
                                    | OpCode::StoreVar(name)
                                    | OpCode::LoadGlobal(name)
                                    | OpCode::StoreGlobal(name) => {
                                        use std::collections::hash_map::DefaultHasher;
                                        use std::hash::{Hash, Hasher};
                                        let mut hasher = DefaultHasher::new();
                                        name.hash(&mut hasher);
                                        let hash = hasher.finish();
                                        cached_var_names.insert(hash, name.clone());
                                    }
                                    _ => {}
                                }
                            }

                            self.jit_var_names_cache
                                .insert(cache_key.clone(), Arc::new(cached_var_names));
                        }

                        let var_names_ptr: *mut HashMap<u64, String> = self
                            .jit_var_names_cache
                            .get_mut(&cache_key)
                            .map(|v| Arc::as_ptr(v) as *mut HashMap<u64, String>)
                            .unwrap_or(std::ptr::null_mut());
                        vm_context.var_names_ptr = var_names_ptr;

                        drop(globals_guard); // Release lock before calling compiled code

                        let status_code = invoke_compiled_fn(compiled_fn, &mut vm_context);
                        if let Some(error) = vm_context.runtime_error.take() {
                            return Err(error);
                        }

                        if status_code < 0 {
                            if std::env::var("DEBUG_JIT").is_ok() {
                                eprintln!(
                                    "JIT: Script execution returned error code: {}",
                                    status_code
                                );
                            }
                            // Fall back to interpreter on JIT error
                        } else {
                            // Script executed successfully
                            // Top of stack is the result (if any)
                            return Ok(self.stack.last().cloned().unwrap_or(Value::Null));
                        }
                    }
                    Err(e) => {
                        if std::env::var("DEBUG_JIT").is_ok() {
                            eprintln!("JIT: Could not compile script: {}", e);
                            eprintln!("JIT: Falling back to interpreter");
                        }
                        // Fall through to interpreter
                    }
                }
            }
        }

        let debug_vm = std::env::var("DEBUG_VM").is_ok();
        // Interpreter fallback or JIT disabled
        let keep_loop_in_vm = self.jit_enabled
            && (self.chunk.call_metadata().has_map_fusion
                || (self.warmup.is_some() && self.chunk.call_metadata().has_record_loop));

        loop {
            if self.interpreter.task_is_cancelled() {
                return Err("Task was cancelled".to_owned());
            }
            if self.ip >= self.chunk.instructions.len() {
                // Reached end of program
                return Ok(Value::Null);
            }

            // Check if we should JIT compile this hot path
            if self.jit_enabled && !keep_loop_in_vm {
                // For loops (backward jumps), check if we should compile
                let jump_target = match self.chunk.instructions.get(self.ip) {
                    Some(OpCode::JumpBack(target)) => Some(*target),
                    _ => None,
                };
                if let Some(jump_target) = jump_target.filter(|&start| {
                    self.warmup.as_mut().is_none_or(|heat| {
                        let code = self.chunk.code_identity();
                        let hot = heat.hot_loop(code, self.ip, start, || {
                            // A hot backedge pays for whole-function lowering on
                            // the next call. Never reset a past or failed attempt.
                            if let Some(score) = self.function_call_counts.get_mut(&code) {
                                let limit =
                                    tiering::Warmup::threshold(self.chunk.instructions.len());
                                let pending = *score < limit;
                                *score = (*score).max(limit - 1);
                                return pending
                                    && !measurement::is_enabled()
                                    && self.chunk.instructions.get(start..self.ip).is_some_and(
                                        |body| {
                                            body.len() <= 128
                                                && body
                                                    .iter()
                                                    .any(|op| matches!(op, OpCode::Call(_)))
                                        },
                                    );
                            }
                            false
                        });
                        #[cfg(feature = "runtime-jit")]
                        if hot
                            && self.jit_compiler.is_none()
                            && !debug_vm
                            && !measurement::is_enabled()
                        {
                            return heat.supports(code, self.ip, || {
                                // Filter call-bearing outer loops. Preserve the normal
                                // hot-entry and failure policy for standalone loops.
                                !self.chunk.instructions.get(start..self.ip).is_some_and(|body| {
                                    body.iter().any(|op| matches!(op, OpCode::Call(_)))
                                }) || JitCompiler::supports_loop(&self.chunk, start, self.ip)
                            });
                        }
                        hot
                    })
                }) {
                    if !self.ensure_jit_compiler() {
                        continue;
                    }
                    if self
                        .jit_compiler
                        .as_ref()
                        .expect("JIT compiler initialized when JIT is enabled")
                        .is_chunk_loop_blocked(self.chunk.code_identity(), jump_target, self.ip)
                    {
                        // Loop is known to be incompatible with JIT
                    } else if self
                        .jit_compiler
                        .as_mut()
                        .expect("JIT compiler initialized when JIT is enabled")
                        .should_execute_chunk_loop(self.chunk.code_identity(), jump_target, self.ip)
                    {
                        // PRE-SCAN: Check if loop contains only supported opcodes
                        // This prevents compilation failures and maintains correctness
                        let mut int_dict_slots = std::collections::HashSet::new();
                        let mut int_dict_loop_valid =
                            !std::env::var("DISABLE_INT_DICT_LOOP_JIT").is_ok();

                        if int_dict_loop_valid {
                            for instr in
                                self.chunk.instructions.iter().take(self.ip + 1).skip(jump_target)
                            {
                                match instr {
                                    OpCode::IndexGetInPlace(slot)
                                    | OpCode::IndexSetInPlace(slot) => {
                                        int_dict_slots.insert(*slot);
                                    }
                                    _ => {}
                                }
                            }

                            if !int_dict_slots.is_empty() {
                                for instr in self
                                    .chunk
                                    .instructions
                                    .iter()
                                    .take(self.ip + 1)
                                    .skip(jump_target)
                                {
                                    match instr {
                                        OpCode::LoadLocal(slot)
                                        | OpCode::FieldGetLocal(slot, _)
                                        | OpCode::StoreLocal(slot)
                                        | OpCode::DefineLocal(slot)
                                        | OpCode::ReleaseDeadLocal(slot) => {
                                            if int_dict_slots.contains(slot) {
                                                int_dict_loop_valid = false;
                                                break;
                                            }
                                        }
                                        _ => {}
                                    }
                                }
                            }

                            if int_dict_loop_valid && !int_dict_slots.is_empty() {
                                if let Some(frame) = self.call_frames.last() {
                                    for slot in &int_dict_slots {
                                        let object = match frame.local_slots.get(*slot) {
                                            Some(value) => value,
                                            None => {
                                                int_dict_loop_valid = false;
                                                break;
                                            }
                                        };

                                        match object {
                                            Value::IntDict(dict) => {
                                                if Arc::strong_count(dict) != 1 {
                                                    int_dict_loop_valid = false;
                                                    break;
                                                }
                                            }
                                            Value::DenseIntDict(values) => {
                                                if Arc::strong_count(values) != 1 {
                                                    int_dict_loop_valid = false;
                                                    break;
                                                }
                                            }
                                            Value::DenseIntDictInt(values) => {
                                                if Arc::strong_count(values) != 1 {
                                                    int_dict_loop_valid = false;
                                                    break;
                                                }
                                            }
                                            Value::DenseIntDictIntFull(values) => {
                                                if Arc::strong_count(values) != 1 {
                                                    int_dict_loop_valid = false;
                                                    break;
                                                }
                                            }
                                            Value::Dict(dict) => {
                                                if !dict.is_empty() {
                                                    int_dict_loop_valid = false;
                                                    break;
                                                }
                                            }
                                            _ => {
                                                int_dict_loop_valid = false;
                                                break;
                                            }
                                        }
                                    }
                                } else {
                                    int_dict_loop_valid = false;
                                }
                            }
                        }

                        let can_compile_loop = if int_dict_loop_valid && !int_dict_slots.is_empty()
                        {
                            self.jit_compiler
                                .as_ref()
                                .expect("JIT compiler initialized when JIT is enabled")
                                .can_compile_loop_with_int_dicts(&self.chunk, jump_target, self.ip)
                        } else {
                            self.jit_compiler
                                .as_ref()
                                .expect("JIT compiler initialized when JIT is enabled")
                                .can_compile_loop(&self.chunk, jump_target, self.ip)
                        };

                        if can_compile_loop {
                            let mut store_vars = std::collections::HashSet::new();
                            for instr in
                                self.chunk.instructions.iter().take(self.ip + 1).skip(jump_target)
                            {
                                match instr {
                                    OpCode::StoreVar(name) | OpCode::StoreGlobal(name) => {
                                        store_vars.insert(name.clone());
                                    }
                                    _ => {}
                                }
                            }

                            if store_vars.len() > 2 {
                                // Skip loop JIT for complex update patterns to preserve correctness
                                // (e.g., multiple dependent variable updates per iteration)
                                self.jit_compiler
                                    .as_mut()
                                    .expect("JIT compiler initialized when JIT is enabled")
                                    .block_chunk_loop(
                                        self.chunk.code_identity(),
                                        jump_target,
                                        self.ip,
                                    );
                            } else {
                                // Try to compile this hot loop
                                // IMPORTANT: Compile from the loop START (jump_target), not from the JumpBack!
                                // The JumpBack just marks the end of the loop
                                let compile_result =
                                    if int_dict_loop_valid && !int_dict_slots.is_empty() {
                                        self.jit_compiler
                                            .as_mut()
                                            .expect("JIT compiler initialized when JIT is enabled")
                                            .compile_loop_with_int_dicts(
                                                &self.chunk,
                                                jump_target,
                                                self.ip,
                                                int_dict_slots,
                                            )
                                    } else {
                                        self.jit_compiler
                                            .as_mut()
                                            .expect("JIT compiler initialized when JIT is enabled")
                                            .compile_loop_with_int_dicts(
                                                &self.chunk,
                                                jump_target,
                                                self.ip,
                                                std::collections::HashSet::new(),
                                            )
                                    };

                                match compile_result {
                                    Ok(compiled_fn) => {
                                        if std::env::var("DEBUG_JIT_LOOP").is_ok() {
                                            eprintln!(
                                                "JIT: Compiled loop ({}..={})",
                                                jump_target, self.ip
                                            );
                                        }
                                        let loop_exit_ip;
                                        let mut max_target = self.ip;

                                        for instr in self
                                            .chunk
                                            .instructions
                                            .iter()
                                            .take(self.ip + 1)
                                            .skip(jump_target)
                                        {
                                            match instr {
                                                OpCode::Jump(target)
                                                | OpCode::JumpIfFalse(target)
                                                | OpCode::JumpIfTrue(target)
                                                | OpCode::JumpBack(target) => {
                                                    if *target > max_target {
                                                        max_target = *target;
                                                    }
                                                }
                                                _ => {}
                                            }
                                        }

                                        loop_exit_ip = max_target + 1;

                                        // Successfully compiled! Now EXECUTE the compiled function
                                        if std::env::var("DEBUG_JIT").is_ok() {
                                            eprintln!(
                                                "JIT: Successfully compiled hot loop starting at offset {} - EXECUTING NOW!",
                                                jump_target
                                            );
                                        }
                                        if std::env::var("DEBUG_JIT_LOOP").is_ok() {
                                            eprintln!(
                                                "JIT: Executing compiled loop ({}..={})",
                                                jump_target, self.ip
                                            );
                                        }

                                        // Get VM pointer early (before any borrows)
                                        let vm_ptr: *mut std::ffi::c_void =
                                            self as *mut _ as *mut std::ffi::c_void;

                                        // Execute the JIT-compiled function
                                        // Get mutable pointers to VM state for VMContext
                                        let stack_ptr: *mut Vec<Value> = &mut self.stack;

                                        // Get globals - lock and get mutable reference to the first scope
                                        let mut globals_guard = self.globals.lock().unwrap();
                                        let globals_ptr: *mut HashMap<String, Value> =
                                            &mut globals_guard.scopes[0];

                                        // Get locals from current call frame, or use globals if at top level
                                        let locals_ptr: *mut HashMap<String, Value> =
                                            if let Some(frame) = self.call_frames.last_mut() {
                                                &mut frame.locals
                                            } else {
                                                // Top-level: use globals as locals
                                                globals_ptr
                                            };

                                        // Create VMContext with VM pointer for Call opcode support
                                        let mut vm_context = crate::jit::VMContext::new_with_vm(
                                            stack_ptr,
                                            locals_ptr,
                                            globals_ptr,
                                            vm_ptr,
                                        );
                                        vm_context.task_cancellation = self
                                            .interpreter
                                            .task_cancellation
                                            .as_ref()
                                            .map_or(std::ptr::null(), Arc::as_ptr);
                                        vm_context.loop_environment_ptr = &mut *globals_guard;
                                        vm_context.loop_stack_base = self.stack.len();
                                        vm_context.local_slots_ptr =
                                            match self.call_frames.last_mut() {
                                                Some(frame) => {
                                                    &mut frame.local_slots as *mut Vec<Value>
                                                }
                                                None => std::ptr::null_mut(),
                                            };
                                        vm_context.obj_stack_ptr =
                                            &mut self.jit_obj_stack as *mut Vec<Value>;

                                        let cache_key = self.chunk.code_identity();
                                        if !self.jit_var_names_cache.contains_key(&cache_key) {
                                            let mut cached_var_names = HashMap::new();
                                            Self::register_jit_local_names(
                                                &self.chunk,
                                                &mut cached_var_names,
                                            );

                                            for instr in &self.chunk.instructions {
                                                match instr {
                                                    OpCode::LoadVar(name)
                                                    | OpCode::StoreVar(name)
                                                    | OpCode::LoadGlobal(name)
                                                    | OpCode::StoreGlobal(name) => {
                                                        use std::collections::hash_map::DefaultHasher;
                                                        use std::hash::{Hash, Hasher};
                                                        let mut hasher = DefaultHasher::new();
                                                        name.hash(&mut hasher);
                                                        let hash = hasher.finish();
                                                        cached_var_names.insert(hash, name.clone());
                                                    }
                                                    _ => {}
                                                }
                                            }

                                            self.jit_var_names_cache.insert(
                                                cache_key.clone(),
                                                Arc::new(cached_var_names),
                                            );
                                        }

                                        let var_names_ptr: *mut HashMap<u64, String> = self
                                            .jit_var_names_cache
                                            .get_mut(&cache_key)
                                            .map(|v| Arc::as_ptr(v) as *mut HashMap<u64, String>)
                                            .unwrap_or(std::ptr::null_mut());
                                        vm_context.var_names_ptr = var_names_ptr;

                                        // Execute the compiled function
                                        let result_code =
                                            invoke_compiled_fn(compiled_fn, &mut vm_context);
                                        // Unwinding may acquire globals; preserve the loop's
                                        // existing lock protection during native execution.
                                        drop(globals_guard);
                                        if let Some(error) = vm_context.runtime_error.take() {
                                            self.throw_runtime_value(Value::Error(error))?;
                                            continue;
                                        }

                                        if let Some(resume_ip) = vm_context.loop_resume_ip {
                                            self.jit_compiler.as_mut().unwrap().record_loop_exit(
                                                self.chunk.code_identity(),
                                                jump_target,
                                                self.ip,
                                                resume_ip <= self.ip,
                                            );
                                            if resume_ip > self.ip
                                                && std::env::var("DEBUG_JIT").is_ok()
                                            {
                                                eprintln!("JIT: Execution completed successfully!");
                                            }
                                            self.ip = resume_ip;
                                            continue;
                                        }

                                        if result_code != 0 {
                                            return Err(format!(
                                                "JIT execution failed with code: {}",
                                                result_code
                                            ));
                                        }

                                        if std::env::var("DEBUG_JIT").is_ok() {
                                            eprintln!("JIT: Execution completed successfully!");
                                        }

                                        // The JIT function executed the loop completely
                                        // Skip past the entire compiled loop range (including exit block)
                                        self.jit_compiler.as_mut().unwrap().record_loop_exit(
                                            self.chunk.code_identity(),
                                            jump_target,
                                            self.ip,
                                            false,
                                        );
                                        self.ip = loop_exit_ip;
                                        continue;
                                    }
                                    Err(e) => {
                                        // Compilation failed - this shouldn't happen if pre-scan worked
                                        if std::env::var("DEBUG_JIT").is_ok() {
                                            eprintln!(
                                                "JIT: Unexpected compilation failure at offset {}: {}",
                                                jump_target, e
                                            );
                                        }
                                        self.jit_compiler
                                            .as_mut()
                                            .expect("JIT compiler initialized when JIT is enabled")
                                            .block_chunk_loop(
                                                self.chunk.code_identity(),
                                                jump_target,
                                                self.ip,
                                            );
                                    }
                                }
                            }
                        } else {
                            // Loop contains unsupported opcodes - skip JIT compilation
                            // This is normal for loops with function calls, strings, etc.
                            if std::env::var("DEBUG_JIT").is_ok() {
                                eprintln!(
                                    "JIT: Loop at offset {} contains unsupported opcodes, using interpreter",
                                    jump_target
                                );
                            }
                            self.jit_compiler
                                .as_mut()
                                .expect("JIT compiler initialized when JIT is enabled")
                                .block_chunk_loop(self.chunk.code_identity(), jump_target, self.ip);
                        }
                    }
                }
            }

            // These operations only borrow opcode metadata while resolving values.
            match &self.chunk.instructions[self.ip] {
                &OpCode::LoadLocal(slot) => {
                    if self.interpreter.task_cancellation.is_none() {
                        // The normal IndexGetInPlace consumes its index before
                        // raising an error. Borrow both operands, so neither the
                        // success path nor the handler needs a temporary operand.
                        if let Some(OpCode::IndexGetInPlace(container)) =
                            self.chunk.instructions.get(self.ip + 1)
                        {
                            if let Some(frame) = self.call_frames.last() {
                                if let (Some(object), Some(index)) =
                                    (frame.local_slots.get(*container), frame.local_slots.get(slot))
                                {
                                    let result = if frame.packed.get(*container).is_some() {
                                        let index = index.clone();
                                        self.call_frames
                                            .last_mut()
                                            .unwrap()
                                            .read_index(*container, &index)
                                    } else {
                                        Self::get_indexed_value(object, index)
                                    };
                                    self.ip += 2;
                                    self.push_arithmetic_result(result)?;
                                    continue;
                                }
                            }
                        }
                        let handled = match self.chunk.instructions.get(self.ip + 2) {
                            Some(OpCode::ForNext(_)) => self.try_array_step(),
                            Some(OpCode::Pop) => self.try_local_index_store(slot)?,
                            Some(OpCode::Call(1))
                                if !debug_vm
                                    && !matches!(self.chunk.instructions.get(self.ip + 1), Some(OpCode::LoadVar(name)) if name == "len") =>
                            {
                                self.try_named_native_call(Some(slot))?
                            }
                            Some(
                                OpCode::Add
                                | OpCode::Sub
                                | OpCode::Mul
                                | OpCode::Div
                                | OpCode::Mod
                                | OpCode::LessThan
                                | OpCode::GreaterThan
                                | OpCode::LessEqual
                                | OpCode::GreaterEqual,
                            ) => self.try_local_numeric(slot),
                            _ => false,
                        };
                        if handled {
                            continue;
                        }
                    }
                    // Packed locals are only eligible for return and equality
                    // loads. Resolve them after the integer and indexing paths
                    // above, none of which consume those instruction shapes.
                    if let Some(frame) = self.call_frames.last_mut() {
                        if let Some(a) = frame.packed.get(slot) {
                            if let [OpCode::LoadLocal(other), op @ (OpCode::Equal | OpCode::NotEqual), ..] =
                                &self.chunk.instructions[self.ip + 1..]
                            {
                                if let Some(b) = frame.packed.get(*other) {
                                    self.stack
                                        .push(Value::Bool((a == b) == matches!(op, OpCode::Equal)));
                                    self.ip += 3;
                                    continue;
                                }
                            }
                            frame.materialize(slot);
                        }
                    }
                    let frame = self.call_frames.last().ok_or("LoadLocal requires call frame")?;
                    let value = frame
                        .local_slots
                        .get(slot)
                        .ok_or_else(|| format!("Invalid local slot: {}", slot))?;
                    self.ip += 1;

                    // For len(local), avoid materializing both the argument and
                    // the lazy builtin. Recheck every scope on every execution.
                    // Explicit bindings and debug tracing use ordinary lookup.
                    if let [OpCode::LoadVar(name), OpCode::Call(1), ..] =
                        &self.chunk.instructions[self.ip..]
                    {
                        if name == "len"
                            && !frame.captured.contains_key(name)
                            && !frame.locals.contains_key(name)
                            && !debug_vm
                            && self.interpreter.task_cancellation.is_none()
                            && !self.globals.lock().unwrap().contains_binding(name)
                        {
                            if let Some(len) = Self::sequence_len(value) {
                                self.interpreter.env.flush_indexed_publication();
                                measurement::add(Metric::Calls, 1);
                                self.stack.push(Value::Int(len));
                                self.ip += 2;
                                continue;
                            }
                        }
                    }
                    if let Value::Int(left) = value {
                        let left = *left;
                        if self.interpreter.task_cancellation.is_none()
                            && !debug_vm
                            && self.try_local_int_consumer(left)
                        {
                            continue;
                        }
                        self.stack.push(Value::Int(left));
                    } else {
                        self.stack.push(value.clone());
                    }
                    continue;
                }
                op @ (OpCode::LessThan | OpCode::Equal)
                    if self.interpreter.task_cancellation.is_none() =>
                {
                    // A conditional jump peeks. Only elide its boolean if the
                    // selected successor actually discards it (short circuit
                    // expressions can retain the value on one edge).
                    if let (Some(OpCode::JumpIfFalse(target)), [.., Value::Int(a), Value::Int(b)]) =
                        (self.chunk.instructions.get(self.ip + 1), self.stack.as_slice())
                    {
                        let take = match op {
                            OpCode::LessThan => a < b,
                            _ => a == b,
                        };
                        let next = if take { self.ip + 2 } else { *target };
                        if matches!(self.chunk.instructions.get(next), Some(OpCode::Pop)) {
                            self.stack.truncate(self.stack.len() - 2);
                            self.ip = next + 1;
                            continue;
                        }
                    }
                }
                OpCode::FieldGetLocal(slot, field) => {
                    let result = self.read_local_field(*slot, field);
                    self.ip += 1;
                    match result {
                        Ok((value, receiver)) => {
                            if let Some(receiver) = receiver {
                                self.stack.push(receiver);
                            }
                            self.stack.push(value);
                        }
                        Err(error) => self.throw_runtime_value(Value::Error(error))?,
                    }
                    continue;
                }
                OpCode::LoadVar(_) | OpCode::LoadGlobal(_) => {
                    if !debug_vm
                        && self.interpreter.task_cancellation.is_none()
                        && self.try_named_native_call(None)?
                    {
                        continue;
                    }
                    self.execute_named_load(debug_vm)?;
                    continue;
                }
                OpCode::UpdateBindingPath(_, _) | OpCode::UpdatePath(_) => {
                    self.execute_path_update()?;
                    continue;
                }
                &OpCode::LoadConst(index) => {
                    // A literal index miss leaves both instructions untouched.
                    // Load the constant here so the generic index operation can
                    // handle negative indices, conversions and exceptions.
                    if !debug_vm && self.interpreter.task_cancellation.is_none() {
                        if let Some(OpCode::IndexGetInPlace(slot)) =
                            self.chunk.instructions.get(self.ip + 1)
                        {
                            if self.try_literal_index(index, *slot)? {
                                continue;
                            }
                        }
                    }
                    self.ip += 1;
                    let constant = &self.chunk.constants[index];
                    let value = match constant {
                        Constant::String(_) => Value::Str(self.chunk.string_literal(index)),
                        _ => self.constant_to_value(constant)?,
                    };
                    self.stack.push(value);
                    continue;
                }
                op @ (&OpCode::DefineLocal(slot) | &OpCode::StoreLocal(slot)) => {
                    self.ip += 1;
                    let defining = matches!(op, OpCode::DefineLocal(_));
                    if self.stack.is_empty() {
                        return Err("Stack underflow".into());
                    }
                    let frame = self.call_frames.last_mut().ok_or(if defining {
                        "DefineLocal requires call frame"
                    } else {
                        "StoreLocal requires call frame"
                    })?;
                    let target = frame
                        .local_slots
                        .get_mut(slot)
                        .ok_or_else(|| format!("Invalid local slot: {}", slot))?;
                    if !defining && frame.local_slot_initialized.get(slot).copied().unwrap_or(false)
                    {
                        let kind = frame
                            .local_slot_binding_kinds
                            .get(slot)
                            .copied()
                            .unwrap_or(BytecodeBindingKind::Mutable);
                        if !matches!(kind, BytecodeBindingKind::Mutable) {
                            let name = self
                                .chunk
                                .local_names
                                .get(slot)
                                .cloned()
                                .unwrap_or_else(|| format!("<local:{}>", slot));
                            self.throw_runtime_value(Value::Error(
                                Self::local_reassignment_error(kind, &name),
                            ))?;
                            continue;
                        }
                    }
                    // Statement stores discard the expression immediately. Move the
                    // operand only after checks, leaving error and catch stacks intact.
                    *target = if self.interpreter.task_cancellation.is_none()
                        && matches!(self.chunk.instructions.get(self.ip), Some(OpCode::Pop))
                    {
                        self.ip += 1;
                        self.stack.pop().expect("checked stack")
                    } else {
                        self.stack.last().expect("checked stack").clone()
                    };
                    if let Some(initialized) = frame.local_slot_initialized.get_mut(slot) {
                        *initialized = true;
                    }
                    if defining
                        && (frame.packed.get(slot).is_some()
                            || (!debug_vm
                                && !self.jit_enabled
                                && self.interpreter.task_cancellation.is_none()
                                && matches!(frame.local_slots[slot], Value::Array(_))))
                    {
                        frame.pack_local(&self.chunk, slot);
                    }
                    continue;
                }
                OpCode::Pop => {
                    self.ip += 1;
                    self.stack.pop().ok_or("Stack underflow")?;
                    continue;
                }
                &OpCode::JumpBack(target) => {
                    self.ip = target;
                    if !debug_vm
                        && !self.jit_enabled
                        && self.interpreter.task_cancellation.is_none()
                    {
                        self.run_local_ops();
                    }
                    continue;
                }
                &OpCode::Jump(target) => {
                    self.ip = target;
                    continue;
                }
                op @ (&OpCode::JumpIfFalse(target) | &OpCode::JumpIfTrue(target)) => {
                    self.ip += 1;
                    let condition = self.stack.last().ok_or("Stack underflow")?;
                    if self.is_truthy(condition) == matches!(op, OpCode::JumpIfTrue(_)) {
                        self.ip = target;
                    }
                    continue;
                }
                _ => {}
            }
            let instruction = self.chunk.instructions[self.ip].clone();
            self.ip += 1;

            match instruction {
                OpCode::LoadConst(_)
                | OpCode::StoreLocal(_)
                | OpCode::DefineLocal(_)
                | OpCode::Pop
                | OpCode::Jump(_)
                | OpCode::JumpBack(_)
                | OpCode::JumpIfTrue(_)
                | OpCode::JumpIfFalse(_) => unreachable!("handled before opcode cloning"),
                OpCode::LoadCapture(index) => self.load_capture(index)?,
                OpCode::StoreCapture(index) => {
                    if let Err(error) = self.store_capture(index) {
                        self.throw_runtime_value(Value::Error(error))?;
                    }
                }

                OpCode::ReleaseDeadLocal(slot) => {
                    let frame = self.call_frames.last_mut().ok_or("Release requires call frame")?;
                    frame.local_slots[slot] = Value::Null;
                    if let Some(name) = self.chunk.local_names.get(slot) {
                        frame.locals.remove(name);
                    }
                }
                OpCode::ReleaseRebindLocal(slot, count) => {
                    // A catch in this invocation can observe the old binding on
                    // failure. Outer callers cannot observe these local slots.
                    let can_catch = self
                        .exception_handlers
                        .iter()
                        .any(|h| h.frame_offset == self.call_frames.len());
                    let ordinary = matches!(self.stack.last(), Some(Value::BytecodeFunction { chunk, .. }) if !chunk.is_async && !chunk.is_generator)
                        || matches!(self.stack.last(), Some(Value::Function(..)));
                    if !can_catch && ordinary && self.stack.len() > count {
                        let argument = &self.stack[self.stack.len() - count - 1];
                        if let Some(frame) = self.call_frames.last_mut() {
                            if frame.local_slot_binding_kinds.get(slot)
                                == Some(&BytecodeBindingKind::Mutable)
                                && crate::interpreter::assignment::same_storage(
                                    &frame.local_slots[slot],
                                    argument,
                                )
                            {
                                frame.local_slots[slot] = Value::Null;
                                if let Some(name) = self.chunk.local_names.get(slot) {
                                    frame.locals.remove(name);
                                }
                            }
                        }
                    }
                }
                OpCode::LoadLocal(_) => unreachable!("handled before opcode cloning"),

                OpCode::LoadVar(_) | OpCode::LoadGlobal(_) => {
                    unreachable!("named loads execute before opcode cloning")
                }

                OpCode::StoreVar(name) => {
                    let value = self.stack.last().ok_or("Stack underflow")?.clone();
                    let global_exists = self.globals.lock().unwrap().get(&name).is_some()
                        || Interpreter::is_builtin_name(&name);
                    let mut assign_global = false;

                    if let Some(frame) = self.call_frames.last_mut() {
                        // Check if this is a captured variable first
                        if let Some(captured_ref) = frame.captured.get(&name) {
                            if let Some(kind) = frame.captured_binding_kinds.get(&name).copied() {
                                if !matches!(kind, BytecodeBindingKind::Mutable) {
                                    return Err(Self::local_reassignment_error(kind, &name));
                                }
                            }
                            if std::env::var("DEBUG_VM").is_ok() {
                                eprintln!("StoreVar('{}'): updating captured variable", name);
                            }
                            *captured_ref.lock().unwrap() = value.clone();
                        } else if frame.locals.contains_key(&name) {
                            if let Some(kind) = frame.locals_binding_kinds.get(&name).copied() {
                                if !matches!(kind, BytecodeBindingKind::Mutable) {
                                    return Err(Self::local_reassignment_error(kind, &name));
                                }
                            }
                            if std::env::var("DEBUG_VM").is_ok() {
                                eprintln!("StoreVar('{}'): updating frame local", name);
                            }
                            frame.locals.insert(name.clone(), value.clone());
                        } else if global_exists {
                            if std::env::var("DEBUG_VM").is_ok() {
                                eprintln!("StoreVar('{}'): updating global binding", name);
                            }
                            assign_global = true;
                        } else {
                            // Assignment to an unresolved name inside a frame defines
                            // a new mutable local, mirroring interpreter assign_checked.
                            if std::env::var("DEBUG_VM").is_ok() {
                                eprintln!("StoreVar('{}'): storing in frame locals", name);
                            }
                            frame
                                .locals_binding_kinds
                                .entry(name.clone())
                                .or_insert(BytecodeBindingKind::Mutable);
                            frame.locals.insert(name.clone(), value.clone());
                        }
                    } else {
                        assign_global = true;
                        if std::env::var("DEBUG_VM").is_ok() {
                            eprintln!("StoreVar('{}'): storing in globals (no frame)", name);
                        }
                    }

                    if assign_global {
                        let result = self.globals.lock().unwrap().assign_checked(name, value);
                        if let Err(error) = result {
                            self.throw_runtime_value(Value::Error(error))?;
                        }
                    }
                }

                OpCode::StoreGlobal(name) => {
                    let value = self.stack.last().ok_or("Stack underflow")?.clone();
                    self.globals.lock().unwrap().assign_checked(name, value)?;
                }

                OpCode::DefineGlobal(name, kind) => {
                    let value = self.stack.last().ok_or("Stack underflow")?.clone();
                    self.globals.lock().unwrap().define_with_kind_checked(
                        name,
                        value,
                        Self::env_binding_kind(kind),
                    )?;
                }

                OpCode::EnsureMutableGlobalForMutation(name) => {
                    let result =
                        self.globals.lock().unwrap().ensure_mutable_for_mutation(name.as_str());
                    if let Err(error) = result {
                        self.throw_runtime_value(Value::Error(error))?;
                    }
                }

                OpCode::Swap => {
                    let count = self.stack.len();
                    let base = self.call_frames.last().map_or(0, |frame| frame.stack_offset);
                    if count.saturating_sub(base) < 2 {
                        return Err("Stack underflow in Swap".into());
                    }
                    self.stack.swap(count - 1, count - 2);
                }

                OpCode::Dup => {
                    let value = self.stack.last().ok_or("Stack underflow")?.clone();
                    self.stack.push(value);
                }

                // Arithmetic operations
                OpCode::Add => {
                    let right = self.stack.pop().ok_or("Stack underflow")?;
                    let left = self.stack.pop().ok_or("Stack underflow")?;
                    let result = match (left, right) {
                        (Value::Str(mut left_str), Value::Str(right_str)) => {
                            Self::append_text(&mut left_str, &right_str);
                            Ok(Value::Str(left_str))
                        }
                        (left_val, right_val) => self.binary_op(&left_val, "+", &right_val),
                    };
                    self.push_arithmetic_result(result)?;
                }

                OpCode::AddInPlace(slot) => {
                    let rhs = self.stack.pop().ok_or("Stack underflow")?;
                    let apply_add = |target: &mut Value| -> Result<(), String> {
                        match (target, &rhs) {
                            (Value::Int(left), Value::Int(right)) => {
                                *left = Value::checked_int_arithmetic(*left, "+", *right)?;
                                Ok(())
                            }
                            (Value::Float(left), Value::Float(right)) => {
                                *left += *right;
                                Ok(())
                            }
                            (Value::Str(left), Value::Str(right)) => {
                                Self::append_text(left, right);
                                Ok(())
                            }
                            _ => Err("Type mismatch in AddInPlace".to_string()),
                        }
                    };

                    let frame =
                        self.call_frames.last_mut().ok_or("AddInPlace requires call frame")?;
                    let target = frame
                        .local_slots
                        .get_mut(slot)
                        .ok_or_else(|| format!("Invalid local slot: {}", slot))?;
                    let result = apply_add(target).map(|()| Value::Null);
                    self.push_arithmetic_result(result)?;
                }

                OpCode::AppendConstStringInPlace(slot, rhs) => {
                    if let Err(message) =
                        self.append_constant_local(slot, &rhs, "AppendConstStringInPlace")
                    {
                        self.throw_runtime_value(Value::Error(message))?;
                        continue;
                    }
                }

                OpCode::AppendConstCharInPlace(slot, rhs) => {
                    let mut utf8 = [0; 4];
                    if let Err(message) = self.append_constant_local(
                        slot,
                        rhs.encode_utf8(&mut utf8),
                        "AppendConstCharInPlace",
                    ) {
                        self.throw_runtime_value(Value::Error(message))?;
                        continue;
                    }
                }

                OpCode::AppendConstCharUntilLocalInPlace(
                    target_slot,
                    index_slot,
                    limit_slot,
                    rhs,
                ) => {
                    let frame = self
                        .call_frames
                        .last_mut()
                        .ok_or("AppendConstCharUntilLocalInPlace requires call frame")?;

                    // Fast fusion is valid only for independent mutable bindings
                    // and integer counters. All other cases execute the original
                    // bytecode loop, preserving type/operator/error semantics.
                    let counters = match (
                        frame.local_slots.get(index_slot),
                        frame.local_slots.get(limit_slot),
                    ) {
                        (Some(Value::Int(index)), Some(Value::Int(limit))) => {
                            Some((*index, *limit))
                        }
                        _ => None,
                    };
                    let Some((index, limit)) = counters else {
                        self.stack.push(Value::Bool(false));
                        continue;
                    };
                    if index >= limit {
                        // No assignment or target validation occurs in a skipped loop.
                        self.stack.push(Value::Bool(true));
                        continue;
                    }
                    let mutable = [target_slot, index_slot].iter().all(|slot| {
                        self.chunk.local_binding_kinds.get(*slot)
                            == Some(&BytecodeBindingKind::Mutable)
                    });
                    if !mutable
                        || target_slot == index_slot
                        || target_slot == limit_slot
                        || index_slot == limit_slot
                        || !matches!(frame.local_slots.get(target_slot), Some(Value::Str(_)))
                    {
                        self.stack.push(Value::Bool(false));
                        continue;
                    }
                    // Widen before subtraction. Bounded batches avoid enormous
                    // reservations and return to the dispatch cancellation check.
                    let count = ((limit as i128 - index as i128).min(4096)) as usize;
                    let Value::Str(text) = &mut frame.local_slots[target_slot] else {
                        unreachable!()
                    };
                    let text = Arc::make_mut(text);
                    text.reserve(rhs.len_utf8() * count);
                    for _ in 0..count {
                        text.push(rhs);
                    }
                    let next = index + count as i64; // next <= limit <= i64::MAX
                    frame.local_slots[index_slot] = Value::Int(next);
                    if next < limit {
                        self.ip -= 1;
                    } else {
                        self.stack.push(Value::Bool(true));
                    }
                }

                OpCode::FillIntMapWithDoubleUntilLocalInPlace(map_slot, index_slot, limit_slot) => {
                    let frame = self
                        .call_frames
                        .last_mut()
                        .ok_or("FillIntMapWithDoubleUntilLocalInPlace requires call frame")?;

                    let current_index = match frame.local_slots.get(index_slot) {
                        Some(Value::Int(value)) => *value,
                        Some(_) => {
                            return Err(
                                "Type mismatch in FillIntMapWithDoubleUntilLocalInPlace index"
                                    .to_string(),
                            )
                        }
                        None => return Err(format!("Invalid local slot: {}", index_slot)),
                    };

                    let limit_index = match frame.local_slots.get(limit_slot) {
                        Some(Value::Int(value)) => *value,
                        Some(_) => {
                            return Err(
                                "Type mismatch in FillIntMapWithDoubleUntilLocalInPlace limit"
                                    .to_string(),
                            )
                        }
                        None => return Err(format!("Invalid local slot: {}", limit_slot)),
                    };

                    if limit_index > current_index {
                        let target = frame
                            .local_slots
                            .get_mut(map_slot)
                            .ok_or_else(|| format!("Invalid local slot: {}", map_slot))?;

                        Self::prepare_dictionary_write(target, &Value::Int(current_index));
                        match target {
                            Value::DenseIntDictIntFull(values) => {
                                let values_mut = Arc::make_mut(values);
                                let start = usize::try_from(current_index).map_err(|_| {
                                    "Negative index in FillIntMapWithDoubleUntilLocalInPlace"
                                        .to_string()
                                })?;
                                let end = usize::try_from(limit_index).map_err(|_| {
                                    "Negative limit in FillIntMapWithDoubleUntilLocalInPlace"
                                        .to_string()
                                })?;

                                if values_mut.len() < end {
                                    values_mut.reserve(end - values_mut.len());
                                }

                                for index in start..end {
                                    let index_i64 = index as i64;
                                    let value = Value::checked_int_arithmetic(index_i64, "*", 2)?;
                                    if index == values_mut.len() {
                                        values_mut.push(value);
                                    } else if index < values_mut.len() {
                                        values_mut[index] = value;
                                    } else {
                                        values_mut.resize(index + 1, 0);
                                        values_mut[index] = value;
                                    }
                                }
                            }
                            Value::DenseIntDictInt(values) => {
                                let values_mut = Arc::make_mut(values);
                                let start = usize::try_from(current_index).map_err(|_| {
                                    "Negative index in FillIntMapWithDoubleUntilLocalInPlace"
                                        .to_string()
                                })?;
                                let end = usize::try_from(limit_index).map_err(|_| {
                                    "Negative limit in FillIntMapWithDoubleUntilLocalInPlace"
                                        .to_string()
                                })?;

                                if values_mut.len() < end {
                                    values_mut.resize(end, None);
                                }

                                for index in start..end {
                                    let index_i64 = index as i64;
                                    values_mut[index] =
                                        Some(Value::checked_int_arithmetic(index_i64, "*", 2)?);
                                }
                            }
                            Value::DenseIntDict(values) => {
                                let values_mut = Arc::make_mut(values);
                                let start = usize::try_from(current_index).map_err(|_| {
                                    "Negative index in FillIntMapWithDoubleUntilLocalInPlace"
                                        .to_string()
                                })?;
                                let end = usize::try_from(limit_index).map_err(|_| {
                                    "Negative limit in FillIntMapWithDoubleUntilLocalInPlace"
                                        .to_string()
                                })?;

                                if values_mut.len() < end {
                                    values_mut.resize(end, Value::Null);
                                }

                                for index in start..end {
                                    let index_i64 = index as i64;
                                    values_mut[index] = Value::Int(Value::checked_int_arithmetic(
                                        index_i64, "*", 2,
                                    )?);
                                }
                            }
                            Value::IntDict(dict) => {
                                let dict_mut = Arc::make_mut(dict);
                                for index in current_index..limit_index {
                                    let doubled = Value::checked_int_arithmetic(index, "*", 2)?;
                                    dict_mut.insert(index, Value::Int(doubled));
                                }
                            }
                            Value::Dict(dict) => {
                                if dict.is_empty() && current_index >= 0 {
                                    let end = usize::try_from(limit_index).map_err(|_| {
                                        "Negative limit in FillIntMapWithDoubleUntilLocalInPlace"
                                            .to_string()
                                    })?;
                                    let start = usize::try_from(current_index).map_err(|_| {
                                        "Negative index in FillIntMapWithDoubleUntilLocalInPlace"
                                            .to_string()
                                    })?;

                                    let mut values = vec![0; end];
                                    for index in start..end {
                                        let index_i64 = index as i64;
                                        values[index] =
                                            Value::checked_int_arithmetic(index_i64, "*", 2)?;
                                    }
                                    *target = Value::DenseIntDictIntFull(Arc::new(values));
                                } else {
                                    let dict_mut = Arc::make_mut(dict);
                                    for index in current_index..limit_index {
                                        let doubled = Value::checked_int_arithmetic(index, "*", 2)?;
                                        dict_mut.insert(
                                            Arc::from(index.to_string().as_str()),
                                            Value::Int(doubled),
                                        );
                                    }
                                }
                            }
                            Value::FixedDict { keys, values } => {
                                if keys.is_empty() && values.is_empty() && current_index >= 0 {
                                    let end = usize::try_from(limit_index).map_err(|_| {
                                        "Negative limit in FillIntMapWithDoubleUntilLocalInPlace"
                                            .to_string()
                                    })?;
                                    let start = usize::try_from(current_index).map_err(|_| {
                                        "Negative index in FillIntMapWithDoubleUntilLocalInPlace"
                                            .to_string()
                                    })?;

                                    let mut dense_values = vec![0; end];
                                    for index in start..end {
                                        let index_i64 = index as i64;
                                        dense_values[index] =
                                            Value::checked_int_arithmetic(index_i64, "*", 2)?;
                                    }
                                    *target = Value::DenseIntDictIntFull(Arc::new(dense_values));
                                } else {
                                    let mut dict = DictMap::default();
                                    for (key, value) in
                                        keys.iter().cloned().zip(values.iter().cloned())
                                    {
                                        dict.insert(key, value);
                                    }
                                    for index in current_index..limit_index {
                                        let doubled = Value::checked_int_arithmetic(index, "*", 2)?;
                                        dict.insert(
                                            Arc::from(index.to_string().as_str()),
                                            Value::Int(doubled),
                                        );
                                    }
                                    *target = Value::Dict(Arc::new(dict));
                                }
                            }
                            _ => {
                                return Err(
                                    "Type mismatch in FillIntMapWithDoubleUntilLocalInPlace map"
                                        .to_string(),
                                )
                            }
                        }
                    }

                    if let Some(index_value) = frame.local_slots.get_mut(index_slot) {
                        *index_value = Value::Int(limit_index);
                    } else {
                        return Err(format!("Invalid local slot: {}", index_slot));
                    }
                }

                OpCode::SumIntMapUntilLocalInPlace(map_slot, sum_slot, index_slot, limit_slot) => {
                    let frame = self
                        .call_frames
                        .last_mut()
                        .ok_or("SumIntMapUntilLocalInPlace requires call frame")?;

                    let current_index = match frame.local_slots.get(index_slot) {
                        Some(Value::Int(value)) => *value,
                        Some(_) => {
                            return Err(
                                "Type mismatch in SumIntMapUntilLocalInPlace index".to_string()
                            )
                        }
                        None => return Err(format!("Invalid local slot: {}", index_slot)),
                    };

                    let limit_index = match frame.local_slots.get(limit_slot) {
                        Some(Value::Int(value)) => *value,
                        Some(_) => {
                            return Err(
                                "Type mismatch in SumIntMapUntilLocalInPlace limit".to_string()
                            )
                        }
                        None => return Err(format!("Invalid local slot: {}", limit_slot)),
                    };

                    let mut running_sum = match frame.local_slots.get(sum_slot) {
                        Some(Value::Int(value)) => *value,
                        Some(_) => {
                            return Err(
                                "Type mismatch in SumIntMapUntilLocalInPlace sum".to_string()
                            )
                        }
                        None => return Err(format!("Invalid local slot: {}", sum_slot)),
                    };

                    let map_value = frame
                        .local_slots
                        .get(map_slot)
                        .cloned()
                        .ok_or_else(|| format!("Invalid local slot: {}", map_slot))?;

                    if limit_index > current_index {
                        let start = usize::try_from(current_index).map_err(|_| {
                            "Negative index in SumIntMapUntilLocalInPlace".to_string()
                        })?;
                        let end = usize::try_from(limit_index).map_err(|_| {
                            "Negative limit in SumIntMapUntilLocalInPlace".to_string()
                        })?;

                        match map_value {
                            Value::DenseIntDictIntFull(values) => {
                                if end > values.len() {
                                    return Err("Type mismatch in binary operation".to_string());
                                }

                                for value in values[start..end].iter() {
                                    running_sum =
                                        Value::checked_int_arithmetic(running_sum, "+", *value)?;
                                }
                            }
                            Value::DenseIntDictInt(values) => {
                                if end > values.len() {
                                    return Err("Type mismatch in binary operation".to_string());
                                }

                                for value in values[start..end].iter() {
                                    match value {
                                        Some(int_value) => {
                                            running_sum = Value::checked_int_arithmetic(
                                                running_sum,
                                                "+",
                                                *int_value,
                                            )?;
                                        }
                                        None => {
                                            return Err(
                                                "Type mismatch in binary operation".to_string()
                                            )
                                        }
                                    }
                                }
                            }
                            Value::DenseIntDict(values) => {
                                if end > values.len() {
                                    return Err("Type mismatch in binary operation".to_string());
                                }

                                for value in values[start..end].iter() {
                                    match value {
                                        Value::Int(int_value) => {
                                            running_sum = Value::checked_int_arithmetic(
                                                running_sum,
                                                "+",
                                                *int_value,
                                            )?;
                                        }
                                        _ => {
                                            return Err(
                                                "Type mismatch in binary operation".to_string()
                                            )
                                        }
                                    }
                                }
                            }
                            Value::IntDict(dict) => {
                                for key in current_index..limit_index {
                                    match dict.get(&key) {
                                        Some(Value::Int(int_value)) => {
                                            running_sum = Value::checked_int_arithmetic(
                                                running_sum,
                                                "+",
                                                *int_value,
                                            )?;
                                        }
                                        _ => {
                                            return Err(
                                                "Type mismatch in binary operation".to_string()
                                            )
                                        }
                                    }
                                }
                            }
                            Value::Dict(dict) => {
                                for key in current_index..limit_index {
                                    let key_string = key.to_string();
                                    match dict.get(key_string.as_str()) {
                                        Some(Value::Int(int_value)) => {
                                            running_sum = Value::checked_int_arithmetic(
                                                running_sum,
                                                "+",
                                                *int_value,
                                            )?;
                                        }
                                        _ => {
                                            return Err(
                                                "Type mismatch in binary operation".to_string()
                                            )
                                        }
                                    }
                                }
                            }
                            Value::FixedDict { keys, values } => {
                                for key in current_index..limit_index {
                                    let key_string = key.to_string();
                                    let match_index = keys
                                        .iter()
                                        .position(|item| item.as_ref() == key_string.as_str());

                                    match match_index.and_then(|idx| values.get(idx)) {
                                        Some(Value::Int(int_value)) => {
                                            running_sum = Value::checked_int_arithmetic(
                                                running_sum,
                                                "+",
                                                *int_value,
                                            )?;
                                        }
                                        _ => {
                                            return Err(
                                                "Type mismatch in binary operation".to_string()
                                            )
                                        }
                                    }
                                }
                            }
                            _ => {
                                return Err(
                                    "Type mismatch in SumIntMapUntilLocalInPlace map".to_string()
                                )
                            }
                        }
                    }

                    if let Some(sum_value) = frame.local_slots.get_mut(sum_slot) {
                        *sum_value = Value::Int(running_sum);
                    } else {
                        return Err(format!("Invalid local slot: {}", sum_slot));
                    }

                    if let Some(index_value) = frame.local_slots.get_mut(index_slot) {
                        *index_value = Value::Int(limit_index);
                    } else {
                        return Err(format!("Invalid local slot: {}", index_slot));
                    }
                }

                OpCode::Sub => {
                    let right = self.stack.pop().ok_or("Stack underflow")?;
                    let left = self.stack.pop().ok_or("Stack underflow")?;
                    let result = self.binary_op(&left, "-", &right);
                    self.push_arithmetic_result(result)?;
                }

                OpCode::Mul => {
                    let right = self.stack.pop().ok_or("Stack underflow")?;
                    let left = self.stack.pop().ok_or("Stack underflow")?;
                    let result = self.binary_op(&left, "*", &right);
                    self.push_arithmetic_result(result)?;
                }

                OpCode::Div => {
                    let right = self.stack.pop().ok_or("Stack underflow")?;
                    let left = self.stack.pop().ok_or("Stack underflow")?;
                    let result = self.binary_op(&left, "/", &right);
                    self.push_arithmetic_result(result)?;
                }

                OpCode::Mod => {
                    let right = self.stack.pop().ok_or("Stack underflow")?;
                    let left = self.stack.pop().ok_or("Stack underflow")?;
                    let result = self.binary_op(&left, "%", &right);
                    self.push_arithmetic_result(result)?;
                }

                OpCode::Negate => {
                    let value = self.stack.pop().ok_or("Stack underflow")?;
                    let result = self.unary_op("-", &value);
                    self.push_arithmetic_result(result)?;
                }

                // Comparison operations
                OpCode::Equal => {
                    let right = self.stack.pop().ok_or("Stack underflow")?;
                    let left = self.stack.pop().ok_or("Stack underflow")?;
                    let result = Value::Bool(self.values_equal(&left, &right));
                    self.stack.push(result);
                }

                OpCode::NotEqual => {
                    let right = self.stack.pop().ok_or("Stack underflow")?;
                    let left = self.stack.pop().ok_or("Stack underflow")?;
                    let result = Value::Bool(!self.values_equal(&left, &right));
                    self.stack.push(result);
                }

                OpCode::LessThan => {
                    let right = self.stack.pop().ok_or("Stack underflow")?;
                    let left = self.stack.pop().ok_or("Stack underflow")?;
                    let result = self.compare_op(&left, "<", &right);
                    self.push_arithmetic_result(result)?;
                }

                OpCode::GreaterThan => {
                    let right = self.stack.pop().ok_or("Stack underflow")?;
                    let left = self.stack.pop().ok_or("Stack underflow")?;
                    let result = self.compare_op(&left, ">", &right);
                    self.push_arithmetic_result(result)?;
                }

                OpCode::LessEqual => {
                    let right = self.stack.pop().ok_or("Stack underflow")?;
                    let left = self.stack.pop().ok_or("Stack underflow")?;
                    let result = self.compare_op(&left, "<=", &right);
                    self.push_arithmetic_result(result)?;
                }

                OpCode::GreaterEqual => {
                    let right = self.stack.pop().ok_or("Stack underflow")?;
                    let left = self.stack.pop().ok_or("Stack underflow")?;
                    let result = self.compare_op(&left, ">=", &right);
                    self.push_arithmetic_result(result)?;
                }

                // Logical operations
                OpCode::Not => {
                    let value = self.stack.pop().ok_or("Stack underflow")?;
                    let result = self.unary_op("!", &value);
                    self.push_arithmetic_result(result)?;
                }

                OpCode::And => {
                    let right = self.stack.pop().ok_or("Stack underflow")?;
                    let left = self.stack.pop().ok_or("Stack underflow")?;
                    let result = Value::Bool(self.is_truthy(&left) && self.is_truthy(&right));
                    self.stack.push(result);
                }

                OpCode::Or => {
                    let right = self.stack.pop().ok_or("Stack underflow")?;
                    let left = self.stack.pop().ok_or("Stack underflow")?;
                    let result = Value::Bool(self.is_truthy(&left) || self.is_truthy(&right));
                    self.stack.push(result);
                }

                // Function operations
                OpCode::Call(arg_count) => {
                    measurement::add(Metric::Calls, 1);
                    // Function is on top of stack, then arguments below it
                    // Stack layout: [... arg1, arg2, ..., argN, function]
                    let function = self.stack.pop().ok_or("Stack underflow in Call")?;

                    // Test the resolved callee, so aliases work and a shadowed len
                    // still runs user code. Read the current argument on every call.
                    if arg_count == 1
                        && matches!(&function, Value::NativeFunction(name) if name == "len")
                    {
                        if let Some(arg) = self.stack.last_mut() {
                            if let Some(len) = Self::sequence_len(arg) {
                                // Preserve the publication boundary of call_native_function_impl.
                                self.interpreter.env.flush_indexed_publication();
                                *arg = Value::Int(len);
                                continue;
                            }
                        }
                    }

                    if !debug_vm && (1..=2).contains(&arg_count) && arg_count <= self.stack.len() {
                        if let Value::BytecodeFunction { chunk, captured, .. } = &function {
                            let start = self.stack.len() - arg_count;
                            if matches!(self.stack[start], Value::Array(_) | Value::Str(_))
                                && captured.is_empty()
                                && chunk.call_metadata().has_loop
                            {
                                if let Some(acc) =
                                    borrowed_fold::run(self, chunk, &self.stack[start..])
                                {
                                    self.stack.truncate(start);
                                    self.stack.push(Value::Int(acc));
                                    continue;
                                }
                            }
                        }
                    }

                    // A closed worker borrows the original argument window. A
                    // missed guard leaves it untouched for ordinary dispatch.
                    #[cfg(feature = "runtime-jit")]
                    if self.warmup.is_some()
                        && self.jit_enabled
                        && !debug_vm
                        && (1..=4).contains(&arg_count)
                        && arg_count <= self.stack.len()
                        && !self.task_async_entry
                        && self.interpreter.task_cancellation.is_none()
                        && !measurement::is_enabled()
                    {
                        let depth = self.remaining_native_depth();
                        if let (Some(heat), Value::BytecodeFunction { chunk, captured, .. }) =
                            (self.warmup.as_mut(), &function)
                        {
                            let start = self.stack.len() - arg_count;
                            if captured.is_empty() {
                                if let Some(n) = heat.1.execute(
                                    chunk,
                                    &self.stack[start..],
                                    &self.globals,
                                    depth,
                                ) {
                                    self.stack.truncate(start);
                                    self.stack.push(Value::Int(n));
                                    continue;
                                }
                            }
                        }
                        if let (Some(compiler), Value::BytecodeFunction { chunk, captured, .. }) =
                            (self.jit_compiler.as_mut(), &function)
                        {
                            let start = self.stack.len() - arg_count;
                            if captured.is_empty() {
                                let value = if chunk.call_metadata().has_loop {
                                    compiler.run_closed_loop(
                                        chunk,
                                        &self.stack[start..],
                                        &self.globals,
                                        depth,
                                    )
                                } else {
                                    compiler.run_private_recursion(
                                        chunk,
                                        &self.stack[start..],
                                        &self.globals,
                                        depth,
                                    )
                                };
                                if let Some(n) = value {
                                    self.stack.truncate(start);
                                    self.stack.push(Value::Int(n));
                                    continue;
                                }
                            }
                        }
                    }

                    // Ordinary exact-arity calls already have their arguments in
                    // parameter order. Move them straight into the callee frame.
                    // Receiver adaptation, tasks and JIT retries still need an owned buffer.
                    let warming_loop = self.warmup.is_some()
                        && self.chunk.call_metadata().has_loop
                        && !measurement::is_enabled();
                    if (!self.jit_enabled || warming_loop)
                        && arg_count <= self.stack.len()
                        && matches!(&function, Value::BytecodeFunction { chunk, .. }
                            if !chunk.is_async && !chunk.is_generator
                                && chunk.params.len() == arg_count
                                && !chunk.name.as_deref().is_some_and(|name| name.contains('.')))
                    {
                        let start = self.stack.len() - arg_count;
                        if !debug_vm
                            && !measurement::is_enabled()
                            && !self.task_async_entry
                            && self.interpreter.task_cancellation.is_none()
                            && self.remaining_native_depth() > 0
                        {
                            if let Value::BytecodeFunction { chunk, captured, .. } = &function {
                                if captured.is_empty() {
                                    if let Some(n) =
                                        integer_leaf::evaluate(chunk, &self.stack[start..])
                                    {
                                        self.stack.truncate(start);
                                        self.stack.push(Value::Int(n));
                                        continue;
                                    }
                                }
                            }
                        }
                        // During automatic warmup only a successful pure leaf
                        // may skip dispatch. Keep normal heat and frame handling
                        // for every other callee, including nested hot loops.
                        if !self.jit_enabled {
                            if let Err(error) = self.enter_bytecode_frame(
                                function,
                                Vec::new(),
                                FrameArguments::StackWindow(start),
                            ) {
                                self.throw_runtime_value(Value::Error(error))?;
                            }
                            continue;
                        }
                    }

                    // Only resolved, argument-only natives can borrow the VM stack.
                    // Keep the normal dispatcher for capability checks and diagnostics.
                    // Callback and receiver operations must own their argument buffers.
                    if let Value::NativeFunction(name) = &function {
                        if Self::borrows_native_arguments(name) {
                            let start = self
                                .stack
                                .len()
                                .checked_sub(arg_count)
                                .ok_or("Stack underflow in Call args")?;
                            let result = self
                                .interpreter
                                .call_native_function_impl(name, &self.stack[start..]);
                            self.stack.truncate(start);
                            match result {
                                Value::Error(message) | Value::ErrorObject { message, .. } => {
                                    self.throw_runtime_value(Value::Error(message))?
                                }
                                value => self.stack.push(value),
                            }
                            continue;
                        }
                    }

                    let call_site_id = CallSiteId::new(self.chunk.code_identity(), self.ip);
                    let start = self
                        .stack
                        .len()
                        .checked_sub(arg_count)
                        .ok_or("Stack underflow in Call args")?;
                    let mut args = self.stack.split_off(start);

                    // Check if this is a bytecode function or native function
                    match &function {
                        Value::BytecodeFunction {
                            chunk,
                            captured: _,
                            captured_binding_kinds: _,
                        } => {
                            let raw_arg_count = args.len();
                            // Only legacy methods need a second view of the receiver
                            // for lexical field binding. Ordinary arguments move once.
                            let raw_args = Self::legacy_receiver_args(chunk, &args);
                            let args = match self.prepare_bytecode_call_args(chunk, args) {
                                Ok(args) => args,
                                Err(error) => {
                                    self.throw_runtime_value(Value::Error(error))?;
                                    continue;
                                }
                            };

                            self.record_jit_dispatch(&args);
                            // Track function calls for JIT compilation
                            if self.jit_enabled
                                && !chunk.is_generator
                                && !chunk.is_async
                                && raw_arg_count == args.len()
                                && self.track_native_site(chunk.code_identity())
                                && !Self::requires_closure_vm(chunk)
                                // Scalar arguments use the immediate ABI; other parameters move
                                // from named callee bindings into frame-local owned roots.
                                // Legacy receiver adaptation still requires the VM.
                                && args.len() == chunk.params.len()
                            {
                                let func_name = chunk.name.as_deref().unwrap_or("<anonymous>");

                                // Get VM pointer early (before any borrows)
                                let vm_ptr: *mut std::ffi::c_void =
                                    self as *mut _ as *mut std::ffi::c_void;

                                // === INLINE CACHE FAST PATH ===
                                // Check inline cache for this specific call site
                                // This is faster than HashMap lookups because:
                                // 1. We cache the compiled_fn pointer directly (no string hash)
                                // 2. We cache var_names to avoid rebuilding on every call
                                // 3. We validate with a code identity comparison (guard)
                                if let Some(cache_entry) = self.inline_cache.get_mut(&call_site_id)
                                {
                                    // Cache hit! Validate that function hasn't changed (guard)
                                    if cache_entry.expected_code_id == chunk.code_identity() {
                                        cache_entry.hit_count += 1;

                                        // If we have a compiled function, use it directly
                                        if let Some(compiled_fn) = cache_entry.compiled_fn {
                                            // Create locals HashMap for the function parameters
                                            let mut func_locals = HashMap::new();

                                            let has_loop = chunk.call_metadata().has_loop;
                                            // Check if we can use fast arg passing (≤4 immediate args)
                                            let use_fast_args = !has_loop
                                                && args.len() <= 4
                                                && args.iter().all(|a| {
                                                    crate::native_scalar::encode(a).is_some()
                                                });

                                            // Bind arguments to parameter names
                                            for (i, param_name) in chunk.params.iter().enumerate() {
                                                if let Some(arg) = args.get(i) {
                                                    func_locals
                                                        .insert(param_name.clone(), arg.clone());
                                                }
                                            }

                                            // OPTIMIZATION: Get mutable pointer directly to cached var_names
                                            // This avoids HashMap clone on every call!
                                            let var_names_ptr: *mut HashMap<u64, String> =
                                                &mut cache_entry.var_names;

                                            // Save stack size to detect return value
                                            let stack_size_before = self.stack.len();

                                            // Execute the JIT-compiled function
                                            let stack_ptr: *mut Vec<Value> = &mut self.stack;

                                            // Get globals - drop lock before execution
                                            let globals_ptr: *mut HashMap<String, Value> = {
                                                let mut globals_guard =
                                                    self.globals.lock().unwrap();
                                                let ptr = &mut globals_guard.scopes[0]
                                                    as *mut HashMap<String, Value>;
                                                drop(globals_guard);
                                                ptr
                                            };

                                            let locals_ptr: *mut HashMap<String, Value> =
                                                &mut func_locals;
                                            let local_slots_ptr: *mut Vec<Value> =
                                                match self.call_frames.last_mut() {
                                                    Some(frame) => {
                                                        &mut frame.local_slots as *mut Vec<Value>
                                                    }
                                                    None => std::ptr::null_mut(),
                                                };
                                            // var_names_ptr already created above from cache entry

                                            // Create VMContext with fast arg fields
                                            let mut vm_context = crate::jit::VMContext {
                                                stack_ptr,
                                                locals_ptr,
                                                globals_ptr,
                                                var_names_ptr,
                                                local_slots_ptr,
                                                obj_stack_ptr: &mut self.jit_obj_stack
                                                    as *mut Vec<Value>,
                                                vm_ptr,
                                                return_value: 0,
                                                has_return_value: false,
                                                return_value_kind: 0,
                                                runtime_error: None,
                                                task_cancellation: self
                                                    .interpreter
                                                    .task_cancellation
                                                    .as_ref()
                                                    .map_or(std::ptr::null(), Arc::as_ptr),
                                                call_name_ptr: func_name.as_ptr(),
                                                call_name_len: func_name.len(),
                                                native_call_depth: 0,
                                                #[cfg(feature = "runtime-jit")]
                                                scalar_budget: 0,
                                                #[cfg(feature = "runtime-jit")]
                                                scalar_second: 0,
                                                #[cfg(feature = "runtime-jit")]
                                                native_stack_bases: Default::default(),
                                                #[cfg(feature = "runtime-jit")]
                                                field_receiver_pending: false,
                                                #[cfg(feature = "runtime-jit")]
                                                owned_roots: Default::default(),
                                                #[cfg(feature = "runtime-jit")]
                                                vm_owned_views: true,
                                                #[cfg(feature = "runtime-jit")]
                                                path_depth_valid: Default::default(),
                                                #[cfg(feature = "runtime-jit")]
                                                owned_return: None,
                                                loop_dense_views: Default::default(),
                                                loop_environment_ptr: std::ptr::null_mut(),
                                                loop_resume_ip: None,
                                                loop_stack_base: 0,
                                                arg_kinds: std::array::from_fn(|index| {
                                                    args.get(index)
                                                        .and_then(crate::native_scalar::encode)
                                                        .map_or(0, |value| value.1)
                                                }),
                                                arg0: if use_fast_args && args.len() > 0 {
                                                    crate::native_scalar::encode(&args[0])
                                                        .map_or(0, |value| value.0)
                                                } else {
                                                    0
                                                },
                                                arg1: if use_fast_args && args.len() > 1 {
                                                    crate::native_scalar::encode(&args[1])
                                                        .map_or(0, |value| value.0)
                                                } else {
                                                    0
                                                },
                                                arg2: if use_fast_args && args.len() > 2 {
                                                    crate::native_scalar::encode(&args[2])
                                                        .map_or(0, |value| value.0)
                                                } else {
                                                    0
                                                },
                                                arg3: if use_fast_args && args.len() > 3 {
                                                    crate::native_scalar::encode(&args[3])
                                                        .map_or(0, |value| value.0)
                                                } else {
                                                    0
                                                },
                                                arg_count: if use_fast_args {
                                                    args.len() as i64
                                                } else {
                                                    0
                                                },
                                            };

                                            let target = self.select_loop_target(
                                                chunk,
                                                &args,
                                                compiled_fn,
                                                &mut vm_context,
                                            );
                                            drop(args);
                                            drop(raw_args);
                                            let result_code =
                                                Self::invoke_loop_target(target, &mut vm_context);
                                            if let Some(error) = vm_context.runtime_error.take() {
                                                self.throw_runtime_value(Value::Error(error))?;
                                                continue;
                                            }

                                            if result_code != 0 {
                                                return Err(format!(
                                                    "JIT execution failed with code: {}",
                                                    result_code
                                                ));
                                            }

                                            if vm_context.has_return_value {
                                                self.stack
                                                    .push(vm_context.take_return_value(
                                                        vm_context.return_value,
                                                    ));
                                            } else if self.stack.len() > stack_size_before {
                                                // Return value was pushed to stack
                                            } else {
                                                return Err(
                                                    "JIT-compiled function did not return a value"
                                                        .to_string(),
                                                );
                                            }

                                            continue; // Skip to next instruction
                                        }
                                    } else {
                                        // Cache miss - function at this call site changed (polymorphic)
                                        cache_entry.miss_count += 1;
                                    }
                                }

                                // === SLOW PATH - populate cache and execute ===
                                // PHASE 7 STEP 12: Check for direct-arg version FIRST for single-int-arg calls
                                // This is the key optimization for recursive functions - avoids FFI on each call
                                if args.len() == 1 {
                                    if let Some((arg_val, _)) =
                                        crate::native_scalar::encode(&args[0])
                                    {
                                        if let Some(fn_info) =
                                            self.compiled_fn_info.get(&chunk.code_identity())
                                        {
                                            if let Some(direct_fn) = fn_info.fn_with_arg {
                                                // ULTRA-FAST PATH: Use direct-arg JIT variant!
                                                // This function takes an i64 directly and returns the result
                                                // WITHOUT going through VMContext arg fields or FFI for recursion

                                                // Create minimal VMContext for the function
                                                let stack_ptr: *mut Vec<Value> = &mut self.stack;
                                                let globals_ptr: *mut HashMap<String, Value> = {
                                                    let mut globals_guard =
                                                        self.globals.lock().unwrap();
                                                    let ptr = &mut globals_guard.scopes[0]
                                                        as *mut HashMap<String, Value>;
                                                    drop(globals_guard);
                                                    ptr
                                                };
                                                let names = self.jit_function_names(chunk);
                                                let mut func_locals = HashMap::new();
                                                let locals_ptr: *mut HashMap<String, Value> =
                                                    &mut func_locals;
                                                let local_slots_ptr: *mut Vec<Value> =
                                                    match self.call_frames.last_mut() {
                                                        Some(frame) => {
                                                            &mut frame.local_slots
                                                                as *mut Vec<Value>
                                                        }
                                                        None => std::ptr::null_mut(),
                                                    };

                                                let mut vm_context = crate::jit::VMContext {
                                                    stack_ptr,
                                                    locals_ptr,
                                                    globals_ptr,
                                                    var_names_ptr: Arc::as_ptr(&names)
                                                        as *mut HashMap<u64, String>,
                                                    local_slots_ptr,
                                                    obj_stack_ptr: &mut self.jit_obj_stack
                                                        as *mut Vec<Value>,
                                                    vm_ptr,
                                                    return_value: 0,
                                                    has_return_value: false,
                                                    return_value_kind: 0,
                                                    runtime_error: None,
                                                    task_cancellation: self
                                                        .interpreter
                                                        .task_cancellation
                                                        .as_ref()
                                                        .map_or(std::ptr::null(), Arc::as_ptr),
                                                    call_name_ptr: func_name.as_ptr(),
                                                    call_name_len: func_name.len(),
                                                    native_call_depth: 0,
                                                    #[cfg(feature = "runtime-jit")]
                                                    scalar_budget: 0,
                                                    #[cfg(feature = "runtime-jit")]
                                                    scalar_second: 0,
                                                    #[cfg(feature = "runtime-jit")]
                                                    native_stack_bases: Default::default(),
                                                    #[cfg(feature = "runtime-jit")]
                                                    field_receiver_pending: false,
                                                    #[cfg(feature = "runtime-jit")]
                                                    owned_roots: Default::default(),
                                                    #[cfg(feature = "runtime-jit")]
                                                    vm_owned_views: true,
                                                    #[cfg(feature = "runtime-jit")]
                                                    path_depth_valid: Default::default(),
                                                    #[cfg(feature = "runtime-jit")]
                                                    owned_return: None,
                                                    loop_dense_views: Default::default(),
                                                    loop_environment_ptr: std::ptr::null_mut(),
                                                    loop_resume_ip: None,
                                                    loop_stack_base: 0,
                                                    arg_kinds: std::array::from_fn(|index| {
                                                        args.get(index)
                                                            .and_then(crate::native_scalar::encode)
                                                            .map_or(0, |value| value.1)
                                                    }),
                                                    arg0: arg_val,
                                                    arg1: 0,
                                                    arg2: 0,
                                                    arg3: 0,
                                                    arg_count: 1,
                                                };

                                                // Execute direct-arg function - result is returned directly!
                                                let result = Self::invoke_direct(
                                                    self.remaining_native_depth(),
                                                    direct_fn,
                                                    &mut vm_context,
                                                    arg_val,
                                                    func_name,
                                                );
                                                if let Some(error) = vm_context.runtime_error.take()
                                                {
                                                    self.throw_runtime_value(Value::Error(error))?;
                                                    continue;
                                                }

                                                if std::env::var("DEBUG_JIT").is_ok() {
                                                    eprintln!("JIT: Interpreter direct-arg call to '{}' with arg {} returned {}", 
                                                        func_name, arg_val, result);
                                                }

                                                self.stack
                                                    .push(vm_context.take_return_value(result));
                                                continue; // Skip to next instruction
                                            }
                                        }
                                    }
                                }

                                // Check if we have a JIT-compiled version (standard path)
                                if let Some(compiled_fn) =
                                    self.compiled_functions.get(&chunk.code_identity())
                                {
                                    // Fast path: Call JIT-compiled version

                                    // Create locals HashMap for the function parameters
                                    let mut func_locals = HashMap::new();

                                    // Bind arguments to parameter names
                                    for (i, param_name) in chunk.params.iter().enumerate() {
                                        if let Some(arg) = args.get(i) {
                                            func_locals.insert(param_name.clone(), arg.clone());
                                        }
                                    }

                                    // Get or create var_names from cache
                                    let code_id = chunk.code_identity();
                                    let var_names = if let Some(cached) =
                                        self.jit_var_names_cache.get(&code_id)
                                    {
                                        cached.as_ref().clone()
                                    } else {
                                        // Build var_names once and cache it
                                        let mut cached_var_names = HashMap::new();
                                        Self::register_jit_local_names(
                                            chunk,
                                            &mut cached_var_names,
                                        );

                                        // Register parameter names
                                        for param_name in &chunk.params {
                                            use std::collections::hash_map::DefaultHasher;
                                            use std::hash::{Hash, Hasher};
                                            let mut hasher = DefaultHasher::new();
                                            param_name.hash(&mut hasher);
                                            let hash = hasher.finish();
                                            cached_var_names.insert(hash, param_name.clone());
                                        }

                                        // Register all LoadVar names
                                        for instr in &chunk.instructions {
                                            if let OpCode::LoadVar(name)
                                            | OpCode::StoreVar(name)
                                            | OpCode::LoadGlobal(name)
                                            | OpCode::StoreGlobal(name) = instr
                                            {
                                                use std::collections::hash_map::DefaultHasher;
                                                use std::hash::{Hash, Hasher};
                                                let mut hasher = DefaultHasher::new();
                                                name.hash(&mut hasher);
                                                let hash = hasher.finish();
                                                cached_var_names.insert(hash, name.clone());
                                            }
                                        }

                                        self.jit_var_names_cache
                                            .insert(code_id, Arc::new(cached_var_names.clone()));
                                        cached_var_names
                                    };

                                    // === POPULATE INLINE CACHE ===
                                    // Store in inline cache for faster lookup next time
                                    self.inline_cache.insert(
                                        call_site_id,
                                        InlineCacheEntry::new(
                                            chunk.code_identity(),
                                            Some(*compiled_fn),
                                            var_names.clone(),
                                        ),
                                    );

                                    let mut var_names_mut = var_names;

                                    // Save stack size to detect return value
                                    let stack_size_before = self.stack.len();

                                    // Execute the JIT-compiled function
                                    // Get mutable pointers to VM state for VMContext
                                    let stack_ptr: *mut Vec<Value> = &mut self.stack;

                                    // Get globals - drop lock before execution to avoid deadlock on recursive calls
                                    let globals_ptr: *mut HashMap<String, Value> = {
                                        let mut globals_guard = self.globals.lock().unwrap();
                                        let ptr = &mut globals_guard.scopes[0]
                                            as *mut HashMap<String, Value>;
                                        drop(globals_guard);
                                        ptr
                                    };

                                    // Use the function's locals (with bound parameters)
                                    let locals_ptr: *mut HashMap<String, Value> = &mut func_locals;
                                    let local_slots_ptr: *mut Vec<Value> = match self
                                        .call_frames
                                        .last_mut()
                                    {
                                        Some(frame) => &mut frame.local_slots as *mut Vec<Value>,
                                        None => std::ptr::null_mut(),
                                    };

                                    // Set up var_names for JIT variable resolution
                                    let var_names_ptr: *mut HashMap<u64, String> =
                                        &mut var_names_mut;

                                    let has_loop = chunk.call_metadata().has_loop;
                                    // Check if we can use fast arg passing (≤4 immediate args)
                                    let use_fast_args = !has_loop
                                        && args.len() <= 4
                                        && args
                                            .iter()
                                            .all(|a| crate::native_scalar::encode(a).is_some());

                                    // Create VMContext with fast arg fields
                                    let mut vm_context = crate::jit::VMContext {
                                        stack_ptr,
                                        locals_ptr,
                                        globals_ptr,
                                        var_names_ptr,
                                        local_slots_ptr,
                                        obj_stack_ptr: &mut self.jit_obj_stack as *mut Vec<Value>,
                                        vm_ptr,
                                        return_value: 0,
                                        has_return_value: false,
                                        return_value_kind: 0,
                                        runtime_error: None,
                                        task_cancellation: self
                                            .interpreter
                                            .task_cancellation
                                            .as_ref()
                                            .map_or(std::ptr::null(), Arc::as_ptr),
                                        call_name_ptr: func_name.as_ptr(),
                                        call_name_len: func_name.len(),
                                        native_call_depth: 0,
                                        #[cfg(feature = "runtime-jit")]
                                        scalar_budget: 0,
                                        #[cfg(feature = "runtime-jit")]
                                        scalar_second: 0,
                                        #[cfg(feature = "runtime-jit")]
                                        native_stack_bases: Default::default(),
                                        #[cfg(feature = "runtime-jit")]
                                        field_receiver_pending: false,
                                        #[cfg(feature = "runtime-jit")]
                                        owned_roots: Default::default(),
                                        #[cfg(feature = "runtime-jit")]
                                        vm_owned_views: true,
                                        #[cfg(feature = "runtime-jit")]
                                        path_depth_valid: Default::default(),
                                        #[cfg(feature = "runtime-jit")]
                                        owned_return: None,
                                        loop_dense_views: Default::default(),
                                        loop_environment_ptr: std::ptr::null_mut(),
                                        loop_resume_ip: None,
                                        loop_stack_base: 0,
                                        arg_kinds: std::array::from_fn(|index| {
                                            args.get(index)
                                                .and_then(crate::native_scalar::encode)
                                                .map_or(0, |value| value.1)
                                        }),
                                        arg0: if use_fast_args && args.len() > 0 {
                                            crate::native_scalar::encode(&args[0])
                                                .map_or(0, |value| value.0)
                                        } else {
                                            0
                                        },
                                        arg1: if use_fast_args && args.len() > 1 {
                                            crate::native_scalar::encode(&args[1])
                                                .map_or(0, |value| value.0)
                                        } else {
                                            0
                                        },
                                        arg2: if use_fast_args && args.len() > 2 {
                                            crate::native_scalar::encode(&args[2])
                                                .map_or(0, |value| value.0)
                                        } else {
                                            0
                                        },
                                        arg3: if use_fast_args && args.len() > 3 {
                                            crate::native_scalar::encode(&args[3])
                                                .map_or(0, |value| value.0)
                                        } else {
                                            0
                                        },
                                        arg_count: if use_fast_args {
                                            args.len() as i64
                                        } else {
                                            0
                                        },
                                    };

                                    // Execute the compiled function!
                                    // Lock is NOT held during execution to allow recursive calls
                                    let target = self.select_loop_target(
                                        chunk,
                                        &args,
                                        *compiled_fn,
                                        &mut vm_context,
                                    );
                                    drop(args);
                                    drop(raw_args);
                                    let result_code =
                                        Self::invoke_loop_target(target, &mut vm_context);
                                    if let Some(error) = vm_context.runtime_error.take() {
                                        self.throw_runtime_value(Value::Error(error))?;
                                        continue;
                                    }

                                    if result_code != 0 {
                                        return Err(format!(
                                            "JIT execution failed with code: {}",
                                            result_code
                                        ));
                                    }

                                    // Check for return value - prefer optimized VMContext.return_value
                                    // This is the FAST PATH from Phase 7 Step 8 optimization
                                    if vm_context.has_return_value {
                                        // Use the optimized return value directly
                                        self.stack.push(
                                            vm_context.take_return_value(vm_context.return_value),
                                        );
                                    } else if self.stack.len() > stack_size_before {
                                        // Fallback: return value was pushed to stack (old path)
                                        // No action needed - value is already on stack
                                    } else {
                                        return Err("JIT-compiled function did not return a value"
                                            .to_string());
                                    }

                                    // Skip the normal bytecode execution
                                    continue;
                                }

                                // Increment call counter
                                let count = self
                                    .function_call_counts
                                    .entry(chunk.code_identity())
                                    .or_insert(0);
                                *count = count.saturating_add(1);
                                let call_count = *count;

                                // A large counted loop can amortize compilation on its first
                                // invocation. Saturate its heat even on failure, so it is
                                // never retried at the ordinary promotion threshold.
                                // Branching self-calls repeatedly pay for full VM frames.
                                // Count actual recursion before paying for code generation.
                                let predicted = self.warmup.is_some() && ((call_count == 1
                                    && tiering::large_loop(chunk, &args)) ||
                                    (call_count == 512 && tiering::Warmup::threshold(chunk.instructions.len()) > call_count
                                    && self.chunk.code_identity() == chunk.code_identity()
                                    && !measurement::is_enabled() && !self.task_async_entry
                                    && self.interpreter.task_cancellation.is_none()
                                    && chunk.instructions.windows(2).filter(|pair| matches!(pair,
                                      [OpCode::LoadVar(name), OpCode::Call(_)] if Some(name)==chunk.name.as_ref())).take(2).count()==2));
                                if predicted {
                                    *count = tiering::Warmup::threshold(chunk.instructions.len());
                                }

                                if (self.promote_function(call_count, chunk) || predicted)
                                    && std::env::var("DISABLE_FUNCTION_JIT").is_err()
                                    && !chunk.call_metadata().has_map_fusion
                                    && (self.warmup.is_none()
                                        || !chunk.call_metadata().has_record_loop)
                                    && self.ensure_jit_compiler()
                                {
                                    if std::env::var("DEBUG_JIT").is_ok() {
                                        eprintln!(
                                            "JIT: Function '{}' hit threshold ({} calls), attempting compilation...",
                                            func_name, call_count
                                        );
                                        // Dump bytecode for debugging
                                        eprintln!("JIT: Bytecode for '{}':", func_name);
                                        for (pc, instr) in chunk.instructions.iter().enumerate() {
                                            eprintln!("  {:3}: {:?}", pc, instr);
                                        }
                                        // Dump constants
                                        eprintln!("JIT: Constants for '{}':", func_name);
                                        for (idx, constant) in chunk.constants.iter().enumerate() {
                                            eprintln!("  {:3}: {:?}", idx, constant);
                                        }
                                    }

                                    // Emit just the closed worker when all observable state
                                    // can be reconstructed from the original arguments.
                                    #[cfg(feature = "runtime-jit")]
                                    if self.warmup.is_some()
                                        && !measurement::is_enabled()
                                        && !debug_vm
                                        && !self.task_async_entry
                                        && self.interpreter.task_cancellation.is_none()
                                        && raw_args.is_none()
                                        && matches!(&function, Value::BytecodeFunction {captured,..} if captured.is_empty())
                                        && args.iter().all(|v| matches!(v, Value::Int(_)))
                                        && self.remaining_native_depth() >= 2
                                    {
                                        let depth = self.remaining_native_depth();
                                        let compiler = self.jit_compiler.as_mut().unwrap();
                                        let result =
                                            if compiler.compile_closed_loop(chunk, &self.globals) {
                                                Some(compiler.run_closed_loop(
                                                    chunk,
                                                    &args,
                                                    &self.globals,
                                                    depth,
                                                ))
                                            } else if compiler
                                                .compile_private_recursion(chunk, &self.globals)
                                            {
                                                Some(compiler.run_private_recursion(
                                                    chunk,
                                                    &args,
                                                    &self.globals,
                                                    depth,
                                                ))
                                            } else {
                                                None
                                            };
                                        if let Some(value) = result {
                                            if let Some(n) = value {
                                                self.stack.push(Value::Int(n));
                                            } else if let Err(error) = self.call_bytecode_function(
                                                function,
                                                Vec::new(),
                                                args,
                                            ) {
                                                self.throw_runtime_value(Value::Error(error))?;
                                            }
                                            continue;
                                        }
                                    }

                                    // Attempt to compile the function with enhanced info

                                    // This creates both standard and direct-arg variants for recursion
                                    match self
                                        .jit_compiler
                                        .as_mut()
                                        .expect("JIT compiler initialized when JIT is enabled")
                                        .compile_function_for_vm(chunk, func_name)
                                    {
                                        Ok(info) => {
                                            #[cfg(feature = "runtime-jit")]
                                            self.jit_compiler
                                                .as_mut()
                                                .expect(
                                                    "JIT compiler initialized when JIT is enabled",
                                                )
                                                .try_inline_leaf_loop(
                                                    chunk,
                                                    func_name,
                                                    &self.globals,
                                                );

                                            if std::env::var("DEBUG_JIT").is_ok() {
                                                eprintln!(
                                                    "JIT: Successfully compiled function '{}'",
                                                    func_name
                                                );
                                            }

                                            self.compiled_functions
                                                .insert(chunk.code_identity(), info.fn_ptr);
                                            self.compiled_fn_info
                                                .insert(chunk.code_identity(), info);

                                            // The current call already paid the compilation cost.
                                            // Restore its operands and retry the Call opcode so it
                                            // executes native code immediately instead of spending
                                            // the first invocation in the VM.
                                            if std::env::var("DEBUG_JIT").is_ok() {
                                                eprintln!(
                                                    "JIT: Retrying current call to '{}' with native code",
                                                    func_name
                                                );
                                            }
                                            for arg in raw_args.as_ref().unwrap_or(&args) {
                                                self.stack.push(arg.clone());
                                            }
                                            self.stack.push(function.clone());
                                            self.ip = self.ip.saturating_sub(1);
                                            continue;
                                        }
                                        Err(e) => {
                                            if std::env::var("DEBUG_JIT").is_ok() {
                                                eprintln!(
                                                    "JIT: Failed to compile function '{}': {}",
                                                    func_name, e
                                                );
                                            }
                                        }
                                    }
                                }
                            }

                            if let Err(error) = self.call_bytecode_function(
                                function,
                                raw_args.unwrap_or_default(),
                                args,
                            ) {
                                self.throw_runtime_value(Value::Error(error))?;
                            }
                        }
                        Value::NativeFunction(name) => {
                            if standalone_script && name == "parse_json" {
                                if let Some((value, consumed)) =
                                    self.try_terminal_projection(&mut args)
                                {
                                    // The final print still uses normal dispatch.
                                    self.stack.push(value);
                                    self.ip += consumed;
                                    continue;
                                }
                            }
                            if name == "map" {
                                if let Some(value) = self.try_map_json(&args) {
                                    self.stack.push(value);
                                    continue;
                                }
                            }
                            match self.call_native_function_vm(function.clone(), args) {
                                Ok(result) => self.stack.push(result),
                                Err(err) => {
                                    self.throw_runtime_value(Value::Error(err))?;
                                }
                            }
                        }
                        Value::Function(..)
                        | Value::AsyncFunction(..)
                        | Value::GeneratorDef(..) => {
                            match self.call_interpreter_callable(&function, args) {
                                Ok(result) => self.stack.push(result),
                                Err(error) => self.throw_runtime_value(Value::Error(error))?,
                            }
                        }
                        _ => {
                            self.throw_runtime_value(Value::Error(
                                Self::non_callable_error_message(
                                    "the value being called is not callable",
                                ),
                            ))?;
                        }
                    }
                }

                OpCode::Return if self.generator_mode && self.call_frames.len() == 1 => {
                    measurement::add(Metric::Returns, 1);
                    self.stack.pop().ok_or("Stack underflow in generator return")?;
                    return Ok(Value::Null);
                }
                OpCode::ReturnNone if self.generator_mode && self.call_frames.len() == 1 => {
                    measurement::add(Metric::Returns, 1);
                    return Ok(Value::Null);
                }
                OpCode::Return => {
                    measurement::add(Metric::Returns, 1);
                    let return_value = self.stack.pop().ok_or("Stack underflow in return")?;

                    if let Some(frame) = self.pop_call_frame() {
                        self.discard_returned_frame_handlers();
                        // Pop from function call stack for error reporting
                        self.function_call_stack.pop();

                        // Decrement recursion depth
                        if self.recursion_depth > 0 {
                            self.recursion_depth -= 1;
                        }

                        // Restore previous state
                        self.ip = frame.return_ip;
                        if let Some(prev_chunk) = frame.prev_chunk {
                            self.set_chunk(prev_chunk);
                        }

                        // Clear stack to frame offset
                        self.stack.truncate(frame.stack_offset);

                        self.stack.push(return_value);
                    } else {
                        // Top-level return
                        return Ok(return_value);
                    }
                }

                OpCode::ReturnNone => {
                    measurement::add(Metric::Returns, 1);
                    if let Some(frame) = self.pop_call_frame() {
                        self.discard_returned_frame_handlers();
                        self.function_call_stack.pop();
                        // Decrement recursion depth
                        if self.recursion_depth > 0 {
                            self.recursion_depth -= 1;
                        }

                        self.ip = frame.return_ip;
                        if let Some(prev_chunk) = frame.prev_chunk {
                            self.set_chunk(prev_chunk);
                        }
                        self.stack.truncate(frame.stack_offset);

                        self.stack.push(Value::Null);
                    } else {
                        return Ok(Value::Null);
                    }
                }

                OpCode::MakeClosure(func_index) => {
                    let constant = self
                        .chunk
                        .constants
                        .get(func_index)
                        .ok_or("Invalid closure constant index")?;
                    if let Constant::Function(chunk) = constant {
                        if let Some(sources) = &chunk.capture_sources {
                            if sources.len() != chunk.upvalues.len() {
                                return Err(
                                    "Capture descriptor count does not match capture names"
                                        .to_owned(),
                                );
                            }
                        }
                        // Capture upvalues listed in the function's chunk
                        let mut captured = HashMap::new();
                        let mut captured_binding_kinds = HashMap::new();

                        if std::env::var("DEBUG_VM").is_ok() {
                            eprintln!(
                                "MakeClosure: function has {} upvalues: {:?}",
                                chunk.upvalues.len(),
                                chunk.upvalues
                            );
                            eprintln!("  Call stack depth: {}", self.call_frames.len());
                            if let Some(frame) = self.call_frames.last() {
                                eprintln!(
                                    "  Current frame has {} locals: {:?}, {} captured: {:?}",
                                    frame.locals.len(),
                                    frame.locals.keys().collect::<Vec<_>>(),
                                    frame.captured.len(),
                                    frame.captured.keys().collect::<Vec<_>>()
                                );
                            } else {
                                eprintln!("  No current frame!");
                            }
                        }

                        for (capture_index, upvalue_name) in chunk.upvalues.iter().enumerate() {
                            // Find the variable in current scope (locals only - NOT globals)
                            // Prefer local slots (authoritative for locals) and fall back to locals map
                            let capture_entry = if let Some(sources) = &chunk.capture_sources {
                                let source = sources
                                    .get(capture_index)
                                    .ok_or("Invalid capture descriptor index")?;
                                let frame = self.call_frames.last();
                                match source {
                                    CaptureSource::Local(slot) => {
                                        let frame =
                                            frame.ok_or("Local capture requires call frame")?;
                                        let value = frame
                                            .local_slots
                                            .get(*slot)
                                            .ok_or("Invalid capture local slot")?
                                            .clone();
                                        let kind = *frame
                                            .local_slot_binding_kinds
                                            .get(*slot)
                                            .ok_or("Invalid capture binding kind")?;
                                        Some((value, kind))
                                    }
                                    CaptureSource::Upvalue(index) => {
                                        let frame =
                                            frame.ok_or("Upvalue capture requires call frame")?;
                                        let name = self
                                            .chunk
                                            .upvalues
                                            .get(*index)
                                            .ok_or("Invalid parent capture index")?;
                                        if let Some(cell) = frame.captured.get(name) {
                                            let value = cell
                                                .lock()
                                                .map_err(|_| "Poisoned capture cell")?
                                                .clone();
                                            let kind = *frame
                                                .captured_binding_kinds
                                                .get(name)
                                                .ok_or("Missing capture binding kind")?;
                                            Some((value, kind))
                                        } else {
                                            // Optional named captures may resolve to globals;
                                            // forwarding retains that distinction.
                                            None
                                        }
                                    }
                                    CaptureSource::Environment(name, kind) => {
                                        let value =
                                            self.globals.lock().unwrap().get(name).ok_or_else(
                                                || Self::undefined_variable_message(name),
                                            )?;
                                        Some((value, *kind))
                                    }
                                    CaptureSource::Named(name) if frame.is_none() => {
                                        let environment = self.globals.lock().unwrap();
                                        environment
                                            .scopes
                                            .iter()
                                            .skip(1)
                                            .any(|scope| scope.contains_key(name))
                                            .then(|| environment.get(name))
                                            .flatten()
                                            .map(|value| (value, BytecodeBindingKind::Mutable))
                                    }
                                    CaptureSource::Named(name) => frame.and_then(|frame| {
                                        frame.locals.get(name).cloned().map(|value| {
                                            (
                                                value,
                                                frame
                                                    .locals_binding_kinds
                                                    .get(name)
                                                    .copied()
                                                    .unwrap_or(BytecodeBindingKind::Mutable),
                                            )
                                        })
                                    }),
                                }
                            } else if let Some(frame) = self.call_frames.last() {
                                if let Some(existing) = frame.captured.get(upvalue_name) {
                                    let value = existing.lock().unwrap().clone();
                                    let kind = frame
                                        .captured_binding_kinds
                                        .get(upvalue_name)
                                        .copied()
                                        .unwrap_or(BytecodeBindingKind::Mutable);
                                    Some((value, kind))
                                } else if let Some(slot) = self
                                    .chunk
                                    .local_names
                                    .iter()
                                    .rposition(|name| name == upvalue_name)
                                {
                                    let value = frame
                                        .local_slots
                                        .get(slot)
                                        .cloned()
                                        .or_else(|| frame.locals.get(upvalue_name).cloned());
                                    let kind = frame
                                        .local_slot_binding_kinds
                                        .get(slot)
                                        .copied()
                                        .or_else(|| {
                                            frame.locals_binding_kinds.get(upvalue_name).copied()
                                        })
                                        .unwrap_or(BytecodeBindingKind::Mutable);
                                    value.map(|value| (value, kind))
                                } else {
                                    frame.locals.get(upvalue_name).cloned().map(|value| {
                                        let kind = frame
                                            .locals_binding_kinds
                                            .get(upvalue_name)
                                            .copied()
                                            .unwrap_or(BytecodeBindingKind::Mutable);
                                        (value, kind)
                                    })
                                }
                            } else {
                                None
                            };

                            if let Some((val, binding_kind)) = capture_entry {
                                if std::env::var("DEBUG_VM").is_ok() {
                                    eprintln!(
                                        "  Captured '{}' from locals = {:?}",
                                        upvalue_name, val
                                    );
                                }
                                // Wrap in Arc<Mutex<>> for shared mutable state
                                captured.insert(upvalue_name.clone(), Arc::new(Mutex::new(val)));
                                captured_binding_kinds.insert(upvalue_name.clone(), binding_kind);
                            } else {
                                if std::env::var("DEBUG_VM").is_ok() {
                                    eprintln!(
                                        "  Skipped '{}' (not in locals, will resolve at runtime)",
                                        upvalue_name
                                    );
                                }
                                // Variable not in locals - it's either a global or undefined
                                // Don't capture it - let it be resolved at runtime
                            }
                        }

                        measurement::add(Metric::Closures, 1);
                        measurement::add(Metric::CaptureCells, captured.len() as u64);
                        measurement::add(
                            Metric::CaptureShallowBytes,
                            captured.len().saturating_mul(std::mem::size_of::<Value>()) as u64,
                        );
                        // Create a closure value with captured variables
                        let value = Value::BytecodeFunction {
                            chunk: (**chunk).clone(),
                            captured,
                            captured_binding_kinds,
                        };
                        self.stack.push(value);
                    } else {
                        return Err("Expected function constant".to_string());
                    }
                }

                // Collection operations
                OpCode::MakeArray(_) | OpCode::MakeArrayFromMarker => {
                    // The stack suffix is already in source order. Move it
                    // once, respecting the closest marker even in legacy
                    // counted chunks and nested spreads.
                    let count = match instruction {
                        OpCode::MakeArray(n) => Some(n),
                        _ => None,
                    };
                    let len = self.stack.len();
                    let start = len.saturating_sub(count.unwrap_or(len));
                    let marker =
                        self.stack[start..].iter().rposition(|v| matches!(v, Value::ArrayMarker));
                    let elements = if let Some(offset) = marker {
                        let elements = self.stack.split_off(start + offset + 1);
                        self.stack.pop();
                        elements
                    } else if count.is_some_and(|n| n <= len) {
                        self.stack.split_off(start)
                    } else {
                        self.stack.clear();
                        return Err(if count.is_some() {
                            "Stack underflow in MakeArray"
                        } else {
                            "Missing array marker in MakeArrayFromMarker"
                        }
                        .into());
                    };
                    if !self.push_checked_value(
                        Value::Array(Arc::new(elements)),
                        "building array literal",
                    )? {
                        continue;
                    }
                }

                OpCode::PushArrayMarker => {
                    self.stack.push(Value::ArrayMarker);
                }

                OpCode::MakeDict(count) => {
                    let mut dict = DictMap::default();
                    dict.reserve(count);
                    let mut entries = Vec::with_capacity(count);
                    let mut invalid_key = false;
                    for _ in 0..count {
                        let value = self.stack.pop().ok_or("Stack underflow")?;
                        let key = self.stack.pop().ok_or("Stack underflow")?;

                        let key_str = match key {
                            Value::Str(s) => Arc::from(s.as_str()),
                            _ => {
                                invalid_key = true;
                                break;
                            }
                        };

                        entries.push((key_str, value));
                    }

                    if invalid_key {
                        let message = "Dict keys must be strings".to_string();
                        if self.exception_handlers.is_empty() {
                            return Err(message);
                        }
                        self.throw_runtime_value(Value::Error(message))?;
                        continue;
                    }

                    // Preserve source order so later key occurrences override earlier ones.
                    entries.reverse();
                    for (key, value) in entries {
                        dict.insert(key, value);
                    }
                    if !self.push_checked_value(
                        Value::Dict(Arc::new(dict)),
                        "building dictionary literal",
                    )? {
                        continue;
                    }
                }

                OpCode::MakeDictFromMarker => {
                    let mut dict = DictMap::default();
                    let mut entries = Vec::new();

                    loop {
                        let value =
                            self.stack.pop().ok_or("Missing dict marker in MakeDictFromMarker")?;
                        let key =
                            self.stack.pop().ok_or("Missing dict marker in MakeDictFromMarker")?;

                        if matches!(key, Value::ArrayMarker) && matches!(value, Value::ArrayMarker)
                        {
                            break;
                        }

                        let key_str = match key {
                            Value::Str(s) => Arc::from(s.as_str()),
                            _ => return Err("Dict keys must be strings".to_string()),
                        };

                        entries.push((key_str, value));
                    }

                    // Preserve source order so spread/literal override behavior is deterministic.
                    entries.reverse();
                    for (key, value) in entries {
                        dict.insert(key, value);
                    }

                    if !self.push_checked_value(
                        Value::Dict(Arc::new(dict)),
                        "building dictionary literal",
                    )? {
                        continue;
                    }
                }

                OpCode::MakeDictWithKeys(keys) => {
                    let mut values = Vec::with_capacity(keys.len());
                    for _ in 0..keys.len() {
                        values.push(self.stack.pop().ok_or("Stack underflow")?);
                    }
                    values.reverse();
                    if !self.push_checked_value(
                        Value::FixedDict { keys: Arc::clone(&keys), values: values.into() },
                        "building fixed dictionary literal",
                    )? {
                        continue;
                    }
                }

                OpCode::IndexGet => {
                    let index = self.stack.pop().ok_or("Stack underflow")?;
                    let object = self.stack.pop().ok_or("Stack underflow")?;
                    let result = match Self::get_indexed_value(&object, &index) {
                        Ok(value) => value,
                        Err(error) => {
                            self.throw_runtime_value(Value::Error(error))?;
                            continue;
                        }
                    };

                    self.stack.push(result);
                }

                OpCode::IndexSet => {
                    let index = self.stack.pop().ok_or("Stack underflow")?;
                    let object = self.stack.pop().ok_or("Stack underflow")?;
                    let value = self.stack.pop().ok_or("Stack underflow")?;
                    // Release a loaded temporary only when its destination still has
                    // identical backing storage. Compiler-emitted writes load after
                    // evaluating the index; legacy bytecode may retain an older root.
                    // Genuine snapshots must remain on the ordinary detachment path.
                    let mut operands = Some((object, index, value));
                    let mut fast_result = None;
                    let global_target = match self.chunk.instructions.get(self.ip) {
                        Some(OpCode::StoreGlobal(name)) => Some(name),
                        // Top-level loops lower assignments through StoreVar. Its
                        // captured/local precedence must be resolved before touching
                        // a global that happens to share the same name or value.
                        Some(OpCode::StoreVar(name))
                            if self.call_frames.last().is_none_or(|frame| {
                                !frame.captured.contains_key(name)
                                    && !frame.locals.contains_key(name)
                            }) =>
                        {
                            Some(name)
                        }
                        _ => None,
                    };
                    if let Some(name) = global_target {
                        let cache = &mut self.path_depth_valid;
                        let _ = self.globals.lock().unwrap().try_mutate_checked(name, |root| {
                            let (object, index, _) = operands.as_ref().unwrap();
                            let context = match (&*root, object, index) {
                                (Value::Array(a), Value::Array(b), Value::Int(_))
                                    if Arc::ptr_eq(a, b) =>
                                {
                                    "updating array element"
                                }
                                (Value::Dict(a), Value::Dict(b), Value::Str(_))
                                    if Arc::ptr_eq(a, b) =>
                                {
                                    "updating dictionary entry"
                                }
                                _ => return Ok(false),
                            };
                            let (object, index, value) = operands.take().unwrap();
                            drop(object);
                            fast_result = Some(
                                crate::interpreter::assignment::update_checked(
                                    root,
                                    &[crate::interpreter::assignment::Access::Index(index)],
                                    value,
                                    cache,
                                )
                                .map(|()| root.clone())
                                .map_err(|error| {
                                    error.replace("updating nested assignment", context)
                                }),
                            );
                            match fast_result.as_ref().unwrap() {
                                Ok(_) => Ok(true),
                                Err(error) => Err(error.clone()),
                            }
                        });
                    }
                    if let Some(result) = fast_result {
                        match result {
                            Ok(updated) => self.stack.push(updated),
                            Err(error) => {
                                self.throw_runtime_value(Value::Error(error))?;
                            }
                        }
                        continue;
                    }
                    let (object, index, value) = operands.unwrap();
                    match Self::index_set_result(object, index, value, |key| {
                        self.int_key_string(key)
                    }) {
                        Ok(updated) => self.stack.push(updated),
                        Err(error) => {
                            self.throw_runtime_value(Value::Error(error))?;
                            continue;
                        }
                    }
                }

                OpCode::IndexGetInPlace(slot) => {
                    // Pop index from stack
                    let index = self.stack.pop().ok_or("Stack underflow")?;

                    let frame =
                        self.call_frames.last_mut().ok_or("IndexGetInPlace requires call frame")?;
                    let result = match frame.read_index(slot, &index) {
                        Ok(value) => value,
                        Err(error) => {
                            self.throw_runtime_value(Value::Error(error))?;
                            continue;
                        }
                    };

                    self.stack.push(result);
                }

                OpCode::IndexSetInPlace(slot) => {
                    // Stack layout: [... value, index] (index on top)
                    // Pop index and value from stack
                    let index = self.stack.pop().ok_or("Stack underflow")?;
                    let value = self.stack.pop().ok_or("Stack underflow")?;
                    let frame =
                        self.call_frames.last_mut().ok_or("IndexSetInPlace requires call frame")?;

                    let kind = frame
                        .local_slot_binding_kinds
                        .get(slot)
                        .copied()
                        .unwrap_or(BytecodeBindingKind::Mutable);
                    if !matches!(kind, BytecodeBindingKind::Mutable) {
                        let binding_name = self
                            .chunk
                            .local_names
                            .get(slot)
                            .cloned()
                            .unwrap_or_else(|| format!("<local:{}>", slot));
                        self.throw_runtime_value(Value::Error(Self::local_mutation_error(
                            kind,
                            &binding_name,
                        )))?;
                        continue;
                    }

                    if let Some(Value::Bytes(bytes)) = frame.local_slots.get_mut(slot) {
                        if let Err(error) =
                            crate::interpreter::assignment::write_byte(bytes, &index, &value)
                        {
                            self.throw_runtime_value(Value::Error(error))?;
                        } else {
                            self.ip += 1;
                        }
                        continue;
                    }

                    {
                        if let Err(error) = frame.write_index(slot, index, value) {
                            self.throw_runtime_value(Value::Error(error))?;
                            continue;
                        }
                    }

                    if self.interpreter.task_cancellation.is_none()
                        && matches!(self.chunk.instructions.get(self.ip), Some(OpCode::Pop))
                    {
                        self.ip += 1;
                    } else {
                        self.stack.push(Value::Null);
                    }
                }

                OpCode::FieldGetLocal(_, _) => unreachable!("handled before opcode cloning"),

                OpCode::FieldGet(field) => {
                    let object = self.stack.pop().ok_or("Stack underflow")?;
                    let result = Self::get_field_value(&object, &field, |name| {
                        self.globals.lock().unwrap().get(name)
                    });
                    match result {
                        Ok((value, receiver)) => {
                            if let Some(receiver) = receiver {
                                self.stack.push(receiver);
                            }
                            self.stack.push(value);
                        }
                        Err(error) => {
                            self.throw_runtime_value(Value::Error(error))?;
                            continue;
                        }
                    }
                }

                OpCode::TryPopRebind(binding, pair_slot, argc, shape, end) => {
                    use crate::interpreter::assignment::Access;
                    let mut path = Vec::new();
                    for access in shape.into_iter().rev() {
                        path.push(match access {
                            Some(field) => Access::Field(field),
                            None => Access::Index(self.stack.pop().ok_or("Stack underflow")?),
                        });
                    }
                    path.reverse();
                    let function = self.stack.pop().ok_or("Stack underflow")?;
                    let key = if argc == 2 {
                        Some(self.stack.pop().ok_or("Stack underflow")?)
                    } else {
                        None
                    };
                    let mut original = Some(self.stack.pop().ok_or("Stack underflow")?);
                    if matches!(&function, Value::NativeFunction(name) if (name == "pop" && argc == 1) || (name == "remove" && argc == 2))
                    {
                        // This slot belongs to the forthcoming fresh declaration,
                        // not an in-scope binding. Release a previous loop iteration's
                        // dead temporary before COW. Retained closures own snapshots.
                        let frame =
                            self.call_frames.last_mut().ok_or("Pop rebind requires a frame")?;
                        *frame.local_slots.get_mut(pair_slot).ok_or("Invalid pair slot")? =
                            Value::Null;
                        let mut pair = None;
                        let mut cache = std::mem::take(&mut self.path_depth_valid);
                        let _ = self.mutate_binding(&binding, |root| {
                            pair = if path.is_empty() {
                                crate::interpreter::assignment::collection_rebinding_path(
                                    root,
                                    &path,
                                    &mut original,
                                    key.as_ref(),
                                )
                            } else {
                                crate::interpreter::assignment::collection_rebinding_path_checked(
                                    root,
                                    &path,
                                    &mut original,
                                    key.as_ref(),
                                    &mut cache,
                                )
                            };
                            Ok(())
                        });
                        self.path_depth_valid = cache;
                        if let Some(pair) = pair {
                            self.stack.push(pair);
                            self.ip = end;
                            continue;
                        }
                    }
                    self.stack.push(original.unwrap());
                    if let Some(key) = key {
                        self.stack.push(key);
                    }
                    self.stack.push(function);
                }

                OpCode::GuardAppendPath(fallback) => {
                    let n = self.stack.len();
                    if n < 3 {
                        return Err("Stack underflow".into());
                    }
                    if !(matches!(&self.stack[n-1], Value::NativeFunction(name) if matches!(name.as_str(), "push" | "append"))
                        && matches!(&self.stack[n - 3], Value::Array(_)))
                        && !(matches!(&self.stack[n-1], Value::NativeFunction(name) if name == "concat")
                            && matches!(
                                (&self.stack[n - 3], &self.stack[n - 2]),
                                (Value::Bytes(_), Value::Bytes(_))
                            ))
                    {
                        self.ip = fallback;
                        continue;
                    }
                }
                OpCode::AppendBindingPath(binding, shape) => {
                    use crate::interpreter::assignment::{self, Access};
                    let mut path = Vec::new();
                    for access in shape.into_iter().rev() {
                        path.push(match access {
                            Some(field) => Access::Field(field),
                            None => Access::Index(self.stack.pop().ok_or("Stack underflow")?),
                        });
                    }
                    path.reverse();
                    let function = self.stack.pop().ok_or("Stack underflow")?;
                    let item = self.stack.pop().ok_or("Stack underflow")?;
                    let original = self.stack.pop().ok_or("Stack underflow")?;
                    let mut cache = std::mem::take(&mut self.path_depth_valid);
                    let result = self.mutate_binding(&binding, |root| {
                        if matches!(&function, Value::NativeFunction(name) if name == "concat") {
                            assignment::concat_bytes_path(
                                root,
                                &path,
                                original,
                                item,
                                Some(&mut cache),
                            )
                        } else {
                            assignment::append_path(root, &path, original, item, Some(&mut cache))
                        }
                    });
                    self.path_depth_valid = cache;
                    if let Err(error) = result {
                        self.throw_runtime_value(Value::Error(error))?;
                        continue;
                    }
                    self.stack.push(Value::Null);
                }

                OpCode::TryStringAppendAssign(binding, end) => {
                    let suffix = self.stack.pop().ok_or("Stack underflow")?;
                    let mut original = Some(self.stack.pop().ok_or("Stack underflow")?);
                    let appended = matches!(original.as_ref(), Some(Value::Str(_)))
                        && matches!(&suffix, Value::Str(_))
                        && self
                            .mutate_binding(&binding, |root| {
                                Ok(crate::interpreter::assignment::concat_string_rebinding(
                                    root,
                                    &mut original,
                                    &suffix,
                                ))
                            })
                            .unwrap_or(false);
                    if appended {
                        self.ip = end;
                        continue;
                    }
                    self.stack.push(original.unwrap());
                    self.stack.push(suffix);
                }

                OpCode::TryAppendAssign(binding, end) => {
                    let function = self.stack.pop().ok_or("Stack underflow")?;
                    let mut item = Some(self.stack.pop().ok_or("Stack underflow")?);
                    let mut original = Some(self.stack.pop().ok_or("Stack underflow")?);
                    let eligible = matches!(&function, Value::NativeFunction(name) if matches!(name.as_str(), "push" | "append" | "concat"))
                        && Self::value_nesting_depth(item.as_ref().unwrap())
                            < runtime_limits::DEFAULT_MAX_VALUE_NESTING_DEPTH;
                    let appended = eligible
                        && self
                            .mutate_binding(&binding, |root| {
                                Ok(if matches!(&function, Value::NativeFunction(name) if name == "concat") { crate::interpreter::assignment::concat_bytes_rebinding(root, &mut original, item.as_ref().unwrap()) } else { crate::interpreter::assignment::append_rebinding(root, &mut original, &mut item) })
                            })
                            .unwrap_or(false);
                    if appended {
                        self.ip = end;
                        continue;
                    }
                    self.stack.push(original.unwrap());
                    self.stack.push(item.unwrap());
                    self.stack.push(function);
                }

                OpCode::UpdateBindingPath(_, _) | OpCode::UpdatePath(_) => {
                    unreachable!("assignment paths are handled before opcode cloning")
                }

                OpCode::FieldSet(field) => {
                    let object = self.stack.pop().ok_or("Stack underflow")?;
                    let value = self.stack.pop().ok_or("Stack underflow")?;
                    let (updated, context) = match Self::set_field_value(object, value, field) {
                        Ok(result) => result,
                        Err(error) => {
                            self.throw_runtime_value(Value::Error(error))?;
                            continue;
                        }
                    };
                    if !self.push_checked_value(updated, context)? {
                        continue;
                    }
                }

                // Spread operations
                OpCode::SpreadArray => {
                    let array = self.stack.pop().ok_or("Stack underflow")?;

                    match array {
                        Value::Array(arr) => {
                            for elem in arr.iter() {
                                self.stack.push(elem.clone());
                            }
                        }
                        _ => return Err("Can only spread arrays".to_string()),
                    }
                }

                OpCode::SpreadDict => {
                    let dict = self.stack.pop().ok_or("Stack underflow")?;

                    match dict {
                        Value::Dict(d) => {
                            for (key, value) in d.iter() {
                                self.stack.push(Value::Str(Arc::new(key.to_string())));
                                self.stack.push(value.clone());
                            }
                        }
                        Value::FixedDict { keys, values } => {
                            for (key, value) in keys.iter().zip(values.iter()) {
                                self.stack.push(Value::Str(Arc::new(key.to_string())));
                                self.stack.push(value.clone());
                            }
                        }
                        Value::IntDict(d) => {
                            for (key, value) in d.iter() {
                                self.stack.push(Value::Str(Arc::new(key.to_string())));
                                self.stack.push(value.clone());
                            }
                        }
                        Value::DenseIntDict(values) => {
                            for (index, value) in values.iter().enumerate() {
                                self.stack.push(Value::Str(Arc::new(index.to_string())));
                                self.stack.push(value.clone());
                            }
                        }
                        _ => return Err("Can only spread dicts".to_string()),
                    }
                }

                OpCode::SpreadArgs => {
                    // Similar to SpreadArray but for function arguments
                    let array = self.stack.pop().ok_or("Stack underflow")?;

                    match array {
                        Value::Array(arr) => {
                            for elem in arr.iter() {
                                self.stack.push(elem.clone());
                            }
                        }
                        _ => return Err("Can only spread arrays as arguments".to_string()),
                    }
                }

                // Pattern matching
                OpCode::MatchPattern(pattern_index, binding_kind) => {
                    let constant = self.chunk.constants[pattern_index].clone();
                    if let Constant::Pattern(pattern) = constant {
                        let value = self.stack.last().ok_or("Stack underflow")?.clone();
                        let success = self.match_pattern(&pattern, &value, binding_kind)?;
                        self.stack.push(Value::Bool(success));
                    } else {
                        return Err("Expected pattern constant".to_string());
                    }
                }

                OpCode::MatchCasePattern(pattern) => {
                    let value = self.stack.last().ok_or("Stack underflow")?.clone();
                    let success = self.match_case_pattern(pattern.as_str(), &value);
                    self.stack.push(Value::Bool(success));
                }

                OpCode::BeginCase | OpCode::EndCase => {
                    // These are markers for debugging/disassembly
                }

                // Result/Option operations
                OpCode::MakeOk => {
                    let value = self.stack.pop().ok_or("Stack underflow")?;
                    if !self.push_checked_value(
                        Value::Result { is_ok: true, value: Box::new(value) },
                        "building result value",
                    )? {
                        continue;
                    }
                }

                OpCode::MakeErr => {
                    let value = self.stack.pop().ok_or("Stack underflow")?;
                    if !self.push_checked_value(
                        Value::Result { is_ok: false, value: Box::new(value) },
                        "building result value",
                    )? {
                        continue;
                    }
                }

                OpCode::MakeSome => {
                    let value = self.stack.pop().ok_or("Stack underflow")?;
                    if !self.push_checked_value(
                        Value::Option { is_some: true, value: Box::new(value) },
                        "building option value",
                    )? {
                        continue;
                    }
                }

                OpCode::MakeNone => {
                    if !self.push_checked_value(
                        Value::Option { is_some: false, value: Box::new(Value::Null) },
                        "building option value",
                    )? {
                        continue;
                    }
                }

                OpCode::TryUnwrap => {
                    let value = self.stack.pop().ok_or("Stack underflow")?;

                    match value {
                        Value::Result { is_ok, value } => {
                            if is_ok {
                                self.stack.push(*value);
                            } else {
                                // Early return from current function with Err(...)
                                let early_return = Value::Result { is_ok: false, value };
                                if let Some(frame) = self.pop_call_frame() {
                                    self.function_call_stack.pop();
                                    if self.recursion_depth > 0 {
                                        self.recursion_depth -= 1;
                                    }
                                    self.ip = frame.return_ip;
                                    if let Some(prev_chunk) = frame.prev_chunk {
                                        self.set_chunk(prev_chunk);
                                    }
                                    self.stack.truncate(frame.stack_offset);
                                    self.stack.push(early_return);
                                } else {
                                    return Ok(early_return);
                                }
                            }
                        }
                        Value::Option { is_some, value } => {
                            if is_some {
                                self.stack.push(*value);
                            } else {
                                // Early return from current function with None
                                let early_return =
                                    Value::Option { is_some: false, value: Box::new(Value::Null) };
                                if let Some(frame) = self.pop_call_frame() {
                                    self.function_call_stack.pop();
                                    if self.recursion_depth > 0 {
                                        self.recursion_depth -= 1;
                                    }
                                    self.ip = frame.return_ip;
                                    if let Some(prev_chunk) = frame.prev_chunk {
                                        self.set_chunk(prev_chunk);
                                    }
                                    self.stack.truncate(frame.stack_offset);
                                    self.stack.push(early_return);
                                } else {
                                    return Ok(early_return);
                                }
                            }
                        }
                        _ => return Err("Try operator requires Result or Option".to_string()),
                    }
                }

                // Struct operations
                OpCode::MakeStruct(name, fields) => {
                    let mut field_map = HashMap::with_capacity(fields.len());

                    for field_name in fields.iter().rev() {
                        let value = self.stack.pop().ok_or("Stack underflow")?;
                        field_map.insert(field_name.clone(), value);
                    }

                    if !self.push_checked_value(
                        Value::Struct { name, fields: field_map.into() },
                        "building struct value",
                    )? {
                        continue;
                    }
                }

                // Environment management
                OpCode::PushScope => {
                    self.globals.lock().unwrap().push_scope();
                }
                OpCode::PopScope => {
                    self.globals.lock().unwrap().pop_scope();
                }

                // Iterator operations
                OpCode::MakeIterator => {
                    let collection = self.stack.pop().ok_or("Stack underflow")?;
                    // Call interpreter's built-in iterator function
                    self.ensure_interpreter_environment();
                    let result = self.interpreter.call_native_function_impl("iter", &[collection]);
                    self.stack.push(result);
                }

                OpCode::IteratorNext => {
                    let iterator = self.stack.pop().ok_or("Stack underflow")?;
                    // Call next() on the iterator
                    let result = self
                        .interpreter
                        .call_native_function_impl("iterator_next", &[iterator.clone()]);
                    self.stack.push(iterator); // Keep iterator on stack
                    self.stack.push(result); // Push result (Some/None)
                }

                OpCode::IteratorHasNext => {
                    let iterator = self.stack.last().ok_or("Stack underflow")?.clone();
                    // Check if iterator has more values
                    let has_next = match &iterator {
                        Value::Iterator { index, source, .. } => match source.as_ref() {
                            Value::Array(arr) => *index < arr.len(),
                            _ => false,
                        },
                        _ => false,
                    };
                    self.stack.push(Value::Bool(has_next));
                }

                // Generator operations
                OpCode::MakeGenerator => {
                    let function = self.stack.pop().ok_or("Stack underflow in MakeGenerator")?;
                    if let Value::BytecodeFunction { mut chunk, captured, captured_binding_kinds } =
                        function
                    {
                        chunk.is_generator = true;
                        self.call_bytecode_function(
                            Value::BytecodeFunction { chunk, captured, captured_binding_kinds },
                            Vec::new(),
                            Vec::new(),
                        )?;
                    } else {
                        return Err("MakeGenerator requires a BytecodeFunction".to_string());
                    }
                }
                OpCode::Yield => {
                    if !self.generator_mode || self.call_frames.len() != 1 {
                        return Err("Yield can only be used inside generator functions".to_string());
                    }
                    // Expression-statement lowering pops this value after resume.
                    self.generator_yielded =
                        Some(self.stack.last().cloned().ok_or("Stack underflow in Yield")?);
                    return Ok(Value::Null);
                }

                OpCode::ForNext(target) => {
                    let index = self.stack.pop().ok_or("Stack underflow in ForNext")?;
                    let iterable = self.stack.pop().ok_or("Stack underflow in ForNext")?;
                    match iterable {
                        Value::BytecodeGenerator { .. } => match self.generator_next(iterable) {
                            Ok(Value::Option { is_some: true, value }) => self.stack.push(*value),
                            Ok(Value::Option { is_some: false, .. }) => self.ip = target,
                            Ok(_) => return Err("Invalid generator step result".to_owned()),
                            Err(error) => self.throw_runtime_value(Value::Error(error))?,
                        },
                        Value::Bytes(values) => match index {
                            Value::Int(index) if index >= 0 => match values.get(index as usize) {
                                Some(value) => self.stack.push(Value::Int(i64::from(*value))),
                                None => self.ip = target,
                            },
                            _ => return Err("ForNext requires a nonnegative index".to_owned()),
                        },
                        Value::Array(values) => match index {
                            Value::Int(index) if index >= 0 => match values.get(index as usize) {
                                Some(value) => self.stack.push(value.clone()),
                                None => self.ip = target,
                            },
                            _ => return Err("ForNext requires a nonnegative index".to_owned()),
                        },
                        _ => return Err("ForNext requires a normalized iterable".to_owned()),
                    }
                }

                OpCode::ResumeGenerator => {
                    // Resume generator by calling generator_next()
                    // This pops the generator from stack and pushes the result (Some(value) or None)
                    let generator = self.stack.pop().ok_or("Stack underflow in ResumeGenerator")?;
                    let result = self.generator_next(generator)?;
                    self.stack.push(result);
                }

                // Async/await operations
                OpCode::Await => {
                    // Pop promise from stack and await it
                    let promise = self.stack.pop().ok_or("Stack underflow in Await")?;

                    match promise {
                        Value::Promise { receiver, is_polled, cached_result, task_handle } => {
                            // Check if we've already polled this promise
                            {
                                let polled = is_polled.lock().unwrap();
                                let cached = cached_result.lock().unwrap();

                                if *polled {
                                    // Use cached result
                                    match cached.as_ref() {
                                        Some(Ok(val)) => {
                                            self.stack.push(val.clone());
                                            continue;
                                        }
                                        Some(Err(err)) => {
                                            self.throw_runtime_value(Value::Error(format!(
                                                "Promise rejected: {}",
                                                err
                                            )))?;
                                            continue;
                                        }
                                        None => {
                                            self.throw_runtime_value(Value::Error(
                                                "Promise polled but no result cached".to_string(),
                                            ))?;
                                            continue;
                                        }
                                    }
                                }
                            }

                            if self.cooperative_suspend_enabled {
                                let try_result = {
                                    let mut recv_guard = receiver.lock().unwrap();
                                    recv_guard.try_recv()
                                };

                                match try_result {
                                    Ok(Ok(value)) => {
                                        let mut polled = is_polled.lock().unwrap();
                                        let mut cached = cached_result.lock().unwrap();
                                        *cached = Some(Ok(value.clone()));
                                        *polled = true;
                                        self.stack.push(value);
                                    }
                                    Ok(Err(error)) => {
                                        let mut polled = is_polled.lock().unwrap();
                                        let mut cached = cached_result.lock().unwrap();
                                        *cached = Some(Err(error.clone()));
                                        *polled = true;
                                        self.throw_runtime_value(Value::Error(format!(
                                            "Promise rejected: {}",
                                            error
                                        )))?;
                                    }
                                    Err(tokio::sync::oneshot::error::TryRecvError::Empty) => {
                                        let pending_promise = Value::Promise {
                                            receiver,
                                            is_polled,
                                            cached_result,
                                            task_handle,
                                        };

                                        self.stack.push(pending_promise);
                                        self.ip = self.ip.saturating_sub(1);

                                        let context_id = if let Some(active_context) =
                                            self.active_execution_context
                                        {
                                            active_context
                                        } else {
                                            let new_context =
                                                self.create_execution_context_from_current();
                                            self.active_execution_context = Some(new_context);
                                            new_context
                                        };

                                        let snapshot = self.save_execution_state();
                                        self.execution_contexts.insert(context_id, snapshot);
                                        return Err(Self::suspend_error(context_id));
                                    }
                                    Err(tokio::sync::oneshot::error::TryRecvError::Closed) => {
                                        let mut polled = is_polled.lock().unwrap();
                                        let mut cached = cached_result.lock().unwrap();
                                        *cached = Some(Err("Promise never resolved".to_string()));
                                        *polled = true;
                                        self.throw_runtime_value(Value::Error(
                                            "Promise never resolved (channel closed)".to_string(),
                                        ))?;
                                    }
                                }

                                continue;
                            }

                            // Poll the promise using tokio runtime - blocks until result is ready
                            let result = {
                                let recv_guard = receiver.lock().unwrap();
                                // Clone an independent waiter; completion remains shared

                                let actual_rx = recv_guard.clone();
                                drop(recv_guard); // Release lock before blocking

                                // Debug logging
                                if std::env::var("DEBUG_ASYNC").is_ok() {
                                    eprintln!("VM Await: about to block_on receiver");
                                }

                                // Use the runtime handle to block on the receiver
                                // This works even when we're already inside a tokio runtime
                                let result = match self.runtime_handle.as_ref() {
                                    Some(handle) => handle.block_on(actual_rx),
                                    None => crate::interpreter::AsyncRuntime::runtime()
                                        .block_on(actual_rx),
                                };

                                if std::env::var("DEBUG_ASYNC").is_ok() {
                                    eprintln!(
                                        "VM Await: block_on completed with result: {:?}",
                                        match &result {
                                            Ok(Ok(_)) => "Ok(Ok(value))",
                                            Ok(Err(e)) => {
                                                eprintln!("VM Await: Promise rejected: {}", e);
                                                "Ok(Err(...))"
                                            }
                                            Err(_) => "Err (channel closed)",
                                        }
                                    );
                                }

                                result
                            };
                            let mut polled = is_polled.lock().unwrap();
                            let mut cached = cached_result.lock().unwrap();

                            match result {
                                Ok(Ok(value)) => {
                                    *cached = Some(Ok(value.clone()));
                                    *polled = true;
                                    self.stack.push(value);
                                }
                                Ok(Err(error)) => {
                                    *cached = Some(Err(error.clone()));
                                    *polled = true;
                                    self.throw_runtime_value(Value::Error(format!(
                                        "Promise rejected: {}",
                                        error
                                    )))?;
                                }
                                Err(_) => {
                                    *cached = Some(Err("Promise never resolved".to_string()));
                                    *polled = true;
                                    self.throw_runtime_value(Value::Error(
                                        "Promise never resolved (channel closed)".to_string(),
                                    ))?;
                                }
                            }
                        }
                        _ => {
                            // Not a promise - just push it back (treat as already resolved)
                            self.stack.push(promise);
                        }
                    }
                }

                OpCode::SpawnDetached => {
                    let function = self.stack.pop().ok_or("Stack underflow in SpawnDetached")?;
                    let result = crate::interpreter::tasks::submit_detached_vm(
                        function,
                        &*self.globals.lock().map_err(|_| "Spawn globals lock poisoned")?,
                        self.interpreter.capability_policy().clone(),
                        self.interpreter.output_buffer(),
                        self.interpreter.vm_jit_requested,
                    );
                    if let Err(error) = result {
                        self.throw_runtime_value(Value::Error(error))?;
                    }
                }

                OpCode::MakePromise => {
                    // Pop value from stack and wrap it in a resolved promise
                    let value = self.stack.pop().ok_or("Stack underflow in MakePromise")?;

                    // Create a tokio oneshot channel that immediately sends the value
                    let (tx, rx) = tokio::sync::oneshot::channel();
                    tx.send(Ok(value.clone())).map_err(|_| "Failed to send to promise channel")?;

                    // Create promise with the result already available
                    let promise = Value::Promise {
                        receiver: Arc::new(Mutex::new(rx.into())),
                        is_polled: Arc::new(Mutex::new(false)),
                        cached_result: Arc::new(Mutex::new(None)),
                        task_handle: None,
                    };

                    self.stack.push(promise);
                }

                OpCode::MarkAsync => {
                    // This is a no-op marker used during compilation
                    // It marks that the current context is async but doesn't generate runtime code
                }

                // Exception handling
                OpCode::BeginTry(catch_ip) => {
                    // Push exception handler onto stack
                    self.exception_handlers.push(ExceptionHandlerFrame {
                        catch_ip,
                        stack_offset: self.stack.len(),
                        frame_offset: self.call_frames.len(),
                        scope_depth: self.globals.lock().unwrap().scopes.len(),
                    });
                }

                OpCode::EndTry => {
                    // Pop exception handler (normal exit from try block)
                    if self.exception_handlers.is_empty() {
                        return Err("EndTry without matching BeginTry".to_string());
                    }
                    self.exception_handlers.pop();
                }

                OpCode::Throw => {
                    let error_value = self.stack.pop().ok_or("Stack underflow in Throw")?;
                    self.throw_runtime_value(error_value)?;
                }

                OpCode::BeginCatch(var_name) => {
                    // Pop error from stack and bind to local variable
                    let error_value = self.stack.pop().ok_or("Stack underflow in BeginCatch")?;

                    // Convert error to structured error object if needed
                    let error_obj = match error_value {
                        Value::Str(msg) => {
                            // Simple string error - wrap in error struct
                            let mut fields = HashMap::new();
                            fields.insert("message".to_string(), Value::Str(msg));
                            fields.insert("stack".to_string(), Value::Array(Arc::new(Vec::new())));
                            fields.insert("line".to_string(), Value::Int(0));
                            Value::Struct { name: "Error".to_string(), fields: fields.into() }
                        }
                        Value::Error(msg) => {
                            // Legacy Error type - wrap in struct
                            let mut fields = HashMap::new();
                            fields.insert("message".to_string(), Value::Str(Arc::new(msg)));
                            fields.insert("stack".to_string(), Value::Array(Arc::new(Vec::new())));
                            fields.insert("line".to_string(), Value::Int(0));
                            Value::Struct { name: "Error".to_string(), fields: fields.into() }
                        }
                        Value::ErrorObject { message, stack, line, cause } => {
                            // Full error object - convert to struct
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
                            Value::Struct { name: "Error".to_string(), fields: fields.into() }
                        }
                        other => {
                            // Any other value - wrap as message
                            let mut fields = HashMap::new();
                            fields.insert(
                                "message".to_string(),
                                Value::Str(Arc::new(format!("{:?}", other))),
                            );
                            fields.insert("stack".to_string(), Value::Array(Arc::new(Vec::new())));
                            fields.insert("line".to_string(), Value::Int(0));
                            Value::Struct { name: "Error".to_string(), fields: fields.into() }
                        }
                    };

                    // Bind error to variable in current frame
                    if let Some(frame) = self.call_frames.last_mut() {
                        frame.locals.insert(var_name, error_obj);
                    } else {
                        // No call frame - store in globals
                        self.globals.lock().unwrap().set(var_name, error_obj);
                    }
                }

                OpCode::EndCatch => {
                    // Nothing to do - handler already removed by Throw
                    // This opcode marks the end of the catch block for debugging/profiling
                }

                // Native function calls
                OpCode::CallNative(name, arg_count) => {
                    measurement::add(Metric::NativeCalls, 1);
                    let start = self
                        .stack
                        .len()
                        .checked_sub(arg_count)
                        .ok_or("Stack underflow in CallNative")?;
                    if Self::borrows_native_arguments(&name) {
                        self.ensure_interpreter_environment();
                        let result =
                            self.interpreter.call_native_function_impl(&name, &self.stack[start..]);
                        self.stack.truncate(start);
                        match result {
                            Value::Error(_) | Value::ErrorObject { .. } => {
                                self.throw_runtime_value(result)?
                            }
                            value => self.stack.push(value),
                        }
                        continue;
                    }
                    let args = self.stack.split_off(start);

                    let result: Result<Value, Value> = match name.as_str() {
                        "__vm_import_all" => self.vm_import_all(&args).map_err(Value::Error),
                        "__vm_import_symbol" => self.vm_import_symbol(&args).map_err(Value::Error),
                        _ => {
                            let native_result = if name == "ai_stream_chat"
                                && args.len() == 3
                                && matches!(args[2], Value::BytecodeFunction { .. })
                            {
                                let callback = args[2].clone();
                                crate::interpreter::native_functions::http::handle_ai_stream_chat_with_callback_invoker(
                                    &args,
                                    |delta, raw| {
                                        let value = self
                                            .call_function_from_jit(
                                                callback.clone(),
                                                vec![Value::Str(Arc::new(delta.to_string())), raw.clone()],
                                            )
                                            .map_err(Value::Error)?;
                                        match value {
                                            Value::Error(_) | Value::ErrorObject { .. } => Err(value),
                                            Value::Bool(false) => Ok(false),
                                            _ => Ok(true),
                                        }
                                    },
                                )
                                .unwrap_or_else(|| {
                                    Value::Error("ai_stream_chat() callback dispatch failed".to_string())
                                })
                            } else {
                                self.ensure_interpreter_environment();
                                self.interpreter.call_native_function_impl(&name, &args)
                            };
                            match native_result {
                                Value::Error(msg) => Err(Value::Error(msg)),
                                Value::ErrorObject { .. } => Err(native_result),
                                other => Ok(other),
                            }
                        }
                    };

                    match result {
                        Ok(value) => self.stack.push(value),
                        Err(error_value) => self.throw_runtime_value(error_value)?,
                    }
                }

                // Closure & upvalue operations
                OpCode::CaptureUpvalue(name) => {
                    // Find the variable in the current scope (locals or globals)
                    let value = if let Some(frame) = self.call_frames.last() {
                        frame.locals.get(&name).cloned()
                    } else {
                        None
                    }
                    .or_else(|| {
                        // Try globals
                        self.globals.lock().unwrap().get(&name)
                    })
                    .ok_or_else(|| format!("Variable '{}' not found for capture", name))?;

                    // Create a new upvalue with the captured value
                    let upvalue = Upvalue {
                        value: Arc::new(Mutex::new(value)),
                        is_closed: true, // Immediately close it (move to heap)
                    };

                    let upvalue_index = self.upvalues.len();
                    self.upvalues.push(upvalue);

                    // Push the upvalue index onto the stack (for MakeClosure to use)
                    self.stack.push(Value::Int(upvalue_index as i64));
                }

                OpCode::LoadUpvalue(index) => {
                    // Load the value from the upvalue
                    if index >= self.upvalues.len() {
                        return Err(format!("Invalid upvalue index: {}", index));
                    }

                    let upvalue = &self.upvalues[index];
                    let value = upvalue.value.lock().unwrap().clone();
                    self.stack.push(value);
                }

                OpCode::StoreUpvalue(index) => {
                    // Store the top of stack to the upvalue
                    if index >= self.upvalues.len() {
                        return Err(format!("Invalid upvalue index: {}", index));
                    }

                    let value = self.stack.pop().ok_or("Stack underflow in StoreUpvalue")?;
                    let upvalue = &self.upvalues[index];
                    *upvalue.value.lock().unwrap() = value;
                }

                OpCode::CloseUpvalues(_slot) => {
                    // In our simplified implementation, upvalues are immediately closed
                    // (moved to heap) when captured. This operation is a no-op.
                    // A more sophisticated implementation would keep upvalues on the stack
                    // until they go out of scope, then move them to the heap.
                }

                // Channel operations
                OpCode::MakeChannel | OpCode::ChannelSend | OpCode::ChannelRecv => {
                    // Channels require concurrent runtime support
                    // For now, return an error - will implement in Week 5-6
                    return Err("Channel operations not yet implemented in VM".to_string());
                }

                // Debug operations
                OpCode::DebugPrint(msg) => {
                    eprintln!("DEBUG: {}", msg);
                }

                OpCode::Nop => {
                    // Do nothing
                }

                OpCode::DebugStack => {
                    eprintln!("Stack: {:?}", self.stack);
                }
            }
        }
    }

    fn define_import_binding_in_current_scope(&mut self, name: String, value: Value) {
        if let Some(frame) = self.call_frames.last_mut() {
            frame.locals_binding_kinds.insert(name.clone(), BytecodeBindingKind::Mutable);
            frame.locals.insert(name, value);
        } else {
            self.globals.lock().unwrap().define_with_kind(name, value, BindingKind::Mutable);
        }
    }

    pub(crate) fn module_binding_name(module_name: &str) -> String {
        module_name.rsplit('.').next().unwrap_or(module_name).to_string()
    }

    fn wrap_module_export_for_method_call(value: &Value) -> Value {
        match value {
            Value::Function(params, body, captured_env) => {
                let mut method_params = Vec::with_capacity(params.len() + 1);
                method_params.push("__module_receiver".to_string());
                method_params.extend(params.iter().cloned());
                Value::Function(method_params, body.clone(), captured_env.clone())
            }
            Value::AsyncFunction(params, body, captured_env) => {
                let mut method_params = Vec::with_capacity(params.len() + 1);
                method_params.push("__module_receiver".to_string());
                method_params.extend(params.iter().cloned());
                Value::AsyncFunction(method_params, body.clone(), captured_env.clone())
            }
            Value::GeneratorDef(params, body, captured) => {
                let mut method_params = Vec::with_capacity(params.len() + 1);
                method_params.push("__module_receiver".to_string());
                method_params.extend(params.iter().cloned());
                Value::GeneratorDef(method_params, body.clone(), captured.clone())
            }
            other => other.clone(),
        }
    }

    pub(crate) fn module_namespace_value(
        module_name: &str,
        exports: &HashMap<String, Value>,
    ) -> Value {
        let mut module_fields = HashMap::with_capacity(exports.len());
        for (name, value) in exports {
            module_fields.insert(name.clone(), Self::wrap_module_export_for_method_call(value));
        }
        Value::Struct {
            name: format!("__module_namespace_{}", module_name),
            fields: module_fields.into(),
        }
    }

    fn vm_import_all(&mut self, args: &[Value]) -> Result<Value, String> {
        if args.len() != 1 {
            return Err(format!("__vm_import_all expects 1 arguments, got {}", args.len()));
        }

        let module_name = match args.first() {
            Some(Value::Str(name)) => name.as_ref().clone(),
            _ => return Err("__vm_import_all expects module name as string".to_string()),
        };

        let exports = self
            .interpreter
            .module_loader
            .get_all_exports(&module_name)
            .map_err(|err| err.message)?;

        let module_binding_name = Self::module_binding_name(&module_name);
        let module_namespace_value = if exports.contains_key(module_binding_name.as_str()) {
            None
        } else {
            Some(Self::module_namespace_value(&module_name, &exports))
        };

        for (name, value) in exports {
            self.define_import_binding_in_current_scope(name, value);
        }

        if let Some(module_value) = module_namespace_value {
            self.define_import_binding_in_current_scope(module_binding_name, module_value);
        }

        Ok(Value::Null)
    }

    fn vm_import_symbol(&mut self, args: &[Value]) -> Result<Value, String> {
        if args.len() != 2 {
            return Err(format!("__vm_import_symbol expects 2 arguments, got {}", args.len()));
        }

        let module_name = match args.first() {
            Some(Value::Str(name)) => name.as_ref().clone(),
            _ => return Err("__vm_import_symbol expects module name as string".to_string()),
        };
        let symbol_name = match args.get(1) {
            Some(Value::Str(name)) => name.as_ref().clone(),
            _ => return Err("__vm_import_symbol expects symbol name as string".to_string()),
        };

        let value = self
            .interpreter
            .module_loader
            .get_symbol(&module_name, &symbol_name)
            .map_err(|err| err.message)?;

        self.define_import_binding_in_current_scope(symbol_name, value);
        Ok(Value::Null)
    }

    /// Run the full VM instruction set without borrowing/re-entering the caller VM.
    /// Shared globals and closure cells retain lexical state; no temporary global
    /// names or trusted interpreter are introduced by the bridge.
    pub(crate) fn call_interpreter_callback(
        function: Value,
        args: Vec<Value>,
        globals: Arc<Mutex<Environment>>,
        policy: RuntimeCapabilityPolicy,
        output: Option<Arc<Mutex<Vec<u8>>>>,
        cancellation: Option<Arc<std::sync::atomic::AtomicBool>>,
        task_capture_globals: Option<crate::interpreter::TaskCaptureGlobals>,
        jit_requested: bool,
        module_loader: &mut crate::module::ModuleLoader,
    ) -> Result<Value, String> {
        let _depth = runtime_limits::CallbackBridgeGuard::enter()?;
        let mut vm = VM::with_callback_policy(jit_requested, cancellation);
        vm.interpreter.task_capture_globals = task_capture_globals;
        vm.cooperative_suspend_enabled = false;
        vm.set_capability_policy(policy);
        vm.set_callback_globals(globals);
        if let Some(output) = output {
            vm.interpreter.set_output(output);
        }
        // Transfer the caller's loader exactly as module evaluation does. This
        // preserves cache identity, search paths and in-progress import cycles
        // without holding a lock while user code runs.
        std::mem::swap(&mut vm.interpreter.module_loader, module_loader);
        let mut wrapper = BytecodeChunk::new();
        wrapper.emit(OpCode::Call(args.len()));
        wrapper.emit(OpCode::Return);
        vm.set_chunk(wrapper);
        vm.stack.extend(args);
        vm.stack.push(function);
        vm.skip_execute_reset_once = true;
        let result = vm.execute_preloaded_callback();
        // Restore even when the callback returns a language/runtime error.
        std::mem::swap(&mut vm.interpreter.module_loader, module_loader);
        result
    }

    pub(crate) fn set_task_capture_globals(
        &mut self,
        globals: Option<crate::interpreter::TaskCaptureGlobals>,
    ) {
        self.interpreter.task_capture_globals = globals;
    }

    /// Reuse one VM for a fixed synchronous callback. Invocation boundaries
    /// transfer the caller's loader and refresh lazy interpreter globals.
    pub(crate) fn reusable_sync_callback(
        function: &Value,
        globals: Arc<Mutex<Environment>>,
        policy: RuntimeCapabilityPolicy,
        output: Option<Arc<Mutex<Vec<u8>>>>,
        cancellation: Option<Arc<std::sync::atomic::AtomicBool>>,
        jit_requested: bool,
    ) -> Option<Self> {
        let Value::BytecodeFunction { chunk, .. } = function else { return None };
        if chunk.is_async || chunk.is_generator {
            return None;
        }
        let mut vm = Self::with_callback_policy(jit_requested, cancellation);
        vm.callback_needs_interpreter_state = !(chunk.lexical_self.is_none()
            && chunk.instructions.iter().all(|op| {
                matches!(
                    op,
                    OpCode::LoadConst(_)
                        | OpCode::LoadVar(_)
                        | OpCode::LoadGlobal(_)
                        | OpCode::LoadLocal(_)
                        | OpCode::LoadCapture(_)
                        | OpCode::StoreCapture(_)
                        | OpCode::DefineLocal(_)
                        | OpCode::StoreLocal(_)
                        | OpCode::Pop
                        | OpCode::Dup
                        | OpCode::Swap
                        | OpCode::Add
                        | OpCode::Sub
                        | OpCode::Mul
                        | OpCode::Div
                        | OpCode::Mod
                        | OpCode::Negate
                        | OpCode::Equal
                        | OpCode::NotEqual
                        | OpCode::LessThan
                        | OpCode::GreaterThan
                        | OpCode::LessEqual
                        | OpCode::GreaterEqual
                        | OpCode::Not
                        | OpCode::And
                        | OpCode::Or
                        | OpCode::Jump(_)
                        | OpCode::JumpIfFalse(_)
                        | OpCode::JumpIfTrue(_)
                        | OpCode::JumpBack(_)
                        | OpCode::Return
                        | OpCode::ReturnNone
                        | OpCode::IndexGet
                        | OpCode::IndexGetInPlace(_)
                        | OpCode::FieldGet(_)
                        | OpCode::FieldGetLocal(_, _)
                        | OpCode::PushScope
                        | OpCode::PopScope
                        | OpCode::ReleaseDeadLocal(_)
                        | OpCode::ReleaseRebindLocal(_, _)
                )
            }));
        vm.cooperative_suspend_enabled = false;
        vm.set_capability_policy(policy);
        vm.set_callback_globals(globals);
        if let Some(output) = output {
            vm.interpreter.set_output(output);
        }
        Some(vm)
    }

    /// The operation owns this VM and one fixed callback. Nested operations
    /// receive their own VMs; failures end this operation and drop its VM.
    pub(crate) fn call_reused_sync_callback(
        &mut self,
        function: Value,
        args: &[Value],
        module_loader: &mut crate::module::ModuleLoader,
    ) -> Result<Value, String> {
        let _depth = runtime_limits::CallbackBridgeGuard::enter()?;
        debug_assert!(self.call_frames.is_empty());
        debug_assert!(self.exception_handlers.is_empty());
        debug_assert_eq!(self.recursion_depth, 0);
        if self.callback_needs_interpreter_state {
            self.interpreter_env_pending = true;
        }
        self.ip = 0;
        self.stack.clear();
        self.upvalues.clear();
        self.function_call_stack.clear();
        // Keep one call-site identity for this operation instead of allocating
        // a fresh inline-cache entry for every comparison or replacement.
        if !matches!(self.chunk.instructions.as_slice(),
            [OpCode::Call(arity), OpCode::Return] if *arity == args.len())
        {
            let mut wrapper = BytecodeChunk::new();
            wrapper.emit(OpCode::Call(args.len()));
            wrapper.emit(OpCode::Return);
            self.set_chunk(wrapper);
        }
        self.stack.extend_from_slice(args);
        self.stack.push(function);
        self.skip_execute_reset_once = true;
        if self.callback_needs_interpreter_state {
            std::mem::swap(&mut self.interpreter.module_loader, module_loader);
        }
        let result = self.execute_preloaded_callback();
        if self.callback_needs_interpreter_state {
            std::mem::swap(&mut self.interpreter.module_loader, module_loader);
        }
        self.stack.clear();
        self.jit_obj_stack.clear();
        // A fresh bridge dropped this temporary environment after each call.
        // Do not retain artificial collection aliases across invocations.
        if self.callback_needs_interpreter_state && !self.interpreter_env_pending {
            self.interpreter.env = Environment::new();
            self.interpreter_env_pending = true;
        }
        result
    }

    pub(crate) fn execute_language_task(
        function: Value,
        args: Vec<Value>,
        environment: Environment,
        policy: RuntimeCapabilityPolicy,
        output: Option<Arc<Mutex<Vec<u8>>>>,
        cancelled: Arc<std::sync::atomic::AtomicBool>,
        jit_requested: bool,
    ) -> Result<Value, String> {
        let mut vm = VM::with_task_policy(jit_requested, Some(cancelled));
        vm.cooperative_suspend_enabled = false;
        vm.set_capability_policy(policy);
        vm.set_globals(Arc::new(Mutex::new(environment)));
        if let Some(output) = output {
            vm.interpreter.set_output(output);
        }
        vm.task_async_entry = true;
        let mut wrapper = BytecodeChunk::new();
        wrapper.emit(OpCode::Call(args.len()));
        wrapper.emit(OpCode::Return);
        vm.set_chunk(wrapper);
        vm.stack.extend(args);
        vm.stack.push(function);
        vm.skip_execute_reset_once = true;
        vm.execute_preloaded_callback()
    }

    fn call_interpreter_callable(
        &mut self,
        function: &Value,
        args: Vec<Value>,
    ) -> Result<Value, String> {
        if !matches!(function, Value::BytecodeFunction { .. }) {
            self.ensure_interpreter_environment();
        }
        // Both runtimes consume the same collection representations. Passing ownership
        // directly avoids recursively scanning or rebuilding argument graphs.
        self.interpreter.vm_globals = Some(Arc::clone(&self.globals));
        let saved_return = self.interpreter.return_value.take();
        let result = self.interpreter.call_user_function_owned(function, args);
        self.interpreter.return_value = saved_return;
        match result {
            Value::Error(message) => Err(message),
            Value::ErrorObject { message, .. } => Err(message),
            other => Ok(other),
        }
    }

    // A return can bypass EndTry. Only handlers belonging to the frame that
    // just returned (or deeper frames) are expired; the caller's handlers stay
    // available for its next error. Depth order makes the common empty case O(1).
    fn discard_returned_frame_handlers(&mut self) {
        while self
            .exception_handlers
            .last()
            .is_some_and(|handler| handler.frame_offset > self.call_frames.len())
        {
            self.exception_handlers.pop();
        }
    }

    /// Convert a constant to a runtime value
    fn constant_to_value(&self, constant: &Constant) -> Result<Value, String> {
        match constant {
            Constant::Int(n) => Ok(Value::Int(*n)),
            Constant::Float(f) => Ok(Value::Float(*f)),
            Constant::String(s) => Ok(Value::Str(Arc::new(s.clone()))),
            Constant::Bytes(bytes) => Ok(Value::bytes(bytes.clone())),
            Constant::Bool(b) => Ok(Value::Bool(*b)),
            Constant::None => Ok(Value::Null),
            Constant::Function(chunk) => Ok(Value::BytecodeFunction {
                chunk: (**chunk).clone(),
                captured: HashMap::new(),
                captured_binding_kinds: HashMap::new(),
            }),
            Constant::Pattern(_) => Err("Cannot convert pattern to value".to_string()),
            Constant::Type(_) => Err("Cannot convert type annotation to value".to_string()),
            Constant::Array(elements) => {
                let mut array = Vec::new();
                for elem in elements {
                    array.push(self.constant_to_value(elem)?);
                }
                Ok(Value::Array(Arc::new(array)))
            }
            Constant::Dict(pairs) => {
                let mut dict = DictMap::default();
                for (key_const, value_const) in pairs {
                    let key = self.constant_to_value(key_const)?;
                    let value = self.constant_to_value(value_const)?;

                    // Key must be a string
                    if let Value::Str(key_str) = key {
                        dict.insert(Arc::from(key_str.as_str()), value);
                    } else {
                        return Err("Dict constant keys must be strings".to_string());
                    }
                }
                Ok(Value::Dict(Arc::new(dict)))
            }
        }
    }

    fn take_frame_slots(&mut self, chunk: &BytecodeChunk) -> FrameSlotStorage {
        let mut storage = self.frame_slot_pool.pop().unwrap_or_default();
        debug_assert!(storage.values.is_empty());
        storage.values.resize(chunk.local_count, Value::Null);
        storage.kinds.extend_from_slice(&chunk.local_binding_kinds);
        if storage.kinds.len() < chunk.local_count {
            storage.kinds.resize(chunk.local_count, BytecodeBindingKind::Mutable);
        }
        storage.initialized.resize(chunk.local_count, false);
        storage
    }

    fn pop_call_frame(&mut self) -> Option<CallFrame> {
        let mut frame = self.call_frames.pop()?;
        // Suspended and recursive frames never enter this pool. Drop every Value
        // before retaining storage, including values holding closures/resources.
        if self.frame_slot_pool.len() < 32
            && (1..=256).contains(&frame.local_slots.capacity())
            && frame.local_slot_binding_kinds.capacity() <= 256
            && frame.local_slot_initialized.capacity() <= 256
        {
            let mut storage = FrameSlotStorage {
                values: std::mem::take(&mut frame.local_slots),
                kinds: std::mem::take(&mut frame.local_slot_binding_kinds),
                initialized: std::mem::take(&mut frame.local_slot_initialized),
            };
            storage.values.clear();
            storage.kinds.clear();
            storage.initialized.clear();
            self.frame_slot_pool.push(storage);
        }
        Some(frame)
    }

    fn legacy_receiver_args(chunk: &BytecodeChunk, args: &[Value]) -> Option<Vec<Value>> {
        (chunk.name.as_deref().is_some_and(|name| name.contains('.'))
            && !chunk.params.first().is_some_and(|name| name == "self"))
        .then(|| args.to_vec())
    }

    fn prepare_bytecode_call_args(
        &self,
        chunk: &BytecodeChunk,
        mut args: Vec<Value>,
    ) -> Result<Vec<Value>, String> {
        let param_names = &chunk.params;

        let is_method = chunk.name.as_deref().is_some_and(|name| name.contains('.'))
            && matches!(args.first(), Some(Value::Struct { .. }));
        let has_self_param = param_names.first().is_some_and(|p| p == "self");
        let expected = param_names.len() - usize::from(is_method && has_self_param);
        let received = args.len() - usize::from(is_method);
        // Successful exact-arity checks need only counts. Keep the existing error
        // contract, but do not clone the callable name or every parameter string.
        if received != expected {
            return Err(format!(
                "{} expects {} arguments, got {}",
                chunk.name.as_deref().unwrap_or("<lambda>"),
                expected,
                received
            ));
        }
        // Compatibility: legacy methods expose receiver fields as lexical names.
        if is_method && !has_self_param {
            args.remove(0);
        }

        Ok(args)
    }

    /// Call a function
    /// Set up a call frame for a bytecode function (doesn't return - Return opcode will handle that)
    fn call_bytecode_function(
        &mut self,
        function: Value,
        raw_args: Vec<Value>,
        call_args: Vec<Value>,
    ) -> Result<(), String> {
        self.enter_bytecode_frame(function, raw_args, FrameArguments::Prepared(call_args))
    }

    fn enter_bytecode_frame(
        &mut self,
        function: Value,
        raw_args: Vec<Value>,
        arguments: FrameArguments,
    ) -> Result<(), String> {
        if let Value::BytecodeFunction { chunk, captured, captured_binding_kinds } = function {
            let (call_args, start) = match arguments {
                FrameArguments::Prepared(args) => (args, self.stack.len()),
                FrameArguments::StackWindow(start) => {
                    debug_assert!(!chunk.is_generator && !chunk.is_async);
                    debug_assert_eq!(chunk.params.len(), self.stack.len() - start);
                    (Vec::new(), start)
                }
            };
            let execute_async_body = std::mem::take(&mut self.task_async_entry);
            if chunk.is_async && !execute_async_body {
                let environment = self
                    .globals
                    .lock()
                    .map_err(|_| "Task globals lock poisoned")?
                    .global_snapshot();
                let task = crate::interpreter::tasks::submit(
                    Value::BytecodeFunction { chunk, captured, captured_binding_kinds },
                    call_args,
                    environment,
                    None,
                    self.interpreter.capability_policy().clone(),
                    self.interpreter.output_buffer(),
                    self.interpreter.vm_jit_requested,
                )?;
                self.stack.push(task.completion.clone());
                return Ok(());
            }

            let max_depth = runtime_limits::DEFAULT_MAX_VM_CALL_DEPTH;
            if self.remaining_native_depth() == 0 {
                // Match popped arguments on the ordinary error path.
                self.stack.truncate(start);
                let callable = chunk.name.as_deref().unwrap_or("<anonymous>");
                return Err(format!(
                    "Maximum VM call stack depth of {} exceeded while calling {}",
                    max_depth, callable
                ));
            }

            // Create new call frame with parameters bound
            let mut locals = HashMap::new();
            let mut locals_binding_kinds = HashMap::new();

            // Self is frame-owned, never inserted into its captured cells. This
            // supports escaped recursion without a strong closure/self cycle.
            if let Some(name) = &chunk.lexical_self {
                locals.insert(
                    name.clone(),
                    Value::BytecodeFunction {
                        chunk: chunk.clone(),
                        captured: captured.clone(),
                        captured_binding_kinds: captured_binding_kinds.clone(),
                    },
                );
                locals_binding_kinds.insert(name.clone(), BytecodeBindingKind::Mutable);
            }

            // Backward-compat method support:
            // For methods compiled without explicit `self`, interpreter mode exposes
            // receiver fields as lexical names inside the method body. Mirror that
            // behavior in VM mode so legacy method code like `return x * 2` remains
            // additive and parity-safe.
            let is_legacy_method =
                chunk.name.as_deref().map(|name| name.contains('.')).unwrap_or(false)
                    && chunk.params.first().map(|p| p == "self").unwrap_or(false) == false;

            let compat_receiver_fields =
                if is_legacy_method && raw_args.len() == chunk.params.len() + 1 {
                    match raw_args.first() {
                        Some(Value::Struct { fields, .. }) => Some(fields.clone()),
                        _ => None,
                    }
                } else if is_legacy_method && raw_args.is_empty() {
                    // Some call lowerings can leave the receiver on the VM value stack
                    // instead of in explicit call arguments for field-access calls.
                    match self.stack.last() {
                        Some(Value::Struct { fields, .. }) => Some(fields.clone()),
                        _ => None,
                    }
                } else {
                    None
                };
            let param_names = &chunk.params;

            let FrameSlotStorage {
                values: mut local_slots,
                kinds: mut local_slot_binding_kinds,
                initialized: mut local_slot_initialized,
            } = self.take_frame_slots(&chunk);

            if let Some(fields) = compat_receiver_fields {
                for (field_name, field_value) in Arc::unwrap_or_clone(fields) {
                    locals.insert(field_name.clone(), field_value.clone());
                    locals_binding_kinds.insert(field_name.clone(), BytecodeBindingKind::Mutable);
                    if let Some(slot) =
                        chunk.local_names.iter().position(|name| name == &field_name)
                    {
                        if slot < local_slots.len() {
                            local_slots[slot] = field_value.clone();
                            local_slot_binding_kinds[slot] = BytecodeBindingKind::Mutable;
                            local_slot_initialized[slot] = true;
                        }
                    }
                }
            }

            // Both sources move their values. Only one iterator can be nonempty.
            let args = call_args.into_iter().chain(self.stack.drain(start..));
            for ((param_name, arg_value), (slot, named)) in
                param_names.iter().zip(args).zip(chunk.parameter_bindings())
            {
                if let Some(slot) = *slot {
                    local_slots[slot] = arg_value;
                    local_slot_binding_kinds[slot] = BytecodeBindingKind::Mutable;
                    local_slot_initialized[slot] = true;
                    // Hand-built/legacy chunks may still address a parameter by name.
                    if *named {
                        locals.insert(param_name.clone(), local_slots[slot].clone());
                        locals_binding_kinds
                            .insert(param_name.clone(), BytecodeBindingKind::Mutable);
                    }
                } else {
                    locals.insert(param_name.clone(), arg_value);
                    locals_binding_kinds.insert(param_name.clone(), BytecodeBindingKind::Mutable);
                }
            }

            if std::env::var("DEBUG_VM").is_ok() {
                eprintln!(
                    "CallFrame has {} captured variables: {:?}",
                    captured.len(),
                    captured.keys().collect::<Vec<_>>()
                );
            }

            let frame = CallFrame {
                return_ip: if chunk.is_generator { 0 } else { self.ip },
                stack_offset: if chunk.is_generator { 0 } else { self.stack.len() },
                locals,
                locals_binding_kinds,
                local_slots,
                local_slot_binding_kinds,
                local_slot_initialized,
                captured,
                captured_binding_kinds,
                packed: Default::default(),
                captured_slots: Vec::new(),
                prev_chunk: if chunk.is_generator {
                    None
                } else {
                    // Keep the shared caller code until return/unwind. Installing
                    // the callee below releases our current reference; creating
                    // an empty placeholder here would allocate on every call.
                    Some(self.chunk.clone())
                },
            };

            if chunk.is_generator {
                measurement::add(Metric::Generators, 1);
                measurement::add(
                    Metric::GeneratorShallowBytes,
                    std::mem::size_of::<GeneratorState>() as u64,
                );
                let state = GeneratorState {
                    continuation: Some(GeneratorContinuation {
                        ip: 0,
                        stack: Vec::new(),
                        frames: vec![frame],
                        chunk,
                        upvalues: Vec::new(),
                        handlers: Vec::new(),
                        function_stack: Vec::new(),
                        scopes: Environment::empty_scopes(),
                    }),
                    ip: 0,
                    is_exhausted: false,
                    running: false,
                    failure: None,
                    policy: self.interpreter.capability_policy().clone(),
                    globals: Arc::downgrade(&self.globals),
                };
                self.stack.push(Value::BytecodeGenerator { state: Arc::new(Mutex::new(state)) });
                return Ok(());
            }

            self.call_frames.push(frame);

            // Track recursion depth for optimization and profiling
            self.recursion_depth += 1;
            if self.recursion_depth > self.max_recursion_depth {
                self.max_recursion_depth = self.recursion_depth;
            }

            // Track function call for error reporting
            let func_name = chunk.name.as_deref().unwrap_or("<anonymous>").to_string();
            self.function_call_stack.push(func_name);

            // Switch to function's chunk and reset IP
            self.set_chunk(chunk);
            self.ip = 0;

            Ok(())
        } else {
            Err("Expected BytecodeFunction".to_string())
        }
    }

    fn match_http_route_pattern(pattern: &str, path: &str) -> Option<HashMap<String, String>> {
        let pattern_parts: Vec<&str> = pattern.split('/').collect();
        let path_parts: Vec<&str> = path.split('/').collect();

        if pattern_parts.len() != path_parts.len() {
            return None;
        }

        let mut params = HashMap::new();
        for (pattern_part, path_part) in pattern_parts.iter().zip(path_parts.iter()) {
            if let Some(param_name) = pattern_part.strip_prefix(':') {
                params.insert(param_name.to_string(), path_part.to_string());
            } else if *pattern_part != *path_part {
                return None;
            }
        }

        Some(params)
    }

    fn http_value_to_constant(value: &Value) -> Result<Constant, String> {
        match value {
            Value::Null => Ok(Constant::None),
            Value::Int(n) => Ok(Constant::Int(*n)),
            Value::Float(f) => Ok(Constant::Float(*f)),
            Value::Str(s) => Ok(Constant::String(s.as_ref().clone())),
            Value::Bytes(bytes) => Ok(Constant::Bytes(bytes.to_vec())),
            Value::Bool(b) => Ok(Constant::Bool(*b)),
            Value::Array(items) => {
                let mut constants = Vec::with_capacity(items.len());
                for item in items.iter() {
                    constants.push(Self::http_value_to_constant(item)?);
                }
                Ok(Constant::Array(constants))
            }
            Value::Dict(dict) => {
                let mut pairs = Vec::with_capacity(dict.len());
                for (key, value) in dict.iter() {
                    pairs.push((
                        Constant::String(key.as_ref().to_string()),
                        Self::http_value_to_constant(value)?,
                    ));
                }
                Ok(Constant::Dict(pairs))
            }
            Value::FixedDict { keys, values } => {
                let mut pairs = Vec::with_capacity(keys.len());
                for (key, value) in keys.iter().zip(values.iter()) {
                    pairs.push((
                        Constant::String(key.as_ref().to_string()),
                        Self::http_value_to_constant(value)?,
                    ));
                }
                Ok(Constant::Dict(pairs))
            }
            _ => Err(format!(
                "Unsupported request value type for HTTP handler invocation: {:?}",
                value
            )),
        }
    }

    fn call_http_handler_vm(&mut self, handler: Value, req_obj: Value) -> Result<Value, String> {
        match handler {
            Value::BytecodeFunction { .. } | Value::NativeFunction(_) => {
                let handler_name = format!(
                    "__http_handler_tmp_{}",
                    HTTP_HANDLER_SEQUENCE.fetch_add(1, Ordering::Relaxed)
                );

                {
                    let mut globals = self.globals.lock().unwrap();
                    globals.set(handler_name.clone(), handler);
                }

                let req_constant = Self::http_value_to_constant(&req_obj)?;

                let mut wrapper_chunk = BytecodeChunk::new();
                wrapper_chunk.name = Some("__http_handler_wrapper".to_string());
                let request_constant_idx = wrapper_chunk.add_constant(req_constant);

                wrapper_chunk.emit(OpCode::LoadConst(request_constant_idx));
                wrapper_chunk.emit(OpCode::LoadGlobal(handler_name.clone()));
                wrapper_chunk.emit(OpCode::Call(1));
                wrapper_chunk.emit(OpCode::Return);

                let mut temp_vm = VM::new();
                temp_vm.jit_enabled = false;
                temp_vm.set_capability_policy(self.interpreter.capability_policy().clone());
                temp_vm.set_globals(Arc::clone(&self.globals));
                let result = temp_vm.execute(wrapper_chunk);

                {
                    let mut globals = self.globals.lock().unwrap();
                    globals.set(handler_name, Value::Null);
                }

                result
            }
            Value::Function(..) => self.call_interpreter_callable(&handler, vec![req_obj]),
            _ => Err(Self::non_callable_error_message(
                "route handlers must evaluate to a callable function",
            )),
        }
    }

    #[cfg(kujo_data)]
    #[allow(unused_variables)]
    fn start_http_server_vm(
        &mut self,
        host: String,
        port: u16,
        routes: Vec<(String, String, Value)>,
        upload_routes: Vec<crate::interpreter::HttpUploadRoute>,
    ) -> Result<Value, String> {
        Err("HTTP serving is unavailable in kujo-data".into())
    }

    #[cfg(not(kujo_data))]
    fn start_http_server_vm(
        &mut self,
        host: String,
        port: u16,
        routes: Vec<(String, String, Value)>,
        upload_routes: Vec<crate::interpreter::HttpUploadRoute>,
    ) -> Result<Value, String> {
        use tiny_http::{Response, Server};
        if let Err(error) = self
            .interpreter
            .require_capability(NativeCapability::NetworkServer, "http_server.listen")
        {
            if let Value::Error(message) = error {
                return Err(message);
            }
            return Err("Capability denied: network-server required for http_server.listen; rerun with --allow-net-server".to_string());
        }
        if !upload_routes.is_empty() {
            for capability in
                [NativeCapability::FilesystemWrite, NativeCapability::FilesystemDelete]
            {
                if let Err(error) =
                    self.interpreter.require_capability(capability, "http_server.route_upload")
                {
                    if let Value::Error(message) = error {
                        return Err(message);
                    }
                    return Err(format!(
                        "Capability denied: {} required for http_server.route_upload",
                        capability.as_str()
                    ));
                }
            }
        }

        println!("Starting HTTP server on {}:{}...", host, port);
        let server = Server::http_with_read_timeout(
            format!("{}:{}", host, port),
            http_request_utils::routed_http_read_timeout(),
        )
        .map_err(|e| format!("Failed to start server: {}", e))?;

        println!("Server listening on http://{}:{}", host, port);
        println!("Press Ctrl+C to stop");

        let maximum_in_flight = http_request_utils::routed_http_max_in_flight();
        let in_flight = Arc::new(AtomicUsize::new(0));
        http_request_utils::install_routed_http_shutdown_handler();

        loop {
            if http_request_utils::routed_http_shutdown_requested() {
                break;
            }
            let mut request =
                match server.recv_timeout(http_request_utils::routed_http_accept_poll_interval()) {
                    Ok(Some(request)) => request,
                    Ok(None) => continue,
                    Err(error) => return Err(format!("HTTP server receive failed: {error}")),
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
                        if let Some(params) = Self::match_http_route_pattern(&route.path, &url_path)
                        {
                            matched_upload = Some((route.clone(), params));
                            break;
                        }
                    }
                }
            }

            if let Some((upload_route, path_params)) = matched_upload {
                let declared_body_length = request.body_length();
                let mut req_fields = Interpreter::routed_upload_request_fields(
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
                let authorization = self.call_http_handler_vm(
                    upload_route.authorize.clone(),
                    Value::Dict(Arc::new(req_fields.clone())),
                );
                match authorization {
                    Ok(Value::Bool(true)) => {}
                    Ok(Value::Bool(false)) => {
                        let _ = request
                            .respond(Response::from_string("Forbidden").with_status_code(403));
                        continue;
                    }
                    Ok(Value::HttpResponse { status, body, headers }) => {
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
                let result = self
                    .call_http_handler_vm(upload_route.handler, Value::Dict(Arc::new(req_fields)));
                if http_request_utils::cleanup_routed_http_upload(&spool.path).is_err() {
                    let _ = request.respond(
                        Response::from_string("Internal Server Error").with_status_code(500),
                    );
                    continue;
                }
                match result {
                    Ok(Value::HttpResponse { status, body, headers }) => {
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
                    Ok(Value::HttpStreamingResponse { status, headers, stream, callback }) => {
                        self.respond_incremental_http_vm(
                            request, status, headers, stream, callback,
                        );
                    }
                    _ => {
                        let _ = request.respond(
                            Response::from_string("Internal Server Error").with_status_code(500),
                        );
                    }
                }
                continue;
            }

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

            let mut matched_handler: Option<(Value, HashMap<String, String>)> = None;

            for (route_method, route_path, handler) in &routes {
                if method == *route_method && url_path == *route_path {
                    matched_handler = Some((handler.clone(), HashMap::new()));
                    break;
                }
            }

            if matched_handler.is_none() {
                for (route_method, route_path, handler) in &routes {
                    if method != *route_method {
                        continue;
                    }
                    if route_path.contains(':') {
                        if let Some(path_params) =
                            Self::match_http_route_pattern(route_path, &url_path)
                        {
                            matched_handler = Some((handler.clone(), path_params));
                            break;
                        }
                    }
                }
            }

            let response = if let Some((handler, path_params)) = matched_handler {
                let mut params_dict = DictMap::default();
                for (key, value) in &path_params {
                    params_dict
                        .insert(Arc::from(key.as_str()), Value::Str(Arc::new(value.clone())));
                }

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
                let globals = Arc::clone(&self.globals);
                let capability_policy = self.interpreter.capability_policy().clone();
                let req_obj = Value::Dict(Arc::new(req_fields));
                std::thread::spawn(move || {
                    let _permit = permit;
                    let mut worker = VM::new();
                    worker.jit_enabled = false;
                    worker.set_capability_policy(capability_policy);
                    worker.set_globals(globals);
                    match worker.call_http_handler_vm(handler, req_obj) {
                        Ok(Value::HttpResponse { status, body, headers }) => {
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
                        Ok(Value::HttpStreamingResponse { status, headers, stream, callback }) => {
                            worker.respond_incremental_http_vm(
                                request, status, headers, stream, callback,
                            )
                        }
                        Ok(_) => {
                            let _ = request.respond(
                                Response::from_string(
                                    "Internal Server Error: route handler must return an HTTP response",
                                )
                                .with_status_code(500),
                            );
                        }
                        Err(error) => {
                            let _ =
                                request.respond(Response::from_string(error).with_status_code(500));
                        }
                    }
                });
                continue;
            } else {
                Response::from_string("Not Found").with_status_code(404)
            };

            let _ = request.respond(response);
        }

        if !http_request_utils::wait_for_routed_http_handlers(in_flight.as_ref()) {
            return Err("HTTP server shutdown grace period expired".to_string());
        }

        Ok(Value::Int(0))
    }

    fn respond_incremental_http_vm(
        &mut self,
        request: tiny_http::Request,
        status: u16,
        headers: HashMap<String, String>,
        stream: crate::interpreter::SharedHttpResponseStream,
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
                Interpreter::http_stream_event_type(&event),
                Some("complete" | "error" | "cancelled")
            );
            if let Some(callback) = callback.as_deref() {
                let callback_result = match callback {
                    Value::BytecodeFunction { .. } => self
                        .call_function_from_jit(callback.clone(), vec![event])
                        .unwrap_or_else(Value::Error),
                    _ => {
                        self.ensure_interpreter_environment();
                        self.interpreter.call_user_function(callback, &[event])
                    }
                };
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

    /// Call a native function (returns synchronously)
    fn call_native_function_vm(
        &mut self,
        function: Value,
        mut args: Vec<Value>,
    ) -> Result<Value, String> {
        let result = self.call_native_function_vm_borrowed(function, &mut args);
        #[cfg(feature = "runtime-jit")]
        Self::recycle_native_arguments(&mut self.native_argument_pool, args);
        result
    }

    // Keep the argument buffer owned by the caller across early returns and
    // nested callbacks. Only empty buffers enter the pool after dispatch ends.
    fn call_native_function_vm_borrowed(
        &mut self,
        function: Value,
        args: &mut Vec<Value>,
    ) -> Result<Value, String> {
        if let Value::NativeFunction(name) = function {
            if name == "ai_stream_chat"
                && args.len() == 3
                && matches!(args[2], Value::BytecodeFunction { .. })
            {
                let callback = args[2].clone();
                let result =
                    crate::interpreter::native_functions::http::handle_ai_stream_chat_with_callback_invoker(
                        args,
                        |delta, raw| {
                            let value = self
                                .call_function_from_jit(
                                    callback.clone(),
                                    vec![Value::Str(Arc::new(delta.to_string())), raw.clone()],
                                )
                                .map_err(Value::Error)?;
                            match value {
                                Value::Error(_) | Value::ErrorObject { .. } => Err(value),
                                Value::Bool(false) => Ok(false),
                                _ => Ok(true),
                            }
                        },
                    )
                    .unwrap_or_else(|| {
                        Value::Error("ai_stream_chat() callback dispatch failed".to_string())
                    });
                return match result {
                    Value::Error(message) => Err(message),
                    Value::ErrorObject { message, .. } => Err(message),
                    other => Ok(other),
                };
            }

            if name == "__vm_for_iterable"
                && args.len() == 1
                && matches!(args[0], Value::BytecodeGenerator { .. })
            {
                return Ok(args.remove(0));
            }

            // Handle channel method calls
            if name.starts_with("__channel_method_") {
                let method_name = name.strip_prefix("__channel_method_").unwrap();
                // Method-call lowering supplies a duplicate receiver after the
                // user arguments, matching the image/server marker paths.
                if matches!(args.last(), Some(Value::Channel(_))) {
                    args.pop();
                }
                // The channel object was pushed onto the stack before the function marker
                // So it's at the bottom of our "args" - but actually, it's still on the stack
                // because FieldGet pushed it back. We need to pop it from the stack!
                let channel = self.stack.pop().ok_or("Stack underflow getting channel")?;

                if let Value::Channel(chan) = channel {
                    return match method_name {
                        "send" => {
                            if args.len() != 1 {
                                return Err(format!(
                                    "Channel.send expects 1 arguments, got {}",
                                    args.len()
                                ));
                            }
                            let value = args.remove(0);
                            let sender = chan
                                .lock()
                                .map_err(|_| "channel.send: shared state lock poisoned")?
                                .0
                                .clone();
                            match sender.send(value) {
                                Ok(_) => Ok(Value::Bool(true)),
                                Err(_) => Err("Failed to send to channel".to_string()),
                            }
                        }
                        "receive" => {
                            if !args.is_empty() {
                                return Err(format!(
                                    "Channel.receive expects 0 arguments, got {}",
                                    args.len()
                                ));
                            }
                            loop {
                                if self.interpreter.task_is_cancelled() {
                                    break Err("Task was cancelled".to_owned());
                                }
                                let received = {
                                    let guard = chan.lock().map_err(|_| {
                                        "channel.receive: shared state lock poisoned"
                                    })?;
                                    guard.1.try_recv()
                                };
                                match received {
                                    Ok(value) => break Ok(value),
                                    Err(std::sync::mpsc::TryRecvError::Empty) => {
                                        std::thread::sleep(std::time::Duration::from_millis(1));
                                    }
                                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                                        break Err("Channel disconnected".to_owned());
                                    }
                                }
                            }
                        }
                        _ => Err(format!("Channel has no method '{}'", method_name)),
                    };
                } else {
                    return Err("Expected Channel for channel method call".to_string());
                }
            }

            // Handle image method calls.
            if name.starts_with("__image_method_") {
                let method_name = name.strip_prefix("__image_method_").unwrap();

                if method_name == "save" {
                    if let Err(error) = self
                        .interpreter
                        .require_capability(NativeCapability::FilesystemWrite, "save")
                    {
                        if let Value::Error(message) = error {
                            return Err(message);
                        }
                        return Err("Capability denied: filesystem-write required for save; rerun with --allow-fs-write".to_string());
                    }
                }

                // Remove the duplicate receiver argument emitted by MethodCall compilation.
                if !args.is_empty() {
                    args.pop();
                }

                // Retrieve receiver value left on the VM stack.
                let image = self.stack.pop().ok_or("Stack underflow getting image")?;

                match Interpreter::call_image_method_impl(&image, method_name, args) {
                    Some(Value::Error(msg)) => return Err(msg),
                    Some(other) => return Ok(other),
                    None => return Err("Expected Image for image method call".to_string()),
                }
            }

            // Handle HttpServer method calls.
            if name.starts_with("__http_server_method_") {
                let method_name = name.strip_prefix("__http_server_method_").unwrap();

                // Remove duplicate receiver argument emitted by MethodCall compilation.
                if !args.is_empty() {
                    args.pop();
                }

                let server = self.stack.pop().ok_or("Stack underflow getting HTTP server")?;

                if let Value::HttpServer { host, port, routes, upload_routes } = server {
                    return match method_name {
                        "route" => {
                            if args.len() != 3 {
                                Err("route() requires (method, path, handler_function)".to_string())
                            } else {
                                match (&args[0], &args[1], &args[2]) {
                                    (
                                        Value::Str(method),
                                        Value::Str(path),
                                        Value::BytecodeFunction { .. } | Value::NativeFunction(_),
                                    ) => {
                                        let mut new_routes = routes.clone();
                                        new_routes.push((
                                            method.as_ref().clone(),
                                            path.as_ref().clone(),
                                            args[2].clone(),
                                        ));
                                        Ok(Value::HttpServer {
                                            host,
                                            port,
                                            routes: new_routes,
                                            upload_routes,
                                        })
                                    }
                                    _ => Err("route() requires (method, path, handler_function)"
                                        .to_string()),
                                }
                            }
                        }
                        "route_upload" => {
                            if args.len() != 6 {
                                Err("route_upload() requires (method, path, spool_directory, max_body_bytes, authorize_function, handler_function)".to_string())
                            } else {
                                match (&args[0], &args[1], &args[2], &args[3], &args[4], &args[5]) {
                                    (
                                        Value::Str(method),
                                        Value::Str(path),
                                        Value::Str(directory),
                                        Value::Int(maximum),
                                        authorize @ (Value::BytecodeFunction { .. } | Value::NativeFunction(_)),
                                        handler @ (Value::BytecodeFunction { .. } | Value::NativeFunction(_)),
                                    ) if *maximum > 0
                                        && (*maximum as u64)
                                            <= http_request_utils::MAX_ROUTED_HTTP_UPLOAD_BYTES =>
                                    {
                                        let mut next = upload_routes;
                                        next.push(crate::interpreter::HttpUploadRoute {
                                            method: method.as_ref().clone(),
                                            path: path.as_ref().clone(),
                                            spool_directory: directory.as_ref().clone(),
                                            max_body_bytes: *maximum as u64,
                                            authorize: authorize.clone(),
                                            handler: handler.clone(),
                                        });
                                        Ok(Value::HttpServer {
                                            host,
                                            port,
                                            routes,
                                            upload_routes: next,
                                        })
                                    }
                                    _ => Err("route_upload() requires valid strings, bounded max_body_bytes, and callable authorize/handler functions".to_string()),
                                }
                            }
                        }
                        "listen" | "start" => {
                            if !args.is_empty() {
                                Err(format!(
                                    "HttpServer.{} expects 0 arguments, got {}",
                                    method_name,
                                    args.len()
                                ))
                            } else {
                                if let Err(error) = self.interpreter.require_capability(
                                    NativeCapability::NetworkServer,
                                    "http_server.listen",
                                ) {
                                    if let Value::Error(message) = error {
                                        return Err(message);
                                    }
                                    return Err("Capability denied: network-server required for http_server.listen; rerun with --allow-net-server".to_string());
                                }
                                self.start_http_server_vm(host, port, routes, upload_routes)
                            }
                        }
                        _ => Err(format!("HttpServer has no method '{}'", method_name)),
                    };
                } else {
                    return Err("Expected HttpServer for HTTP server method call".to_string());
                }
            }

            // Handle ArgParser method calls.
            if name.starts_with("__arg_parser_method_") {
                let method_name = name.strip_prefix("__arg_parser_method_").unwrap();

                // Remove duplicate receiver argument emitted by MethodCall compilation.
                if !args.is_empty() {
                    args.pop();
                }

                let parser = self.stack.pop().ok_or("Stack underflow getting ArgParser")?;

                if let Value::Struct { name, mut fields } = parser {
                    if name != "ArgParser" {
                        return Err("Expected ArgParser for arg_parser method call".to_string());
                    }

                    return match method_name {
                        "add_argument" => {
                            if args.is_empty() {
                                return Err("add_argument requires at least a long argument name"
                                    .to_string());
                            }

                            let mut long_name = String::new();
                            let mut short_name: Option<String> = None;
                            let mut arg_type = String::from("string");
                            let mut required = false;
                            let mut help = String::new();
                            let mut default: Option<String> = None;

                            if let Some(Value::Str(s)) = args.first() {
                                long_name = s.as_ref().clone();
                            }

                            let mut index = 1;
                            if let Some(Value::Str(s)) = args.get(1) {
                                let short_candidate = s.as_ref();
                                if short_candidate.starts_with('-')
                                    && short_candidate != "short"
                                    && short_candidate != "type"
                                    && short_candidate != "required"
                                    && short_candidate != "help"
                                    && short_candidate != "default"
                                {
                                    short_name = Some(short_candidate.to_string());
                                    index = 2;
                                }
                            }

                            while index + 1 < args.len() {
                                if let Value::Str(key) = &args[index] {
                                    let value = &args[index + 1];
                                    match key.as_ref().as_str() {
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
                                                required = *b;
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
                                }
                                index += 2;
                            }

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

                            if let Some(Value::Array(arg_list)) = fields.get("_args").cloned() {
                                let mut arg_list_vec =
                                    Arc::try_unwrap(arg_list).unwrap_or_else(|arc| (*arc).clone());
                                arg_list_vec.push(Value::Dict(Arc::new(arg_def)));
                                Arc::make_mut(&mut fields).insert(
                                    "_args".to_string(),
                                    Value::Array(Arc::new(arg_list_vec)),
                                );
                            }

                            Ok(Value::Struct { name, fields })
                        }
                        "parse" => {
                            let mut arg_defs: Vec<crate::builtins::ArgumentDef> = Vec::new();

                            if let Some(Value::Array(arg_list)) = fields.get("_args") {
                                for arg_val in arg_list.iter() {
                                    if let Value::Dict(arg_dict) = arg_val {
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

                                        arg_defs.push(crate::builtins::ArgumentDef {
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

                            let cli_args = crate::builtins::get_args();
                            match crate::builtins::parse_arguments(&arg_defs, &cli_args) {
                                Ok(parsed) => Ok(Value::Dict(Arc::new(parsed))),
                                Err(msg) => Err(msg),
                            }
                        }
                        "help" => {
                            let mut arg_defs: Vec<crate::builtins::ArgumentDef> = Vec::new();

                            if let Some(Value::Array(arg_list)) = fields.get("_args") {
                                for arg_val in arg_list.iter() {
                                    if let Value::Dict(arg_dict) = arg_val {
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

                                        arg_defs.push(crate::builtins::ArgumentDef {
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

                            let help_text =
                                crate::builtins::generate_help(&arg_defs, &app_name, &description);
                            Ok(Value::Str(Arc::new(help_text)))
                        }
                        _ => Err(format!("ArgParser has no method '{}'", method_name)),
                    };
                } else {
                    return Err("Expected ArgParser for arg_parser method call".to_string());
                }
            }

            if name == "dict" {
                if !args.is_empty() {
                    return Err("dict() expects 0 arguments".to_string());
                }
                return Ok(Value::Dict(Arc::new(DictMap::default())));
            }

            if let Some(result) = self.call_vm_higher_order(&name, args) {
                return result;
            }

            // Use the interpreter's native function implementation
            // This gives us access to ALL 100+ built-in functions automatically
            // while preserving globals declared or imported after VM startup.
            // Higher-order native functions execute bytecode callbacks in fresh
            // VMs, so a stale interpreter snapshot would silently hide those
            // dependencies from the callback.
            // Argument-only builtins do not consult the interpreter environment.
            // Refreshing it here clones every global bytecode function for each
            // arithmetic/string/collection operation. Keep the conservative
            // refresh for callbacks, host APIs, and unknown future builtins.
            if !matches!(
                name.as_str(),
                "wrapping_add"
                    | "wrapping_sub"
                    | "wrapping_mul"
                    | "abs"
                    | "sqrt"
                    | "floor"
                    | "ceil"
                    | "round"
                    | "sin"
                    | "cos"
                    | "tan"
                    | "log"
                    | "exp"
                    | "pow"
                    | "min"
                    | "max"
                    | "bit_and"
                    | "bit_or"
                    | "bit_xor"
                    | "bit_not"
                    | "bit_shl"
                    | "bit_shr"
                    | "len"
                    | "push"
                    | "append"
                    | "pop"
                    | "slice"
                    | "concat"
                    | "contains"
                    | "has_key"
                    | "get"
                    | "get_default"
                    | "keys"
                    | "values"
                    | "remove"
                    | "remove_at"
                    | "insert"
                    | "clear"
                    | "sort"
                    | "reverse"
                    | "range"
                    | "Queue"
                    | "queue_enqueue"
                    | "queue_dequeue"
                    | "queue_size"
                    | "queue_peek"
                    | "queue_is_empty"
                    | "queue_to_array"
                    | "Stack"
                    | "stack_push"
                    | "stack_pop"
                    | "stack_size"
                    | "stack_peek"
                    | "stack_is_empty"
                    | "stack_to_array"
                    | "to_int"
                    | "to_float"
                    | "to_string"
                    | "str"
                    | "type"
                    | "bytes"
                    | "utf8_encode"
                    | "utf8_decode"
                    | "byte_length"
                    | "substring"
                    | "substr"
                    | "split"
                    | "join"
                    | "trim"
                    | "repeat"
                    | "starts_with"
                    | "ends_with"
                    | "format_fixed"
                    | "encode_base64"
                    | "decode_base64"
                    | "parse_json"
                    | "to_json"
                    | "regex_count"
                    | "parse_csv_rows"
                    | "__vm_for_iterable"
            ) {
                self.interpreter.set_env(Arc::clone(&self.globals));
                self.interpreter_env_pending = false;
            }
            let result = self.interpreter.call_native_function_impl(&name, args);

            // Check if the result is an error
            match result {
                Value::Error(msg) => Err(msg),
                Value::ErrorObject { message, .. } => Err(message),
                other => Ok(other),
            }
        } else {
            Err("Expected NativeFunction".to_string())
        }
    }

    // A one-shot CLI script may consume a fresh, unobserved binding directly.
    // Match the entire remaining program. Embedders, shared globals, shadowed
    // calls and scripts with any later use retain the regular decoded array.
    fn try_terminal_projection(&self, args: &mut [Value]) -> Option<(Value, usize)> {
        use OpCode::*;
        let [Value::Str(text)] = args else { return None };
        if !self.disposable_cli
            || self.jit_enabled
            || !self.call_frames.is_empty()
            || !self.exception_handlers.is_empty()
            || !self.execution_contexts.is_empty()
            || self.active_execution_context.is_some()
            || !self.stack.is_empty()
            || text.len() > runtime_limits::MAX_FILE_IO_BYTES
            || text.len() < 1024
            || measurement::is_enabled()
            || std::env::var_os("DEBUG_VM").is_some()
            || !self.private_globals()
        {
            return None;
        }
        let tail = self.chunk.instructions.get(self.ip..)?;
        let [StoreGlobal(dest) | DefineGlobal(dest, _), Pop, LoadGlobal(input), rest @ ..] = tail
        else {
            return None;
        };
        if dest != input || Interpreter::is_builtin_name(dest) {
            return None;
        }
        let (callback, op, encoder, print) = match rest {
            [LoadGlobal(f), LoadGlobal(op), Call(2), LoadGlobal(enc), Call(1), LoadGlobal(print), Call(1), Pop, ReturnNone]
                if op == "map" && f != dest =>
            {
                (Some(f), op, enc, print)
            }
            [LoadGlobal(op), Call(1), LoadGlobal(enc), Call(1), LoadGlobal(print), Call(1), Pop, ReturnNone]
                if op == "sort" =>
            {
                (None, op, enc, print)
            }
            _ => return None,
        };
        if encoder != "to_json" || print != "print" {
            return None;
        }
        let env = self.globals.try_lock().ok()?;
        if env.scopes.len() != 1
            || env.has_live_capture()
            || env.contains_binding(dest)
            || [op, encoder, print]
                .iter()
                .any(|n| env.contains_binding(n) || !Interpreter::is_builtin_name(n))
            || ["parse_json", op.as_str(), "to_json"]
                .iter()
                .any(|n| !Interpreter::native_function_capabilities(n).is_empty())
        {
            return None;
        }
        let f = match callback {
            Some(n) => Some(env.get(n)?),
            None => None,
        };
        drop(env);
        let encoded = match f {
            None => integer_sort::encode_argument(text)?,
            Some(f @ Value::BytecodeFunction { .. }) => {
                string_map::encode_strings(self, &f, text, dest)?
            }
            Some(f) => {
                crate::interpreter::record_map::stream::project(&self.interpreter, &f, text)?
            }
        };
        Some((Value::str(encoded), tail.len() - 4))
    }

    // Only this VM and its interpreter may have access to these globals.
    fn private_globals(&self) -> bool {
        self.interpreter.vm_globals.as_ref().is_some_and(|g| Arc::ptr_eq(g, &self.globals))
            && Arc::strong_count(&self.globals) == 2
            && Arc::weak_count(&self.globals) == 0
    }

    // At script scope a pure map consumed immediately by the standard JSON
    // encoder can avoid keeping an entire second object graph alive. Commit
    // only after every row and the final global lookup have been checked.
    fn try_map_json(&mut self, args: &[Value]) -> Option<Value> {
        let [Value::Array(rows), func] = args else { return None };
        let [OpCode::LoadVar(name) | OpCode::LoadGlobal(name), OpCode::Call(1), ..] =
            self.chunk.instructions.get(self.ip..)?
        else {
            return None;
        };
        if name != "to_json"
            || !self.call_frames.is_empty()
            || rows.len() < 32
            || self.interpreter.task_cancellation.is_some()
            || measurement::is_enabled()
            || std::env::var_os("DEBUG_VM").is_some()
            || !Interpreter::native_function_capabilities("map").is_empty()
            || !Interpreter::native_function_capabilities("to_json").is_empty()
            || !Interpreter::is_builtin_name("to_json")
        {
            return None;
        }
        let visible = || {
            let env = self.globals.try_lock().ok()?;
            (!env.has_live_capture() && !env.contains_binding("to_json")).then_some(())
        };
        visible()?;
        let encoded = match func {
            Value::BytecodeFunction { .. } => string_map::encode(self, func, rows)?,
            Value::Function(..) => {
                // Use the same read-only proof as ordinary map. A call that
                // would enter user code leaves the entire operation to the VM.
                let mut buf = String::from("[");
                for chunk in rows.chunks(256) {
                    let mut mapped = Vec::with_capacity(chunk.len());
                    crate::interpreter::record_map::prefix(
                        &self.interpreter,
                        func,
                        chunk,
                        &mut mapped,
                    );
                    if mapped.len() != chunk.len() {
                        return None;
                    }
                    let part = crate::builtins::to_json(&Value::array(mapped)).ok()?;
                    if buf.len() > 1 {
                        buf.push(',');
                    }
                    buf.push_str(part.strip_prefix('[')?.strip_suffix(']')?);
                }
                buf.push(']');
                buf
            }
            _ => return None,
        };
        visible()?;
        self.ip += 2;
        Some(Value::str(encoded))
    }

    /// Handle higher-order array functions that receive bytecode closures
    fn call_vm_higher_order(
        &mut self,
        name: &str,
        args: &[Value],
    ) -> Option<Result<Value, String>> {
        let expected = match name {
            "map" | "filter" | "find" | "any" | "all" => 2,
            "reduce" => 3,
            _ => return None,
        };
        if args.len() != expected {
            // Use the shared native arity diagnostic.
            return None;
        }
        match name {
            "map" => {
                let (array, func) = match (args.first(), args.get(1)) {
                    (Some(Value::Array(arr)), Some(func @ Value::BytecodeFunction { .. })) => {
                        (arr.clone(), func.clone())
                    }
                    _ => return None,
                };

                let mut result = Vec::with_capacity(array.len());
                // One fixed function per operation. Only full-VM fallback uses
                // the bridge. Native promotion and scalar dispatch stay intact.
                let mut bridge = crate::interpreter::native_functions::Callback::new(&func);
                string_map::prefix(self, &func, &array, &mut result);
                for element in &array[result.len()..] {
                    let func_result = match self.dispatch_callback(
                        func.clone(),
                        vec![element.clone()],
                        Some(&mut bridge),
                    ) {
                        Ok(value) => value,
                        Err(message) => return Some(Err(message)),
                    };
                    result.push(func_result);
                }

                Some(Ok(Value::Array(Arc::new(result))))
            }
            "filter" => {
                let (array, func) = match (args.first(), args.get(1)) {
                    (Some(Value::Array(arr)), Some(func @ Value::BytecodeFunction { .. })) => {
                        (arr.clone(), func.clone())
                    }
                    _ => return None,
                };

                let mut result = Vec::new();
                for element in array.iter() {
                    let func_result =
                        match self.call_function_from_jit(func.clone(), vec![element.clone()]) {
                            Ok(value) => value,
                            Err(message) => return Some(Err(message)),
                        };

                    if self.is_truthy(&func_result) {
                        result.push(element.clone());
                    }
                }

                Some(Ok(Value::Array(Arc::new(result))))
            }
            "reduce" => {
                let (array, initial, func) = match (args.first(), args.get(1), args.get(2)) {
                    (
                        Some(Value::Array(arr)),
                        Some(init),
                        Some(func @ Value::BytecodeFunction { .. }),
                    ) => (arr.clone(), init.clone(), func.clone()),
                    _ => return None,
                };

                if let Some((op, swap_operands)) = self.match_simple_binary_reduce(&func) {
                    let mut accumulator = initial;
                    for element in array.iter() {
                        let element_value = element.clone();
                        let (left, right) = if swap_operands {
                            (element_value, accumulator)
                        } else {
                            (accumulator, element_value)
                        };

                        accumulator = match self.binary_op(&left, op, &right) {
                            Ok(value) => value,
                            Err(message) => return Some(Err(message)),
                        };
                    }

                    return Some(Ok(accumulator));
                }

                let mut accumulator = initial;
                for element in array.iter() {
                    accumulator = match self
                        .call_function_from_jit(func.clone(), vec![accumulator, element.clone()])
                    {
                        Ok(value) => value,
                        Err(message) => return Some(Err(message)),
                    };
                }

                Some(Ok(accumulator))
            }
            "find" => {
                let (array, func) = match (args.first(), args.get(1)) {
                    (Some(Value::Array(arr)), Some(func @ Value::BytecodeFunction { .. })) => {
                        (arr.clone(), func.clone())
                    }
                    _ => return None,
                };

                for element in array.iter() {
                    let func_result =
                        match self.call_function_from_jit(func.clone(), vec![element.clone()]) {
                            Ok(value) => value,
                            Err(message) => return Some(Err(message)),
                        };

                    if self.is_truthy(&func_result) {
                        return Some(Ok(element.clone()));
                    }
                }

                Some(Ok(Value::Int(0)))
            }
            "any" => {
                let (array, func) = match (args.first(), args.get(1)) {
                    (Some(Value::Array(arr)), Some(func @ Value::BytecodeFunction { .. })) => {
                        (arr.clone(), func.clone())
                    }
                    _ => return None,
                };

                for element in array.iter() {
                    let func_result =
                        match self.call_function_from_jit(func.clone(), vec![element.clone()]) {
                            Ok(value) => value,
                            Err(message) => return Some(Err(message)),
                        };

                    if self.is_truthy(&func_result) {
                        return Some(Ok(Value::Bool(true)));
                    }
                }

                Some(Ok(Value::Bool(false)))
            }
            "all" => {
                let (array, func) = match (args.first(), args.get(1)) {
                    (Some(Value::Array(arr)), Some(func @ Value::BytecodeFunction { .. })) => {
                        (arr.clone(), func.clone())
                    }
                    _ => return None,
                };

                for element in array.iter() {
                    let func_result =
                        match self.call_function_from_jit(func.clone(), vec![element.clone()]) {
                            Ok(value) => value,
                            Err(message) => return Some(Err(message)),
                        };

                    if !self.is_truthy(&func_result) {
                        return Some(Ok(Value::Bool(false)));
                    }
                }

                Some(Ok(Value::Bool(true)))
            }
            _ => None,
        }
    }

    /// Detect a simple binary reducer of the form `return a <op> b`.
    /// Returns (operator, swap_operands) when it matches.
    fn match_simple_binary_reduce(&self, func: &Value) -> Option<(&'static str, bool)> {
        let (chunk, captured) = match func {
            Value::BytecodeFunction { chunk, captured, captured_binding_kinds: _ } => {
                (chunk, captured)
            }
            _ => return None,
        };

        if !captured.is_empty() || chunk.params.len() != 2 {
            return None;
        }

        let param0 = &chunk.params[0];
        let param1 = &chunk.params[1];
        let instructions = &chunk.instructions;

        if instructions.len() != 4 {
            return None;
        }

        let op = match instructions[2] {
            OpCode::Add => "+",
            OpCode::Sub => "-",
            OpCode::Mul => "*",
            OpCode::Div => "/",
            OpCode::Mod => "%",
            _ => return None,
        };

        match (&instructions[0], &instructions[1], &instructions[3]) {
            (OpCode::LoadVar(a), OpCode::LoadVar(b), OpCode::Return)
                if a == param0 && b == param1 =>
            {
                Some((op, false))
            }
            (OpCode::LoadVar(a), OpCode::LoadVar(b), OpCode::Return)
                if a == param1 && b == param0 =>
            {
                Some((op, true))
            }
            _ => None,
        }
    }

    /// Bytecode and native frames share a single logical recursion budget.
    pub(crate) fn remaining_native_depth(&self) -> usize {
        runtime_limits::DEFAULT_MAX_VM_CALL_DEPTH.saturating_sub(
            self.call_frames.len().max(self.recursion_depth).saturating_add(self.native_call_depth),
        )
    }

    pub(crate) fn enter_native_function(&mut self, name: &str) -> Result<(), String> {
        let limit = runtime_limits::DEFAULT_MAX_VM_CALL_DEPTH;
        if self.remaining_native_depth() == 0 {
            return Err(format!(
                "Maximum VM call stack depth of {} exceeded while calling {}",
                limit, name
            ));
        }
        self.native_call_depth += 1;
        Ok(())
    }

    pub(crate) fn leave_native_function(&mut self) {
        self.native_call_depth = self.native_call_depth.saturating_sub(1);
    }

    fn invoke_direct(
        remaining: usize,
        function: crate::jit::CompiledFnWithArg,
        context: &mut crate::jit::VMContext,
        arg: i64,
        name: &str,
    ) -> i64 {
        #[cfg(not(feature = "runtime-jit"))]
        let _ = (remaining, name);
        #[cfg(feature = "runtime-jit")]
        if context.arg_kinds[0] == crate::native_scalar::INTEGER
            && context.task_cancellation.is_null()
            && !measurement::is_enabled()
        {
            context.scalar_budget = remaining as i64;
        }
        let result = invoke_compiled_fn_with_arg(function, context, arg);
        #[cfg(feature = "runtime-jit")]
        if context.scalar_budget < 0 {
            context.runtime_error = Some(format!(
                "Maximum VM call stack depth of {} exceeded while calling {}",
                runtime_limits::DEFAULT_MAX_VM_CALL_DEPTH,
                name
            ));
        }
        result
    }

    // Select before dropping the arguments. Hold no compiler/environment
    // borrow during a native invocation, which may re-enter the VM.
    fn select_loop_target(
        &self,
        chunk: &BytecodeChunk,
        args: &[Value],
        generic: CompiledFn,
        ctx: &mut crate::jit::VMContext,
    ) -> (CompiledFn, Option<CompiledFn>) {
        #[cfg(feature = "runtime-jit")]
        if let Some(compiler) = self.jit_compiler.as_ref() {
            return compiler.select_loop(
                chunk,
                args,
                generic,
                &self.globals,
                self.remaining_native_depth(),
                ctx,
            );
        }
        #[cfg(not(feature = "runtime-jit"))]
        let _ = (chunk, args, ctx);
        (generic, None)
    }

    fn invoke_loop_target(
        (entry, fallback): (CompiledFn, Option<CompiledFn>),
        ctx: &mut crate::jit::VMContext,
    ) -> i64 {
        let result = invoke_compiled_fn(entry, ctx);
        // Only closed speculative workers may decline. Their inputs still
        // live in named parameter storage and no guest effects have run.
        if result == -1 && ctx.runtime_error.is_none() {
            if let Some(generic) = fallback {
                ctx.arg_count = 0;
                [ctx.arg0, ctx.arg1, ctx.arg2, ctx.arg3] = [0; 4];
                return invoke_compiled_fn(generic, ctx);
            }
        }
        result
    }

    fn record_jit_dispatch(&self, args: &[Value]) {
        // Disabled measurement does not scan arguments or allocate.
        if self.jit_enabled && measurement::is_enabled() {
            measurement::add(Metric::JitCallDispatches, 1);
            if args.iter().any(|value| crate::native_scalar::encode(value).is_none()) {
                measurement::add(Metric::JitOwnedArgumentDispatches, 1);
            }
        }
    }

    fn register_jit_local_names(chunk: &BytecodeChunk, names: &mut HashMap<u64, String>) {
        use std::hash::{Hash, Hasher};
        // Slot-only locals can still cross named native helper boundaries.
        for name in
            chunk.local_names.iter().chain(chunk.instructions.iter().filter_map(|instruction| {
                match instruction {
                    OpCode::UpdateBindingPath(crate::bytecode::MutationBinding::Named(name), _) => {
                        Some(name)
                    }
                    _ => None,
                }
            }))
        {
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            name.hash(&mut hasher);
            names.insert(hasher.finish(), name.clone());
        }
    }

    fn jit_function_names(&mut self, chunk: &BytecodeChunk) -> Arc<HashMap<u64, String>> {
        let key = chunk.code_identity();
        if let Some(names) = self.jit_var_names_cache.get(&key) {
            return Arc::clone(names);
        }
        self.jit_var_names_cache
            .entry(key)
            .or_insert_with(|| {
                use std::hash::{Hash, Hasher};
                let mut names = HashMap::new();
                Self::register_jit_local_names(chunk, &mut names);
                for name in
                    chunk.params.iter().chain(chunk.instructions.iter().filter_map(|op| match op {
                        OpCode::LoadVar(name)
                        | OpCode::StoreVar(name)
                        | OpCode::LoadGlobal(name)
                        | OpCode::StoreGlobal(name) => Some(name),
                        _ => None,
                    }))
                {
                    let mut hasher = std::collections::hash_map::DefaultHasher::new();
                    name.hash(&mut hasher);
                    names.insert(hasher.finish(), name.clone());
                }
                Arc::new(names)
            })
            .clone()
    }

    /// Assign globals without touching caller locals; explicit global stores may create bindings.
    pub(crate) fn assign_global_from_jit(
        &mut self,
        name: &str,
        value: Value,
        create: bool,
    ) -> Result<bool, String> {
        let mut globals = self.globals.lock().unwrap();
        if create || globals.get(name).is_some() || Interpreter::is_builtin_name(name) {
            globals.assign_checked(name.to_string(), value)?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Callback state restoration may replace frames and relocate scope maps.
    pub(crate) fn native_context_views(
        &mut self,
    ) -> (*mut HashMap<String, Value>, *mut Vec<Value>) {
        let globals = &mut self.globals.lock().unwrap().scopes[0] as *mut HashMap<String, Value>;
        let slots = self
            .call_frames
            .last_mut()
            .map_or(std::ptr::null_mut(), |frame| &mut frame.local_slots);
        (globals, slots)
    }

    pub(crate) fn has_current_exception_handler(&self) -> bool {
        self.exception_handlers.iter().any(|h| h.frame_offset == self.call_frames.len())
    }

    /// Borrow only the pool field: native helpers can hold a disjoint stack
    /// reference while transferring its argument suffix. No callback runs here.
    /// SAFETY: Access is restricted to the argument pool field.
    /// Preconditions: vm is non-null, aligned and live; its pool is exclusively
    /// accessible, contains only empty buffers, and has no outstanding borrow.
    /// Postconditions: returns an independently owned empty buffer with capacity
    /// for count values; no reference into the VM or pool escapes.
    #[cfg(feature = "runtime-jit")]
    pub(crate) unsafe fn take_native_arguments(vm: *mut Self, count: usize) -> Vec<Value> {
        // SAFETY: the caller satisfies this function's field-access contract.
        // Preconditions: the live VM's pool is exclusively accessible; other
        // borrowed VM fields are disjoint from native_argument_pool.
        // Postconditions: this borrow ends before the owned buffer is returned.
        let pool = unsafe { &mut *std::ptr::addr_of_mut!((*vm).native_argument_pool) };
        let mut arguments = pool.pop().unwrap_or_default();
        debug_assert!(arguments.is_empty());
        arguments.reserve_exact(count);
        arguments
    }

    #[cfg(feature = "runtime-jit")]
    fn recycle_native_arguments(pool: &mut Vec<Vec<Value>>, mut arguments: Vec<Value>) {
        arguments.clear();
        if pool.len() < 32 && (1..=256).contains(&arguments.capacity()) {
            pool.push(arguments);
        }
    }

    #[cfg(test)]
    pub(crate) fn native_path_depth_scan_count(&self) -> usize {
        self.path_depth_valid.scan_count()
    }

    /// Temporarily transfer only the cache field, without borrowing other VM
    /// fields referenced by the native context. No user callback may run while
    /// the synchronous path helper owns this cache.
    // SAFETY:
    // - Preconditions: vm is non-null, aligned and live; its path_depth_valid field
    //   is exclusively accessible. Disjoint VM fields may be borrowed separately.
    // - Postconditions: moves the cache out, replacing it with an empty cache;
    //   no reference to the VM or its fields escapes.
    pub(crate) unsafe fn take_native_path_depth_cache(
        vm: *mut Self,
    ) -> crate::interpreter::assignment::DepthCache {
        // SAFETY:
        // - Preconditions: caller provides exclusive access to this live cache field;
        //   addr_of_mut forms no reference to the enclosing VM or disjoint fields.
        // - Postconditions: mem::take moves the cache without retaining its field borrow.
        unsafe { std::mem::take(&mut *std::ptr::addr_of_mut!((*vm).path_depth_valid)) }
    }

    // SAFETY:
    // - Preconditions: vm is the same live aligned VM from the matching take;
    //   cache access is exclusive, target borrows ended, and no user callback ran.
    // - Postconditions: replaces the temporary cache with the owned result without
    //   accessing other VM fields or retaining borrowed pointers.
    pub(crate) unsafe fn restore_native_path_depth_cache(
        vm: *mut Self,
        cache: crate::interpreter::assignment::DepthCache,
    ) {
        // SAFETY:
        // - Preconditions: the matching take/restore contract grants exclusive access
        //   to this live field; addr_of_mut does not borrow the enclosing VM.
        // - Postconditions: the owned cache is installed and no reference escapes.
        unsafe { *std::ptr::addr_of_mut!((*vm).path_depth_valid) = cache };
    }

    pub(crate) fn mutate_global_from_jit(
        &mut self,
        name: &str,
        operation: impl FnOnce(&mut Value) -> Result<(), String>,
    ) -> Result<(), String> {
        let mut result = Ok(());
        self.globals.lock().unwrap().mutate_checked(name, |root| {
            result = operation(root);
        })?;
        result
    }

    pub(crate) fn try_guarded_global_mutation_from_jit(
        &mut self,
        name: &str,
        operation: impl FnOnce(&mut Value) -> bool,
    ) -> bool {
        let mut applied = false;
        let _ = self.globals.lock().unwrap().mutate_checked(name, |root| {
            applied = operation(root);
        });
        applied
    }

    /// Call a function from JIT-compiled code
    /// This is invoked by the jit_call_function runtime helper
    pub fn call_function_from_jit(
        &mut self,
        function: Value,
        args: Vec<Value>,
    ) -> Result<Value, String> {
        self.dispatch_callback(function, args, None)
    }

    fn bridge_callback(
        &mut self,
        function: &Value,
        args: Vec<Value>,
        bridge: Option<&mut crate::interpreter::native_functions::Callback<'_>>,
    ) -> Result<Value, String> {
        let Some(bridge) = bridge else {
            return self.call_interpreter_callable(function, args);
        };
        self.interpreter.env.flush_indexed_publication();
        self.interpreter.vm_globals = Some(Arc::clone(&self.globals));
        let saved = self.interpreter.return_value.take();
        let result = bridge.invoke(&mut self.interpreter, &args);
        self.interpreter.return_value = saved;
        match result {
            Value::Error(message) | Value::ErrorObject { message, .. } => Err(message),
            other => Ok(other),
        }
    }

    fn dispatch_callback(
        &mut self,
        function: Value,
        args: Vec<Value>,
        bridge: Option<&mut crate::interpreter::native_functions::Callback<'_>>,
    ) -> Result<Value, String> {
        match &function {
            Value::BytecodeFunction { chunk, captured: _, captured_binding_kinds: _ } => {
                self.record_jit_dispatch(&args);
                if Self::requires_closure_vm(chunk) || chunk.call_metadata().has_try {
                    // Creation needs the full VM dispatcher. Reuse the guarded
                    // bridge, including the caller's capabilities and output.
                    return self.bridge_callback(&function, args, bridge);
                }
                // Native callers must contribute to the same hot-call policy as
                // VM Call opcodes. Otherwise a parent can compile just before its
                // helper reaches the threshold and strand that helper in fallback.
                if self.jit_enabled && args.len() == chunk.params.len() {
                    let name = chunk.name.as_deref().unwrap_or("<anonymous>");
                    if !self.compiled_functions.contains_key(&chunk.code_identity())
                        && self.track_native_site(chunk.code_identity())
                    {
                        let count =
                            self.function_call_counts.entry(chunk.code_identity()).or_insert(0);
                        *count = count.saturating_add(1);
                        let calls = *count;
                        if self.promote_function(calls, chunk) {
                            match self.jit_compile_bytecode_function(&function) {
                                Ok(true) => {
                                    if std::env::var("DEBUG_JIT").is_ok() {
                                        eprintln!("JIT: Successfully compiled function '{}' from native callback", name);
                                    }
                                }
                                Err(error) => {
                                    if std::env::var("DEBUG_JIT").is_ok() {
                                        eprintln!(
                                            "JIT: Native callback compilation skipped for '{}': {}",
                                            name, error
                                        );
                                    }
                                }
                                Ok(false) => {}
                            }
                        }
                    }
                }

                // OPTIMIZATION: Check if target function is JIT-compiled
                // If so, make direct JIT → JIT call for maximum performance
                if self.jit_enabled
                    && !Self::requires_closure_vm(chunk)
                    && args.len() == chunk.params.len()
                {
                    let func_name = chunk.name.as_deref().unwrap_or("<anonymous>");

                    // PHASE 7 STEP 12: Check for direct-arg optimized variant first
                    // This enables direct JIT recursion without FFI boundary crossing
                    if args.len() == 1 {
                        if let Some((arg_val, _)) = crate::native_scalar::encode(&args[0]) {
                            // Copy the function info to avoid borrow checker issues
                            let fn_info_opt =
                                self.compiled_fn_info.get(&chunk.code_identity()).copied();

                            if let Some(fn_info) = fn_info_opt {
                                if let Some(direct_fn) = fn_info.fn_with_arg {
                                    // ULTRA-FAST PATH: Call the direct-arg variant!
                                    // This is the key optimization for recursive functions

                                    // Get VM pointer for VMContext
                                    let vm_ptr: *mut std::ffi::c_void =
                                        self as *mut _ as *mut std::ffi::c_void;
                                    let stack_ptr: *mut Vec<Value> = &mut self.stack;

                                    // Get globals pointer
                                    let globals_ptr: *mut HashMap<String, Value> = {
                                        let mut globals_guard = self.globals.lock().unwrap();
                                        let ptr = &mut globals_guard.scopes[0]
                                            as *mut HashMap<String, Value>;
                                        drop(globals_guard);
                                        ptr
                                    };

                                    // Create minimal VMContext - direct-arg functions don't need HashMap
                                    let names = self.jit_function_names(chunk);
                                    let mut func_locals = HashMap::new();
                                    let locals_ptr: *mut HashMap<String, Value> = &mut func_locals;
                                    let local_slots_ptr: *mut Vec<Value> = match self
                                        .call_frames
                                        .last_mut()
                                    {
                                        Some(frame) => &mut frame.local_slots as *mut Vec<Value>,
                                        None => std::ptr::null_mut(),
                                    };

                                    let mut vm_context = crate::jit::VMContext {
                                        stack_ptr,
                                        locals_ptr,
                                        globals_ptr,
                                        var_names_ptr: Arc::as_ptr(&names)
                                            as *mut HashMap<u64, String>,
                                        local_slots_ptr,
                                        obj_stack_ptr: &mut self.jit_obj_stack as *mut Vec<Value>,
                                        vm_ptr,
                                        return_value: 0,
                                        has_return_value: false,
                                        return_value_kind: 0,
                                        runtime_error: None,
                                        task_cancellation: self
                                            .interpreter
                                            .task_cancellation
                                            .as_ref()
                                            .map_or(std::ptr::null(), Arc::as_ptr),
                                        call_name_ptr: func_name.as_ptr(),
                                        call_name_len: func_name.len(),
                                        native_call_depth: 0,
                                        #[cfg(feature = "runtime-jit")]
                                        scalar_budget: 0,
                                        #[cfg(feature = "runtime-jit")]
                                        scalar_second: 0,
                                        #[cfg(feature = "runtime-jit")]
                                        native_stack_bases: Default::default(),
                                        #[cfg(feature = "runtime-jit")]
                                        field_receiver_pending: false,
                                        #[cfg(feature = "runtime-jit")]
                                        owned_roots: Default::default(),
                                        #[cfg(feature = "runtime-jit")]
                                        vm_owned_views: true,
                                        #[cfg(feature = "runtime-jit")]
                                        path_depth_valid: Default::default(),
                                        #[cfg(feature = "runtime-jit")]
                                        owned_return: None,
                                        loop_dense_views: Default::default(),
                                        loop_environment_ptr: std::ptr::null_mut(),
                                        loop_resume_ip: None,
                                        loop_stack_base: 0,
                                        arg_kinds: std::array::from_fn(|index| {
                                            args.get(index)
                                                .and_then(crate::native_scalar::encode)
                                                .map_or(0, |value| value.1)
                                        }),
                                        arg0: arg_val,
                                        arg1: 0,
                                        arg2: 0,
                                        arg3: 0,
                                        arg_count: 1,
                                    };

                                    // Execute the direct-arg variant!
                                    // The function returns the actual result (not a status code)
                                    let result = Self::invoke_direct(
                                        self.remaining_native_depth(),
                                        direct_fn,
                                        &mut vm_context,
                                        arg_val,
                                        func_name,
                                    );
                                    if let Some(error) = vm_context.runtime_error.take() {
                                        return Err(error);
                                    }

                                    if std::env::var("DEBUG_JIT").is_ok() {
                                        eprintln!(
                                            "JIT: Direct-arg call to '{}' with arg {} returned {}",
                                            func_name, arg_val, result
                                        );
                                    }

                                    return Ok(vm_context.take_return_value(result));
                                }
                            }
                        }
                    }

                    // Copy the function pointer to avoid borrow checker issues
                    let compiled_fn_opt =
                        self.compiled_functions.get(&chunk.code_identity()).copied();

                    if let Some(compiled_fn) = compiled_fn_opt {
                        // Fast path: Direct JIT → JIT call!

                        // OPTIMIZATION: For simple immediate-valued functions with ≤4 args,
                        // pass arguments directly via VMContext fields instead of HashMap
                        let has_loop = chunk.call_metadata().has_loop;
                        let use_fast_args = !has_loop
                            && args.len() <= 4
                            && args.iter().all(|a| crate::native_scalar::encode(a).is_some());

                        // Immediate arguments use VMContext fields. Other values can
                        // move positionally only when compiler metadata confirms that
                        // every parameter is initialized through an ordered SSA slot.
                        // Functions without that proof retain their named bindings.
                        let mut func_locals: HashMap<String, Value>;
                        let use_positional_args = !use_fast_args
                            && self
                                .compiled_fn_info
                                .get(&chunk.code_identity())
                                .is_some_and(|info| info.supports_positional_arguments);
                        let use_empty_locals = use_fast_args || use_positional_args;

                        if use_empty_locals {
                            // Parameters arrive through immediate fields or the owned vector.
                            func_locals = HashMap::new();
                        } else {
                            // Reserve parameter bindings once; avoid growth during call setup.
                            func_locals = HashMap::with_capacity(chunk.params.len());

                            // Bind arguments to parameter names
                            for (i, param_name) in chunk.params.iter().enumerate() {
                                if let Some(arg) = args.get(i) {
                                    func_locals.insert(param_name.clone(), arg.clone());
                                }
                            }
                        }

                        // Get or create var_names from cache (avoids re-hashing on every call)

                        // OPTIMIZATION: Get reference to cached var_names instead of cloning
                        // This avoids HashMap clone on every recursive call
                        let cached_var_names_exists =
                            self.jit_var_names_cache.contains_key(&chunk.code_identity());
                        if !cached_var_names_exists {
                            // Build var_names once and cache it
                            let mut cached_var_names = HashMap::new();
                            Self::register_jit_local_names(chunk, &mut cached_var_names);

                            // Register parameter names
                            for param_name in &chunk.params {
                                use std::collections::hash_map::DefaultHasher;
                                use std::hash::{Hash, Hasher};
                                let mut hasher = DefaultHasher::new();
                                param_name.hash(&mut hasher);
                                let hash = hasher.finish();
                                cached_var_names.insert(hash, param_name.clone());
                            }

                            // Register all LoadVar names
                            for instr in &chunk.instructions {
                                if let OpCode::LoadVar(name)
                                | OpCode::StoreVar(name)
                                | OpCode::LoadGlobal(name)
                                | OpCode::StoreGlobal(name) = instr
                                {
                                    use std::collections::hash_map::DefaultHasher;
                                    use std::hash::{Hash, Hasher};
                                    let mut hasher = DefaultHasher::new();
                                    name.hash(&mut hasher);
                                    let hash = hasher.finish();
                                    cached_var_names.insert(hash, name.clone());
                                }
                            }

                            self.jit_var_names_cache
                                .insert(chunk.code_identity(), Arc::new(cached_var_names));
                        }

                        // Get pointer to cached var_names (no clone!)
                        let var_names_ptr: *mut HashMap<u64, String> = self
                            .jit_var_names_cache
                            .get_mut(&chunk.code_identity())
                            .map(|v| Arc::as_ptr(v) as *mut HashMap<u64, String>)
                            .unwrap_or(std::ptr::null_mut());

                        let vm_ptr: *mut std::ffi::c_void = self as *mut _ as *mut std::ffi::c_void;

                        // Save stack size to detect return value
                        let stack_size_before = self.stack.len();

                        // Get mutable pointers to VM state for VMContext
                        let stack_ptr: *mut Vec<Value> = &mut self.stack;

                        // Get globals - we need to drop the lock before executing
                        // to avoid deadlock on recursive calls. Since JIT execution
                        // is single-threaded, we can safely use a raw pointer.
                        let globals_ptr: *mut HashMap<String, Value> = {
                            let mut globals_guard = self.globals.lock().unwrap();
                            let ptr = &mut globals_guard.scopes[0] as *mut HashMap<String, Value>;
                            // Explicitly drop to release lock before JIT execution
                            drop(globals_guard);
                            ptr
                        };

                        let locals_ptr: *mut HashMap<String, Value> = &mut func_locals;
                        let local_slots_ptr: *mut Vec<Value> = match self.call_frames.last_mut() {
                            Some(frame) => &mut frame.local_slots as *mut Vec<Value>,
                            None => std::ptr::null_mut(),
                        };

                        // Create VMContext with fast argument fields
                        let mut vm_context = crate::jit::VMContext {
                            stack_ptr,
                            locals_ptr,
                            globals_ptr,
                            var_names_ptr,
                            local_slots_ptr,
                            obj_stack_ptr: &mut self.jit_obj_stack as *mut Vec<Value>,
                            vm_ptr,
                            return_value: 0,
                            has_return_value: false,
                            return_value_kind: 0,
                            runtime_error: None,
                            task_cancellation: self
                                .interpreter
                                .task_cancellation
                                .as_ref()
                                .map_or(std::ptr::null(), Arc::as_ptr),
                            call_name_ptr: func_name.as_ptr(),
                            call_name_len: func_name.len(),
                            native_call_depth: 0,
                            #[cfg(feature = "runtime-jit")]
                            scalar_budget: 0,
                            #[cfg(feature = "runtime-jit")]
                            scalar_second: 0,
                            #[cfg(feature = "runtime-jit")]
                            native_stack_bases: Default::default(),
                            #[cfg(feature = "runtime-jit")]
                            field_receiver_pending: false,
                            #[cfg(feature = "runtime-jit")]
                            owned_roots: Default::default(),
                            #[cfg(feature = "runtime-jit")]
                            vm_owned_views: true,
                            #[cfg(feature = "runtime-jit")]
                            path_depth_valid: Default::default(),
                            #[cfg(feature = "runtime-jit")]
                            owned_return: None,
                            loop_dense_views: Default::default(),
                            loop_environment_ptr: std::ptr::null_mut(),
                            loop_resume_ip: None,
                            loop_stack_base: 0,
                            arg_kinds: std::array::from_fn(|index| {
                                args.get(index)
                                    .and_then(crate::native_scalar::encode)
                                    .map_or(0, |value| value.1)
                            }),
                            arg0: if use_fast_args && args.len() > 0 {
                                crate::native_scalar::encode(&args[0]).map_or(0, |value| value.0)
                            } else {
                                0
                            },
                            arg1: if use_fast_args && args.len() > 1 {
                                crate::native_scalar::encode(&args[1]).map_or(0, |value| value.0)
                            } else {
                                0
                            },
                            arg2: if use_fast_args && args.len() > 2 {
                                crate::native_scalar::encode(&args[2]).map_or(0, |value| value.0)
                            } else {
                                0
                            },
                            arg3: if use_fast_args && args.len() > 3 {
                                crate::native_scalar::encode(&args[3]).map_or(0, |value| value.0)
                            } else {
                                0
                            },
                            arg_count: if use_fast_args { args.len() as i64 } else { 0 },
                        };

                        // Execute the compiled function!
                        // Lock is NOT held during execution to allow recursive calls
                        #[cfg(feature = "runtime-jit")]
                        {
                            vm_context.owned_roots =
                                self.native_root_pool.pop().unwrap_or_default();
                        }
                        #[cfg(feature = "runtime-jit")]
                        if use_positional_args {
                            vm_context
                                .owned_roots
                                .set_arguments(args)
                                .map_err(|error| format!("Native ownership error: {error:?}"))?;
                        } else {
                            Self::recycle_native_arguments(&mut self.native_argument_pool, args);
                        }
                        #[cfg(not(feature = "runtime-jit"))]
                        drop(args);
                        let result_code = invoke_compiled_fn(compiled_fn, &mut vm_context);

                        #[cfg(feature = "runtime-jit")]
                        if let Some(arguments) = vm_context.owned_roots.take_argument_buffer() {
                            Self::recycle_native_arguments(
                                &mut self.native_argument_pool,
                                arguments,
                            );
                        }

                        // The boundary has moved any owned return out of the root
                        // store and unwound its scopes, including on language errors.
                        // Malformed/unbalanced stores are dropped, never recycled.
                        #[cfg(feature = "runtime-jit")]
                        if self.native_root_pool.len() < 32 && vm_context.owned_roots.is_reusable()
                        {
                            self.native_root_pool.push(std::mem::take(&mut vm_context.owned_roots));
                        }

                        if let Some(error) = vm_context.runtime_error.take() {
                            return Err(error);
                        }

                        if result_code != 0 {
                            return Err(format!("JIT execution failed with code: {}", result_code));
                        }

                        // Check for return value - prefer optimized VMContext.return_value
                        // This is the FAST PATH from Phase 7 Step 8 optimization
                        if vm_context.has_return_value {
                            // Use the optimized return value directly
                            return Ok(vm_context.take_return_value(vm_context.return_value));
                        } else if self.stack.len() > stack_size_before {
                            // Fallback: return value was pushed to stack (old path)
                            let result = self.stack.pop().unwrap();
                            return Ok(result);
                        } else {
                            return Err("JIT-compiled function did not return a value".to_string());
                        }
                    }
                }

                // The compact callback dispatcher below is only a scalar subset
                // of the VM. Decide before executing any instruction so a cold
                // helper can use the full bridge without replaying prior effects.
                // Cached native functions above keep their existing fast path.
                if !chunk.instructions.iter().all(|instruction| {
                    matches!(
                        instruction,
                        OpCode::LoadCapture(_)
                            | OpCode::StoreCapture(_)
                            | OpCode::LoadConst(_)
                            | OpCode::LoadLocal(_)
                            | OpCode::LoadVar(_)
                            | OpCode::LoadGlobal(_)
                            | OpCode::StoreVar(_)
                            | OpCode::DefineLocal(_)
                            | OpCode::StoreLocal(_)
                            | OpCode::StoreGlobal(_)
                            | OpCode::DefineGlobal(_, _)
                            | OpCode::EnsureMutableGlobalForMutation(_)
                            | OpCode::Pop
                            | OpCode::Dup
                            | OpCode::Swap
                            | OpCode::Add
                            | OpCode::Sub
                            | OpCode::Mul
                            | OpCode::Div
                            | OpCode::Mod
                            | OpCode::Negate
                            | OpCode::Not
                            | OpCode::And
                            | OpCode::Or
                            | OpCode::LessThan
                            | OpCode::GreaterThan
                            | OpCode::LessEqual
                            | OpCode::GreaterEqual
                            | OpCode::Equal
                            | OpCode::NotEqual
                            | OpCode::Return
                            | OpCode::ReturnNone
                            | OpCode::Call(_)
                            | OpCode::CallNative(_, _)
                            | OpCode::FieldGet(_)
                            | OpCode::FieldGetLocal(_, _)
                            | OpCode::MakeStruct(_, _)
                            | OpCode::Jump(_)
                            | OpCode::JumpIfFalse(_)
                            | OpCode::JumpIfTrue(_)
                            | OpCode::JumpBack(_)
                            | OpCode::IndexGetInPlace(_)
                            | OpCode::PushScope
                            | OpCode::PopScope
                    )
                }) {
                    return self.bridge_callback(&function, args, bridge);
                }

                // Slow path: Execute the supported scalar subset inline.
                // Save current execution state
                let saved_ip = self.ip;
                let saved_chunk = self.chunk.clone();
                let call_frame_depth = self.call_frames.len();

                // Set up the call (creates call frame, switches chunk, resets IP)
                let receiver_args = Self::legacy_receiver_args(chunk, &args);
                let prepared_args = self.prepare_bytecode_call_args(chunk, args)?;
                self.call_bytecode_function(
                    function,
                    receiver_args.unwrap_or_default(),
                    prepared_args,
                )?;

                // Execute until this function returns
                // (call_frames will pop back to call_frame_depth)
                while self.call_frames.len() > call_frame_depth {
                    // Higher-order callbacks can run entirely in this dispatcher,
                    // without returning to execute_dispatch's cancellation poll.
                    if self.interpreter.task_is_cancelled() {
                        return Err("Task was cancelled".to_string());
                    }
                    // Check bounds
                    if self.ip >= self.chunk.instructions.len() {
                        return Err("Function execution reached end without return".to_string());
                    }

                    // Get instruction (clone to avoid borrow checker issues)
                    let instruction = self.chunk.instructions[self.ip].clone();
                    self.ip += 1;

                    // Execute the instruction
                    // We need to handle the most common opcodes inline
                    // For complex ones, we could call back to the main run loop
                    match instruction {
                        OpCode::LoadCapture(index) => self.load_capture(index)?,
                        OpCode::StoreCapture(index) => self.store_capture(index)?,
                        OpCode::LoadConst(idx) => {
                            let constant = &self.chunk.constants[idx];
                            let value = self.constant_to_value(constant)?;
                            self.stack.push(value);
                        }

                        OpCode::LoadLocal(slot) => {
                            let frame =
                                self.call_frames.last().ok_or("LoadLocal requires call frame")?;
                            let value = frame
                                .local_slots
                                .get(slot)
                                .cloned()
                                .ok_or_else(|| format!("Invalid local slot: {}", slot))?;
                            self.stack.push(value);
                        }

                        OpCode::LoadVar(name) => {
                            if let Some(frame) = self.call_frames.last() {
                                if let Some(value) = frame.locals.get(&name) {
                                    self.stack.push(value.clone());
                                } else if let Some(value_ref) = frame.captured.get(&name) {
                                    let value = value_ref.lock().unwrap().clone();
                                    self.stack.push(value);
                                } else if let Some(value) = self.resolve_global_value(&name) {
                                    self.stack.push(value);
                                } else {
                                    return Err(Self::undefined_variable_message(&name));
                                }
                            } else {
                                return Err("No call frame for LoadVar".to_string());
                            }
                        }

                        OpCode::LoadGlobal(name) => {
                            let value = self
                                .resolve_global_value(&name)
                                .ok_or_else(|| Self::undefined_variable_message(&name))?;
                            self.stack.push(value);
                        }

                        OpCode::StoreVar(name) => {
                            let value = self.stack.last().ok_or("Stack underflow")?.clone();
                            let global_exists = self.globals.lock().unwrap().get(&name).is_some()
                                || Interpreter::is_builtin_name(&name);
                            let mut assign_global = false;

                            if let Some(frame) = self.call_frames.last_mut() {
                                if let Some(captured_ref) = frame.captured.get(&name) {
                                    if let Some(kind) =
                                        frame.captured_binding_kinds.get(&name).copied()
                                    {
                                        if !matches!(kind, BytecodeBindingKind::Mutable) {
                                            return Err(Self::local_reassignment_error(
                                                kind, &name,
                                            ));
                                        }
                                    }
                                    *captured_ref.lock().unwrap() = value.clone();
                                } else if frame.locals.contains_key(&name) {
                                    if let Some(kind) =
                                        frame.locals_binding_kinds.get(&name).copied()
                                    {
                                        if !matches!(kind, BytecodeBindingKind::Mutable) {
                                            return Err(Self::local_reassignment_error(
                                                kind, &name,
                                            ));
                                        }
                                    }
                                    frame.locals.insert(name.clone(), value.clone());
                                } else if global_exists {
                                    assign_global = true;
                                } else {
                                    frame
                                        .locals_binding_kinds
                                        .entry(name.clone())
                                        .or_insert(BytecodeBindingKind::Mutable);
                                    frame.locals.insert(name.clone(), value.clone());
                                }
                            } else {
                                assign_global = true;
                            }

                            if assign_global {
                                self.globals.lock().unwrap().assign_checked(name, value)?;
                            }
                        }

                        OpCode::DefineLocal(slot) => {
                            let value = self.stack.last().ok_or("Stack underflow")?.clone();
                            let frame = self
                                .call_frames
                                .last_mut()
                                .ok_or("DefineLocal requires call frame")?;
                            let target = frame
                                .local_slots
                                .get_mut(slot)
                                .ok_or_else(|| format!("Invalid local slot: {}", slot))?;
                            *target = value;
                            if let Some(initialized) = frame.local_slot_initialized.get_mut(slot) {
                                *initialized = true;
                            }
                        }

                        OpCode::StoreLocal(slot) => {
                            let value = self.stack.last().ok_or("Stack underflow")?.clone();
                            let binding_name = self
                                .chunk
                                .local_names
                                .get(slot)
                                .cloned()
                                .unwrap_or_else(|| format!("<local:{}>", slot));
                            if let Some(frame) = self.call_frames.last_mut() {
                                if slot >= frame.local_slots.len() {
                                    frame.local_slots.resize(slot + 1, Value::Null);
                                    frame
                                        .local_slot_binding_kinds
                                        .resize(slot + 1, BytecodeBindingKind::Mutable);
                                    frame.local_slot_initialized.resize(slot + 1, false);
                                }
                                let kind = frame
                                    .local_slot_binding_kinds
                                    .get(slot)
                                    .copied()
                                    .unwrap_or(BytecodeBindingKind::Mutable);
                                let initialized = frame
                                    .local_slot_initialized
                                    .get(slot)
                                    .copied()
                                    .unwrap_or(false);
                                if initialized && !matches!(kind, BytecodeBindingKind::Mutable) {
                                    return Err(Self::local_reassignment_error(
                                        kind,
                                        &binding_name,
                                    ));
                                }
                                frame.local_slots[slot] = value;
                                frame.local_slot_initialized[slot] = true;
                            }
                        }

                        OpCode::StoreGlobal(name) => {
                            let value = self.stack.last().ok_or("Stack underflow")?.clone();
                            self.globals.lock().unwrap().assign_checked(name, value)?;
                        }

                        OpCode::DefineGlobal(name, kind) => {
                            let value = self.stack.last().ok_or("Stack underflow")?.clone();
                            self.globals.lock().unwrap().define_with_kind_checked(
                                name,
                                value,
                                Self::env_binding_kind(kind),
                            )?;
                        }

                        OpCode::EnsureMutableGlobalForMutation(name) => {
                            self.globals
                                .lock()
                                .unwrap()
                                .ensure_mutable_for_mutation(name.as_str())?;
                        }

                        OpCode::Pop => {
                            self.stack.pop().ok_or("Stack underflow")?;
                        }

                        OpCode::Swap => {
                            let count = self.stack.len();
                            let base =
                                self.call_frames.last().map_or(0, |frame| frame.stack_offset);
                            if count.saturating_sub(base) < 2 {
                                return Err("Stack underflow in Swap".into());
                            }
                            self.stack.swap(count - 1, count - 2);
                        }

                        OpCode::Dup => {
                            let value = self.stack.last().ok_or("Stack underflow")?.clone();
                            self.stack.push(value);
                        }

                        OpCode::Add => {
                            let right = self.stack.pop().ok_or("Stack underflow")?;
                            let left = self.stack.pop().ok_or("Stack underflow")?;
                            let result = self.binary_op(&left, "+", &right)?;
                            self.stack.push(result);
                        }

                        OpCode::Sub => {
                            let right = self.stack.pop().ok_or("Stack underflow")?;
                            let left = self.stack.pop().ok_or("Stack underflow")?;
                            let result = self.binary_op(&left, "-", &right)?;
                            self.stack.push(result);
                        }

                        OpCode::Mul => {
                            let right = self.stack.pop().ok_or("Stack underflow")?;
                            let left = self.stack.pop().ok_or("Stack underflow")?;
                            let result = self.binary_op(&left, "*", &right)?;
                            self.stack.push(result);
                        }

                        OpCode::Div => {
                            let right = self.stack.pop().ok_or("Stack underflow")?;
                            let left = self.stack.pop().ok_or("Stack underflow")?;
                            let result = self.binary_op(&left, "/", &right)?;
                            self.stack.push(result);
                        }

                        OpCode::Mod => {
                            let right = self.stack.pop().ok_or("Stack underflow")?;
                            let left = self.stack.pop().ok_or("Stack underflow")?;
                            let result = self.binary_op(&left, "%", &right)?;
                            self.stack.push(result);
                        }

                        OpCode::Negate => {
                            let value = self.stack.pop().ok_or("Stack underflow")?;
                            let result = self.unary_op("-", &value)?;
                            self.stack.push(result);
                        }

                        OpCode::Not => {
                            let value = self.stack.pop().ok_or("Stack underflow")?;
                            let result = self.unary_op("!", &value)?;
                            self.stack.push(result);
                        }

                        OpCode::And => {
                            let right = self.stack.pop().ok_or("Stack underflow")?;
                            let left = self.stack.pop().ok_or("Stack underflow")?;
                            let result =
                                Value::Bool(self.is_truthy(&left) && self.is_truthy(&right));
                            self.stack.push(result);
                        }

                        OpCode::Or => {
                            let right = self.stack.pop().ok_or("Stack underflow")?;
                            let left = self.stack.pop().ok_or("Stack underflow")?;
                            let result =
                                Value::Bool(self.is_truthy(&left) || self.is_truthy(&right));
                            self.stack.push(result);
                        }

                        OpCode::LessThan => {
                            let right = self.stack.pop().ok_or("Stack underflow")?;
                            let left = self.stack.pop().ok_or("Stack underflow")?;
                            let result = self.compare_op(&left, "<", &right)?;
                            self.stack.push(result);
                        }

                        OpCode::GreaterThan => {
                            let right = self.stack.pop().ok_or("Stack underflow")?;
                            let left = self.stack.pop().ok_or("Stack underflow")?;
                            let result = self.compare_op(&left, ">", &right)?;
                            self.stack.push(result);
                        }

                        OpCode::LessEqual => {
                            let right = self.stack.pop().ok_or("Stack underflow")?;
                            let left = self.stack.pop().ok_or("Stack underflow")?;
                            let result = self.compare_op(&left, "<=", &right)?;
                            self.stack.push(result);
                        }

                        OpCode::GreaterEqual => {
                            let right = self.stack.pop().ok_or("Stack underflow")?;
                            let left = self.stack.pop().ok_or("Stack underflow")?;
                            let result = self.compare_op(&left, ">=", &right)?;
                            self.stack.push(result);
                        }

                        OpCode::Equal => {
                            let right = self.stack.pop().ok_or("Stack underflow")?;
                            let left = self.stack.pop().ok_or("Stack underflow")?;
                            let result = Value::Bool(self.values_equal(&left, &right));
                            self.stack.push(result);
                        }

                        OpCode::NotEqual => {
                            let right = self.stack.pop().ok_or("Stack underflow")?;
                            let left = self.stack.pop().ok_or("Stack underflow")?;
                            let result = Value::Bool(!self.values_equal(&left, &right));
                            self.stack.push(result);
                        }

                        OpCode::Return => {
                            measurement::add(Metric::Returns, 1);
                            let return_value =
                                self.stack.pop().ok_or("Stack underflow in return")?;

                            if let Some(frame) = self.pop_call_frame() {
                                self.discard_returned_frame_handlers();
                                // Pop from function call stack
                                self.function_call_stack.pop();
                                self.recursion_depth = self.recursion_depth.saturating_sub(1);

                                // Restore saved state
                                self.ip = saved_ip;
                                self.set_chunk(saved_chunk);

                                // Clear stack to frame offset
                                self.stack.truncate(frame.stack_offset);

                                // Return the value
                                return Ok(return_value);
                            } else {
                                return Ok(return_value);
                            }
                        }

                        OpCode::ReturnNone => {
                            measurement::add(Metric::Returns, 1);
                            if let Some(frame) = self.pop_call_frame() {
                                self.discard_returned_frame_handlers();
                                self.function_call_stack.pop();
                                self.recursion_depth = self.recursion_depth.saturating_sub(1);
                                self.ip = saved_ip;
                                self.set_chunk(saved_chunk);
                                self.stack.truncate(frame.stack_offset);
                                return Ok(Value::Null);
                            } else {
                                return Ok(Value::Null);
                            }
                        }

                        OpCode::Call(arg_count) => {
                            measurement::add(Metric::Calls, 1);
                            // Nested function call from within JIT-called function
                            // We can handle this recursively
                            let func = self.stack.pop().ok_or("Stack underflow")?;
                            let mut args = Vec::new();
                            for _ in 0..arg_count {
                                args.push(self.stack.pop().ok_or("Stack underflow")?);
                            }
                            args.reverse();

                            // Recursive call
                            let result = self.call_function_from_jit(func, args)?;
                            self.stack.push(result);
                        }

                        OpCode::CallNative(name, arg_count) => {
                            measurement::add(Metric::NativeCalls, 1);
                            let mut args = Vec::new();
                            for _ in 0..arg_count {
                                args.push(self.stack.pop().ok_or("Stack underflow")?);
                            }
                            args.reverse();

                            let result = match name.as_str() {
                                "__vm_import_all" => self.vm_import_all(&args),
                                "__vm_import_symbol" => self.vm_import_symbol(&args),
                                _ => {
                                    let native_result = if name == "ai_stream_chat"
                                        && args.len() == 3
                                        && matches!(args[2], Value::BytecodeFunction { .. })
                                    {
                                        let callback = args[2].clone();
                                        crate::interpreter::native_functions::http::handle_ai_stream_chat_with_callback_invoker(
                                            &args,
                                            |delta, raw| {
                                                let value = self
                                                    .call_function_from_jit(
                                                        callback.clone(),
                                                        vec![
                                                            Value::Str(Arc::new(delta.to_string())),
                                                            raw.clone(),
                                                        ],
                                                    )
                                                    .map_err(Value::Error)?;
                                                match value {
                                                    Value::Error(_) | Value::ErrorObject { .. } => {
                                                        Err(value)
                                                    }
                                                    Value::Bool(false) => Ok(false),
                                                    _ => Ok(true),
                                                }
                                            },
                                        )
                                        .unwrap_or_else(|| {
                                            Value::Error(
                                                "ai_stream_chat() callback dispatch failed"
                                                    .to_string(),
                                            )
                                        })
                                    } else {
                                        self.ensure_interpreter_environment();
                                        self.interpreter.call_native_function_impl(&name, &args)
                                    };
                                    match native_result {
                                        Value::Error(msg) => Err(msg),
                                        Value::ErrorObject { message, .. } => Err(message),
                                        other => Ok(other),
                                    }
                                }
                            }?;

                            self.stack.push(result);
                        }

                        OpCode::FieldGetLocal(slot, field) => {
                            let (value, receiver) = self.read_local_field(slot, &field)?;
                            if let Some(receiver) = receiver {
                                self.stack.push(receiver);
                            }
                            self.stack.push(value);
                        }

                        OpCode::FieldGet(field) => {
                            let object = self.stack.pop().ok_or("Stack underflow")?;
                            let (value, receiver) =
                                Self::get_field_value(&object, &field, |name| {
                                    self.globals.lock().unwrap().get(name)
                                })?;
                            if let Some(receiver) = receiver {
                                self.stack.push(receiver);
                            }
                            self.stack.push(value);
                        }

                        OpCode::MakeStruct(name, field_names) => {
                            let mut fields = HashMap::new();
                            for field_name in field_names.iter().rev() {
                                let value = self.stack.pop().ok_or("Stack underflow")?;
                                fields.insert(field_name.clone(), value);
                            }
                            if !self.push_checked_value(
                                Value::Struct { name, fields: fields.into() },
                                "building struct value",
                            )? {
                                continue;
                            }
                        }

                        OpCode::Jump(target) => {
                            self.ip = target;
                        }

                        OpCode::JumpIfFalse(target) => {
                            let condition = self.stack.last().ok_or("Stack underflow")?;
                            if !self.is_truthy(condition) {
                                self.ip = target;
                            }
                        }

                        OpCode::JumpIfTrue(target) => {
                            let condition = self.stack.last().ok_or("Stack underflow")?;
                            if self.is_truthy(condition) {
                                self.ip = target;
                            }
                        }

                        OpCode::JumpBack(target) => {
                            self.ip = target;
                        }

                        OpCode::IndexGetInPlace(slot) => {
                            let index = self.stack.pop().ok_or("Stack underflow")?;
                            let frame = self
                                .call_frames
                                .last()
                                .ok_or("IndexGetInPlace requires call frame")?;
                            let object = frame
                                .local_slots
                                .get(slot)
                                .ok_or_else(|| format!("Invalid local slot: {}", slot))?;
                            let result = Self::get_indexed_value(object, &index)?;

                            self.stack.push(result);
                        }

                        OpCode::PushScope => {
                            self.globals.lock().unwrap().push_scope();
                        }
                        OpCode::PopScope => {
                            self.globals.lock().unwrap().pop_scope();
                        }

                        _ => {
                            // For now, unsupported opcodes in nested calls
                            return Err(format!(
                                "Unsupported opcode in JIT function call: {:?}",
                                instruction
                            ));
                        }
                    }
                }

                // Should not reach here - function should have returned
                Err("Function execution completed without explicit return".to_string())
            }
            Value::NativeFunction(_) => {
                // Native function - call it directly
                self.call_native_function_vm(function, args)
            }
            Value::Function(..) | Value::AsyncFunction(..) | Value::GeneratorDef(..) => {
                self.call_interpreter_callable(&function, args)
            }
            _ => Err(Self::non_callable_error_message("the value being called is not callable")),
        }
    }

    /// Call a bytecode function from interpreter context while preserving VM state
    pub fn call_bytecode_function_from_interpreter(
        &mut self,
        function: Value,
        args: Vec<Value>,
    ) -> Result<Value, String> {
        let saved_ip = self.ip;
        let saved_chunk = self.chunk.clone();
        let saved_stack = std::mem::take(&mut self.stack);
        let saved_call_frames = std::mem::take(&mut self.call_frames);
        let saved_exception_handlers = std::mem::take(&mut self.exception_handlers);
        let saved_function_call_stack = std::mem::take(&mut self.function_call_stack);
        let saved_recursion_depth = self.recursion_depth;
        let saved_max_recursion_depth = self.max_recursion_depth;

        let result = self.call_function_from_jit(function, args);

        self.ip = saved_ip;
        self.set_chunk(saved_chunk);
        self.stack = saved_stack;
        self.call_frames = saved_call_frames;
        self.exception_handlers = saved_exception_handlers;
        self.function_call_stack = saved_function_call_stack;
        self.recursion_depth = saved_recursion_depth;
        self.max_recursion_depth = saved_max_recursion_depth;

        result
    }

    /// Convert a value to string representation for printing
    fn value_to_string(value: &Value) -> String {
        match value {
            Value::Int(n) => n.to_string(),
            Value::Float(f) => f.to_string(),
            Value::Str(s) => s.as_ref().clone(),
            Value::Secret(_) => "***".to_string(),
            Value::Bool(b) => b.to_string(),
            Value::Null => "null".to_string(),
            Value::Array(arr) => {
                let items: Vec<String> = arr.iter().map(Self::value_to_string).collect();
                format!("[{}]", items.join(", "))
            }
            Value::FixedDict { keys, values } => {
                let mut pairs: Vec<(&Arc<str>, &Value)> = keys.iter().zip(values.iter()).collect();
                pairs.sort_by(|(a, _), (b, _)| a.as_ref().cmp(b.as_ref()));
                let items: Vec<String> = pairs
                    .iter()
                    .map(|(k, v)| format!("{}: {}", k, Self::value_to_string(v)))
                    .collect();
                format!("{{{}}}", items.join(", "))
            }
            Value::Dict(dict) => {
                let mut keys: Vec<&Arc<str>> = dict.keys().collect();
                keys.sort_by(|a, b| a.as_ref().cmp(b.as_ref()));
                let items: Vec<String> = keys
                    .iter()
                    .map(|k| {
                        format!("{}: {}", k, Self::value_to_string(dict.get(k.as_ref()).unwrap()))
                    })
                    .collect();
                format!("{{{}}}", items.join(", "))
            }
            Value::IntDict(dict) => {
                let mut keys: Vec<i64> = dict.keys().cloned().collect();
                keys.sort();
                let items: Vec<String> = keys
                    .iter()
                    .map(|k| format!("{}: {}", k, Self::value_to_string(dict.get(k).unwrap())))
                    .collect();
                format!("{{{}}}", items.join(", "))
            }
            Value::DenseIntDict(values) => {
                let items: Vec<String> = values
                    .iter()
                    .enumerate()
                    .map(|(index, value)| format!("{}: {}", index, Self::value_to_string(value)))
                    .collect();
                format!("{{{}}}", items.join(", "))
            }
            _ => format!("{:?}", value),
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
            Value::Dict(_) => "dict",
            Value::Struct { .. } => "struct",
            Value::Function(..) => "function",
            Value::NativeFunction(_) => "native_function",
            Value::Null => "null",
            Value::Error(_) | Value::ErrorObject { .. } => "error",
            _ => "value",
        }
    }

    pub(crate) fn invalid_binary_operation(op: &str, left: &Value, right: &Value) -> String {
        format!(
            "Invalid binary operation: {} {} {}",
            Self::value_type_name(left),
            op,
            Self::value_type_name(right)
        )
    }

    fn try_call_vm_binary_operator_method(
        &mut self,
        left: &Value,
        op: &str,
        right: &Value,
    ) -> Option<Result<Value, String>> {
        let method_name = crate::ast::operator_methods::binary_op_method(op)?;
        let struct_name = match left {
            Value::Struct { name, .. } => name,
            _ => return None,
        };

        let method_global_name = format!("{}.{}", struct_name, method_name);
        let method_value = self.globals.lock().unwrap().get(&method_global_name)?;

        Some(self.call_function_from_jit(method_value, vec![left.clone(), right.clone()]))
    }

    fn try_call_vm_unary_operator_method(
        &mut self,
        value: &Value,
        op: &str,
    ) -> Option<Result<Value, String>> {
        let method_name = crate::ast::operator_methods::unary_op_method(op)?;
        let struct_name = match value {
            Value::Struct { name, .. } => name,
            _ => return None,
        };

        let method_global_name = format!("{}.{}", struct_name, method_name);
        let method_value = self.globals.lock().unwrap().get(&method_global_name)?;
        Some(self.call_function_from_jit(method_value, vec![value.clone()]))
    }

    /// A shared prefix needs a copy. Size that copy once for the actual
    /// result. Unique strings use String's ordinary amortized growth.
    pub(crate) fn append_text(prefix: &mut Arc<String>, suffix: &str) {
        if let Some(text) = Arc::get_mut(prefix) {
            text.push_str(suffix);
        } else {
            let mut text = String::with_capacity(prefix.len() + suffix.len());
            text.push_str(prefix);
            text.push_str(suffix);
            *prefix = Arc::new(text);
        }
    }

    fn append_constant_local(
        &mut self,
        slot: usize,
        suffix: &str,
        opcode: &str,
    ) -> Result<(), String> {
        let target = self
            .call_frames
            .last_mut()
            .ok_or_else(|| format!("{opcode} requires call frame"))?
            .local_slots
            .get_mut(slot)
            .ok_or_else(|| format!("Invalid local slot: {slot}"))?;
        let left = match target {
            Value::Str(text) => {
                Self::append_text(text, suffix);
                return Ok(());
            }
            value @ Value::Struct { .. } => value.clone(),
            _ => return Err(format!("Type mismatch in {opcode}")),
        };
        // No frame/slot borrow spans a user operator callback. Resolve the
        // destination again after evaluation, just like ordinary assignment.
        let result = self.binary_op(&left, "+", &Value::Str(Arc::new(suffix.to_owned())))?;
        let target = self
            .call_frames
            .last_mut()
            .ok_or_else(|| format!("{opcode} requires call frame"))?
            .local_slots
            .get_mut(slot)
            .ok_or_else(|| format!("Invalid local slot: {slot}"))?;
        *target = result;
        Ok(())
    }

    /// Binary operation
    pub(crate) fn binary_op(
        &mut self,
        left: &Value,
        op: &str,
        right: &Value,
    ) -> Result<Value, String> {
        if let Some(result) = self.try_call_vm_binary_operator_method(left, op, right) {
            return result;
        }

        match (left, right) {
            (Value::Int(a), Value::Int(b)) => match op {
                "+" | "-" | "*" | "/" | "%" => {
                    Value::checked_int_arithmetic(*a, op, *b).map(Value::Int)
                }
                _ => Err(Self::invalid_binary_operation(op, left, right)),
            },
            (Value::Float(a), Value::Float(b)) => match op {
                "+" | "-" | "*" | "/" | "%" => {
                    Value::checked_float_arithmetic(*a, op, *b).map(Value::Float)
                }
                _ => Err(Self::invalid_binary_operation(op, left, right)),
            },
            (Value::Int(a), Value::Float(b)) => match op {
                "+" | "-" | "*" | "/" | "%" => {
                    Value::checked_float_arithmetic(*a as f64, op, *b).map(Value::Float)
                }
                _ => Err(Self::invalid_binary_operation(op, left, right)),
            },
            (Value::Float(a), Value::Int(b)) => match op {
                "+" | "-" | "*" | "/" | "%" => {
                    Value::checked_float_arithmetic(*a, op, *b as f64).map(Value::Float)
                }
                _ => Err(Self::invalid_binary_operation(op, left, right)),
            },
            (Value::Str(a), Value::Str(b)) if op == "+" => {
                let mut result = a.clone();
                Self::append_text(&mut result, b);
                Ok(Value::Str(result))
            }
            _ => Err(Self::invalid_binary_operation(op, left, right)),
        }
    }

    /// Unary operation
    pub(crate) fn unary_op(&mut self, op: &str, value: &Value) -> Result<Value, String> {
        if let Some(result) = self.try_call_vm_unary_operator_method(value, op) {
            return result;
        }

        match (op, value) {
            ("-", Value::Int(n)) => {
                n.checked_neg().map(Value::Int).ok_or_else(|| format!("Integer overflow: -({})", n))
            }
            ("-", Value::Float(f)) => Ok(Value::Float(-f)),
            ("!", Value::Bool(b)) => Ok(Value::Bool(!b)),
            _ => Err(format!("Invalid unary operation: {} {:?}", op, value)),
        }
    }

    /// Comparison operation
    pub(crate) fn compare_op(
        &mut self,
        left: &Value,
        op: &str,
        right: &Value,
    ) -> Result<Value, String> {
        if let Some(result) = self.try_call_vm_binary_operator_method(left, op, right) {
            return result;
        }
        Value::compare_order(left, op, right).map(Value::Bool)
    }

    /// Check if value is truthy
    fn is_truthy(&self, value: &Value) -> bool {
        value.is_truthy()
    }

    /// Check if two values are equal
    fn values_equal(&self, left: &Value, right: &Value) -> bool {
        Value::equals(left, right)
    }

    /// Match a pattern against a value
    fn match_pattern(
        &mut self,
        pattern: &Pattern,
        value: &Value,
        binding_kind: BytecodeBindingKind,
    ) -> Result<bool, String> {
        match pattern {
            Pattern::Identifier(name) => {
                self.bind_pattern_name(name, value.clone(), binding_kind);
                Ok(true)
            }

            Pattern::Ignore => Ok(true),

            Pattern::Array { elements, rest } => {
                if let Value::Array(arr) = value {
                    if rest.is_none() && arr.len() != elements.len() {
                        return Ok(false);
                    }

                    if arr.len() < elements.len() {
                        return Ok(false);
                    }

                    for (index, element_pattern) in elements.iter().enumerate() {
                        if !self.match_pattern(element_pattern, &arr[index], binding_kind)? {
                            return Ok(false);
                        }
                    }

                    if let Some(rest_name) = rest {
                        let rest_values = arr[elements.len()..].to_vec();
                        self.bind_pattern_name(
                            rest_name,
                            Value::Array(std::sync::Arc::new(rest_values)),
                            binding_kind,
                        );
                    }

                    Ok(true)
                } else {
                    Ok(false)
                }
            }

            Pattern::Dict { keys, rest } => match value {
                Value::Dict(dict) => {
                    for key in keys {
                        let Some(dict_value) = dict.get(key.as_str()) else {
                            return Ok(false);
                        };
                        self.bind_pattern_name(key, dict_value.clone(), binding_kind);
                    }

                    if let Some(rest_name) = rest {
                        let mut rest_dict = DictMap::default();
                        for (key, dict_value) in dict.iter() {
                            if !keys.iter().any(|existing| existing.as_str() == key.as_ref()) {
                                rest_dict.insert(key.clone(), dict_value.clone());
                            }
                        }
                        self.bind_pattern_name(
                            rest_name,
                            Value::Dict(std::sync::Arc::new(rest_dict)),
                            binding_kind,
                        );
                    }

                    Ok(true)
                }
                Value::FixedDict { keys: dict_keys, values } => {
                    for key in keys {
                        let key_index =
                            dict_keys.iter().position(|dict_key| dict_key.as_ref() == key.as_str());
                        let Some(index) = key_index else {
                            return Ok(false);
                        };
                        self.bind_pattern_name(key, values[index].clone(), binding_kind);
                    }

                    if let Some(rest_name) = rest {
                        let mut rest_dict = DictMap::default();
                        for (dict_key, dict_value) in dict_keys.iter().zip(values.iter()) {
                            if !keys.iter().any(|existing| existing.as_str() == dict_key.as_ref()) {
                                rest_dict.insert(dict_key.clone(), dict_value.clone());
                            }
                        }
                        self.bind_pattern_name(
                            rest_name,
                            Value::Dict(std::sync::Arc::new(rest_dict)),
                            binding_kind,
                        );
                    }

                    Ok(true)
                }
                _ => Ok(false),
            },
        }
    }

    fn match_case_pattern(&mut self, pattern: &str, value: &Value) -> bool {
        let (case_tag, binding_name) = if let Some(open_paren) = pattern.find('(') {
            if pattern.ends_with(')') {
                let tag = pattern[..open_paren].trim();
                let binding = pattern[open_paren + 1..pattern.len() - 1].trim();
                if !binding.is_empty() {
                    (tag.to_string(), Some(binding.to_string()))
                } else {
                    (tag.to_string(), None)
                }
            } else {
                (pattern.trim().to_string(), None)
            }
        } else {
            (pattern.trim().to_string(), None)
        };

        match value {
            Value::Result { is_ok, value } => {
                let short_tag = if *is_ok { "Ok" } else { "Err" };
                let full_tag = format!("Result::{}", short_tag);
                if case_tag == short_tag || case_tag == full_tag {
                    if let Some(name) = binding_name {
                        self.bind_pattern_name(
                            name.as_str(),
                            (**value).clone(),
                            BytecodeBindingKind::Mutable,
                        );
                    }
                    true
                } else {
                    false
                }
            }
            Value::Option { is_some, value } => {
                let short_tag = if *is_some { "Some" } else { "None" };
                let full_tag = format!("Option::{}", short_tag);
                if case_tag == short_tag || case_tag == full_tag {
                    if let Some(name) = binding_name {
                        if *is_some {
                            self.bind_pattern_name(
                                name.as_str(),
                                (**value).clone(),
                                BytecodeBindingKind::Mutable,
                            );
                        }
                    }
                    true
                } else {
                    false
                }
            }
            Value::Tagged { tag, fields } => {
                if case_tag == *tag {
                    if let Some(name) = binding_name {
                        if let Some(bound) = fields.get("$0") {
                            self.bind_pattern_name(
                                name.as_str(),
                                bound.clone(),
                                BytecodeBindingKind::Mutable,
                            );
                        }
                    }
                    true
                } else {
                    false
                }
            }
            Value::Enum(enum_name) => case_tag == *enum_name,
            Value::Str(s) => case_tag == s.as_ref().as_str(),
            Value::Float(n) => case_tag == n.to_string(),
            _ => false,
        }
    }

    fn bind_pattern_name(&mut self, name: &str, value: Value, binding_kind: BytecodeBindingKind) {
        if self.call_frames.len() <= 1 {
            self.globals.lock().unwrap().define_with_kind(
                name.to_string(),
                value.clone(),
                Self::env_binding_kind(binding_kind),
            );
        }

        if let Some(frame) = self.call_frames.last_mut() {
            frame.locals_binding_kinds.insert(name.to_string(), binding_kind);
            frame.locals.insert(name.to_string(), value);
        }
    }

    /// Resume through the ordinary dispatcher, restoring every caller-owned
    /// execution field on success, exhaustion and language error.
    pub fn generator_next(&mut self, generator: Value) -> Result<Value, String> {
        measurement::add(Metric::GeneratorResumes, 1);
        let Value::BytecodeGenerator { state } = generator else {
            return Err("generator_next() requires a BytecodeGenerator".to_owned());
        };
        if self.generator_resume_depth >= 32 {
            return Err("Maximum generator resume depth of 32 exceeded".to_owned());
        }
        let (continuation, policy) = {
            let mut state = state.try_lock().map_err(|_| "Generator is already being resumed")?;
            if state.running {
                return Err("Generator is already being resumed".to_owned());
            }
            if let Some(error) = &state.failure {
                return Err(error.clone());
            }
            if state.is_exhausted {
                return Ok(Value::Option { is_some: false, value: Box::new(Value::Null) });
            }
            if !std::sync::Weak::ptr_eq(&state.globals, &Arc::downgrade(&self.globals)) {
                return Err("Generator belongs to a different runtime environment".to_owned());
            }
            let continuation =
                state.continuation.take().ok_or("Generator continuation is missing")?;
            state.running = true;
            (continuation, state.policy.intersection(self.interpreter.capability_policy()))
        };
        let caller = self.save_execution_state();
        let caller_policy = self.interpreter.capability_policy().clone();
        let caller_mode = self.generator_mode;
        let caller_yield = self.generator_yielded.take();
        let caller_cooperative = self.cooperative_suspend_enabled;
        let caller_skip = self.skip_execute_reset_once;
        let caller_jit = self.jit_enabled;
        let caller_scopes = self
            .globals
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .swap_local_scopes(continuation.scopes);
        self.ip = continuation.ip;
        self.stack = continuation.stack;
        self.call_frames = continuation.frames;
        self.chunk = continuation.chunk;
        self.upvalues = continuation.upvalues;
        self.exception_handlers = continuation.handlers;
        self.function_call_stack = continuation.function_stack;
        self.recursion_depth = self.call_frames.len();
        self.generator_mode = true;
        self.generator_resume_depth += 1;
        self.cooperative_suspend_enabled = false;
        self.skip_execute_reset_once = true;
        self.jit_enabled = false;
        self.interpreter.set_capability_policy(policy);
        // The continuation already owns the active chunk and the one-shot reset
        // guard tells `execute` to resume that loaded state. Passing another copy
        // cloned the complete instruction and constant vectors on every yield,
        // even though `execute` intentionally ignored the argument in this path.
        let result = self.execute(BytecodeChunk::new());
        let yielded = self.generator_yielded.take();
        let scopes =
            self.globals.lock().unwrap_or_else(|p| p.into_inner()).swap_local_scopes(caller_scopes);
        let next = if result.is_ok() && yielded.is_some() {
            Some(GeneratorContinuation {
                ip: self.ip,
                stack: std::mem::take(&mut self.stack),
                frames: std::mem::take(&mut self.call_frames),
                chunk: std::mem::replace(&mut self.chunk, BytecodeChunk::new()),
                upvalues: std::mem::take(&mut self.upvalues),
                handlers: std::mem::take(&mut self.exception_handlers),
                function_stack: std::mem::take(&mut self.function_call_stack),
                scopes,
            })
        } else {
            None
        };
        self.restore_execution_state(caller);
        self.interpreter.set_capability_policy(caller_policy);
        self.generator_mode = caller_mode;
        self.generator_yielded = caller_yield;
        self.generator_resume_depth -= 1;
        self.cooperative_suspend_enabled = caller_cooperative;
        self.skip_execute_reset_once = caller_skip;
        self.jit_enabled = caller_jit;
        {
            let mut state = state.lock().unwrap_or_else(|p| p.into_inner());
            state.running = false;
            state.ip = next.as_ref().map_or(0, |c| c.ip);
            state.is_exhausted = next.is_none();
            state.continuation = next;
            state.failure = result.as_ref().err().cloned();
        }
        result?;
        Ok(match yielded {
            Some(value) => Value::Option { is_some: true, value: Box::new(value) },
            None => Value::Option { is_some: false, value: Box::new(Value::Null) },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::Compiler;
    use crate::lexer;
    use crate::parser::Parser;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn script_globals_match_the_interpreter_and_stay_local() {
        let vm = VM::new_for_script();
        let globals = vm.globals.lock().unwrap();
        for scope in [&*globals, &vm.interpreter.env] {
            assert!(matches!(scope.get("PI"), Some(Value::Float(x)) if x == std::f64::consts::PI));
            assert!(matches!(scope.get("E"), Some(Value::Float(x)) if x == std::f64::consts::E));
            assert!(matches!(scope.get("null"), Some(Value::Null)));
        }
        let embedded = VM::new();
        let empty = embedded.globals.lock().unwrap();
        for name in ["PI", "E", "null"] {
            assert!(empty.get(name).is_none());
        }
    }

    #[cfg(feature = "runtime-jit")]
    #[test]
    fn native_private_rebind_ignores_only_caller_exception_handlers() {
        use crate::jit::{jit_enter_function, jit_leave_function, jit_release_rebind, VMContext};
        for native in [false, true] {
            let mut vm = VM::new();
            vm.exception_handlers.push(ExceptionHandlerFrame {
                catch_ip: 0,
                stack_offset: 0,
                frame_offset: 0,
                scope_depth: 0,
            });
            let mut ctx = VMContext::new_with_vm(
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &mut vm as *mut VM as *mut std::ffi::c_void,
            );
            if native {
                // SAFETY: ctx and its exclusive VM remain live; other views are null.
                // Preconditions: no VM borrow spans entry, and no cancellation/name pointer is set.
                // Postconditions: successful entry is paired with leave below.
                assert_eq!(unsafe { jit_enter_function(&mut ctx) }, 0);
            } else {
                ctx.owned_roots.enter().unwrap();
            }
            let (target, kind) =
                ctx.owned_roots.encode(Value::array(vec![Value::Int(1); 4096])).unwrap();
            let original = ctx.owned_roots.duplicate(target, kind).unwrap();
            let (function, function_kind) = ctx
                .owned_roots
                .encode(Value::BytecodeFunction {
                    chunk: BytecodeChunk::new(),
                    captured: HashMap::new(),
                    captured_binding_kinds: HashMap::new(),
                })
                .unwrap();
            assert_eq!(
                // SAFETY: roots and the exclusive VM belong to this live context.
                // Preconditions: location 1 uses validated current-scope root identities;
                // the private native frame has no same-invocation handler.
                // Postconditions: the operand root survives any eligible snapshot release.
                unsafe {
                    jit_release_rebind(
                        &mut ctx,
                        1,
                        target,
                        kind,
                        original,
                        kind,
                        1,
                        function,
                        function_kind,
                    )
                },
                0
            );
            let strong = match ctx.owned_roots.current_value_mut(original, kind).unwrap() {
                Value::Array(a) => Arc::strong_count(a),
                _ => panic!(),
            };
            assert_eq!(strong, if native { 1 } else { 2 }, "native={native}");
            assert_eq!(vm.exception_handlers.len(), 1);
            if native {
                // SAFETY: the live context/VM have no outstanding helper borrow.
                // Preconditions: native entry above succeeded exactly once.
                // Postconditions: that activation and its owned roots are released.
                unsafe { jit_leave_function(&mut ctx) };
            } else {
                ctx.owned_roots.leave().unwrap();
            }
        }
    }

    #[cfg(feature = "runtime-jit")]
    #[test]
    fn native_generator_steps_refresh_vm_views_after_success_and_failure() {
        use crate::jit::{jit_for_next, VMContext};
        for (fails, alias_globals) in [(false, false), (true, false), (false, true), (true, true)] {
            let env = Arc::new(Mutex::new(Interpreter::new().env));
            let mut vm = VM::new();
            vm.set_globals(env.clone());
            let source = if fails {
                "func* values() { missing } let instance := values()"
            } else {
                "func* values() { yield 7 } let instance := values()"
            };
            let parsed = Parser::new(lexer::tokenize(source).unwrap()).parse();
            vm.execute(Compiler::new().compile(&parsed).unwrap()).unwrap();
            vm.call_frames.push(CallFrame {
                return_ip: 0,
                stack_offset: 0,
                locals: HashMap::new(),
                locals_binding_kinds: HashMap::new(),
                local_slots: vec![Value::Int(11)],
                local_slot_binding_kinds: vec![BytecodeBindingKind::Mutable],
                local_slot_initialized: vec![true],
                captured: HashMap::new(),
                captured_binding_kinds: HashMap::new(),
                packed: Default::default(),
                captured_slots: Vec::new(),
                prev_chunk: None,
            });
            let generator = env.lock().unwrap().get("instance").unwrap();
            let mut own_locals = HashMap::new();
            let mut ctx =
                VMContext::new(std::ptr::null_mut(), &mut own_locals, std::ptr::null_mut());
            ctx.vm_ptr = (&mut vm as *mut VM).cast();
            ctx.vm_owned_views = true;
            let (globals, slots) = vm.native_context_views();
            ctx.globals_ptr = globals;
            if alias_globals {
                ctx.locals_ptr = globals;
            }
            ctx.local_slots_ptr = slots;
            // Force a scope relocation too, without dereferencing the stale view.
            {
                let mut environment = env.lock().unwrap();
                let mut relocated = Vec::with_capacity(environment.scopes.len() + 128);
                relocated.append(&mut environment.scopes);
                environment.scopes = relocated;
            }

            ctx.owned_roots.enter().unwrap();
            let (generator, kind) = ctx.owned_roots.encode(generator).unwrap();
            // SAFETY: the generator root and exclusive VM remain live for this callback.
            // Preconditions: no environment lock is held; deliberately stale VM views
            // are not dereferenced before generator restoration refreshes them.
            // Postconditions: success and error paths both replace the stale views.
            let result = unsafe {
                jit_for_next(&mut ctx, generator, kind, 0, crate::native_scalar::INTEGER)
            };
            assert_eq!(ctx.runtime_error.is_some(), fails);
            if !fails {
                assert_eq!(result, 7);
            }
            let (globals_after, slots_after) = vm.native_context_views();
            assert_ne!(slots, slots_after, "generator restoration must replace caller storage");
            assert_ne!(globals, globals_after, "fixture must relocate the scope vector");
            assert_eq!(ctx.globals_ptr, globals_after);
            assert_eq!(ctx.local_slots_ptr, slots_after);
            assert_eq!(
                ctx.locals_ptr,
                if alias_globals { globals_after } else { &mut own_locals as *mut _ }
            );
            assert!(matches!(vm.call_frames.last().unwrap().local_slots[0], Value::Int(11)));
            ctx.owned_roots.leave().unwrap();
        }
    }

    #[test]
    fn native_name_tables_remain_stable_across_cache_growth() {
        use std::hash::{Hash, Hasher};
        let mut vm = VM::new();
        let mut chunk = BytecodeChunk::new();
        chunk.name = Some("owner".into());
        chunk.params = vec!["argument".into()];
        chunk.local_names = vec!["slot_only".into()];
        for op in [
            OpCode::LoadVar("read".into()),
            OpCode::StoreVar("write".into()),
            OpCode::LoadGlobal("global_read".into()),
            OpCode::StoreGlobal("global_write".into()),
        ] {
            chunk.emit(op);
        }
        let names = vm.jit_function_names(&chunk);
        for index in 0..512 {
            let mut other = BytecodeChunk::new();
            other.name = Some(format!("callee_{index}"));
            vm.jit_function_names(&other);
        }
        assert!(Arc::ptr_eq(&names, &vm.jit_function_names(&chunk)));
        for name in ["argument", "slot_only", "read", "write", "global_read", "global_write"] {
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            name.hash(&mut hasher);
            assert_eq!(names.get(&hasher.finish()).map(String::as_str), Some(name));
        }
    }

    #[test]
    fn callback_bridges_do_not_initialize_discarded_module_loaders() {
        use crate::module::module_loader_initialization_count as count;
        let before = count();
        let _ordinary = VM::new();
        assert_eq!(count(), before + 1, "ordinary VMs retain normal module discovery");
        let script = compile_chunk("func read(x) { return x + 1 }");
        let chunk = script
            .constants
            .iter()
            .find_map(|constant| match constant {
                Constant::Function(chunk) => Some((**chunk).clone()),
                _ => None,
            })
            .unwrap();
        let function = Value::BytecodeFunction {
            chunk,
            captured: HashMap::new(),
            captured_binding_kinds: HashMap::new(),
        };
        for jit in [false, true] {
            if jit && !cfg!(feature = "runtime-jit") {
                continue;
            }
            let globals = Arc::new(Mutex::new(Environment::new()));
            let mut loader = crate::module::ModuleLoader::new();
            let initialized = count();
            let mut reused = VM::reusable_sync_callback(
                &function,
                globals.clone(),
                RuntimeCapabilityPolicy::trusted(),
                None,
                None,
                jit,
            )
            .unwrap();
            for args in [vec![Value::Int(5)], vec![], vec![Value::Int(5)]] {
                let fresh = VM::call_interpreter_callback(
                    function.clone(),
                    args.clone(),
                    globals.clone(),
                    RuntimeCapabilityPolicy::trusted(),
                    None,
                    None,
                    None,
                    jit,
                    &mut loader,
                );
                let repeated =
                    reused.call_reused_sync_callback(function.clone(), &args, &mut loader);
                if args.is_empty() {
                    assert!(fresh.is_err());
                    assert!(repeated.is_err());
                } else {
                    assert!(matches!(fresh, Ok(Value::Int(6))));
                    assert!(matches!(repeated, Ok(Value::Int(6))));
                }
                assert_eq!(count(), initialized, "callback initialized an unused loader");
            }
        }
    }

    #[test]
    fn callback_globals_are_not_copied_until_interpreter_fallback_needs_them() {
        let payload = Arc::new(vec![7_u8; 1024]);
        let mut globals = Environment::new();
        globals.define("payload".into(), Value::Bytes(Arc::clone(&payload)));
        globals.define("answer".into(), Value::Int(42));
        let globals = Arc::new(Mutex::new(globals));
        let mut vm = VM::new();
        let owners = Arc::strong_count(&payload);
        vm.set_callback_globals(Arc::clone(&globals));
        assert_eq!(Arc::strong_count(&payload), owners);
        assert!(vm.interpreter.env.get("payload").is_none());
        let function = Value::Function(
            vec![],
            crate::interpreter::LeakyFunctionBody::new(vec![crate::ast::Stmt::Return(Some(
                crate::ast::Expr::Identifier("answer".into()),
            ))]),
            None,
        );
        let result = vm.call_interpreter_callable(&function, vec![]).unwrap();
        assert!(matches!(result, Value::Int(42)));
        assert!(!vm.interpreter_env_pending);
        assert_eq!(Arc::strong_count(&payload), owners + 1);
    }

    #[test]
    fn cached_parameter_metadata_preserves_legacy_named_slots_after_code_edits() {
        let mut chunk = BytecodeChunk::new();
        chunk.params = vec!["x".into()];
        chunk.local_names = vec!["x".into()];
        chunk.local_count = 1;
        chunk.instructions = vec![OpCode::LoadVar("x".into()), OpCode::Return];
        assert!(chunk.uses_named_binding("x"));
        let mut slotted = chunk.clone();
        slotted.instructions[0] = OpCode::LoadLocal(0);
        for (code, named) in [(chunk, true), (slotted, false)] {
            let mut vm = VM::new();
            vm.call_bytecode_function(
                Value::BytecodeFunction {
                    chunk: code,
                    captured: HashMap::new(),
                    captured_binding_kinds: HashMap::new(),
                },
                vec![Value::Int(42)],
                vec![Value::Int(42)],
            )
            .unwrap();
            assert_eq!(vm.call_frames[0].locals.contains_key("x"), named);
            assert!(matches!(vm.call_frames[0].local_slots[0], Value::Int(42)));
        }
    }

    #[test]
    fn call_frames_share_the_suspended_callers_instruction_storage() {
        let mut vm = VM::new();
        vm.chunk.instructions = vec![OpCode::Nop; 1024];
        let caller_storage = vm.chunk.instructions.as_ptr();
        let mut callee = BytecodeChunk::new();
        callee.instructions = vec![OpCode::Return];
        let callee_storage = callee.instructions.as_ptr();
        vm.call_bytecode_function(
            Value::BytecodeFunction {
                chunk: callee,
                captured: HashMap::new(),
                captured_binding_kinds: HashMap::new(),
            },
            Vec::new(),
            Vec::new(),
        )
        .unwrap();
        assert_eq!(
            vm.call_frames[0].prev_chunk.as_ref().unwrap().instructions.as_ptr(),
            caller_storage
        );
        assert_eq!(vm.chunk.instructions.as_ptr(), callee_storage);
    }

    #[test]
    fn argument_only_native_calls_do_not_snapshot_unrelated_globals() {
        let mut vm = VM::new();
        let unrelated = Arc::new(vec![0_u8; 1024]);
        vm.globals.lock().unwrap().define("unrelated".into(), Value::Bytes(unrelated.clone()));
        let owners = Arc::strong_count(&unrelated);
        for _ in 0..100 {
            let result = vm
                .call_native_function_vm(
                    Value::NativeFunction("wrapping_add".into()),
                    vec![Value::Int(1), Value::Int(2)],
                )
                .unwrap();
            assert!(matches!(result, Value::Int(3)));
            assert_eq!(Arc::strong_count(&unrelated), owners);
        }
    }

    #[test]
    fn nesting_checks_walk_shared_allocations_without_exponential_expansion() {
        let mut tree = Value::array(vec![Value::Int(0)]);
        for _ in 0..40 {
            tree = Value::array(vec![tree.clone(), tree]);
        }
        let mut visits = 0;
        assert_eq!(VM::walk_value_nesting_depth(&tree, || visits += 1), 41);
        assert_eq!(visits, 82); // one root, two edges per level, one scalar
    }

    #[test]
    fn nesting_checks_revisit_shared_values_reached_on_deeper_paths() {
        let leaf = Value::array(vec![Value::Int(0)]);
        let deep = Value::array(vec![Value::array(vec![leaf.clone()])]);
        // Exercise both traversal orders; a pointer-only visited set would
        // incorrectly skip the deep occurrence after visiting the shallow one.
        for values in [vec![deep.clone(), leaf.clone()], vec![leaf, deep]] {
            assert_eq!(VM::value_nesting_depth(&Value::array(values)), 4);
        }
        let mut value = Value::array(vec![Value::Int(0)]);
        assert_eq!(VM::value_nesting_depth(&value), 1);
        let Value::Array(items) = &mut value else { unreachable!() };
        Arc::make_mut(items)[0] = Value::array(vec![Value::Int(0)]);
        assert_eq!(VM::value_nesting_depth(&value), 2);
    }

    /// Helper to compile and run Kujo code through the VM
    fn run_vm_code(code: &str) -> Result<Value, String> {
        let tokens = lexer::tokenize(code).map_err(|diagnostics| {
            diagnostics
                .first()
                .map(|diagnostic| diagnostic.message.clone())
                .unwrap_or_else(|| "unknown lexer error".to_string())
        })?;
        let mut parser = Parser::new(tokens);
        let ast = parser.parse();

        let mut compiler = Compiler::new();
        let chunk = compiler.compile(&ast)?;

        let mut vm = VM::new();
        // This helper returns the top-level value and has no scheduler driver.
        // Cooperative scheduling is tested by language_task_contracts and CLI
        // lifecycle contracts; await here must finish before returning a value.
        vm.cooperative_suspend_enabled = false;
        vm.execute(chunk)
    }

    #[test]
    fn singleton_dictionary_and_shared_string_reserve_for_actual_payloads() {
        let mut map = Value::Dict(Arc::new(DictMap::default()));
        VM::set_indexed_value(&mut map, Value::Int(0), Value::Null).unwrap();
        let Value::DenseIntDictInt(values) = &map else { panic!("expected dense storage") };
        assert_eq!(values.as_slice(), &[None]);
        assert!(values.capacity() <= 8);
        let snapshot = map.clone();
        for i in 1..1024 {
            VM::set_indexed_value(&mut map, Value::Int(i), Value::Int(i)).unwrap();
        }
        assert!(matches!(VM::get_indexed_value(&map, &Value::Int(1023)), Ok(Value::Int(1023))));
        assert!(VM::get_indexed_value(&snapshot, &Value::Int(1)).is_err());

        let original = Arc::new("α".repeat(2048));
        let mut text = original.clone();
        VM::append_text(&mut text, &original);
        assert_eq!(text.as_str(), "α".repeat(4096));
        assert!(text.capacity() <= 2 * text.len());
        let suffix = "β".repeat(8192);
        VM::append_text(&mut text, &suffix);
        assert!(text.ends_with(&suffix));
        assert!(text.capacity() <= 2 * text.len());
        assert_eq!(original.as_str(), "α".repeat(2048));
    }

    #[test]
    fn local_numeric_runs_commit_only_successful_pairs() {
        let mut vm = VM::new();
        let mut chunk = BytecodeChunk::new();
        chunk.local_count = 1;
        chunk.local_names.push("x".into());
        chunk.params.push("x".into());
        chunk.constants = vec![Constant::Int(2), Constant::Int(0)];
        chunk.instructions = vec![
            OpCode::LoadLocal(0),
            OpCode::LoadConst(0),
            OpCode::Mul,
            OpCode::LoadConst(1),
            OpCode::Div,
            OpCode::StoreLocal(0),
            OpCode::Pop,
        ];
        let function = Value::BytecodeFunction {
            chunk,
            captured: HashMap::new(),
            captured_binding_kinds: HashMap::new(),
        };
        vm.call_bytecode_function(function, vec![], vec![Value::Int(7)]).unwrap();
        assert!(vm.try_local_numeric(0));
        assert_eq!(vm.ip, 3);
        assert!(matches!(vm.stack.as_slice(), [Value::Int(14)]));
        assert!(matches!(vm.call_frames[0].local_slots[0], Value::Int(7)));
        vm.chunk.constants[1] = Constant::Int(2);
        vm.ip = 0;
        vm.stack.clear();
        assert!(vm.try_local_numeric(0));
        assert_eq!(vm.ip, 7);
        assert!(vm.stack.is_empty());
        assert!(matches!(vm.call_frames[0].local_slots[0], Value::Int(7)));
        vm.ip = 0;
        vm.call_frames[0].local_slots[0] = Value::Int(i64::MAX);
        assert!(!vm.try_local_numeric(0));
        assert_eq!(vm.ip, 0);
        assert!(vm.stack.is_empty());
    }

    #[test]
    fn local_numeric_runs_keep_fallbacks_and_handler_state() {
        let result = run_vm_code(
            r#"
            func chain(x, y) { return (x * 2 + y) % 5 }
            func count() {
                mut n := 0
                mut v := 1
                while n < 4 {
                    try { v = (v + 1) / n } except err { v += 2 }
                    n += 1
                }
                if v >= 1 { return v }
                return 0
            }
            return [chain(-5, 2), chain(3, 1.5), count()]
        "#,
        )
        .unwrap();
        assert!(matches!(result, Value::Array(a) if matches!(a.as_slice(),
            [Value::Int(-3), Value::Float(f), Value::Int(1)] if *f == 2.5)));
        let error = run_vm_code("func add(x) { return x + 1 } return add(9223372036854775807)")
            .unwrap_err();
        assert!(error.contains("Integer overflow"), "{error}");
    }

    #[test]
    fn stack_arguments_keep_caller_operands_order_and_aliases() {
        let result = run_vm_code(
            r#"
            func zero() { return 4 }
            func pair(x,y) { return x * 10 + y }
            func select(a,i) { return a[i] }
            func run_case(a) {
                mut total := 100 + pair(select(a,-1), zero())
                try { total += select(a,9) } except err { total += 1 }
                try { total += pair(2) } except err { total += 1 }
                return total + select({"x":5},"x") + select(a,0)
            }
            return run_case([1,2])
        "#,
        )
        .unwrap();
        assert!(matches!(result, Value::Int(132)), "{result:?}");
    }

    #[test]
    fn stack_arguments_unwind_only_the_call_window_at_depth_limit() {
        let mut vm = VM::new();
        vm.native_call_depth = runtime_limits::DEFAULT_MAX_VM_CALL_DEPTH;
        let mut chunk = BytecodeChunk::new();
        chunk.params.push("x".into());
        let function = Value::BytecodeFunction {
            chunk,
            captured: HashMap::new(),
            captured_binding_kinds: HashMap::new(),
        };
        vm.stack.extend([Value::Int(7), Value::Int(42)]);
        let error =
            vm.enter_bytecode_frame(function, vec![], FrameArguments::StackWindow(1)).unwrap_err();
        assert!(error.contains("Maximum VM call stack depth"));
        assert!(matches!(vm.stack.as_slice(), [Value::Int(7)]));
        assert!(vm.call_frames.is_empty());
    }

    #[test]
    fn literal_index_calls_preserve_utf8_and_conversion_failure_order() {
        let source = r#"
            func read_record(fields, row) {
                mut errors := 0
                try { to_int(fields[8]) } except e { errors += 1 }
                try { to_int(fields[1]) } except e { errors += 1 }
                try { byte_length(row["other"]) } except e { errors += 1 }
                try { byte_length(row["count"]) } except e { errors += 1 }
                return [to_int(fields[0]), byte_length(fields[1]), len(fields[1]),
                    to_float(row["id"]), row["count"], fields[-1], errors]
            }
            func override_reader(row) {
                func to_int(value) { return 99 }
                func byte_length(value) { return 41 }
                return to_int(row["id"]) + byte_length(row["id"])
            }
            let vals := ["  -42 ", "café", "end"]
            let obj := {"id":"1.5", "count":8}
            return to_json([read_record(vals, obj), override_reader(obj)])
        "#;
        let result = run_vm_code_with_natives(
            source,
            &["to_int", "to_float", "byte_length", "len", "to_json"],
        )
        .unwrap();
        assert!(
            matches!(result, Value::Str(text) if text.as_str() == r#"[[-42,5,4,1.5,8,"end",4],140]"#)
        );
        let error = run_vm_code_with_natives(
            "func missing(a) { return to_int(a[2]) } return missing([])",
            &["to_int"],
        )
        .unwrap_err();
        assert!(error.contains("Index out of bounds: 2"), "{error}");
    }

    #[test]
    fn borrowed_builtin_windows_preserve_types_shadowing_and_errors() {
        let code = r#"
            func inspect(data, delim) {
                let pieces := split(data, delim)
                let encoded := to_json(pieces)
                let decoded := parse_json(encoded)
                let f := contains
                return [len(data), contains(data, delim), contains(decoded,"β"), f(decoded,"x"), len(decoded)]
            }
            func custom() {
                func len(x) { return 41 }
                func contains(x,y) { return 7 }
                func to_json(x) { return 6 }
                let s := "ok"
                return len(s)+contains(s,"o")+to_json(s)
            }
            func update(i,key) {
                mut arr := [1,2]
                mut mapping := {"k":10}
                let old := arr
                arr[i] = 9
                mapping[key] = arr[i]
                mut caught := 0
                let fixed := [1]
                try { arr[5] = 0 } except err { caught += 1 }
                try { fixed[i] = 8 } except err { caught += 1 }
                try { contains(arr) } except err { caught += 1 }
                try { parse_json(key) } except err { caught += 1 }
                return [arr[i], old[i], mapping[key], caught]
            }
            return to_json([inspect("a β"," "), custom(), update(-1,"k"), [1,...[2,3],...[4], []]])
        "#;
        let result =
            run_vm_code_with_natives(code, &["len", "split", "contains", "to_json", "parse_json"])
                .unwrap();
        assert!(
            matches!(result, Value::Str(text) if text.as_str() == "[[3,1,true,false,2],54,[9,2,9,4],[1,2,3,4,[]]]")
        );
    }

    #[test]
    fn counted_array_and_direct_native_windows_keep_outer_operands() {
        let mut chunk = BytecodeChunk::new();
        chunk.constants = vec![Constant::Int(41), Constant::Int(5)];
        chunk.instructions = vec![
            OpCode::LoadConst(0),
            OpCode::PushArrayMarker,
            OpCode::LoadConst(1),
            OpCode::MakeArray(3),
            OpCode::CallNative("len".into(), 1),
            OpCode::Add,
            OpCode::Return,
        ];
        assert!(matches!(VM::new().execute(chunk), Ok(Value::Int(42))));
        for (op, diagnostic) in [
            (OpCode::MakeArray(1), "Stack underflow in MakeArray"),
            (OpCode::MakeArrayFromMarker, "Missing array marker in MakeArrayFromMarker"),
        ] {
            let mut chunk = BytecodeChunk::new();
            chunk.emit(op);
            assert_eq!(VM::new().execute(chunk).unwrap_err(), diagnostic);
        }
    }

    #[test]
    fn map_bridge_fused_calls_follow_bindings_and_array_boundaries() {
        let code = r#"func trim(s) { return s + "!" }
            func transform(xs) {
                out := []
                for x in xs { out = push(out,trim(x)) }
                return out
            }
            return to_json(map([[],[" a ","b"]],transform))"#;
        let result =
            run_vm_code_with_natives(code, &["map", "to_json", "push", "__vm_for_iterable"])
                .unwrap();
        assert!(matches!(result,Value::Str(v) if v.as_str()==r#"[[],[" a !","b!"]]"#));
    }

    #[test]
    fn map_bridge_flat_depth_matches_the_full_walk() {
        for values in [
            vec![],
            vec![Value::Int(1), Value::Str(Arc::new("ok".into()))],
            vec![Value::array(vec![Value::Int(1)])],
            vec![Value::Null; 17],
        ] {
            let keys = Arc::new((0..values.len()).map(|n| Arc::from(n.to_string())).collect());
            for value in
                [Value::array(values.clone()), Value::FixedDict { keys, values: values.into() }]
            {
                assert_eq!(Value::nesting_depth(&value), Value::walk_nesting_depth(&value, || {}));
            }
        }
    }

    #[test]
    fn map_bridge_local_stores_keep_aliases_and_respect_shadowing() {
        let code = r#"func project(row) {
            saved := row
            row = trim(row)
            if row != "" { local := row
                row = local + "!" }
            return [saved,row]
        }
        return to_json(map([" a "," "],project))"#;
        let output = run_vm_code_with_natives(code, &["trim", "map", "to_json"]).unwrap();
        assert!(matches!(output,Value::Str(s) if s.as_str()==r#"[[" a ","a!"],[" ",""]]"#));
    }

    #[test]
    fn map_bridge_literals_are_copy_on_write_and_invalidate_on_edit() {
        let mut code = BytecodeChunk::new();
        code.constants.push(Constant::String("abc".into()));
        let original = code.clone();
        let mut value = code.string_literal(0);
        assert!(Arc::ptr_eq(&value, &original.string_literal(0)));
        Arc::make_mut(&mut value).push('x');
        code.constants[0] = Constant::String("def".into());
        assert_eq!(original.string_literal(0).as_str(), "abc");
        assert_eq!(code.string_literal(0).as_str(), "def");
        assert_eq!(value.as_str(), "abcx");
    }

    #[test]
    fn map_bridge_native_arguments_preserve_stack_and_errors() {
        let code = r#"func f(x) { return 5 + len(split(trim(x), ",")) }
            return to_json(map([" a,b ", "c", "x,,y"], f))"#;
        let names = &["map", "trim", "len", "split", "to_json"];
        let value = run_vm_code_with_natives(code, names).unwrap();
        assert!(matches!(value, Value::Str(s) if s.as_str() == "[7,6,8]"));
        assert!(run_vm_code_with_natives("return trim(1)", names).unwrap_err().contains("string"));
    }

    #[test]
    fn map_bridge_keeps_order_and_isolates_nested_calls() {
        let code = r#"
            func row(x) {
                values := []
                for n in map([x, x+1], func(v) { return v * 2 }) {
                    values = push(values, n)
                }
                return {"row":values}
            }
            return to_json(map([3,1,4], row))
        "#;
        let value = run_vm_code_with_natives(code, &["map", "push", "to_json"]).unwrap();
        assert!(
            matches!(value, Value::Str(s) if s.as_str() == r#"[{"row":[6,8]},{"row":[2,4]},{"row":[8,10]}]"#)
        );
    }

    #[test]
    fn map_bridge_propagates_failure_without_replaying() {
        let code = r#"
            func check(x) {
                if x == 2 { throw("map_stop") }
                return {"item":x}
            }
            return map([1,2,3], check)
        "#;
        assert!(run_vm_code_with_natives(code, &["map"]).unwrap_err().contains("map_stop"));
    }

    fn run_vm_code_with_natives(code: &str, native_names: &[&str]) -> Result<Value, String> {
        let tokens = lexer::tokenize(code).map_err(|diagnostics| {
            diagnostics
                .first()
                .map(|diagnostic| diagnostic.message.clone())
                .unwrap_or_else(|| "unknown lexer error".to_string())
        })?;
        let mut parser = Parser::new(tokens);
        let ast = parser.parse();

        let mut compiler = Compiler::new();
        let chunk = compiler.compile(&ast)?;

        let mut vm = VM::new();
        {
            let mut globals = vm.globals.lock().unwrap();
            for native_name in native_names {
                globals.define(
                    (*native_name).to_string(),
                    Value::NativeFunction((*native_name).to_string()),
                );
            }
        }

        vm.execute(chunk)
    }

    #[test]
    fn map_bridge_terminal_projection_requires_private_dead_input_and_native_output() {
        let mut vm = VM::new();
        let body =
            crate::parser::Parser::new(crate::lexer::tokenize(r#"return {"v":x["n"]}"#).unwrap())
                .parse();
        let f = Value::Function(
            vec!["x".into()],
            crate::interpreter::LeakyFunctionBody::new(body),
            Some(Arc::new(Mutex::new(Environment::new()))),
        );
        let mut env = Environment::new();
        env.define("project".into(), f);
        vm.set_globals(Arc::new(Mutex::new(env)));
        let src = r#"records := parse_json(data)
            print(to_json(map(records,project)))"#;
        vm.chunk = compile_chunk(src);
        vm.ip =
            vm.chunk.instructions.iter().position(|op| matches!(op, OpCode::Call(1))).unwrap() + 1;
        let mut args = [Value::str(format!("[{}]", vec![r#"{"n":12}"#; 160].join(",")))];
        assert!(vm.try_terminal_projection(&mut args).is_none());
        vm.disposable_cli = true;
        vm.ip -= 2;
        vm.stack.push(args[0].clone());
        assert!(!vm.try_named_native_call(None).unwrap());
        assert_eq!(vm.stack.len(), 1);
        vm.stack.clear();
        vm.ip += 2;
        let Some((Value::Str(s), 8)) = vm.try_terminal_projection(&mut args) else {
            panic!("{:?}", vm.chunk.instructions)
        };
        assert_eq!(s.as_str(), format!("[{}]", vec![r#"{"v":12}"#; 160].join(",")));
        let shared = vm.globals.clone();
        assert!(vm.try_terminal_projection(&mut args).is_none());
        drop(shared);
        vm.chunk = compile_chunk(&format!("{src}\nprint(records)"));
        assert!(vm.try_terminal_projection(&mut args).is_none());
        vm.chunk = compile_chunk(src);
        vm.globals.lock().unwrap().define("print".into(), Value::Int(9));
        assert!(vm.try_terminal_projection(&mut args).is_none());
    }

    #[test]
    fn map_bridge_terminal_sort_keeps_signed_boundaries_and_rejects_non_integers() {
        let mut vm = VM::new();
        vm.set_globals(Arc::new(Mutex::new(Environment::new())));
        vm.disposable_cli = true;
        vm.chunk = compile_chunk("xs := parse_json(data)\nprint(to_json(sort(xs)))");
        vm.ip =
            vm.chunk.instructions.iter().position(|op| matches!(op, OpCode::Call(1))).unwrap() + 1;
        let probe = |s: &str| {
            vm.try_terminal_projection(&mut [Value::str(format!("{}{}", " ".repeat(1024), s))])
        };
        let Some((Value::Str(s), 7)) = probe("[9223372036854775807,-9223372036854775808,7,7]")
        else {
            panic!()
        };
        assert_eq!(s.as_str(), "[-9223372036854775808,7,7,9223372036854775807]");
        for input in
            ["[-0]", "[0.0]", "[9223372036854775808]", "[1,null]", "[1]true", "[true]", "{}"]
        {
            assert!(probe(input).is_none(), "{input}");
        }
    }

    fn compile_chunk(code: &str) -> BytecodeChunk {
        let tokens = lexer::tokenize(code).expect("test source should tokenize");
        let mut parser = Parser::new(tokens);
        let ast = parser.parse();
        let mut compiler = Compiler::new();
        compiler.compile(&ast).expect("compile should succeed")
    }

    #[test]
    fn named_script_capture_reads_live_environment_storage() {
        let mut chunk = compile_chunk("func read() { return item } return read()");
        let child = chunk
            .constants
            .iter_mut()
            .find_map(|constant| match constant {
                Constant::Function(child) => Some(child),
                _ => None,
            })
            .expect("compiled function");
        child.upvalues = vec!["item".into()];
        child.capture_sources = Some(vec![CaptureSource::Named("item".into())]);
        let mut env = Environment::new();
        env.define("item".into(), Value::Int(11));
        env.push_scope();
        env.define("item".into(), Value::Int(7));
        let owner = Arc::new(Mutex::new(env));
        let env = Environment::capture_activation(&owner);
        let mut vm = VM::new();
        vm.set_globals(Arc::new(Mutex::new(env)));
        let result = vm.execute(chunk);
        assert!(matches!(result, Ok(Value::Int(7))), "unexpected result: {result:?}");
    }

    #[test]
    fn test_vm_resolves_builtin_functions_lazily() {
        let result = run_vm_code(r#"return len("abc")"#)
            .expect("VM should resolve builtins without eagerly populated globals");
        assert!(matches!(result, Value::Int(3)));
    }

    #[test]
    fn test_vm_builtin_assignment_preserves_global_binding_semantics() {
        let result = run_vm_code(
            r#"
            func replace_builtin() {
                len = 7
                return len
            }

            return replace_builtin()
            "#,
        )
        .expect("assignment to a builtin name should retain its global semantics");
        assert!(matches!(result, Value::Int(7)));
    }

    #[cfg(feature = "runtime-jit")]
    #[test]
    fn automatic_private_workers_and_unsupported_outer_loop_leave_backend_cold() {
        let mut vm = VM::new();
        vm.enable_auto_jit();
        let program = compile_chunk(
            r#"
            func next_value(n, seed) {
                mut x := seed
                mut i := 0
                while i < n { x = (x * 7 + i) % 97 i += 1 }
                return x
            }
            mut sum := 0
            mut i := 0
            while i < 3000 {
                if i >= 0 { sum += next_value(512, 13) }
                i += 1
            }
            return sum
        "#,
        );
        let expected = (0..512).fold(13i64, |x, i| (x * 7 + i) % 97);
        assert!(matches!(vm.execute(program), Ok(Value::Int(n)) if n==expected*3000));
        assert!(vm.jit_compiler.is_none());
    }

    #[test]
    fn cold_auto_skips_initialization_and_a_failed_hot_entry_stays_on_vm() {
        let mut vm = VM::new();
        vm.enable_auto_jit();
        REJECT_NEXT_COMPILER.with(|flag| flag.set(true));
        assert!(matches!(vm.execute(compile_chunk("return 42")), Ok(Value::Int(42))));
        assert!(REJECT_NEXT_COMPILER.with(|flag| flag.get()));
        assert!(vm.jit_compiler.is_none());
        let hot = compile_chunk("mut i := 0 while i < 40000 { i += 1 } return i");
        assert!(matches!(vm.execute(hot), Ok(Value::Int(40000))));
        assert!(!REJECT_NEXT_COMPILER.with(|flag| flag.get()));
        assert!(!vm.jit_enabled());
        assert!(!vm.ensure_jit_compiler());
        assert!(vm.jit_compiler.is_none());
    }

    #[test]
    fn test_jit_is_disabled_by_default() {
        let vm = VM::new();
        assert!(!vm.jit_enabled(), "JIT should require explicit opt-in");
    }

    #[test]
    fn test_vm_for_numeric_iteration_matches_interpreter_range_contract() {
        let int_result = run_vm_code_with_natives(
            r#"
            total := 0
            for i in 3 {
                total := total + i
            }
            return total
            "#,
            &["len", "__vm_for_iterable"],
        )
        .expect("VM should execute integer for-range");
        assert!(matches!(int_result, Value::Int(3)));

        let float_result = run_vm_code_with_natives(
            r#"
            total := 0
            for i in 3.9 {
                total := total + i
            }
            return total
            "#,
            &["len", "__vm_for_iterable"],
        )
        .expect("VM should execute float for-range");
        assert!(matches!(float_result, Value::Int(3)));
    }

    #[test]
    fn field_resolution_preserves_member_precedence_and_receiver_markers() {
        let value = Value::Struct {
            name: "Widget".into(),
            fields: HashMap::from([("value".into(), Value::Int(7))]).into(),
        };
        let (field, receiver) =
            VM::get_field_value(&value, "value", |_| panic!("field shadowed method lookup"))
                .unwrap();
        assert!(matches!(field, Value::Int(7)));
        assert!(receiver.is_none());
        let (method, receiver) = VM::get_field_value(&value, "method", |name| {
            assert_eq!(name, "Widget.method");
            Some(Value::NativeFunction("fixture".into()))
        })
        .unwrap();
        assert!(matches!(method, Value::NativeFunction(name) if name == "fixture"));
        assert!(receiver.is_none());
        assert_eq!(
            VM::get_field_value(&value, "missing", |_| None).unwrap_err(),
            "Field not found: missing"
        );
        let parser = Value::Struct {
            name: "ArgParser".into(),
            fields: HashMap::from([("help".into(), Value::Int(99))]).into(),
        };
        let (method, receiver) =
            VM::get_field_value(&parser, "help", |_| panic!("marker must precede lookup")).unwrap();
        assert!(
            matches!(method, Value::NativeFunction(name) if name == "__arg_parser_method_help")
        );
        assert!(Value::equals(&receiver.unwrap(), &parser));
        assert!(VM::get_field_value(&Value::Int(7), "field", |_| None)
            .unwrap_err()
            .contains("non-struct value"));
    }

    #[cfg(feature = "runtime-jit")]
    #[test]
    fn test_validate_jit_supported_surfaces_reports_unsupported_opcode() {
        let chunk = compile_chunk(
            r#"
            values := [1, 2, 3]
            expanded := [...values]
            return expanded[0]
            "#,
        );

        let vm = VM::new();
        let error =
            vm.validate_jit_supported_surfaces(&chunk).expect_err("array spread remains VM-only");
        assert!(error.contains("unsupported opcode"));
        assert!(error.contains("PushArrayMarker") || error.contains("MakeArrayFromMarker"));
    }

    #[test]
    fn test_jit_supported_arithmetic_program_executes_when_enabled() {
        let chunk = compile_chunk(
            r#"
            return (1 + 2) * 5
            "#,
        );

        let mut vm = VM::new();
        vm.set_jit_enabled(true);
        vm.validate_jit_supported_surfaces(&chunk)
            .expect("pure arithmetic script should be JIT-compatible");

        match vm.execute(chunk) {
            Ok(Value::Int(value)) => assert_eq!(value, 15),
            Ok(other) => panic!("Expected int 15, got {:?}", other),
            Err(error) => panic!("Expected success, got VM error: {}", error),
        }
    }

    #[cfg(feature = "runtime-jit")]
    #[test]
    fn test_jit_supported_function_call_path_matches_interpreter_result() {
        let chunk = compile_chunk(
            r#"
            func inc(x) {
                return x + 1
            }

            return inc(41)
            "#,
        );

        let function_chunk = chunk
            .constants
            .iter()
            .find_map(|constant| match constant {
                Constant::Function(function_chunk) => Some((**function_chunk).clone()),
                _ => None,
            })
            .expect("expected compiled function constant");

        let mut vm = VM::new();
        vm.set_jit_enabled(true);

        let compiled = vm
            .jit_compile_bytecode_function(&Value::BytecodeFunction {
                chunk: function_chunk,
                captured: HashMap::new(),
                captured_binding_kinds: HashMap::new(),
            })
            .expect("jit compilation attempt should not hard-fail");
        assert!(compiled, "expected JIT to compile supported function chunk");

        match vm.execute(chunk) {
            Ok(Value::Int(value)) => assert_eq!(value, 42),
            Ok(other) => panic!("Expected int 42, got {:?}", other),
            Err(error) => panic!("Expected success, got VM error: {}", error),
        }
    }

    #[test]
    fn reused_callbacks_release_temporary_interpreter_collection_aliases() {
        let mut chunk = BytecodeChunk::new();
        chunk.name = Some("iterator_callback".into());
        chunk.params = vec!["input".into()];
        chunk.constants.push(Constant::Int(7));
        chunk.emit(OpCode::LoadVar("input".into()));
        // MakeIterator explicitly materializes the interpreter environment.
        chunk.emit(OpCode::MakeIterator);
        chunk.emit(OpCode::Pop);
        chunk.emit(OpCode::LoadConst(0));
        chunk.emit(OpCode::Return);
        let function = Value::BytecodeFunction {
            chunk,
            captured: HashMap::new(),
            captured_binding_kinds: HashMap::new(),
        };
        for jit in [false, true] {
            if jit && !cfg!(feature = "runtime-jit") {
                continue;
            }
            let retained = Arc::new(vec![Value::Int(99)]);
            let input = Arc::new(vec![Value::Int(3)]);
            let mut environment = Environment::new();
            environment.define("retained".into(), Value::Array(retained.clone()));
            let mut vm = VM::reusable_sync_callback(
                &function,
                Arc::new(Mutex::new(environment)),
                RuntimeCapabilityPolicy::default(),
                None,
                None,
                jit,
            )
            .unwrap();
            assert!(vm.callback_needs_interpreter_state);
            let mut loader = crate::module::ModuleLoader::default();
            for _ in 0..3 {
                let result = vm
                    .call_reused_sync_callback(
                        function.clone(),
                        &[Value::Array(input.clone())],
                        &mut loader,
                    )
                    .unwrap();
                assert!(matches!(result, Value::Int(7)));
                assert_eq!(Arc::strong_count(&retained), 2, "temporary global snapshot retained");
                assert_eq!(Arc::strong_count(&input), 1, "callback argument retained");
                assert!(vm.interpreter_env_pending);
            }
        }
    }

    #[cfg(feature = "runtime-jit")]
    #[test]
    fn reused_callbacks_keep_one_inline_call_site() {
        let script = compile_chunk("func read(x) { return x + 1 }");
        let chunk = script
            .constants
            .iter()
            .find_map(|constant| match constant {
                Constant::Function(chunk) => Some((**chunk).clone()),
                _ => None,
            })
            .unwrap();
        let function = Value::BytecodeFunction {
            chunk,
            captured: HashMap::new(),
            captured_binding_kinds: HashMap::new(),
        };
        let mut vm = VM::reusable_sync_callback(
            &function,
            Arc::new(Mutex::new(Environment::new())),
            RuntimeCapabilityPolicy::default(),
            None,
            None,
            true,
        )
        .unwrap();
        assert!(!vm.callback_needs_interpreter_state);
        let mut module_loader = crate::module::ModuleLoader::default();
        let mut wrapper_id = None;
        for _ in 0..200 {
            let result = vm
                .call_reused_sync_callback(function.clone(), &[Value::Int(5)], &mut module_loader)
                .unwrap();
            assert!(matches!(result, Value::Int(6)));
            let id = vm.chunk.code_identity();
            assert_eq!(*wrapper_id.get_or_insert(id), id);
            assert!(vm.inline_cache.len() <= 1);
        }
        assert_eq!(vm.inline_cache.len(), 1);
        assert_eq!(vm.compiled_functions.len(), 1);
        assert!(vm.call_reused_sync_callback(function, &[], &mut module_loader).is_err());
    }

    #[cfg(feature = "runtime-jit")]
    #[test]
    fn same_name_functions_compile_and_dispatch_independently() {
        let mut vm = VM::new();
        vm.set_jit_enabled(true);
        let mut functions = Vec::new();
        for source in ["func read(x) { return x + 1 }", "func read(x) { return x + 2 }"] {
            let script = compile_chunk(source);
            let chunk = script
                .constants
                .iter()
                .find_map(|constant| match constant {
                    Constant::Function(chunk) => Some((**chunk).clone()),
                    _ => None,
                })
                .unwrap();
            let function = Value::BytecodeFunction {
                chunk,
                captured: HashMap::new(),
                captured_binding_kinds: HashMap::new(),
            };
            assert!(vm.jit_compile_bytecode_function(&function).unwrap());
            functions.push(function);
        }
        assert_eq!(
            vm.compiled_functions.len(),
            2,
            "both bodies must compile, not silently fall back"
        );
        assert_eq!(vm.compiled_fn_info.len(), 2);
        for _ in 0..4 {
            for (index, function) in functions.iter().enumerate() {
                let result =
                    vm.call_function_from_jit(function.clone(), vec![Value::Int(5)]).unwrap();
                assert!(matches!(result, Value::Int(value) if value == 6 + index as i64));
            }
        }
    }

    #[cfg(feature = "runtime-jit")]
    #[test]
    fn native_callbacks_promote_hot_helpers_and_loop_helpers() {
        for (source, threshold) in [
            ("func helper(a) { return a[0] }", JIT_FUNCTION_THRESHOLD),
            ("func helper(a) { mut n := 0; mut i := 0; while i < 3 { n += a[0]; i += 1 }; return n }", 1),
        ] {
            let chunk = compile_chunk(source);
            let function_chunk = chunk.constants.iter().find_map(|c| match c {
                Constant::Function(f) => Some((**f).clone()), _ => None,
            }).unwrap();
            let code_id = function_chunk.code_identity();
            let function = Value::BytecodeFunction { chunk: function_chunk, captured: HashMap::new(), captured_binding_kinds: HashMap::new() };
            let mut vm = VM::new();
            vm.set_jit_enabled(true);
            let snapshot = Arc::new(vec![Value::Int(7)]);
            for call in 1..=threshold+2 {
                let result = vm.call_function_from_jit(function.clone(), vec![Value::Array(snapshot.clone())]).unwrap();
                assert!(matches!(result, Value::Int(n) if n == if threshold==1 {21} else {7}));
                assert_eq!(vm.compiled_functions.contains_key(&code_id), call>=threshold);
                assert!(matches!(snapshot[0],Value::Int(7)));
            }
            // Invalid arity remains a language error after native promotion.
            assert!(vm.call_function_from_jit(function, vec![]).is_err());
        }
    }

    #[test]
    fn frame_slot_pool_has_fixed_retention_limits() {
        let mut vm = VM::new();
        let make_function = |count| {
            let mut chunk = BytecodeChunk::new();
            chunk.local_count = count;
            Value::BytecodeFunction {
                chunk,
                captured: HashMap::new(),
                captured_binding_kinds: HashMap::new(),
            }
        };
        for _ in 0..40 {
            vm.call_bytecode_function(make_function(1), Vec::new(), Vec::new()).unwrap();
        }
        for _ in 0..40 {
            vm.pop_call_frame().unwrap();
        }
        assert_eq!(vm.frame_slot_pool.len(), 32);
        vm.call_bytecode_function(make_function(257), Vec::new(), Vec::new()).unwrap();
        vm.pop_call_frame().unwrap();
        assert_eq!(vm.frame_slot_pool.len(), 31, "oversized frame was retained");
        for storage in &vm.frame_slot_pool {
            assert!(storage.values.is_empty() && storage.values.capacity() <= 256);
            assert!(storage.kinds.is_empty() && storage.kinds.capacity() <= 256);
            assert!(storage.initialized.is_empty() && storage.initialized.capacity() <= 256);
        }
    }

    #[test]
    fn frame_slot_pool_releases_values_and_resets_metadata() {
        let mut vm = VM::new();
        let mut chunk = BytecodeChunk::new();
        chunk.name = Some("frame".into());
        chunk.params.push("x".into());
        chunk.local_names.push("x".into());
        chunk.local_count = 1;
        chunk.local_binding_kinds.push(BytecodeBindingKind::LetImmutable);
        let function = Value::BytecodeFunction {
            chunk: chunk.clone(),
            captured: HashMap::new(),
            captured_binding_kinds: HashMap::new(),
        };
        let value = Arc::new(vec![Value::Int(7)]);
        let weak = Arc::downgrade(&value);
        vm.call_bytecode_function(function, Vec::new(), vec![Value::Array(value)]).unwrap();
        let pointer = vm.call_frames.last().unwrap().local_slots.as_ptr();
        let retired = vm.pop_call_frame().unwrap();
        assert!(retired.local_slots.is_empty());
        assert!(weak.upgrade().is_none(), "pool retained an argument");
        let storage = vm.take_frame_slots(&chunk);
        assert_eq!(storage.values.as_ptr(), pointer);
        assert!(matches!(storage.values[0], Value::Null));
        assert_eq!(storage.kinds, vec![BytecodeBindingKind::LetImmutable]);
        assert_eq!(storage.initialized, vec![false]);
        let active = vm.take_frame_slots(&chunk);
        assert_ne!(active.values.as_ptr(), storage.values.as_ptr());
        assert!(vm.frame_slot_pool.is_empty());
    }

    #[cfg(feature = "runtime-jit")]
    #[test]
    fn native_argument_pool_is_empty_bounded_and_exclusive() {
        let mut vm = VM::new();
        // SAFETY: exclusive VM with no native execution or outstanding pool borrow.
        let first = unsafe { VM::take_native_arguments(&mut vm, 3) };
        let pointer = first.as_ptr();
        // SAFETY: first owns its buffer; it holds no borrow into the exclusive pool.
        let second = unsafe { VM::take_native_arguments(&mut vm, 3) };
        assert_ne!(pointer, second.as_ptr(), "active buffers must not alias");
        VM::recycle_native_arguments(&mut vm.native_argument_pool, first);
        // SAFETY: recycling finished; the live pool has no outstanding borrow.
        let mut reused = unsafe { VM::take_native_arguments(&mut vm, 3) };
        assert_eq!(reused.as_ptr(), pointer);
        assert!(reused.is_empty());
        let value = Arc::new(vec![Value::Int(7)]);
        let weak = Arc::downgrade(&value);
        reused.push(Value::Array(value));
        VM::recycle_native_arguments(&mut vm.native_argument_pool, reused);
        assert!(weak.upgrade().is_none(), "pool retained an argument");
        VM::recycle_native_arguments(&mut vm.native_argument_pool, second);
        let before = vm.native_argument_pool.len();
        VM::recycle_native_arguments(&mut vm.native_argument_pool, Vec::with_capacity(257));
        VM::recycle_native_arguments(&mut vm.native_argument_pool, Vec::new());
        assert_eq!(vm.native_argument_pool.len(), before);
        for _ in 0..64 {
            VM::recycle_native_arguments(&mut vm.native_argument_pool, Vec::with_capacity(1));
        }
        assert_eq!(vm.native_argument_pool.len(), 32);
        assert!(vm.native_argument_pool.iter().all(|v| v.is_empty() && v.capacity() <= 256));

        let retained = vm.native_argument_pool.last().unwrap().as_ptr();
        let mut stack = vec![Value::NativeFunction("to_int".into()), Value::Int(7)];
        let mut context =
            crate::jit::VMContext::new(&mut stack, std::ptr::null_mut(), std::ptr::null_mut());
        context.vm_ptr = (&mut vm as *mut VM).cast();
        // SAFETY: context, independent stack and VM are live and exclusively held.
        assert_eq!(unsafe { crate::jit::jit_call_function(&mut context, std::ptr::null(), 1) }, 0);
        assert!(context.runtime_error.is_none());
        assert!(matches!(stack.as_slice(), [Value::Int(7)]));
        assert_eq!(vm.native_argument_pool.len(), 32, "builtin consumed a reusable buffer");
        assert_eq!(vm.native_argument_pool.last().unwrap().as_ptr(), retained);
    }

    #[cfg(feature = "runtime-jit")]
    #[test]
    fn builtin_argument_buffer_recycles_on_success_and_error() {
        let mut vm = VM::new();
        for name in ["len", "dict"] {
            // SAFETY: VM and its pool are exclusively held; the prior call returned
            // before the next extraction, and extracted buffers are independently owned.
            let mut args = unsafe { VM::take_native_arguments(&mut vm, 1) };
            let pointer = args.as_ptr();
            let array = Arc::new(vec![Value::Int(7)]);
            let weak = Arc::downgrade(&array);
            args.push(Value::Array(array));
            let result = vm.call_native_function_vm(Value::NativeFunction(name.into()), args);
            if name == "len" {
                assert!(matches!(result, Ok(Value::Int(1))));
            } else {
                assert!(result.unwrap_err().contains("expects 0 arguments"));
            }
            assert!(weak.upgrade().is_none(), "builtin pool retained an argument");
            assert_eq!(vm.native_argument_pool.len(), 1);
            assert!(vm.native_argument_pool[0].is_empty());
            assert_eq!(vm.native_argument_pool[0].as_ptr(), pointer);
        }
    }

    #[cfg(feature = "runtime-jit")]
    #[test]
    fn compiled_callback_reuses_empty_roots_after_success_and_error() {
        let chunk = compile_chunk(
            "func update(input, index) { mut data := input; data[index] = 9; return data }",
        );
        let function_chunk = chunk
            .constants
            .iter()
            .find_map(|c| match c {
                Constant::Function(f) => Some((**f).clone()),
                _ => None,
            })
            .unwrap();
        let function = Value::BytecodeFunction {
            chunk: function_chunk,
            captured: HashMap::new(),
            captured_binding_kinds: HashMap::new(),
        };
        let mut vm = VM::new();
        vm.set_jit_enabled(true);
        assert!(vm.jit_compile_bytecode_function(&function).unwrap());
        let snapshot = Arc::new(vec![Value::Int(7)]);
        let mut capacity = None;
        let mut last_identity = 0;
        for index in [0, 99, 0, -99, 0].into_iter().cycle().take(100) {
            let result = vm.call_function_from_jit(
                function.clone(),
                vec![Value::Array(snapshot.clone()), Value::Int(index)],
            );
            if index == 0 {
                assert!(
                    matches!(result.unwrap(), Value::Array(a) if matches!(a[0], Value::Int(9)))
                );
            } else {
                assert!(result.is_err());
            }
            assert!(matches!(snapshot[0], Value::Int(7)));
            assert_eq!(Arc::strong_count(&snapshot), 1, "pool retained a value");
            assert!(!vm.native_argument_pool.is_empty());
            assert!(vm.native_argument_pool.len() <= 32);
            assert!(vm.native_argument_pool.iter().all(|v| v.is_empty() && v.capacity() <= 256));
            assert_eq!(vm.native_root_pool.len(), 1);
            let roots = &vm.native_root_pool[0];
            assert!(roots.is_reusable());
            assert!(roots.issued_handles() > last_identity);
            last_identity = roots.issued_handles();
            let state = roots.storage_state();
            assert_eq!(*capacity.get_or_insert(state), state, "capacity grew after warmup");
        }
    }

    #[cfg(feature = "runtime-jit")]
    #[test]
    fn compiled_callback_consumes_unique_collection_arguments() {
        let chunk = compile_chunk(
            r#"
            func replace_first(input) {
                mut data := input
                data[0] = 9
                return data
            }
        "#,
        );
        let function_chunk = chunk
            .constants
            .iter()
            .find_map(|constant| match constant {
                Constant::Function(function) => Some((**function).clone()),
                _ => None,
            })
            .unwrap();
        let function = Value::BytecodeFunction {
            chunk: function_chunk,
            captured: HashMap::new(),
            captured_binding_kinds: HashMap::new(),
        };
        let mut vm = VM::new();
        vm.set_jit_enabled(true);
        assert!(vm.jit_compile_bytecode_function(&function).unwrap());
        for width in [8, 1024] {
            for shared in [false, true] {
                let values = Arc::new(vec![Value::Int(7); width]);
                let pointer = values.as_ptr();
                let snapshot = shared.then(|| values.clone());
                let result = vm
                    .call_function_from_jit(function.clone(), vec![Value::Array(values)])
                    .unwrap();
                let Value::Array(result) = result else { panic!("expected array") };
                assert!(matches!(result[0], Value::Int(9)));
                assert!(result[1..].iter().all(|v| matches!(v, Value::Int(7))));
                if let Some(snapshot) = snapshot {
                    assert_ne!(result.as_ptr(), pointer);
                    assert!(snapshot.iter().all(|v| matches!(v, Value::Int(7))));
                } else {
                    assert_eq!(result.as_ptr(), pointer, "unique argument copied at width {width}");
                }
            }
        }
    }

    #[cfg(feature = "runtime-jit")]
    #[test]
    fn compiled_positional_admission_preserves_named_parameter_fallback() {
        let chunk = compile_chunk(
            r#"
            func positional(a) { return a }
            func named(a) { a = [11]; return a }
        "#,
        );
        assert_eq!(
            chunk.constants.iter().filter(|c| matches!(c, Constant::Function(_))).count(),
            2
        );
        for constant in &chunk.constants {
            let Constant::Function(function_chunk) = constant else { continue };
            let name = function_chunk.name.as_deref().unwrap();
            let mut compiler = crate::jit::JitCompiler::new().unwrap();
            let info = compiler.compile_function_with_info(function_chunk, name).unwrap();
            assert_eq!(info.supports_positional_arguments, name == "positional", "{name}");
            let function = Value::BytecodeFunction {
                chunk: (**function_chunk).clone(),
                captured: HashMap::new(),
                captured_binding_kinds: HashMap::new(),
            };
            let mut vm = VM::new();
            vm.set_jit_enabled(true);
            assert!(vm.jit_compile_bytecode_function(&function).unwrap());
            let result = vm
                .call_function_from_jit(function, vec![Value::array(vec![Value::Int(7)])])
                .unwrap();
            let expected = if name == "positional" { 7 } else { 11 };
            assert!(Value::equals(&result, &Value::array(vec![Value::Int(expected)])));
        }
    }

    #[test]
    fn test_async_function_definition() {
        let code = r#"
            async func fetch_data(id) {
                return "Data for ID";
            }
            
            let promise = fetch_data(42);
            return await promise;
        "#;

        match run_vm_code(code) {
            Ok(Value::Str(s)) => assert_eq!(s.as_ref(), "Data for ID"),
            Ok(other) => panic!("Expected string, got: {:?}", other),
            Err(e) => panic!("VM error: {}", e),
        }
    }

    #[test]
    fn test_save_restore_execution_state_round_trip() {
        let mut vm = VM::new();

        let mut snapshot_chunk = BytecodeChunk::new();
        snapshot_chunk.name = Some("snapshot_chunk".to_string());
        snapshot_chunk.instructions.push(OpCode::Return);

        vm.ip = 7;
        vm.stack = vec![Value::Int(99), Value::Bool(true)];
        vm.chunk = snapshot_chunk.clone();
        vm.upvalues =
            vec![Upvalue { value: Arc::new(Mutex::new(Value::Int(123))), is_closed: true }];
        vm.exception_handlers = vec![ExceptionHandlerFrame {
            catch_ip: 19,
            stack_offset: 2,
            frame_offset: 1,
            scope_depth: 1,
        }];
        vm.function_call_stack = vec!["outer".to_string(), "inner".to_string()];
        vm.function_call_counts.insert(1, 42);
        vm.recursion_depth = 3;
        vm.max_recursion_depth = 5;
        vm.int_key_cache.insert(7, Arc::from("7"));
        vm.jit_obj_stack = vec![Value::Str(Arc::new("jit-object".to_string()))];

        let mut frame_chunk = BytecodeChunk::new();
        frame_chunk.name = Some("frame_chunk".to_string());
        vm.call_frames.push(CallFrame {
            return_ip: 11,
            stack_offset: 1,
            locals: HashMap::from([("local_x".to_string(), Value::Int(10))]),
            locals_binding_kinds: HashMap::from([(
                "local_x".to_string(),
                BytecodeBindingKind::Mutable,
            )]),
            local_slots: vec![Value::Int(10), Value::Bool(false)],
            local_slot_binding_kinds: vec![
                BytecodeBindingKind::Mutable,
                BytecodeBindingKind::Mutable,
            ],
            local_slot_initialized: vec![true, true],
            captured: HashMap::new(),
            captured_binding_kinds: HashMap::new(),
            packed: Default::default(),
            captured_slots: Vec::new(),
            prev_chunk: Some(frame_chunk),
        });

        {
            let mut globals = vm.globals.lock().unwrap();
            globals.define("saved_var".to_string(), Value::Int(314));
        }

        let snapshot = vm.save_execution_state();

        vm.ip = 0;
        vm.stack.clear();
        vm.call_frames.clear();
        vm.chunk = BytecodeChunk::new();
        vm.upvalues.clear();
        vm.exception_handlers.clear();
        vm.function_call_stack.clear();
        vm.function_call_counts.clear();
        vm.recursion_depth = 0;
        vm.max_recursion_depth = 0;
        vm.int_key_cache.clear();
        vm.jit_obj_stack.clear();
        vm.set_globals(Arc::new(Mutex::new(Environment::new())));

        vm.restore_execution_state(snapshot);

        assert_eq!(vm.ip, 7);
        assert_eq!(vm.stack.len(), 2);
        assert!(matches!(vm.stack.first(), Some(Value::Int(99))));
        assert!(matches!(vm.stack.get(1), Some(Value::Bool(true))));
        assert_eq!(vm.call_frames.len(), 1);
        assert_eq!(vm.call_frames[0].return_ip, 11);
        assert_eq!(vm.call_frames[0].stack_offset, 1);
        assert!(matches!(vm.call_frames[0].locals.get("local_x"), Some(Value::Int(10))));
        assert_eq!(vm.call_frames[0].local_slots.len(), 2);
        assert_eq!(vm.chunk.name.as_deref(), Some("snapshot_chunk"));
        assert_eq!(vm.upvalues.len(), 1);
        assert!(vm.upvalues[0].is_closed);
        assert_eq!(vm.exception_handlers.len(), 1);
        assert_eq!(vm.exception_handlers[0].catch_ip, 19);
        assert_eq!(vm.function_call_stack, vec!["outer".to_string(), "inner".to_string()]);
        assert_eq!(vm.function_call_counts.get(&1), Some(&42));
        assert_eq!(vm.recursion_depth, 3);
        assert_eq!(vm.max_recursion_depth, 5);
        assert_eq!(vm.int_key_cache.get(&7), Some(&Arc::from("7")));
        assert_eq!(vm.jit_obj_stack.len(), 1);
        match vm.jit_obj_stack.first() {
            Some(Value::Str(s)) => assert_eq!(s.as_ref(), "jit-object"),
            other => panic!("Expected Value::Str for jit_obj_stack[0], got: {:?}", other),
        }
        let globals = vm.globals.lock().unwrap();
        assert!(matches!(globals.get("saved_var"), Some(Value::Int(314))));
    }

    #[test]
    fn test_execution_snapshot_isolated_from_mutations_after_save() {
        let mut vm = VM::new();
        vm.ip = 2;
        vm.stack.push(Value::Int(1));
        vm.function_call_stack.push("original".to_string());

        let snapshot = vm.save_execution_state();

        vm.ip = 99;
        vm.stack.push(Value::Int(2));
        vm.function_call_stack.push("mutated".to_string());

        assert_eq!(snapshot.ip, 2);
        assert_eq!(snapshot.stack.len(), 1);
        assert!(matches!(snapshot.stack.first(), Some(Value::Int(1))));
        assert_eq!(snapshot.function_call_stack, vec!["original".to_string()]);
    }

    #[test]
    fn test_restore_execution_state_replaces_globals_reference() {
        let mut vm = VM::new();

        let snapshot_globals = Arc::new(Mutex::new(Environment::new()));
        {
            let mut globals = snapshot_globals.lock().unwrap();
            globals.define("from_snapshot".to_string(), Value::Int(88));
        }

        let snapshot = VmExecutionSnapshot {
            ip: 0,
            stack: Vec::new(),
            call_frames: Vec::new(),
            chunk: BytecodeChunk::new(),
            upvalues: Vec::new(),
            exception_handlers: Vec::new(),
            function_call_stack: Vec::new(),
            function_call_counts: HashMap::new(),
            recursion_depth: 0,
            max_recursion_depth: 0,
            int_key_cache: HashMap::new(),
            jit_obj_stack: Vec::new(),
            globals: Arc::clone(&snapshot_globals),
        };

        vm.set_globals(Arc::new(Mutex::new(Environment::new())));
        {
            let mut globals = vm.globals.lock().unwrap();
            globals.define("other".to_string(), Value::Int(1));
        }

        vm.restore_execution_state(snapshot);

        let globals = vm.globals.lock().unwrap();
        assert!(matches!(globals.get("from_snapshot"), Some(Value::Int(88))));
        assert!(globals.get("other").is_none());
    }

    #[test]
    fn test_create_and_list_execution_context_ids() {
        let mut vm = VM::new();
        vm.ip = 10;
        let id_one = vm.create_execution_context_from_current();

        vm.ip = 20;
        let id_two = vm.create_execution_context_from_current();

        assert_ne!(id_one, id_two);
        assert_eq!(vm.active_execution_context_id(), Some(id_one));
        assert!(vm.has_execution_context(id_one));
        assert!(vm.has_execution_context(id_two));
        assert_eq!(vm.list_execution_context_ids(), vec![id_one, id_two]);
    }

    #[test]
    fn test_switch_execution_context_restores_target_and_saves_previous() {
        let mut vm = VM::new();

        vm.ip = 100;
        vm.stack = vec![Value::Int(1)];
        let snapshot_one = vm.save_execution_state();

        vm.ip = 200;
        vm.stack = vec![Value::Int(2)];
        let snapshot_two = vm.save_execution_state();

        let context_one = vm.create_execution_context(snapshot_one);
        let context_two = vm.create_execution_context(snapshot_two);

        vm.switch_execution_context(context_one).expect("switch to context_one should succeed");
        assert_eq!(vm.active_execution_context_id(), Some(context_one));
        assert_eq!(vm.ip, 100);
        assert!(matches!(vm.stack.first(), Some(Value::Int(1))));

        vm.ip = 150;
        vm.stack = vec![Value::Int(15)];

        vm.switch_execution_context(context_two).expect("switch to context_two should succeed");
        assert_eq!(vm.active_execution_context_id(), Some(context_two));
        assert_eq!(vm.ip, 200);
        assert!(matches!(vm.stack.first(), Some(Value::Int(2))));

        vm.switch_execution_context(context_one)
            .expect("switch back to context_one should succeed");
        assert_eq!(vm.active_execution_context_id(), Some(context_one));
        assert_eq!(vm.ip, 150);
        assert!(matches!(vm.stack.first(), Some(Value::Int(15))));
    }

    #[test]
    fn test_switch_execution_context_missing_context_returns_error() {
        let mut vm = VM::new();
        let error =
            vm.switch_execution_context(999).expect_err("switching to missing context should fail");
        assert!(error.contains("not found"));
    }

    #[test]
    fn test_remove_execution_context_rejects_active_context() {
        let mut vm = VM::new();
        vm.ip = 5;

        let active_context = vm.create_execution_context_from_current();
        let extra_context = vm.create_execution_context(vm.save_execution_state());

        let active_err = vm
            .remove_execution_context(active_context)
            .expect_err("active context removal should fail");
        assert!(active_err.contains("Cannot remove active"));

        vm.remove_execution_context(extra_context)
            .expect("non-active context removal should succeed");
        assert!(!vm.has_execution_context(extra_context));
    }

    #[test]
    fn test_execute_until_suspend_and_resume_for_pending_await() {
        let code = r#"
            p := async_sleep(25)
            await p
            return 7
        "#;

        let chunk = compile_chunk(code);

        let mut vm = VM::new();
        {
            let mut globals = vm.globals.lock().unwrap();
            globals.define(
                "async_sleep".to_string(),
                Value::NativeFunction("async_sleep".to_string()),
            );
        }
        let first_result =
            vm.execute_until_suspend(chunk).expect("cooperative execution should not error");

        let context_id = match first_result {
            VmExecutionResult::Suspended { context_id } => context_id,
            VmExecutionResult::Completed => {
                panic!("expected suspension for async_sleep await, got completion")
            }
        };

        let mut completed = false;
        for _ in 0..30 {
            thread::sleep(Duration::from_millis(3));
            match vm.resume_execution_context(context_id).expect("resume should not fail") {
                VmExecutionResult::Suspended { context_id: resumed_context_id } => {
                    assert_eq!(resumed_context_id, context_id);
                }
                VmExecutionResult::Completed => {
                    completed = true;
                    break;
                }
            }
        }

        assert!(completed, "execution did not complete after resume attempts");
    }

    #[test]
    fn test_execute_until_suspend_completes_without_pending_await() {
        let code = r#"
            return 42
        "#;

        let chunk = compile_chunk(code);

        let mut vm = VM::new();
        let result =
            vm.execute_until_suspend(chunk).expect("cooperative execution should not fail");

        assert!(matches!(result, VmExecutionResult::Completed));
    }

    #[test]
    fn test_resume_execution_context_removes_completed_context() {
        let code = r#"
            p := async_sleep(5)
            await p
            return 1
        "#;

        let chunk = compile_chunk(code);
        let mut vm = VM::new();
        {
            let mut globals = vm.globals.lock().unwrap();
            globals.define(
                "async_sleep".to_string(),
                Value::NativeFunction("async_sleep".to_string()),
            );
        }

        let suspended_context = match vm.execute_until_suspend(chunk).expect("initial run") {
            VmExecutionResult::Suspended { context_id } => context_id,
            VmExecutionResult::Completed => panic!("expected suspension"),
        };

        let mut done = false;
        for _ in 0..50 {
            thread::sleep(Duration::from_millis(2));
            match vm.resume_execution_context(suspended_context).expect("resume should not fail") {
                VmExecutionResult::Suspended { .. } => {}
                VmExecutionResult::Completed => {
                    done = true;
                    break;
                }
            }
        }

        assert!(done, "context did not complete in expected window");
        assert_eq!(vm.pending_execution_context_count(), 0);
        assert!(!vm.has_execution_context(suspended_context));
        assert_eq!(vm.active_execution_context_id(), None);
    }

    #[test]
    fn test_run_scheduler_round_for_completed_contexts() {
        let mut vm = VM::new();

        let mut chunk_a = BytecodeChunk::new();
        chunk_a.name = Some("ctx_a".to_string());
        chunk_a.instructions = vec![OpCode::Return];

        let context_a = vm.create_execution_context(VmExecutionSnapshot {
            ip: 0,
            stack: vec![Value::Int(11)],
            call_frames: Vec::new(),
            chunk: chunk_a,
            upvalues: Vec::new(),
            exception_handlers: Vec::new(),
            function_call_stack: Vec::new(),
            function_call_counts: HashMap::new(),
            recursion_depth: 0,
            max_recursion_depth: 0,
            int_key_cache: HashMap::new(),
            jit_obj_stack: Vec::new(),
            globals: Arc::clone(&vm.globals),
        });

        let mut chunk_b = BytecodeChunk::new();
        chunk_b.name = Some("ctx_b".to_string());
        chunk_b.instructions = vec![OpCode::Return];

        let context_b = vm.create_execution_context(VmExecutionSnapshot {
            ip: 0,
            stack: vec![Value::Int(22)],
            call_frames: Vec::new(),
            chunk: chunk_b,
            upvalues: Vec::new(),
            exception_handlers: Vec::new(),
            function_call_stack: Vec::new(),
            function_call_counts: HashMap::new(),
            recursion_depth: 0,
            max_recursion_depth: 0,
            int_key_cache: HashMap::new(),
            jit_obj_stack: Vec::new(),
            globals: Arc::clone(&vm.globals),
        });

        let round_result = vm.run_scheduler_round().expect("scheduler round should succeed");

        assert_eq!(round_result.completed_contexts, 2);
        assert_eq!(round_result.pending_contexts, 0);
        assert!(!vm.has_execution_context(context_a));
        assert!(!vm.has_execution_context(context_b));
        assert_eq!(vm.pending_execution_context_count(), 0);
    }

    #[test]
    fn test_run_scheduler_until_complete_with_pending_async_contexts() {
        let code_one = r#"
            p := async_sleep(8)
            await p
            return 1
        "#;

        let code_two = r#"
            p := async_sleep(12)
            await p
            return 2
        "#;

        let chunk_one = compile_chunk(code_one);
        let chunk_two = compile_chunk(code_two);

        let mut vm = VM::new();
        {
            let mut globals = vm.globals.lock().unwrap();
            globals.define(
                "async_sleep".to_string(),
                Value::NativeFunction("async_sleep".to_string()),
            );
        }

        let context_one = match vm.execute_until_suspend(chunk_one).expect("chunk one run") {
            VmExecutionResult::Suspended { context_id } => context_id,
            VmExecutionResult::Completed => panic!("chunk one should suspend"),
        };

        let context_two = match vm.execute_until_suspend(chunk_two).expect("chunk two run") {
            VmExecutionResult::Suspended { context_id } => context_id,
            VmExecutionResult::Completed => panic!("chunk two should suspend"),
        };

        assert!(vm.has_execution_context(context_one));
        assert!(vm.has_execution_context(context_two));
        assert_eq!(vm.pending_execution_context_count(), 2);

        vm.run_scheduler_until_complete(300).expect("scheduler should complete both contexts");

        assert_eq!(vm.pending_execution_context_count(), 0);
        assert!(!vm.has_execution_context(context_one));
        assert!(!vm.has_execution_context(context_two));
        assert_eq!(vm.active_execution_context_id(), None);
    }

    #[test]
    fn test_run_scheduler_until_complete_with_timeout_with_pending_async_contexts() {
        let code_one = r#"
            p := async_sleep(8)
            await p
            return 1
        "#;

        let code_two = r#"
            p := async_sleep(12)
            await p
            return 2
        "#;

        let chunk_one = compile_chunk(code_one);
        let chunk_two = compile_chunk(code_two);

        let mut vm = VM::new();
        {
            let mut globals = vm.globals.lock().unwrap();
            globals.define(
                "async_sleep".to_string(),
                Value::NativeFunction("async_sleep".to_string()),
            );
        }

        let context_one = match vm.execute_until_suspend(chunk_one).expect("chunk one run") {
            VmExecutionResult::Suspended { context_id } => context_id,
            VmExecutionResult::Completed => panic!("chunk one should suspend"),
        };

        let context_two = match vm.execute_until_suspend(chunk_two).expect("chunk two run") {
            VmExecutionResult::Suspended { context_id } => context_id,
            VmExecutionResult::Completed => panic!("chunk two should suspend"),
        };

        assert!(vm.has_execution_context(context_one));
        assert!(vm.has_execution_context(context_two));
        assert_eq!(vm.pending_execution_context_count(), 2);

        vm.run_scheduler_until_complete_with_timeout(Duration::from_millis(300))
            .expect("scheduler should complete both contexts");

        assert_eq!(vm.pending_execution_context_count(), 0);
        assert!(!vm.has_execution_context(context_one));
        assert!(!vm.has_execution_context(context_two));
        assert_eq!(vm.active_execution_context_id(), None);
    }

    #[test]
    fn test_run_scheduler_until_complete_rejects_zero_rounds() {
        let mut vm = VM::new();
        let err = vm.run_scheduler_until_complete(0).expect_err("zero rounds should fail");
        assert!(err.contains("max_rounds"));
    }

    #[test]
    fn test_run_scheduler_until_complete_with_timeout_rejects_zero_timeout() {
        let mut vm = VM::new();
        let err = vm
            .run_scheduler_until_complete_with_timeout(Duration::from_millis(0))
            .expect_err("zero timeout should fail");
        assert!(err.contains("timeout"));
    }

    #[test]
    fn test_run_scheduler_until_complete_unbounded_completes_pending_async_context() {
        let chunk = compile_chunk(
            r#"
                p := async_sleep(12)
                await p
                return 7
            "#,
        );
        let mut vm = VM::new();
        {
            let mut globals = vm.globals.lock().unwrap();
            globals.define(
                "async_sleep".to_string(),
                Value::NativeFunction("async_sleep".to_string()),
            );
        }
        match vm.execute_until_suspend(chunk).expect("initial run") {
            VmExecutionResult::Suspended { .. } => {}
            VmExecutionResult::Completed => panic!("expected suspension"),
        }
        vm.run_scheduler_until_complete_unbounded()
            .expect("unbounded supervised scheduler should complete");
        assert_eq!(vm.pending_execution_context_count(), 0);
    }

    #[test]
    fn test_run_scheduler_round_reports_pending_for_unready_context() {
        let code = r#"
            p := async_sleep(40)
            await p
            return 9
        "#;

        let chunk = compile_chunk(code);
        let mut vm = VM::new();
        {
            let mut globals = vm.globals.lock().unwrap();
            globals.define(
                "async_sleep".to_string(),
                Value::NativeFunction("async_sleep".to_string()),
            );
        }

        let context_id = match vm.execute_until_suspend(chunk).expect("initial run") {
            VmExecutionResult::Suspended { context_id } => context_id,
            VmExecutionResult::Completed => panic!("expected suspension"),
        };

        let round_result = vm.run_scheduler_round().expect("scheduler round should succeed");
        assert_eq!(round_result.completed_contexts, 0);
        assert_eq!(round_result.pending_contexts, 1);
        assert!(vm.has_execution_context(context_id));
    }

    #[test]
    fn test_run_scheduler_until_complete_errors_when_round_budget_exhausted() {
        let code = r#"
            p := async_sleep(80)
            await p
            return 3
        "#;

        let chunk = compile_chunk(code);
        let mut vm = VM::new();
        {
            let mut globals = vm.globals.lock().unwrap();
            globals.define(
                "async_sleep".to_string(),
                Value::NativeFunction("async_sleep".to_string()),
            );
        }

        match vm.execute_until_suspend(chunk).expect("initial run") {
            VmExecutionResult::Suspended { .. } => {}
            VmExecutionResult::Completed => panic!("expected suspension"),
        }

        let err =
            vm.run_scheduler_until_complete(1).expect_err("single round should be insufficient");
        assert!(err.contains("did not complete"));
        assert!(err.contains("pending"));
    }

    #[test]
    fn test_run_scheduler_until_complete_with_timeout_errors_when_budget_exhausted() {
        let code = r#"
            p := async_sleep(80)
            await p
            return 3
        "#;

        let chunk = compile_chunk(code);
        let mut vm = VM::new();
        {
            let mut globals = vm.globals.lock().unwrap();
            globals.define(
                "async_sleep".to_string(),
                Value::NativeFunction("async_sleep".to_string()),
            );
        }

        match vm.execute_until_suspend(chunk).expect("initial run") {
            VmExecutionResult::Suspended { .. } => {}
            VmExecutionResult::Completed => panic!("expected suspension"),
        }

        let err = vm
            .run_scheduler_until_complete_with_timeout(Duration::from_millis(1))
            .expect_err("tiny timeout budget should be insufficient");
        assert!(err.contains("timed out"));
        assert!(err.contains("pending"));
    }

    #[test]
    fn test_simple_return() {
        let code = r#"
            func get_number() {
                return 42;
            }
            
            return get_number();
        "#;

        let result = run_vm_code(code);
        eprintln!("Simple return test: {:?}", result);

        match result {
            Ok(Value::Int(n)) => assert_eq!(n, 42),
            Ok(other) => panic!("Expected int 42, got: {:?}", other),
            Err(e) => panic!("VM error: {}", e),
        }
    }

    #[test]
    fn test_vm_to_json_serializes_fixed_dict_literals() {
        let code = r#"
            payload := {"title": "Kujo", "count": 2}
            return to_json(payload)
        "#;

        match run_vm_code_with_natives(code, &["to_json"]) {
            Ok(Value::Str(json)) => {
                let decoded: serde_json::Value =
                    serde_json::from_str(json.as_ref()).expect("serialized JSON should parse");
                assert_eq!(decoded["title"], serde_json::Value::String("Kujo".to_string()));
                assert_eq!(decoded["count"], serde_json::Value::Number(2.into()));
            }
            Ok(other) => panic!("Expected JSON string, got: {:?}", other),
            Err(e) => panic!("VM error: {}", e),
        }
    }

    #[test]
    fn test_vm_to_json_array_does_not_duplicate_entries() {
        let code = r#"
            values := [1, 2, 3]
            return to_json(values)
        "#;

        match run_vm_code_with_natives(code, &["to_json"]) {
            Ok(Value::Str(json)) => {
                let decoded: serde_json::Value =
                    serde_json::from_str(json.as_ref()).expect("serialized JSON should parse");
                let items = decoded.as_array().expect("serialized array should decode to an array");
                assert_eq!(items.len(), 3);
                assert_eq!(items[0], serde_json::Value::Number(1.into()));
                assert_eq!(items[1], serde_json::Value::Number(2.into()));
                assert_eq!(items[2], serde_json::Value::Number(3.into()));
            }
            Ok(other) => panic!("Expected JSON string, got: {:?}", other),
            Err(e) => panic!("VM error: {}", e),
        }
    }

    #[test]
    fn borrowed_dispatch_preserves_short_circuit_values_and_nested_stores() {
        let code = r#"
            func walk(rows) {
                mut sum := 0
                for row in rows {
                    for item in row {
                        if item == 0 || item == 4 { continue }
                        if item > 0 && item == 9 { break }
                        let value := item
                        sum += value
                    }
                }
                return sum
            }
            return walk([[0, 1, 4, 2], [], [3, 9, 8]])
        "#;
        assert!(matches!(run_vm_code(code), Ok(Value::Int(6))));
    }

    #[test]
    fn counted_stores_keep_snapshot_and_stop_at_noninteger_element() {
        let code = r#"
            func fill(a, end) {
                mut copy := a
                mut i := 0
                while i < end {
                    copy[i] = i
                    i = i + 1
                }
                return copy[1] + copy[2] + copy[3] + a[1]
            }
            return fill([10, 20, "three", 40], 4)
        "#;
        assert!(matches!(run_vm_code(code), Ok(Value::Int(26))));
    }

    #[test]
    fn counted_stores_resume_after_budget_and_preserve_overflow_order() {
        let code = r#"
            func fill() {
                mut a := [0]
                mut i := 0
                while i < 2051 {
                    a[0] = i
                    i += 2
                }
                let saved := a[0]
                i = 9223372036854775802
                try {
                    while i < 9223372036854775807 {
                        a[0] = i
                        i += 2
                    }
                } except e { return saved + (a[0] - 9223372036854775800) }
                return -1
            }
            return fill()
        "#;
        assert!(matches!(run_vm_code(code), Ok(Value::Int(2056))));
    }

    #[test]
    fn borrowed_constants_survive_index_hits_misses_and_catches() {
        let source = r#"
            func read(items) {
                let prefix := "ok"
                mut total := 10 + items[0]
                try { total = items[9] } except e { total += 20 }
                if prefix == "ok" { return total + 5 }
                return 0
            }
            return read([7])
        "#;
        assert!(matches!(run_vm_code(source), Ok(Value::Int(42))));
    }

    #[test]
    fn local_ops_push_retains_earlier_snapshots() {
        let code = r#"
            func extend(values, seed) {
                mut i := 0
                mut out := seed
                while i < len(values) {
                    let n := values[i]
                    out = push(out, n)
                    i += 1
                }
                return len(seed) + out[3]
            }
            return extend([2, 4, 6], [1])
        "#;
        assert!(matches!(run_vm_code_with_natives(code, &["push", "len"]), Ok(Value::Int(7))));
    }

    #[test]
    fn local_ops_respect_shadowed_push_and_length() {
        let code = r#"
            func push(xs, n) { return [n + 10] }
            func len(xs) { return 3 }
            func extend(values) {
                mut i := 0
                mut out := [0]
                while i < len(values) {
                    let n := values[i]
                    out = push(out, n)
                    i += 1
                }
                return out[0]
            }
            return extend([2, 4, 6, 8])
        "#;
        assert!(matches!(run_vm_code(code), Ok(Value::Int(16))));
    }

    #[test]
    fn local_ops_keep_array_snapshots_and_resume_on_mixed_values() {
        let code = r#"
            func change(rows, source, count) {
                mut copy := source
                mut i := 0
                mut sum := 0
                while i < count {
                    let x := source[i]
                    copy[i] = x
                    for item in rows[i] {
                        sum += item
                        copy[i] = sum
                    }
                    i += 1
                }
                return copy[1] + source[1] + copy[2]
            }
            return change([[1], [2, 3], [4.5]], [0, 10, 20], 3)
        "#;
        assert!(matches!(run_vm_code(code), Ok(Value::Float(26.5))));
    }

    #[test]
    fn local_ops_resume_bounds_failure_without_replaying_updates() {
        let code = r#"
            func fill(source, bound) {
                mut out := source
                mut i := 0
                try {
                    while i < bound {
                        out[i] = i
                        i += 1
                    }
                } except e { return i + out[2] + source[2] }
                return -1
            }
            return fill([8, 8, 8], 4)
        "#;
        assert!(matches!(run_vm_code(code), Ok(Value::Int(13))));
    }

    #[test]
    fn local_ops_overflow_keeps_last_valid_value() {
        let code = r#"
            func bump(items, bound) {
                mut i := 0
                mut n := 9223372036854775805
                try {
                    while i < bound {
                        let x := items[i]
                        n = n + 1
                        i += 1
                    }
                } except e { return i }
                return -1
            }
            return bump([0, 1, 2], 3)
        "#;
        assert!(matches!(run_vm_code(code), Ok(Value::Int(2))));
    }

    #[test]
    fn discarded_counter_updates_preserve_failed_stores_and_other_destinations() {
        let code = r#"
            func step(start) {
                mut i := start
                mut j := 0
                i += 3
                j = i + 4
                i -= 1
                mut full := 9223372036854775807
                try { full += 1 } except e {
                    if full == 9223372036854775807 { return j * 10 + i }
                }
                return -1
            }
            return step(2)
        "#;
        assert!(matches!(run_vm_code(code), Ok(Value::Int(94))));
    }

    #[test]
    fn local_integer_consumers_preserve_branch_edges_and_type_changes() {
        let code = r#"
            func count(limit) {
                mut i := 0
                mut n := 0
                mut bound := limit
                while i < bound {
                    i += 1
                    if i == 1 { continue }
                    if i == 3 { bound = 5.0 }
                    if i < 4 && i == 3 { n += 10 }
                    if i == 5 { break }
                    n += 1
                }
                return n
            }
            return count(8)
        "#;
        assert!(matches!(run_vm_code(code), Ok(Value::Int(13))));
    }

    #[test]
    fn local_array_indices_preserve_rhs_aliases_and_catch_bounds_errors() {
        let code = r#"
            func update(a, initial) {
                mut index := initial
                mut copy := a
                copy[index] = copy
                mut result := copy[index][index]
                index = 2
                try { copy[index] = 0 } except e { result += 10 }
                try { result = copy[index] } except e { result += 20 }
                return result + a[0]
            }
            return update([4, 7], 1)
        "#;
        assert!(matches!(run_vm_code(code), Ok(Value::Int(41))));
    }

    #[test]
    fn test_vm_string_len_and_indexing_use_character_counts() {
        let code = r#"
            s := "Free Tools → Plan"
            mut i := 0
            while i < len(s) {
                ch := s[i]
                i = i + 1
            }
            return "done"
        "#;

        match run_vm_code_with_natives(code, &["len"]) {
            Ok(Value::Str(result)) => assert_eq!(result.as_ref(), "done"),
            Ok(other) => panic!("Expected string result, got: {:?}", other),
            Err(e) => panic!("VM error: {}", e),
        }
    }

    #[test]
    fn test_vm_bytes_indexing_matches_interpreter() {
        let code = r#"
            data := bytes([0, 1, 2, 255])
            return [data[0], data[2], data[-1]]
        "#;

        match run_vm_code_with_natives(code, &["bytes"]) {
            Ok(Value::Array(values)) => {
                assert_eq!(values.len(), 3);
                assert!(matches!(values.first(), Some(Value::Int(0))));
                assert!(matches!(values.get(1), Some(Value::Int(2))));
                assert!(matches!(values.get(2), Some(Value::Int(255))));
            }
            Ok(other) => panic!("Expected byte values, got: {:?}", other),
            Err(e) => panic!("VM error: {}", e),
        }
    }

    #[test]
    fn test_vm_http_server_route_method_returns_updated_server() {
        let code = r#"
            server := http_server(4123)
            server := server.route("GET", "/health", func(req) {
                return http_response(200, "ok")
            })
            return server
        "#;

        let result = run_vm_code_with_natives(code, &["http_server", "http_response"]);
        #[cfg(not(feature = "runtime-network"))]
        assert_eq!(
            result.unwrap_err(),
            "Network native APIs are disabled in this build (enable the 'runtime-network' feature)"
        );
        #[cfg(feature = "runtime-network")]
        match result {
            Ok(Value::HttpServer { host, port, routes, .. }) => {
                assert_eq!(host, "0.0.0.0");
                assert_eq!(port, 4123);
                assert_eq!(routes.len(), 1);
                assert_eq!(routes[0].0, "GET");
                assert_eq!(routes[0].1, "/health");
            }
            Ok(other) => panic!("Expected HttpServer, got: {:?}", other),
            Err(e) => panic!("VM error: {}", e),
        }
    }

    #[test]
    fn test_vm_http_handler_wrapper_executes_lambda_response_correctly() {
        let code = r#"
            func with_cors(response) {
                response := set_header(response, "Access-Control-Allow-Origin", "*")
                response := set_header(response, "Access-Control-Allow-Methods", "GET, POST, PUT, PATCH, DELETE, OPTIONS")
                response := set_header(response, "Access-Control-Allow-Headers", "Content-Type, Authorization")
                return response
            }

            func api_json(status, payload) {
                return with_cors(json_response(status, payload))
            }

            return func(request) {
                return api_json(200, {
                    "service": "Kujo CRUD API Showcase",
                    "status_values": ["draft", "published", "archived"]
                })
            }
        "#;

        let chunk = compile_chunk(code);
        let mut vm = VM::new();
        {
            let mut globals = vm.globals.lock().unwrap();
            globals.define(
                "json_response".to_string(),
                Value::NativeFunction("json_response".to_string()),
            );
            globals
                .define("set_header".to_string(), Value::NativeFunction("set_header".to_string()));
        }

        let handler = vm.execute(chunk).expect("handler should compile and execute");

        let mut req_fields = DictMap::default();
        req_fields.insert("method".into(), Value::Str(Arc::new("GET".to_string())));
        req_fields.insert("path".into(), Value::Str(Arc::new("/".to_string())));
        req_fields.insert("body".into(), Value::Str(Arc::new(String::new())));
        req_fields.insert("params".into(), Value::Dict(Arc::new(DictMap::default())));
        req_fields.insert("headers".into(), Value::Dict(Arc::new(DictMap::default())));

        let result = vm.call_http_handler_vm(handler, Value::Dict(Arc::new(req_fields)));
        #[cfg(not(feature = "runtime-network"))]
        assert_eq!(
            result.unwrap_err(),
            "Network native APIs are disabled in this build (enable the 'runtime-network' feature)"
        );
        #[cfg(feature = "runtime-network")]
        match result {
            Ok(Value::HttpResponse { status, body, .. }) => {
                assert_eq!(status, 200);
                let body_text = String::from_utf8_lossy(&body);
                assert!(body_text.contains("\"service\":\"Kujo CRUD API Showcase\""));
                assert!(body_text.contains("\"status_values\""));
                assert!(body_text.contains("\"archived\""));
            }
            Ok(other) => panic!("Expected HttpResponse, got: {:?}", other),
            Err(e) => panic!("VM error: {}", e),
        }
    }

    #[test]
    fn test_async_await_basic() {
        let code = r#"
            async func get_number() {
                return 42;
            }
            
            let p = get_number();
            return await p;
        "#;

        let result = run_vm_code(code);
        eprintln!("Test result: {:?}", result);

        match result {
            Ok(Value::Int(n)) => assert_eq!(n, 42),
            Ok(other) => panic!("Expected int 42, got: {:?}", other),
            Err(e) => panic!("VM error: {}", e),
        }
    }

    #[test]
    fn test_async_multiple_await() {
        let code = r#"
            async func double(x) {
                return x * 2;
            }
            
            let p1 = double(5);
            let p2 = double(10);
            let p3 = double(15);
            
            let r1 = await p1;
            let r2 = await p2;
            let r3 = await p3;
            
            return r1 + r2 + r3;
        "#;

        match run_vm_code(code) {
            Ok(Value::Int(n)) => assert_eq!(n, 10 + 20 + 30),
            Ok(other) => panic!("Expected int 60, got: {:?}", other),
            Err(e) => panic!("VM error: {}", e),
        }
    }

    #[test]
    fn test_async_nested_calls() {
        let code = r#"
            async func inner(x) {
                return x + 10;
            }
            
            async func outer(x) {
                let p = inner(x);
                let result = await p;
                return result * 2;
            }
            
            let p = outer(5);
            return await p;
        "#;

        match run_vm_code(code) {
            Ok(Value::Int(n)) => assert_eq!(n, (5 + 10) * 2),
            Ok(other) => panic!("Expected int 30, got: {:?}", other),
            Err(e) => panic!("VM error: {}", e),
        }
    }

    #[test]
    fn test_async_with_computation() {
        let code = r#"
            async func calculate_sum(a, b, c) {
                let sum = a + b + c;
                return sum;
            }
            
            let promise = calculate_sum(10, 20, 30);
            return await promise;
        "#;

        match run_vm_code(code) {
            Ok(Value::Int(n)) => assert_eq!(n, 60),
            Ok(other) => panic!("Expected int 60, got: {:?}", other),
            Err(e) => panic!("VM error: {}", e),
        }
    }

    #[test]
    fn test_make_promise_opcode() {
        let code = r#"
            # Test MakePromise opcode (though not directly accessible in syntax)
            # We can test it indirectly through async functions
            async func simple() {
                return 123;
            }
            
            return await simple();
        "#;

        match run_vm_code(code) {
            Ok(Value::Int(n)) => assert_eq!(n, 123),
            Ok(other) => panic!("Expected int 123, got: {:?}", other),
            Err(e) => panic!("VM error: {}", e),
        }
    }

    #[test]
    fn test_async_promise_reuse() {
        let code = r#"
            async func get_value() {
                return 999;
            }
            
            let promise = get_value();
            
            # Await the same promise multiple times
            let first = await promise;
            let second = await promise;
            
            return first == second;
        "#;

        match run_vm_code(code) {
            Ok(Value::Bool(b)) => assert!(b, "Promise should return same value on multiple awaits"),
            Ok(other) => panic!("Expected bool true, got: {:?}", other),
            Err(e) => panic!("VM error: {}", e),
        }
    }

    #[test]
    fn test_await_non_promise() {
        let code = r#"
            # Awaiting a non-promise should just return the value
            let x = 42;
            return await x;
        "#;

        match run_vm_code(code) {
            Ok(Value::Int(n)) => assert_eq!(n, 42),
            Ok(other) => panic!("Expected int 42, got: {:?}", other),
            Err(e) => panic!("VM error: {}", e),
        }
    }

    #[test]
    fn test_sum_int_map_until_local_in_place_result() {
        let code = r#"
            n := 10000
            map := {}
            i := 0
            while i < n {
                map[i] := i * 2
                i := i + 1
            }

            sum := 0
            i := 0
            while i < n {
                sum := sum + map[i]
                i := i + 1
            }

            return sum
        "#;

        match run_vm_code(code) {
            Ok(Value::Int(n)) => assert_eq!(n, 99_990_000),
            Ok(other) => panic!("Expected int 99990000, got: {:?}", other),
            Err(e) => panic!("VM error: {}", e),
        }
    }

    #[test]
    fn test_sum_int_map_until_local_in_place_missing_key_errors() {
        let code = r#"
            map := {}
            map[0] := 1

            sum := 0
            i := 0
            n := 2

            while i < n {
                sum := sum + map[i]
                i := i + 1
            }

            return sum
        "#;

        match run_vm_code(code) {
            Ok(value) => panic!("Expected runtime error, got value: {:?}", value),
            Err(error) => assert!(error.contains("Missing map key")),
        }
    }

    #[test]
    fn test_vm_recursion_boundary_succeeds() {
        let code = r#"
            func countdown(n) {
                if n == 0 {
                    return 0
                }
                return 1 + countdown(n - 1)
            }

            return countdown(64)
        "#;

        match run_vm_code(code) {
            Ok(Value::Int(value)) => assert_eq!(value, 64),
            Ok(other) => panic!("Expected int 64, got: {:?}", other),
            Err(error) => panic!("Expected recursion boundary success, got VM error: {}", error),
        }
    }

    #[test]
    fn test_vm_recursion_exceeding_limit_errors() {
        let code = r#"
            func loop_forever(n) {
                return loop_forever(n + 1)
            }

            return loop_forever(0)
        "#;

        match run_vm_code(code) {
            Ok(value) => panic!("Expected call stack depth error, got value: {:?}", value),
            Err(error) => assert!(error.contains(&format!(
                "Maximum VM call stack depth of {} exceeded",
                runtime_limits::DEFAULT_MAX_VM_CALL_DEPTH
            ))),
        }
    }

    #[test]
    fn test_cooperative_suspend_enabled_by_default() {
        let vm = VM::new();
        // Cooperative suspend should be enabled by default
        assert!(vm.cooperative_suspend_enabled);
    }

    #[test]
    fn test_execute_until_suspend_with_single_awaiting_context() {
        let code = r#"
            p := async_sleep(50)
            await p
            return 42
        "#;

        let chunk = compile_chunk(code);
        let mut vm = VM::new();
        {
            let mut globals = vm.globals.lock().unwrap();
            globals.define(
                "async_sleep".to_string(),
                Value::NativeFunction("async_sleep".to_string()),
            );
        }

        // Initial execution should suspend
        let result = vm.execute_until_suspend(chunk).expect("execute_until_suspend should succeed");

        match result {
            VmExecutionResult::Suspended { context_id } => {
                // Verify the context was created
                assert!(vm.has_execution_context(context_id));
            }
            VmExecutionResult::Completed => {
                panic!("Expected suspension, but execution completed immediately")
            }
        }
    }

    #[test]
    fn test_cooperative_scheduler_resumes_and_completes_pending_await() {
        let code = r#"
            p := async_sleep(25)
            await p
            return 42
        "#;

        let chunk = compile_chunk(code);
        let mut vm = VM::new();
        {
            let mut globals = vm.globals.lock().unwrap();
            globals.define(
                "async_sleep".to_string(),
                Value::NativeFunction("async_sleep".to_string()),
            );
        }

        // Initial execution should suspend
        let initial_result =
            vm.execute_until_suspend(chunk).expect("initial execution should work");
        match initial_result {
            VmExecutionResult::Suspended { .. } => {
                // Suspended as expected - now use scheduler to complete it
                let scheduler_result =
                    vm.run_scheduler_until_complete(50).expect("scheduler should complete");
                assert_eq!(scheduler_result, ()); // No error means success
            }
            VmExecutionResult::Completed => {
                panic!("Expected suspension on initial execution")
            }
        }
    }

    #[test]
    fn test_cooperative_multiple_concurrent_awaits() {
        let code1 = r#"
            p := async_sleep(10)
            await p
            return 1
        "#;

        let code2 = r#"
            p := async_sleep(15)
            await p
            return 2
        "#;

        let chunk1 = compile_chunk(code1);
        let chunk2 = compile_chunk(code2);

        let mut vm = VM::new();
        {
            let mut globals = vm.globals.lock().unwrap();
            globals.define(
                "async_sleep".to_string(),
                Value::NativeFunction("async_sleep".to_string()),
            );
        }

        // Execute first context until suspension
        let ctx1 = match vm.execute_until_suspend(chunk1.clone()).expect("first chunk") {
            VmExecutionResult::Suspended { context_id } => context_id,
            VmExecutionResult::Completed => panic!("expected suspension"),
        };

        // Execute second context until suspension
        let ctx2 = match vm.execute_until_suspend(chunk2.clone()).expect("second chunk") {
            VmExecutionResult::Suspended { context_id } => context_id,
            VmExecutionResult::Completed => panic!("expected suspension"),
        };

        // Verify both contexts exist
        assert!(vm.has_execution_context(ctx1));
        assert!(vm.has_execution_context(ctx2));

        // Scheduler should complete both
        vm.run_scheduler_until_complete(100).expect("scheduler should complete both contexts");

        // Both should be removed after completion
        assert!(!vm.has_execution_context(ctx1));
        assert!(!vm.has_execution_context(ctx2));
    }

    #[test]
    fn test_non_async_code_completes_immediately_even_in_cooperative_mode() {
        let code = r#"
            x := 5
            y := 10
            return x + y
        "#;

        let chunk = compile_chunk(code);
        let mut vm = VM::new();

        // Cooperative mode is enabled by default
        assert!(vm.cooperative_suspend_enabled);

        // Non-async code should still complete immediately
        let result = vm.execute_until_suspend(chunk).expect("execution should not error");
        match result {
            VmExecutionResult::Completed => {
                // Expected - no suspension for non-async code
            }
            VmExecutionResult::Suspended { .. } => {
                panic!("Non-async code should not suspend")
            }
        }
    }

    #[test]
    fn test_mixed_async_and_sync_operations_in_cooperative_mode() {
        let code = r#"
            x := 10
            p := async_sleep(10)
            await p
            y := x + 5
            return y
        "#;

        let chunk = compile_chunk(code);
        let mut vm = VM::new();
        {
            let mut globals = vm.globals.lock().unwrap();
            globals.define(
                "async_sleep".to_string(),
                Value::NativeFunction("async_sleep".to_string()),
            );
        }

        // Should suspend on await
        let result = vm.execute_until_suspend(chunk).expect("execution should work");
        match result {
            VmExecutionResult::Suspended { context_id } => {
                // Resume with scheduler
                vm.run_scheduler_until_complete(50).expect("scheduler should complete");
                assert!(!vm.has_execution_context(context_id));
            }
            VmExecutionResult::Completed => panic!("expected suspension at await"),
        }
    }

    #[test]
    fn test_cooperative_default_preserves_backward_compat_with_non_async_code() {
        // Even with cooperative mode enabled, non-async code should work fine
        let codes = vec![
            r#"return 42"#,
            r#"x := 1 + 2; return x"#,
            r#"arr := [1, 2, 3]; return arr[0]"#,
            r#"func add(a, b) { return a + b }; return add(2, 3)"#,
        ];

        for code in codes {
            let chunk = compile_chunk(code);
            let mut vm = VM::new();
            let result = vm.execute_until_suspend(chunk).expect("execution should not error");
            match result {
                VmExecutionResult::Completed => {
                    // Expected for all non-async code
                }
                VmExecutionResult::Suspended { .. } => {
                    panic!("Non-async code '{}' should not suspend", code)
                }
            }
        }
    }
}

impl Drop for GeneratorState {
    fn drop(&mut self) {
        measurement::add(Metric::GeneratorDrops, 1);
    }
}

#[cfg(test)]
mod helper_ownership_tests {
    use super::*;

    #[test]
    fn helper_rebinding_reuses_unique_argument_buffer() {
        for ast_helper in [false, true] {
            assert_helper_reuses_buffer(ast_helper);
        }
    }

    fn assert_helper_reuses_buffer(ast_helper: bool) {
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
        let chunk = crate::compiler::Compiler::new().compile(&statements).unwrap();
        let mut vm = VM::new();
        vm.jit_enabled = false;
        vm.execute(chunk).unwrap();
        if ast_helper {
            // Imported ordinary functions take this same AST bridge from a VM caller.
            vm.interpreter.eval_stmts(&statements);
            let edit = vm.interpreter.env.get("edit").unwrap();
            vm.globals.lock().unwrap().define("edit".into(), edit);
        }
        let function = vm.globals.lock().unwrap().get("work").unwrap();
        let values = Arc::new(vec![Value::Int(0); 10_000]);
        let buffer = values.as_ptr();
        let mut wrapper = BytecodeChunk::new();
        wrapper.emit(OpCode::Call(1));
        wrapper.emit(OpCode::Return);
        vm.set_chunk(wrapper);
        vm.stack.push(Value::Array(values));
        vm.stack.push(function);
        vm.ip = 0;
        vm.skip_execute_reset_once = true;
        let Value::Array(result) = vm.execute(BytecodeChunk::new()).unwrap() else { panic!() };
        assert_eq!(result.as_ptr(), buffer, "helper copied uniquely owned array");
        assert!(result[..64].iter().all(|v| matches!(v, Value::Int(7))));
    }
}

#[cfg(test)]
mod imported_collection_boundary_tests {
    use super::*;

    #[test]
    fn ast_bridge_preserves_shared_collection_identity() {
        let mut vm = VM::new();
        let statements = crate::parser::Parser::new(
            crate::lexer::tokenize("func identity(a) { return a }").unwrap(),
        )
        .parse();
        vm.interpreter.eval_stmts(&statements);
        let identity = vm.interpreter.env.get("identity").unwrap();
        let row = Value::array(vec![Value::Int(1); 10_000]);
        let mut dag = row.clone();
        for _ in 0..12 {
            dag = Value::array(vec![dag.clone(), dag]);
        }
        let cases = vec![
            row.clone(),
            dag,
            Value::dict([("rows".into(), row.clone())].into_iter().collect()),
            Value::Struct {
                name: "State".into(),
                fields: [("rows".into(), row)].into_iter().collect::<HashMap<_, _>>().into(),
            },
        ];
        for original in cases {
            let result = vm.call_interpreter_callable(&identity, vec![original.clone()]).unwrap();
            match (&original, &result) {
                (Value::Array(a), Value::Array(b)) => assert!(Arc::ptr_eq(a, b)),
                (Value::Dict(a), Value::Dict(b)) => assert!(Arc::ptr_eq(a, b)),
                (Value::Struct { fields: a, .. }, Value::Struct { fields: b, .. }) => {
                    let (Value::Array(a), Value::Array(b)) = (&a["rows"], &b["rows"]) else {
                        panic!()
                    };
                    assert!(Arc::ptr_eq(a, b));
                }
                _ => panic!("representation changed"),
            }
        }
    }
}

#[cfg(test)]
mod code_owner_lifetime_tests {
    use super::*;

    fn assert_pair(value: &Value, expected: i64) {
        let Value::Array(items) = value else { panic!("expected array, got {value:?}") };
        assert_eq!(items.len(), 2);
        assert!(matches!(items[0], Value::Int(value) if value == expected));
        assert!(matches!(items[1], Value::Int(value) if value == expected + 1));
    }

    fn function() -> Value {
        let source = "func retained(x) { return [x, x + 1] }";
        let tokens = crate::lexer::tokenize(source).unwrap();
        let ast = crate::parser::Parser::new(tokens).parse();
        let script = crate::compiler::Compiler::new().compile(&ast).unwrap();
        let chunk = script
            .constants
            .iter()
            .find_map(|constant| match constant {
                Constant::Function(chunk) => Some((**chunk).clone()),
                _ => None,
            })
            .unwrap();
        Value::BytecodeFunction {
            chunk,
            captured: HashMap::new(),
            captured_binding_kinds: HashMap::new(),
        }
    }

    #[test]
    fn returned_values_functions_and_snapshots_survive_original_vm() {
        for jit in [false, cfg!(feature = "runtime-jit")] {
            let function = function();
            let mut vm = VM::new();
            vm.set_jit_enabled(jit);
            assert_eq!(vm.jit_compile_bytecode_function(&function).unwrap(), jit);
            let result = vm.call_function_from_jit(function.clone(), vec![Value::Int(7)]).unwrap();
            vm.globals.lock().unwrap().define("saved_function".into(), function.clone());
            let snapshot = vm.save_execution_state();
            drop(vm);
            assert_pair(&result, 7);
            let mut other = VM::new();
            other.set_jit_enabled(jit);
            other.restore_execution_state(snapshot);
            drop(function);
            let function = other.globals.lock().unwrap().get("saved_function").unwrap();
            assert_eq!(other.jit_compile_bytecode_function(&function).unwrap(), jit);
            let second = other.call_function_from_jit(function, vec![Value::Int(9)]).unwrap();
            assert_pair(&second, 9);
            assert_pair(&result, 7);
        }
    }

    #[cfg(feature = "runtime-jit")]
    #[test]
    fn disabling_jit_does_not_destroy_cached_code() {
        let function = function();
        let mut vm = VM::new();
        vm.set_jit_enabled(true);
        assert!(vm.jit_compile_bytecode_function(&function).unwrap());
        let pointer = *vm.compiled_functions.values().next().unwrap() as usize;
        for enabled in [true, false, true, false, true] {
            vm.set_jit_enabled(enabled);
            let result = vm.call_function_from_jit(function.clone(), vec![Value::Int(3)]).unwrap();
            assert_pair(&result, 3);
            assert_eq!(*vm.compiled_functions.values().next().unwrap() as usize, pointer);
        }
    }

    #[cfg(all(feature = "runtime-jit", any(windows, target_os = "macos", target_os = "linux")))]
    #[test]
    fn vm_drop_revokes_its_executable_entry() {
        // Isolate mapping checks from parallel tests that could reuse freed pages.
        const CHILD: &str = "KUJO_TEST_VM_CODE_LIFETIME_CHILD";
        if std::env::var_os(CHILD).is_none() {
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "vm::code_owner_lifetime_tests::vm_drop_revokes_its_executable_entry",
                    "--test-threads=1",
                    "--nocapture",
                ])
                .env(CHILD, "1")
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{}\n{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            return;
        }
        #[cfg(windows)]
        fn executable(pointer: usize) -> bool {
            use windows_sys::Win32::System::Memory::{
                VirtualQuery, MEMORY_BASIC_INFORMATION, MEM_COMMIT, PAGE_EXECUTE,
                PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE, PAGE_EXECUTE_WRITECOPY,
            };
            let mut region = MEMORY_BASIC_INFORMATION::default();
            let size = std::mem::size_of_val(&region);
            // SAFETY: VirtualQuery only inspects the mapping containing this
            // address, including after retirement. Its output buffer is valid
            // for size bytes and exclusively borrowed for this synchronous call.
            let written = unsafe { VirtualQuery(pointer as *const _, &mut region, size) };
            assert_eq!(written, size, "VirtualQuery failed: {}", std::io::Error::last_os_error());
            if region.State != MEM_COMMIT {
                return false;
            }
            let access = region.Protect & 0xff;
            assert!(
                !matches!(access, PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY),
                "a finalized code page must not permit writes"
            );
            matches!(access, PAGE_EXECUTE | PAGE_EXECUTE_READ)
        }
        #[cfg(target_os = "linux")]
        fn executable(pointer: usize) -> bool {
            // Read mapping metadata only. Never dereference a retired native entry.
            let maps = std::fs::read_to_string("/proc/self/maps").unwrap();
            maps.lines().any(|line| {
                let mut fields = line.split_whitespace();
                let (start, end) = fields.next().unwrap().split_once('-').unwrap();
                let start = usize::from_str_radix(start, 16).unwrap();
                let end = usize::from_str_radix(end, 16).unwrap();
                let permissions = fields.next().unwrap();
                start <= pointer && pointer < end && permissions.contains('x')
            })
        }
        #[cfg(target_os = "macos")]
        fn executable(pointer: usize) -> bool {
            unsafe extern "C" {
                static mach_task_self_: u32;
                fn mach_vm_region(
                    task: u32,
                    address: *mut u64,
                    size: *mut u64,
                    flavor: i32,
                    info: *mut i32,
                    count: *mut u32,
                    object: *mut u32,
                ) -> i32;
                fn mach_port_deallocate(task: u32, name: u32) -> i32;
            }
            let mut address = pointer as u64;
            let mut size = 0u64;
            let mut info = [0i32; 32];
            let mut count = 32u32;
            let mut object = 0u32;
            // SAFETY: query current task into valid initialized output buffers;
            // never invoke or dereference the recorded native entry address.
            let status = unsafe {
                mach_vm_region(
                    mach_task_self_,
                    &mut address,
                    &mut size,
                    9,
                    info.as_mut_ptr(),
                    &mut count,
                    &mut object,
                )
            };
            if object != 0 {
                // SAFETY: release exactly the send right returned by this query.
                assert_eq!(unsafe { mach_port_deallocate(mach_task_self_, object) }, 0);
            }
            assert!(status == 0 || status == 1);
            // The system allocator may retain the mapped pages after deallocation.
            // Cranelift revokes execute permission before returning that storage.
            status == 0
                && address <= pointer as u64
                && (pointer as u64) - address < size
                && info[0] & 4 != 0
        }
        for _ in 0..8 {
            let mut vm = VM::new();
            vm.set_jit_enabled(true);
            assert!(vm.jit_compile_bytecode_function(&function()).unwrap());
            let pointer = *vm.compiled_functions.values().next().unwrap() as usize;
            assert!(executable(pointer));
            drop(vm);
            assert!(!executable(pointer), "VM-owned entry must no longer be executable");
        }
    }
}
