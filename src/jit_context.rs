use super::LoopDenseView;
use crate::interpreter::Value;
use crate::vm::VM;
use std::collections::HashMap;

/// Views into a live VM are resolved when they are used. A callback can replace
/// the call frame, value stack or globals without leaving a stale cached address.
#[repr(C)]
pub struct VMContext<'a> {
    /// Detached callers can supply independent storage instead of VM fields.
    pub stack: Option<&'a mut Vec<Value>>,
    pub locals: Option<&'a mut HashMap<String, Value>>,
    pub globals: Option<&'a mut HashMap<String, Value>>,
    pub var_names: Option<&'a HashMap<u64, String>>,
    pub local_slots: Option<&'a mut Vec<Value>>,
    pub vm: Option<&'a mut VM>,
    pub return_value: i64,
    pub has_return_value: bool,
    pub return_value_kind: i64,
    pub runtime_error: Option<String>,
    pub(crate) task_cancellation: Option<&'a std::sync::atomic::AtomicBool>,
    pub call_name: Option<&'a str>,
    pub native_call_depth: usize,
    /// Zero selects generic frames. A negative value reports exhausted logical depth.
    pub(crate) scalar_budget: i64,
    /// Private recursive entry input, independent of return-slot initialization.
    pub(crate) scalar_second: i64,
    pub(crate) loop_dense_views: HashMap<usize, Box<LoopDenseView>>,
    pub(crate) loop_environment: Option<&'a mut crate::interpreter::Environment>,
    pub(crate) loop_resume_ip: Option<usize>,
    pub(crate) loop_stack_base: usize,
    pub arg_kinds: [i64; 4],
    pub arg0: i64,
    pub arg1: i64,
    pub arg2: i64,
    pub arg3: i64,
    pub arg_count: i64,
}

impl<'a> VMContext<'a> {
    pub fn new(
        stack: Option<&'a mut Vec<Value>>,
        locals: Option<&'a mut HashMap<String, Value>>,
        globals: Option<&'a mut HashMap<String, Value>>,
    ) -> Self {
        Self {
            stack,
            locals,
            globals,
            var_names: None,
            local_slots: None,
            vm: None,
            return_value: 0,
            has_return_value: false,
            return_value_kind: 0,
            runtime_error: None,
            task_cancellation: None,
            call_name: None,
            native_call_depth: 0,
            scalar_budget: 0,
            scalar_second: 0,
            loop_dense_views: HashMap::new(),
            loop_environment: None,
            loop_resume_ip: None,
            loop_stack_base: 0,
            arg_kinds: [0; 4],
            arg0: 0,
            arg1: 0,
            arg2: 0,
            arg3: 0,
            arg_count: 0,
        }
    }

    pub fn new_with_vm(
        vm: &'a mut VM,
        locals: Option<&'a mut HashMap<String, Value>>,
        names: Option<&'a HashMap<u64, String>>,
        call_name: Option<&'a str>,
    ) -> Self {
        Self { vm: Some(vm), var_names: names, call_name, ..Self::new(None, locals, None) }
    }

    pub fn with_var_names(
        stack: Option<&'a mut Vec<Value>>,
        locals: Option<&'a mut HashMap<String, Value>>,
        globals: Option<&'a mut HashMap<String, Value>>,
        var_names: &'a HashMap<u64, String>,
    ) -> Self {
        Self { var_names: Some(var_names), ..Self::new(stack, locals, globals) }
    }
}
