use crate::bytecode::{BytecodeChunk, OpCode};
use crate::interpreter::Value;
use std::collections::{HashMap, HashSet};

#[path = "jit_context.rs"]
mod context;
pub use context::VMContext;

pub(crate) struct LoopDenseView;

impl VMContext<'_> {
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

pub struct JitCompiler {
    enabled: bool,
    execution_counts: HashMap<usize, usize>,
    loop_jit_blacklist: HashSet<usize>,
}

impl JitCompiler {
    pub fn invoke_compiled_fn(&self, entry: CompiledFn, ctx: &mut VMContext) -> i64 {
        invoke_compiled_fn(entry, ctx)
    }

    pub fn invoke_compiled_fn_with_arg(
        &self,
        entry: CompiledFnWithArg,
        ctx: &mut VMContext,
        arg: i64,
    ) -> i64 {
        invoke_compiled_fn_with_arg(entry, ctx, arg)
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
        "JIT support is disabled in this build (enable the 'runtime-jit' feature)".to_string()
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

    pub fn compile(
        &mut self,
        _chunk: &BytecodeChunk,
        _offset: usize,
    ) -> Result<CompiledFn, String> {
        Err(Self::disabled_error())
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
        _chunk: &BytecodeChunk,
        _script_name: &str,
    ) -> Result<CompiledFn, String> {
        Err(Self::disabled_error())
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
