// Isolate borrowed native operand marshalling. Link like quicksort_allocations.rs.
// This diagnostic preserves the borrowing contract; it does not change runtime code.
use kujo::interpreter::Value;
#[path = "../../../tests/support/allocation.rs"]
mod allocation;

use kujo::jit::{
    jit_enter_function, jit_leave_function, jit_release_operand, jit_stack_pop,
    jit_stack_push_scalar, jit_stack_take_scalar, VMContext,
};

fn main() {
    for consuming in [false, true] {
        for calls in [1, 128, 8192] {
            let mut stack = Vec::with_capacity(2);
            let mut context =
                VMContext::new(&mut stack, std::ptr::null_mut(), std::ptr::null_mut());
            // SAFETY: independent live stack and context; calls are sequential.
            assert_eq!(unsafe { jit_enter_function(&mut context) }, 0);
            let mut allocations = 0;
            let mut bytes = 0;
            for _ in 0..calls {
                stack.push(Value::NativeFunction("to_int".into()));
                let operand = unsafe { jit_stack_pop(&mut context) };
                let kind = context.return_value_kind;
                assert!(context.runtime_error.is_none());
                let snapshot = allocation::Snapshot::start();
                if consuming {
                    assert_eq!(unsafe { jit_stack_take_scalar(&mut context, operand, kind) }, 0);
                } else {
                    unsafe { jit_stack_push_scalar(&mut context, operand, kind) };
                }
                let delta = snapshot.finish();
                allocations += delta.0;
                bytes += delta.1;
                assert!(
                    matches!(stack.pop(), Some(Value::NativeFunction(name)) if name == "to_int")
                );
                if !consuming {
                    // The borrowed API must remain reusable; the consuming API is separate.
                    unsafe { jit_stack_push_scalar(&mut context, operand, kind) };
                    assert!(
                        matches!(stack.pop(), Some(Value::NativeFunction(name)) if name == "to_int")
                    );
                    assert_eq!(unsafe { jit_release_operand(&mut context, operand, kind) }, 0);
                }
                assert!(context.runtime_error.is_none());
            }
            println!(
                "consuming={consuming} calls={calls} allocations={} requested_bytes={}",
                allocations,
                bytes
            );
            if consuming {
                assert_eq!(allocations, 0);
                assert_eq!(bytes, 0);
            }
            unsafe { jit_leave_function(&mut context) };
            assert!(context.runtime_error.is_none());
            assert!(stack.is_empty());
        }
    }
}
