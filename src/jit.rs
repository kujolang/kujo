use crate::bytecode::{BytecodeChunk, OpCode};
use crate::interpreter::Value;
use std::collections::{HashMap, HashSet};

#[path = "jit_context.rs"]
mod context;
pub use context::VMContext;

pub(crate) struct LoopDenseView;

pub use crate::vm::SlotPlan;

impl VMContext<'_> {
    fn finish_scalar(&mut self, result: Result<Value, String>) -> i64 {
        self.runtime_error = None;
        self.has_return_value = false;
        self.return_value = 0;
        self.return_value_kind = crate::native_scalar::NULL;
        match result.and_then(|value| {
            crate::native_scalar::encode(&value).ok_or_else(|| "Expected scalar result".to_owned())
        }) {
            Ok((payload, kind)) => {
                self.has_return_value = true;
                self.return_value_kind = kind;
                self.return_value = payload;
            }
            Err(error) => self.runtime_error = Some(error),
        }
        if self.runtime_error.is_some() {
            -1
        } else {
            0
        }
    }

    pub(crate) fn take_return_value(&mut self, value: i64) -> Value {
        self.scalar_value(value)
    }

    pub fn scalar_value(&self, value: i64) -> Value {
        crate::native_scalar::decode(value, self.return_value_kind)
    }
}

pub type CompiledFn = extern "C" fn(&mut VMContext) -> i64;
pub type CompiledFnWithArg = extern "C" fn(&mut VMContext, i64) -> i64;

#[inline]
pub fn invoke_compiled_fn(compiled_fn: CompiledFn, ctx: &mut VMContext) -> i64 {
    compiled_fn(ctx)
}

#[inline]
pub fn invoke_compiled_fn_with_arg(
    compiled_fn: CompiledFnWithArg,
    ctx: &mut VMContext,
    arg: i64,
) -> i64 {
    compiled_fn(ctx, arg)
}

#[derive(Debug, Clone, PartialEq)]
pub struct UnsupportedJitSurface {
    pub chunk_name: String,
    pub instruction_offset: usize,
    pub opcode: OpCode,
}

impl UnsupportedJitSurface {
    pub fn describe(&self) -> String {
        format!(
            "unsupported opcode in chunk '{}' at instruction {}: {:?}",
            self.chunk_name, self.instruction_offset, self.opcode
        )
    }
}

#[derive(Clone, Copy)]
pub struct CompiledFnInfo {
    pub fn_ptr: CompiledFn,
    pub fn_with_arg: Option<CompiledFnWithArg>,
    pub param_count: usize,
    pub supports_direct_recursion: bool,
    /// Every parameter is initialized through an ordered native SSA slot.
    pub supports_positional_arguments: bool,
}

#[derive(Debug, Clone)]
pub struct JitStats {
    pub total_functions: usize,
    pub compiled_functions: usize,
    pub enabled: bool,
}

/// A checked reference to a synchronous unary function. Its lifetime ties the
/// executable bytecode to its owner. No machine-code address is exposed.
#[derive(Clone, Copy)]
pub struct DirectPlan<'a> {
    chunk: &'a BytecodeChunk,
    name: &'a str,
}

impl DirectPlan<'_> {
    fn run(self, ctx: &mut VMContext<'_>, arg: i64) -> Result<Value, String> {
        use crate::interpreter::{Environment, RuntimeCapabilityPolicy};
        use std::sync::{Arc, Mutex};
        let function = Value::BytecodeFunction {
            chunk: self.chunk.clone(),
            captured: Default::default(),
            captured_binding_kinds: Default::default(),
        };
        let args = vec![Value::Int(arg)];
        if let Some(vm) = ctx.vm.as_deref_mut() {
            return vm.call_function_from_jit(function, args);
        }
        // A detached context supplies data, never ambient host capabilities.
        let mut vm = crate::vm::VM::new_for_script();
        vm.set_capability_policy(RuntimeCapabilityPolicy::restricted());
        let mut env = Environment::new();
        if let Some(globals) = ctx.globals.as_deref() {
            for (name, value) in globals {
                env.define(name.clone(), value.clone());
            }
        }
        if env.get(self.name).is_none() {
            env.define(self.name.to_owned(), function.clone());
        }
        let env = Arc::new(Mutex::new(env));
        vm.set_globals(env.clone());
        let result = vm.call_function_from_jit(function, args);
        // Publish writes to caller-owned bindings even on language errors.
        if let Some(globals) = ctx.globals.as_deref_mut() {
            let env = env.lock().map_err(|_| "Cannot read callback globals")?;
            for (name, slot) in globals {
                if let Some(value) = env.get(name) {
                    *slot = value;
                }
            }
        }
        result
    }
}

