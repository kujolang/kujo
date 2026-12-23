#![cfg(feature = "runtime-jit")]
use kujo::interpreter::Value;
use std::collections::HashMap;

#[path = "support/allocation.rs"]
mod allocation;

use kujo::bytecode::{BytecodeBindingKind, BytecodeChunk, OpCode};

#[test]
fn native_call_transfer_has_bounded_allocations() {
    for arity in [1usize, 3, 4, 8, 32] {
        let mut chunk = BytecodeChunk::new();
        chunk.name = Some(format!("callback_{arity}"));
        for n in 0..arity {
            let name = format!("arg{n}");
            chunk.params.push(name.clone());
            chunk.local_names.push(name);
            chunk.local_binding_kinds.push(BytecodeBindingKind::Mutable);
        }
        chunk.local_count = arity;
        let index = chunk.add_constant(kujo::bytecode::Constant::Int(0));
        chunk.emit(OpCode::LoadConst(index));
        chunk.emit(OpCode::IndexGetInPlace(0));
        chunk.emit(OpCode::Return);
        let function = Value::BytecodeFunction {
            chunk,
            captured: HashMap::new(),
            captured_binding_kinds: HashMap::new(),
        };
        let mut vm = kujo::vm::VM::new();
        vm.set_jit_enabled(true);
        assert!(vm.jit_compile_bytecode_function(&function).unwrap());
        let arguments = || {
            let mut a = vec![Value::Int(0); arity];
            a[0] = Value::array(vec![Value::Int(7); 8]);
            a
        };
        assert!(matches!(
            vm.call_function_from_jit(function.clone(), arguments()).unwrap(),
            Value::Int(7)
        ));
        // Measure the warmed callee separately; the bridge may add only its
        // exact-sized argument vector, regardless of the callee's own costs.
        let direct_function = function.clone();
        let direct_arguments = arguments();
        let snapshot = allocation::Snapshot::start();
        let direct_result = vm.call_function_from_jit(direct_function, direct_arguments);
        let measured = snapshot.finish();
        assert!(matches!(direct_result.unwrap(), Value::Int(7)));
        let direct_allocations = measured.0;
        let direct_bytes = measured.1;
        for calls in [1usize, 128] {
            let inputs: Vec<_> = (0..calls)
                .map(|_| {
                    let mut stack = Vec::with_capacity(arity + 1);
                    stack.push(function.clone());
                    stack.extend(arguments());
                    stack
                })
                .collect();

            let snapshot = allocation::Snapshot::start();
            for mut stack in inputs {
                let mut globals = HashMap::new();
                let mut ctx = kujo::jit::VMContext::new(Some(&mut stack), None, Some(&mut globals));
                ctx.vm = Some(&mut vm);
                assert_eq!(
                    kujo::jit::jit_call_function(Some(&mut ctx), std::ptr::null(), arity as i64),
                    0
                );
                assert!(ctx.runtime_error.is_none());
                assert_eq!(stack.len(), 1);
                assert!(matches!(stack[0], Value::Int(7)));
            }

            let measured = snapshot.finish();
            assert!(
                measured.0 <= (direct_allocations + 1) * calls,
                "arity={arity} allocations={}",
                measured.0
            );
            assert!(
                measured.1 <= (direct_bytes + arity * std::mem::size_of::<Value>()) * calls,
                "arity={arity} requested bytes={}",
                measured.1
            );
            println!("arity={arity} calls={calls} allocations={} bytes={}", measured.0, measured.1);
        }
    }
}

use kujo::jit::{jit_call_function, VMContext};
#[test]
fn malformed_native_calls_preserve_stack_contracts() {
    assert_eq!(jit_call_function(None, std::ptr::null(), 0), 1);
    for (values, count, code, remaining) in [
        (vec![], 0, 3, vec![]),
        (vec![1], 2, 4, vec![]),
        (vec![1, 2], 2, 3, vec![2, 1]),
        (vec![9], -1, 5, vec![0]),
        (vec![9, 1, 2], 2, 5, vec![0]),
        (vec![9, 1], i64::MAX, 4, vec![]),
    ] {
        let mut stack: Vec<_> = values.into_iter().map(Value::Int).collect();
        let mut globals = HashMap::new();
        let mut ctx = VMContext::new(Some(&mut stack), None, Some(&mut globals));
        assert_eq!(jit_call_function(Some(&mut ctx), std::ptr::null(), count), code);
        assert_eq!(stack.len(), remaining.len());
        for (actual, want) in stack.iter().zip(remaining) {
            assert!(matches!(actual,Value::Int(n) if *n==want));
        }
        println!("PASS count={count} code={code}");
    }
    let mut ctx = VMContext::new(None, None, None);
    assert_eq!(jit_call_function(Some(&mut ctx), std::ptr::null(), 0), 2);
}

#[test]
fn argument_order_snapshots_and_failures_match_both_runtimes() {
    for mode in [None, Some("--interpreter"), Some("--jit")] {
        let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_kujo"));
        command.args(["run", "--scheduler-no-timeout"]);
        if let Some(mode) = mode {
            command.arg(mode);
        }
        let output = command.arg("tests/fixtures/native_call_transfer.kujo").output().unwrap();
        assert!(output.status.success(), "{mode:?}: {}", String::from_utf8_lossy(&output.stderr));
        assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "PASS");
    }
}

#[test]
fn warmed_builtin_bridge_does_not_allocate_argument_vectors() {
    let mut vm = kujo::vm::VM::new();
    for pass in 0..2 {
        let inputs: Vec<_> =
            (0..128).map(|n| vec![Value::NativeFunction("to_int".into()), Value::Int(n)]).collect();
        let snapshot = allocation::Snapshot::start();
        for (n, mut stack) in inputs.into_iter().enumerate() {
            let mut context = VMContext::new(Some(&mut stack), None, None);
            context.vm = Some(&mut vm);
            assert_eq!(jit_call_function(Some(&mut context), std::ptr::null(), 1), 0);
            assert!(context.runtime_error.is_none());
            assert!(matches!(stack.as_slice(), [Value::Int(value)] if *value == n as i64));
        }
        let measured = snapshot.finish();
        if pass == 1 {
            assert_eq!(measured.0, 0, "warmed builtin bridge allocated");
            assert_eq!(measured.1, 0);
        }
    }
}
