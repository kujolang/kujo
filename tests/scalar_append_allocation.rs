#![cfg(feature = "runtime-jit")]

use kujo::interpreter::Value;
use kujo::jit::{
    jit_duplicate_operand, jit_enter_function, jit_indexed_read, jit_leave_function,
    jit_load_literal, jit_release_operand, jit_try_append, VMContext,
};
use std::{collections::HashMap, sync::Arc};

#[path = "support/allocation.rs"]
mod allocation;

#[test]
fn preallocated_native_scalar_appends_do_not_allocate_per_element() {
    for count in [8usize, 128, 1024] {
        // SAFETY: the context exclusively borrows live stack/global storage.
        // Literal pointers stay live through encoding; subsequent operations
        // use validated root handles inside one paired native activation.
        unsafe {
            let mut stack = Vec::new();
            let mut globals = HashMap::new();
            let mut ctx = VMContext::new(&mut stack, std::ptr::null_mut(), &mut globals);
            assert_eq!(jit_enter_function(&mut ctx), 0);
            let initial = Value::Array(Arc::new(Vec::with_capacity(count + 1)));
            let target = jit_load_literal(Some(&mut ctx), Some(&initial));
            let kind = ctx.return_value_kind;
            drop(initial);
            let function = Value::NativeFunction("push".into());
            let callable = jit_load_literal(Some(&mut ctx), Some(&function));
            let callable_kind = ctx.return_value_kind;
            // Warm root-slot capacity and depth machinery before accounting.
            let original = jit_duplicate_operand(Some(&mut ctx), target, kind);
            assert_eq!(
                jit_try_append(
                    &mut ctx,
                    1,
                    target,
                    kind,
                    original,
                    kind,
                    0,
                    0,
                    1,
                    callable,
                    callable_kind
                ),
                1
            );
            assert_eq!(jit_release_operand(Some(&mut ctx), original, kind), 0);
            let snapshot = allocation::Snapshot::start();
            for n in 0..count {
                let original = jit_duplicate_operand(Some(&mut ctx), target, kind);
                assert_eq!(
                    jit_try_append(
                        &mut ctx,
                        1,
                        target,
                        kind,
                        original,
                        kind,
                        n as i64,
                        0,
                        1,
                        callable,
                        callable_kind
                    ),
                    1
                );
                assert_eq!(jit_release_operand(Some(&mut ctx), original, kind), 0);
            }
            let measured = snapshot.finish();
            assert!(ctx.runtime_error.is_none());
            for n in 0..count {
                assert_eq!(
                    jit_indexed_read(Some(&mut ctx), target, kind, (n + 1) as i64, 0),
                    n as i64
                );
                assert_eq!(ctx.return_value_kind, 0);
            }
            let (allocations, requested_bytes) = measured;
            ctx.has_return_value = false;
            jit_leave_function(&mut ctx);
            assert!(ctx.runtime_error.is_none());
            assert_eq!(allocations, 0, "preallocated scalar appends allocated for count={count}");
            assert_eq!(requested_bytes, 0);
        }
    }
}