pub struct JitCompiler {
    enabled: bool,
    execution_counts: HashMap<usize, usize>,
    loop_jit_blacklist: HashSet<usize>,
}

impl JitCompiler {
    pub fn invoke_compiled_fn(&self, entry: &SlotPlan, ctx: &mut VMContext) -> i64 {
        let mut empty = Vec::new();
        let result = entry.run(ctx.local_slots.as_deref_mut().unwrap_or(&mut empty));
        ctx.finish_scalar(result)
    }

    pub fn compile_function_with_direct_arg<'a>(
        &mut self,
        chunk: &'a BytecodeChunk,
        name: &'a str,
    ) -> Result<DirectPlan<'a>, String> {
        if chunk.params.len() != 1 || chunk.is_async || chunk.is_generator {
            return Err("Direct execution requires one synchronous argument".into());
        }
        Ok(DirectPlan { chunk, name })
    }

    pub fn invoke_compiled_fn_with_arg(
        &self,
        entry: DirectPlan<'_>,
        ctx: &mut VMContext,
        arg: i64,
    ) -> i64 {
        let result = entry.run(ctx, arg);
        ctx.finish_scalar(result);
        ctx.return_value
    }

    pub(crate) fn new_with_cancellation(_cancellation_checks: bool) -> Result<Self, String> {
        Self::new()
    }

    pub fn new() -> Result<Self, String> {
        Ok(Self {
            enabled: false,
            execution_counts: HashMap::new(),
            loop_jit_blacklist: HashSet::new(),
        })
    }

    fn disabled_error() -> String {
        "JIT support is disabled in this build".to_string()
    }

    // Shared VM loop dispatch must remain available without native code support.
    pub(crate) fn is_chunk_loop_blocked(&self, _code: u64, _start: usize, _end: usize) -> bool {
        true
    }

    pub(crate) fn block_chunk_loop(&mut self, _code: u64, _start: usize, _end: usize) {}

    pub(crate) fn record_loop_exit(
        &mut self,
        _code: u64,
        _start: usize,
        _end: usize,
        _fallback: bool,
    ) {
    }

    pub(crate) fn should_execute_chunk_loop(
        &mut self,
        _code: u64,
        _start: usize,
        _end: usize,
    ) -> bool {
        false
    }

    pub fn should_compile(&mut self, offset: usize) -> bool {
        let count = self.execution_counts.entry(offset).or_insert(0);
        *count += 1;
        false
    }

    pub fn is_loop_jit_blocked(&self, offset: usize) -> bool {
        self.loop_jit_blacklist.contains(&offset)
    }

    pub fn mark_loop_jit_blocked(&mut self, offset: usize) {
        self.loop_jit_blacklist.insert(offset);
    }

    pub fn can_compile_loop(&self, _chunk: &BytecodeChunk, _start: usize, _end: usize) -> bool {
        false
    }

    pub fn can_compile_loop_with_int_dicts(
        &self,
        _chunk: &BytecodeChunk,
        _start: usize,
        _end: usize,
    ) -> bool {
        false
    }

    /// Prepare a checked, detached scalar entry over caller-owned slots.
    pub fn compile(&mut self, chunk: &BytecodeChunk, offset: usize) -> Result<SlotPlan, String> {
        SlotPlan::new(chunk, offset)
    }

    pub fn compile_loop_with_int_dicts(
        &mut self,
        _chunk: &BytecodeChunk,
        _offset: usize,
        _end: usize,
        _int_dict_slots: std::collections::HashSet<usize>,
    ) -> Result<CompiledFn, String> {
        Err(Self::disabled_error())
    }

    pub fn compile_function_with_info(
        &mut self,
        _chunk: &BytecodeChunk,
        _function_name: &str,
    ) -> Result<CompiledFnInfo, String> {
        Err(Self::disabled_error())
    }

    pub(crate) fn compile_function_for_vm(
        &mut self,
        chunk: &BytecodeChunk,
        function_name: &str,
    ) -> Result<CompiledFnInfo, String> {
        self.compile_function_with_info(chunk, function_name)
    }

    pub fn compile_script(
        &mut self,
        chunk: &BytecodeChunk,
        _script_name: &str,
    ) -> Result<SlotPlan, String> {
        if !chunk.params.is_empty() {
            return Err("Script entry cannot accept arguments".into());
        }
        self.compile(chunk, 0)
    }

    pub fn first_unsupported_surface(
        &self,
        _chunk: &BytecodeChunk,
    ) -> Option<UnsupportedJitSurface> {
        None
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    pub fn stats(&self) -> JitStats {
        JitStats {
            total_functions: self.execution_counts.len(),
            compiled_functions: 0,
            enabled: self.enabled,
        }
    }
}

impl Default for JitCompiler {
    fn default() -> Self {
        Self::new().expect("JIT disabled compiler should initialize")
    }
}
