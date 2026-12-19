# Unsafe Inventory

Generated: 2026-12-19
Command: grep -RInE --include='*.rs' --exclude-dir=target --exclude='unsafe_inventory_contract.rs' '\<unsafe\>' src tests benches fuzz

## Summary

- Total matches: 309
- Executable matches: 279
- Non-executable matches: 30
- Unknown classifications: 0

## Rows

| Path | Line | Kind | Classification | Text |
| --- | ---: | --- | --- | --- |
| src/http_request_utils.rs | 38 | executable | src_executable_other |         unsafe { |
| src/interpreter/native_functions/compression.rs | 241 | non_executable | src_comment_or_string |         writer.write_all(b""unsafe"").unwrap(); |
| src/interpreter/native_functions/confined_write_windows.rs | 43 | executable | src_executable_other | unsafe extern ""system"" { |
| src/interpreter/native_functions/confined_write_windows.rs | 72 | executable | src_executable_other |         Err(io::Error::from_raw_os_error(unsafe { RtlNtStatusToDosError(status) } as i32)) |
| src/interpreter/native_functions/confined_write_windows.rs | 119 | executable | src_executable_other |     let result = unsafe { |
| src/interpreter/native_functions/confined_write_windows.rs | 135 | executable | src_executable_other |     Ok(unsafe { File::from_raw_handle(handle) }) |
| src/interpreter/native_functions/confined_write_windows.rs | 161 | executable | src_executable_other |     let result = unsafe { |
| src/interpreter/native_functions/confined_write_windows.rs | 180 | executable | src_executable_other |     status_result(unsafe { |
| src/interpreter/native_functions/confined_write_windows.rs | 257 | executable | src_executable_other |         unsafe { |
| src/interpreter/native_functions/confined_write_windows.rs | 274 | executable | src_executable_other |         if unsafe { |
| src/interpreter/native_functions/confined_write_windows.rs | 301 | executable | src_executable_other |     let error = unsafe { |
| src/interpreter/native_functions/confined_write_windows.rs | 327 | executable | src_executable_other |     let private = unsafe { |
| src/interpreter/native_functions/crypto.rs | 2370 | non_executable | src_comment_or_string |         fs::write(&invalid_path, b""unsafe \r\n"").unwrap(); |
| src/interpreter/native_functions/filesystem.rs | 3073 | executable | src_executable_other |         assert_eq!(unsafe { libc::mkfifo(fifo_c.as_ptr(), 0o600) }, 0); |
| src/interpreter/native_functions/io.rs | 759 | non_executable | src_comment_or_string |                                     ""Refusing unsafe private spool directory '{}' (must be a directory without group/other write permission)"", |
| src/interpreter/native_functions/io.rs | 1573 | non_executable | src_comment_or_string |             matches!(refused, Value::Error(message) if message.contains(""unsafe private spool directory"")) |
| src/interpreter/native_functions/pdf.rs | 658 | non_executable | src_comment_or_string |                         ""unsupported or unsafe pdf HTML attribute '{key}' on '{name}'"" |
| src/interpreter/native_functions/pdf.rs | 1098 | non_executable | src_comment_or_string |             ""<p onclick=\""steal()\"">unsafe</p>"", |
| src/interpreter/native_functions/pdf.rs | 1099 | non_executable | src_comment_or_string |             ""<p style=\""background:url(https://attacker.test/x)\"">unsafe</p>"", |
| src/interpreter/native_functions/pdf.rs | 1102 | non_executable | src_comment_or_string |             let error = render_html(html).expect_err(""unsafe HTML must fail closed""); |
| src/interpreter/native_functions/pdf.rs | 1105 | non_executable | src_comment_or_string |                     \|\| error.contains(""unsafe"") |
| src/interpreter/native_functions/platform.rs | 54 | executable | src_executable_other |                     let uid = unsafe { libc::geteuid() }; |
| src/interpreter/native_functions/platform.rs | 73 | executable | src_executable_other |                     let uid = unsafe { libc::geteuid() }; |
| src/interpreter/native_functions/process_job_windows.rs | 33 | executable | src_executable_other |         let raw = unsafe { CreateJobObjectW(ptr::null(), ptr::null()) }; |
| src/interpreter/native_functions/process_job_windows.rs | 38 | executable | src_executable_other |         let job = Self(unsafe { OwnedHandle::from_raw_handle(raw) }); |
| src/interpreter/native_functions/process_job_windows.rs | 42 | executable | src_executable_other |         if unsafe { |
| src/interpreter/native_functions/process_job_windows.rs | 61 | executable | src_executable_other |             unsafe { AssignProcessToJobObject(job.0.as_raw_handle(), child.as_raw_handle()) }; |
| src/interpreter/native_functions/process_job_windows.rs | 79 | executable | src_executable_other |         if unsafe { TerminateJobObject(self.0.as_raw_handle(), 1) } == 0 { |
| src/interpreter/native_functions/process_job_windows.rs | 89 | executable | src_executable_other |     let raw = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) }; |
| src/interpreter/native_functions/process_job_windows.rs | 94 | executable | src_executable_other |     let snapshot = unsafe { OwnedHandle::from_raw_handle(raw) }; |
| src/interpreter/native_functions/process_job_windows.rs | 98 | executable | src_executable_other |     let mut found = unsafe { Thread32First(snapshot.as_raw_handle(), &mut entry) }; |
| src/interpreter/native_functions/process_job_windows.rs | 102 | executable | src_executable_other |             let raw = unsafe { OpenThread(THREAD_SUSPEND_RESUME, 0, entry.th32ThreadID) }; |
| src/interpreter/native_functions/process_job_windows.rs | 107 | executable | src_executable_other |             let thread = unsafe { OwnedHandle::from_raw_handle(raw) }; |
| src/interpreter/native_functions/process_job_windows.rs | 110 | executable | src_executable_other |             if unsafe { ResumeThread(thread.as_raw_handle()) } == u32::MAX { |
| src/interpreter/native_functions/process_job_windows.rs | 117 | executable | src_executable_other |         found = unsafe { Thread32Next(snapshot.as_raw_handle(), &mut entry) }; |
| src/interpreter/native_functions/system.rs | 96 | executable | src_executable_other |         unsafe { |
| src/interpreter/native_functions/system.rs | 650 | executable | src_executable_other |     unsafe { |
| src/interpreter/native_functions/system.rs | 668 | executable | src_executable_other |         if unsafe { libc::kill(process_group, libc::SIGKILL) } == 0 { |
| src/interpreter/native_functions/system.rs | 700 | executable | src_executable_other |     let handle = unsafe { |
| src/interpreter/native_functions/system.rs | 713 | executable | src_executable_other |     Ok(unsafe { File::from_raw_handle(handle) }) |
| src/interpreter/native_functions/tls.rs | 758 | non_executable | src_comment_or_string |             &[plain, string_value(""unsafe"")], |
| src/interpreter/native_functions/web_data.rs | 408 | executable | src_executable_other |         let result = unsafe { libc::renamex_np(src.as_ptr(), dst.as_ptr(), libc::RENAME_EXCL) }; |
| src/interpreter/native_functions/web_data.rs | 410 | executable | src_executable_other |         let result = unsafe { |
| src/interpreter/native_functions/web_data.rs | 441 | executable | src_executable_other |         let result = unsafe { |
| src/interpreter/native_functions/web_data.rs | 1353 | executable | src_executable_other |         let mut usage: libc::rusage = unsafe { std::mem::zeroed() }; |
| src/interpreter/native_functions/web_data.rs | 1354 | executable | src_executable_other |         if unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut usage) } != 0 { |
| src/jit.rs | 80 | executable | jit_executable |     let vm_ctx = unsafe { &mut *ctx }; |
| src/jit.rs | 97 | executable | jit_executable |         let stack = unsafe { &mut *vm_ctx.stack_ptr }; |
| src/jit.rs | 108 | executable | jit_executable |     unsafe { std::mem::transmute(code_ptr) } |
| src/jit.rs | 116 | executable | jit_executable |     unsafe { std::mem::transmute(code_ptr) } |
| src/jit.rs | 214 | executable | jit_executable |     unsafe fn refresh_vm_views(&mut self) { |
| src/jit.rs | 404 | executable | jit_executable |             let vm = unsafe { &mut *(ctx.vm_ptr as *mut crate::vm::VM) }; |
| src/jit.rs | 459 | executable | jit_executable | pub type CompiledFn = unsafe extern ""C"" fn(*mut VMContext) -> i64; |
| src/jit.rs | 464 | executable | jit_executable | pub type CompiledFnWithArg = unsafe extern ""C"" fn(*mut VMContext, i64) -> i64; |
| src/jit.rs | 466 | non_executable | jit_comment_or_doc | /// Invoke a compiled JIT function through one audited unsafe boundary. |
| src/jit.rs | 484 | executable | jit_executable |     let status = unsafe { compiled_fn(ctx as *mut VMContext) }; |
| src/jit.rs | 488 | non_executable | jit_comment_or_doc | /// Invoke a single-argument compiled JIT function through one audited unsafe boundary. |
| src/jit.rs | 509 | executable | jit_executable |     let status = unsafe { compiled_fn(ctx as *mut VMContext, arg) }; |
| src/jit.rs | 669 | executable | jit_executable | pub unsafe extern ""C"" fn jit_stack_push(ctx: *mut VMContext, value: i64) { |
| src/jit.rs | 688 | executable | jit_executable | pub unsafe extern ""C"" fn jit_stack_pop(ctx: *mut VMContext) -> i64 { |
| src/jit.rs | 716 | executable | jit_executable | pub unsafe extern ""C"" fn jit_obj_push_string(ctx: *mut VMContext, ptr: i64, len: i64) -> i64 { |
| src/jit.rs | 744 | executable | jit_executable | pub unsafe extern ""C"" fn jit_obj_to_vm_stack(ctx: *mut VMContext, handle: i64) -> i64 { |
| src/jit.rs | 777 | executable | jit_executable | pub unsafe extern ""C"" fn jit_load_variable( |
| src/jit.rs | 910 | executable | jit_executable | pub unsafe extern ""C"" fn jit_duplicate_operand(ctx: *mut VMContext, value: i64, kind: i64) -> i64 { |
| src/jit.rs | 927 | executable | jit_executable | pub unsafe extern ""C"" fn jit_release_operand(ctx: *mut VMContext, value: i64, kind: i64) -> i64 { |
| src/jit.rs | 947 | executable | jit_executable | pub unsafe extern ""C"" fn jit_release_dead_local( |
| src/jit.rs | 979 | executable | jit_executable | pub unsafe extern ""C"" fn jit_take_parameter( |
| src/jit.rs | 1026 | executable | jit_executable | pub unsafe extern ""C"" fn jit_load_literal(ctx: *mut VMContext, pointer: i64) -> i64 { |
| src/jit.rs | 1052 | executable | jit_executable | pub unsafe extern ""C"" fn jit_load_operand( |
| src/jit.rs | 1100 | executable | jit_executable | pub unsafe extern ""C"" fn jit_field_read( |
| src/jit.rs | 1173 | executable | jit_executable | pub unsafe extern ""C"" fn jit_field_write( |
| src/jit.rs | 1227 | executable | jit_executable | pub unsafe extern ""C"" fn jit_index_set_result( |
| src/jit.rs | 1289 | executable | jit_executable | pub unsafe extern ""C"" fn jit_prepare_field_call(ctx: *mut VMContext, count: i64) -> i64 { |
| src/jit.rs | 1322 | executable | jit_executable | pub unsafe extern ""C"" fn jit_for_next( |
| src/jit.rs | 1391 | executable | jit_executable | pub unsafe extern ""C"" fn jit_indexed_read( |
| src/jit.rs | 1411 | executable | jit_executable | pub unsafe extern ""C"" fn jit_indexed_read_cached( |
| src/jit.rs | 1503 | executable | jit_executable | pub unsafe extern ""C"" fn jit_loop_dense_view(ctx: *mut VMContext, slot: i64) -> i64 { |
| src/jit.rs | 1528 | executable | jit_executable | pub unsafe extern ""C"" fn jit_loop_indexed_read( |
| src/jit.rs | 1571 | executable | jit_executable | pub unsafe extern ""C"" fn jit_indexed_write( |
| src/jit.rs | 1649 | executable | jit_executable | pub unsafe extern ""C"" fn jit_try_pop_rebind( |
| src/jit.rs | 1852 | executable | jit_executable | pub unsafe extern ""C"" fn jit_guard_append_path( |
| src/jit.rs | 1899 | executable | jit_executable | pub unsafe extern ""C"" fn jit_update_binding_path( |
| src/jit.rs | 1929 | executable | jit_executable | pub unsafe extern ""C"" fn jit_append_binding_path( |
| src/jit.rs | 1959 | executable | jit_executable | unsafe fn jit_mutate_binding_path( |
| src/jit.rs | 2127 | executable | jit_executable | pub unsafe extern ""C"" fn jit_loop_resume_guard(ctx: *mut VMContext, value: i64, kind: i64) -> i64 { |
| src/jit.rs | 2193 | executable | jit_executable | pub unsafe extern ""C"" fn jit_loop_resume_prepare(ctx: *mut VMContext, pc: i64) -> i64 { |
| src/jit.rs | 2210 | executable | jit_executable | pub unsafe extern ""C"" fn jit_owned_operator( |
| src/jit.rs | 2267 | executable | jit_executable | pub unsafe extern ""C"" fn jit_load_local_slot(ctx: *mut VMContext, slot: i64) -> i64 { |
| src/jit.rs | 2299 | executable | jit_executable | pub unsafe extern ""C"" fn jit_store_local_slot( |
| src/jit.rs | 2337 | executable | jit_executable | pub unsafe extern ""C"" fn jit_store_variable( |
| src/jit.rs | 2382 | executable | jit_executable | pub unsafe extern ""C"" fn jit_scalar_type_error( |
| src/jit.rs | 2418 | executable | jit_executable | pub unsafe extern ""C"" fn jit_arithmetic_error( |
| src/jit.rs | 2446 | executable | jit_executable | pub unsafe extern ""C"" fn jit_local_initialization( |
| src/jit.rs | 2490 | executable | jit_executable | pub unsafe extern ""C"" fn jit_runtime_failed(ctx: *mut VMContext) -> i64 { |
| src/jit.rs | 2511 | executable | jit_executable | pub unsafe extern ""C"" fn jit_assign_variable( |
| src/jit.rs | 2591 | executable | jit_executable | pub unsafe extern ""C"" fn jit_store_variable_from_stack(ctx: *mut VMContext, name_hash: i64) -> i64 { |
| src/jit.rs | 2645 | executable | jit_executable | pub unsafe extern ""C"" fn jit_append_local( |
| src/jit.rs | 2741 | executable | jit_executable | pub unsafe extern ""C"" fn jit_append_result(ctx: *mut VMContext) -> i64 { |
| src/jit.rs | 2750 | executable | jit_executable | unsafe fn jit_append_target( |
| src/jit.rs | 2782 | executable | jit_executable | pub unsafe extern ""C"" fn jit_release_rebind( |
| src/jit.rs | 2859 | executable | jit_executable | pub unsafe extern ""C"" fn jit_try_string_append( |
| src/jit.rs | 2954 | executable | jit_executable | pub unsafe extern ""C"" fn jit_try_append( |
| src/jit.rs | 3071 | executable | jit_executable | pub unsafe extern ""C"" fn jit_append_const_string_in_place( |
| src/jit.rs | 3121 | executable | jit_executable | pub unsafe extern ""C"" fn jit_append_const_char_in_place( |
| src/jit.rs | 3174 | executable | jit_executable | pub unsafe extern ""C"" fn jit_local_slot_dict_get( |
| src/jit.rs | 3337 | executable | jit_executable | pub unsafe extern ""C"" fn jit_local_slot_dict_set( |
| src/jit.rs | 3612 | executable | jit_executable | pub unsafe extern ""C"" fn jit_local_slot_int_dict_get( |
| src/jit.rs | 3695 | executable | jit_executable | pub unsafe extern ""C"" fn jit_local_slot_int_dict_set( |
| src/jit.rs | 3843 | executable | jit_executable | pub unsafe extern ""C"" fn jit_int_dict_unique_ptr(ctx: *mut VMContext, slot_index: i64) -> i64 { |
| src/jit.rs | 3922 | executable | jit_executable | pub unsafe extern ""C"" fn jit_int_dict_get_ptr(dict_ptr: i64, key: i64) -> i64 { |
| src/jit.rs | 3981 | executable | jit_executable | pub unsafe extern ""C"" fn jit_dense_int_dict_int_get_ptr(dict_ptr: i64, key: i64) -> i64 { |
| src/jit.rs | 4011 | executable | jit_executable | pub unsafe extern ""C"" fn jit_dense_int_dict_int_full_get_ptr(dict_ptr: i64, key: i64) -> i64 { |
| src/jit.rs | 4038 | executable | jit_executable | pub unsafe extern ""C"" fn jit_int_dict_set_ptr(dict_ptr: i64, key: i64, value: i64) -> i64 { |
| src/jit.rs | 4109 | executable | jit_executable | pub unsafe extern ""C"" fn jit_dense_int_dict_int_set_ptr( |
| src/jit.rs | 4145 | executable | jit_executable | pub unsafe extern ""C"" fn jit_dense_int_dict_int_full_set_ptr( |
| src/jit.rs | 4180 | executable | jit_executable | pub unsafe extern ""C"" fn jit_load_variable_float(ctx: *mut VMContext, name_hash: i64) -> f64 { |
| src/jit.rs | 4226 | executable | jit_executable | pub unsafe extern ""C"" fn jit_store_variable_float(ctx: *mut VMContext, name_hash: i64, value: f64) { |
| src/jit.rs | 4261 | executable | jit_executable | pub unsafe extern ""C"" fn jit_check_type_int(ctx: *mut VMContext, name_hash: i64) -> i64 { |
| src/jit.rs | 4307 | executable | jit_executable | pub unsafe extern ""C"" fn jit_check_type_float(ctx: *mut VMContext, name_hash: i64) -> i64 { |
| src/jit.rs | 4353 | executable | jit_executable | pub unsafe extern ""C"" fn jit_push_int(ctx: *mut VMContext, value: i64) -> i64 { |
| src/jit.rs | 4389 | executable | jit_executable | pub unsafe extern ""C"" fn jit_set_return_int(ctx: *mut VMContext, value: i64) -> i64 { |
| src/jit.rs | 4408 | executable | jit_executable | pub unsafe extern ""C"" fn jit_set_return_scalar(ctx: *mut VMContext, value: i64, kind: i64) -> i64 { |
| src/jit.rs | 4422 | executable | jit_executable | pub unsafe extern ""C"" fn jit_return_scalar_kind(ctx: *mut VMContext) -> i64 { |
| src/jit.rs | 4432 | executable | jit_executable | pub unsafe extern ""C"" fn jit_owned_truth(ctx: *mut VMContext, payload: i64) -> i64 { |
| src/jit.rs | 4449 | executable | jit_executable | pub unsafe extern ""C"" fn jit_owned_equal( |
| src/jit.rs | 4472 | executable | jit_executable | pub unsafe extern ""C"" fn jit_stack_push_scalar(ctx: *mut VMContext, value: i64, kind: i64) { |
| src/jit.rs | 4496 | executable | jit_executable | pub unsafe extern ""C"" fn jit_stack_take_scalar(ctx: *mut VMContext, value: i64, kind: i64) -> i64 { |
| src/jit.rs | 4522 | executable | jit_executable |     unsafe { jit_set_return_int(ctx as *mut VMContext, value) } |
| src/jit.rs | 4535 | executable | jit_executable | pub unsafe extern ""C"" fn jit_get_return_int(ctx: *mut VMContext) -> i64 { |
| src/jit.rs | 4559 | executable | jit_executable | pub unsafe extern ""C"" fn jit_get_arg(ctx: *mut VMContext, index: i64, name_hash: i64) -> i64 { |
| src/jit.rs | 4580 | executable | jit_executable | pub unsafe extern ""C"" fn jit_enter_function(ctx: *mut VMContext) -> i64 { |
| src/jit.rs | 4628 | executable | jit_executable | pub unsafe extern ""C"" fn jit_leave_function(ctx: *mut VMContext) { |
| src/jit.rs | 4669 | executable | jit_executable | pub unsafe extern ""C"" fn jit_call_function( |
| src/jit.rs | 4790 | executable | jit_executable | pub unsafe extern ""C"" fn jit_dict_get(ctx: *mut VMContext) -> i64 { |
| src/jit.rs | 4921 | executable | jit_executable | pub unsafe extern ""C"" fn jit_dict_set(ctx: *mut VMContext) -> i64 { |
| src/jit.rs | 5404 | executable | jit_executable |         let (name, names) = unsafe { &*(shape_ptr as *const NativeStructShape) }; |
| src/jit.rs | 5448 | executable | jit_executable |         let keys = unsafe { &*(keys_ptr as *const Vec<Arc<str>>) }; |
| src/jit.rs | 5458 | executable | jit_executable |         let owned_keys = unsafe { |
| src/jit.rs | 10307 | executable | jit_executable |     pub(crate) unsafe fn free_vm_owned_memory(self) { |
| src/jit.rs | 10312 | executable | jit_executable |         unsafe { self.module.free_memory() }; |
| src/jit.rs | 13500 | executable | jit_executable |         assert_eq!(unsafe { jit_enter_function(&mut context) }, 1); |
| src/jit.rs | 13508 | executable | jit_executable |         assert_eq!(unsafe { jit_enter_function(&mut context) }, 1); |
| src/jit.rs | 13517 | executable | jit_executable |         assert_eq!(unsafe { jit_enter_function(&mut context) }, 0); |
| src/jit.rs | 13522 | executable | jit_executable |         unsafe { jit_leave_function(&mut context) }; |
| src/jit.rs | 13685 | executable | jit_executable |                         let pair = unsafe { |
| src/jit.rs | 13786 | executable | jit_executable |                         unsafe { |
| src/jit.rs | 13807 | executable | jit_executable |                         unsafe { |
| src/jit.rs | 13873 | executable | jit_executable |                 let updated = unsafe { |
| src/jit.rs | 13894 | executable | jit_executable |             let updated = unsafe { |
| src/jit.rs | 13934 | executable | jit_executable |                 unsafe { |
| src/jit.rs | 14087 | executable | jit_executable |                     unsafe { |
| src/jit.rs | 14115 | executable | jit_executable |                 unsafe { |
| src/jit.rs | 14142 | executable | jit_executable |                 unsafe { |
| src/jit.rs | 14299 | executable | jit_executable |                         unsafe { jit_index_set_result(&mut ctx, root, kind, 0, 0, index, 0) }; |
| src/jit.rs | 14316 | executable | jit_executable |                 let updated = unsafe { jit_index_set_result(&mut ctx, root, kind, 0, 0, 200, 0) }; |
| src/jit.rs | 14411 | executable | jit_executable |             unsafe { |
| src/jit.rs | 14479 | executable | jit_executable |         assert_eq!(unsafe { jit_loop_dense_view(&mut context, 0) }, 0); |
| src/jit.rs | 14519 | executable | jit_executable |                 unsafe { |
| src/jit.rs | 14534 | executable | jit_executable |             unsafe { jit_indexed_write(&mut context, 1, root, kind, 0, hash as i64, 0, 0, 7, 0) }, |
| src/jit.rs | 14545 | executable | jit_executable |             unsafe { jit_indexed_write(&mut context, 1, root, kind, 1, hash as i64, 0, 0, 9, 0) }, |
| src/jit.rs | 14680 | executable | jit_executable |                     unsafe { jit_indexed_read_cached(&mut context, root, kind, i, ik, pointer) }; |
| src/jit.rs | 14707 | executable | jit_executable |             unsafe { |
| src/jit.rs | 14762 | executable | jit_executable |             let result = unsafe { |
| src/jit.rs | 14796 | executable | jit_executable |         unsafe { |
| src/jit.rs | 14914 | executable | jit_executable |                 unsafe { jit_append_local(&mut context, 1, payload, kind, 'a' as i64, -1) }, |
| src/jit.rs | 14926 | executable | jit_executable |         assert_eq!(unsafe { jit_append_local(&mut context, 1, payload, kind, 'b' as i64, -1) }, 0); |
| src/jit.rs | 15082 | executable | jit_executable |         let root = unsafe { jit_take_parameter(&mut context, hash as i64, 0) }; |
| src/jit.rs | 15097 | executable | jit_executable |                 unsafe { |
| src/jit.rs | 15671 | executable | jit_executable |         unsafe { |
| src/jit.rs | 15708 | executable | jit_executable |                 assert_eq!(unsafe { jit_owned_truth(&mut context, payload) }, expected); |
| src/jit.rs | 15716 | executable | jit_executable |             assert_eq!(unsafe { jit_owned_truth(&mut context, payload) }, 0); |
| src/jit.rs | 15735 | executable | jit_executable |         unsafe { |
| src/jit.rs | 15753 | executable | jit_executable |         assert_eq!(unsafe { jit_stack_take_scalar(&mut context, payload, kind) }, 1); |
| src/jit.rs | 15762 | executable | jit_executable |         assert_eq!(unsafe { jit_stack_take_scalar(&mut context, payload, kind) }, 1); |
| src/jit.rs | 15771 | executable | jit_executable |         assert_eq!(unsafe { jit_stack_take_scalar(&mut context, payload, kind) }, 1); |
| src/jit.rs | 15778 | executable | jit_executable |         assert_eq!(unsafe { jit_stack_take_scalar(&mut context, payload, kind) }, 0); |
| src/jit.rs | 15805 | executable | jit_executable |             assert_eq!(unsafe { jit_stack_take_scalar(&mut context, payload, kind) }, 0); |
| src/jit.rs | 15829 | executable | jit_executable |         unsafe { |
| src/jit.rs | 15857 | executable | jit_executable |         unsafe { jit_stack_push_scalar(&mut context, 123, 99) }; |
| src/jit.rs | 15868 | executable | jit_executable |     unsafe extern ""C"" fn owned_lifetime_probe(ctx: *mut VMContext, depth: i64) -> i64 { |
| src/jit.rs | 15893 | executable | jit_executable |     unsafe extern ""C"" fn owned_standard_probe(ctx: *mut VMContext) -> i64 { |
| src/jit.rs | 15902 | executable | jit_executable |     unsafe extern ""C"" fn owned_direct_probe(ctx: *mut VMContext, depth: i64) -> i64 { |
| src/jit.rs | 15955 | executable | jit_executable |                         unsafe { |
| src/jit.rs | 16021 | executable | jit_executable |             unsafe { |
| src/jit.rs | 16046 | executable | jit_executable |             unsafe { |
| src/jit.rs | 16071 | executable | jit_executable |             unsafe { |
| src/jit.rs | 16114 | executable | jit_executable |                     let result = unsafe { |
| src/jit.rs | 16192 | executable | jit_executable |             unsafe { jit_for_next(&mut ctx, bytes, kind, 1, crate::native_scalar::INTEGER) }, |
| src/jit.rs | 16203 | executable | jit_executable |             unsafe { jit_for_next(&mut ctx, bytes, kind, index, index_kind) }; |
| src/jit.rs | 16213 | executable | jit_executable |         unsafe { |
| src/jit.rs | 16299 | executable | jit_executable |     unsafe extern ""C"" fn dummy_compiled_fn(_ctx: *mut VMContext) -> i64 { |
| src/jit.rs | 16309 | executable | jit_executable |     unsafe extern ""C"" fn dummy_compiled_fn_with_arg(_ctx: *mut VMContext, arg: i64) -> i64 { |
| src/jit.rs | 16485 | executable | jit_executable |         assert_eq!(unsafe { jit_load_variable(&mut context, hash as i64, 0) }, -1); |
| src/jit.rs | 16492 | executable | jit_executable |         assert_eq!(unsafe { jit_load_variable(&mut context, hash as i64, 0) }, 7); |
| src/jit.rs | 16498 | executable | jit_executable |         assert_eq!(unsafe { jit_load_variable(&mut context, hash as i64, 0) }, 9); |
| src/jit.rs | 16517 | executable | jit_executable |         unsafe { |
| src/jit.rs | 17643 | executable | jit_executable |         unsafe { |
| src/module.rs | 1036 | non_executable | src_comment_or_string |             ""expected unsafe traversal error, got: {}"", |
| src/process_lifetime.rs | 29 | executable | src_executable_other |     let job = unsafe { CreateJobObjectW(ptr::null(), ptr::null()) }; |
| src/process_lifetime.rs | 37 | executable | src_executable_other |     let configured = unsafe { |
| src/process_lifetime.rs | 47 | executable | src_executable_other |     if configured == 0 \|\| unsafe { AssignProcessToJobObject(job, GetCurrentProcess()) } == 0 { |
| src/process_lifetime.rs | 51 | executable | src_executable_other |         unsafe { CloseHandle(job) }; |
| src/upgrade.rs | 269 | non_executable | src_comment_or_string |             return Err(""unsafe ZIP entry"".into()); |
| src/upgrade.rs | 288 | non_executable | src_comment_or_string |                 return Err(""unsafe, duplicate, or oversized TAR entry"".into()); |
| src/upgrade.rs | 504 | non_executable | src_comment_or_string |         return Err(""unsafe upgrade lock path"".into()); |
| src/upgrade/tests.rs | 317 | executable | src_executable_other |     if unsafe { libc::geteuid() } != 0 { |
| src/upgrade/tests.rs | 499 | non_executable | src_comment_or_string |     archive.extend(tar_bytes(&[(""../unsafe"", b""evil"", b'0')])); |
| src/vm.rs | 470 | executable | vm_executable |             unsafe { compiler.free_vm_owned_memory() }; |
| src/vm.rs | 9365 | executable | vm_executable |     pub(crate) unsafe fn take_native_arguments(vm: *mut Self, count: usize) -> Vec<Value> { |
| src/vm.rs | 9370 | executable | vm_executable |         let pool = unsafe { &mut *std::ptr::addr_of_mut!((*vm).native_argument_pool) }; |
| src/vm.rs | 9398 | executable | vm_executable |     pub(crate) unsafe fn take_native_path_depth_cache( |
| src/vm.rs | 9405 | executable | vm_executable |         unsafe { std::mem::take(&mut *std::ptr::addr_of_mut!((*vm).path_depth_valid)) } |
| src/vm.rs | 9413 | executable | vm_executable |     pub(crate) unsafe fn restore_native_path_depth_cache( |
| src/vm.rs | 9421 | executable | vm_executable |         unsafe { *std::ptr::addr_of_mut!((*vm).path_depth_valid) = cache }; |
| src/vm.rs | 11089 | executable | vm_executable |                 assert_eq!(unsafe { jit_enter_function(&mut ctx) }, 0); |
| src/vm.rs | 11109 | executable | vm_executable |                 unsafe { |
| src/vm.rs | 11134 | executable | vm_executable |                 unsafe { jit_leave_function(&mut ctx) }; |
| src/vm.rs | 11195 | executable | vm_executable |             let result = unsafe { |
| src/vm.rs | 12246 | executable | vm_executable |         let first = unsafe { VM::take_native_arguments(&mut vm, 3) }; |
| src/vm.rs | 12249 | executable | vm_executable |         let second = unsafe { VM::take_native_arguments(&mut vm, 3) }; |
| src/vm.rs | 12253 | executable | vm_executable |         let mut reused = unsafe { VM::take_native_arguments(&mut vm, 3) }; |
| src/vm.rs | 12278 | executable | vm_executable |         assert_eq!(unsafe { crate::jit::jit_call_function(&mut context, std::ptr::null(), 1) }, 0); |
| src/vm.rs | 12292 | executable | vm_executable |             let mut args = unsafe { VM::take_native_arguments(&mut vm, 1) }; |
| src/vm.rs | 13910 | executable | vm_executable |             unsafe extern ""C"" { |
| src/vm.rs | 13930 | executable | vm_executable |             let status = unsafe { |
| src/vm.rs | 13943 | executable | vm_executable |                 assert_eq!(unsafe { mach_port_deallocate(mach_task_self_, object) }, 0); |
| tests/benchmark_publication_policy_contract.rs | 58 | non_executable | test_comment_or_string |             ""retired launch-unsafe artifact should stay removed: {path}"" |
| tests/bytecode_call_profile.rs | 40 | non_executable | test_comment_or_string | unsafe impl GlobalAlloc for CountingAllocator { |
| tests/bytecode_call_profile.rs | 41 | executable | test_executable |     unsafe fn alloc(&self, layout: Layout) -> *mut u8 { |
| tests/bytecode_call_profile.rs | 44 | executable | test_executable |         unsafe { System.alloc(layout) } |
| tests/bytecode_call_profile.rs | 46 | executable | test_executable |     unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 { |
| tests/bytecode_call_profile.rs | 49 | executable | test_executable |         unsafe { System.alloc_zeroed(layout) } |
| tests/bytecode_call_profile.rs | 51 | executable | test_executable |     unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) { |
| tests/bytecode_call_profile.rs | 53 | executable | test_executable |         unsafe { System.dealloc(ptr, layout) } |
| tests/bytecode_call_profile.rs | 55 | executable | test_executable |     unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 { |
| tests/bytecode_call_profile.rs | 58 | executable | test_executable |         unsafe { System.realloc(ptr, layout, size) } |
| tests/fixtures/unsafe_safety_contracts/malformed_contract.rs | 1 | executable | test_executable | pub unsafe extern ""C"" fn jit_ffi(ptr: *mut i64) -> i64 { |
| tests/fixtures/unsafe_safety_contracts/malformed_contract.rs | 4 | executable | test_executable |     unsafe { *ptr } |
| tests/fixtures/unsafe_safety_contracts/missing_contract.rs | 1 | executable | test_executable | pub unsafe extern ""C"" fn jit_ffi(ptr: *mut i64) -> i64 { |
| tests/fixtures/unsafe_safety_contracts/missing_contract.rs | 2 | executable | test_executable |     unsafe { *ptr } |
| tests/fixtures/unsafe_safety_contracts/type_alias_only.rs | 1 | executable | test_executable | pub type CompiledFn = unsafe extern ""C"" fn(*mut i64) -> i64; |
| tests/fixtures/unsafe_safety_contracts/valid_jit_like.rs | 4 | executable | test_executable | pub unsafe extern ""C"" fn jit_ffi(ptr: *mut i64) -> i64 { |
| tests/fixtures/unsafe_safety_contracts/valid_jit_like.rs | 8 | executable | test_executable |     unsafe { *ptr } |
| tests/fixtures/unsafe_safety_contracts/valid_jit_like.rs | 15 | executable | test_executable |     unsafe { *raw } |
| tests/fixtures/unsafe_safety_contracts/wrong_headings.rs | 1 | executable | test_executable | pub unsafe extern ""C"" fn jit_ffi(ptr: *mut i64) -> i64 { |
| tests/fixtures/unsafe_safety_contracts/wrong_headings.rs | 5 | executable | test_executable |     unsafe { *ptr } |
| tests/generated_artifact_freshness_contract.rs | 150 | non_executable | test_comment_or_string |     let output_md = temp_dir.join(""unsafe.md""); |
| tests/generated_artifact_freshness_contract.rs | 151 | non_executable | test_comment_or_string |     let output_csv = temp_dir.join(""unsafe.csv""); |
| tests/http_route_concurrency.rs | 204 | executable | test_executable |         let signal_result = unsafe { libc::kill(child.id() as libc::pid_t, libc::SIGTERM) }; |
| tests/jit_boolean_returns.rs | 97 | executable | test_executable |             let result = unsafe { compiled(&mut ctx, argument) }; |
| tests/jit_checked_arithmetic.rs | 116 | executable | test_executable |             assert_eq!(unsafe { compiled(&mut ctx, valid) }, expected); |
| tests/jit_checked_arithmetic.rs | 119 | executable | test_executable |             unsafe { compiled(&mut ctx, bad) }; |
| tests/jit_checked_arithmetic.rs | 209 | executable | test_executable |     assert_ne!(unsafe { compiled(&mut ctx) }, 0); |
| tests/jit_global_assignment.rs | 139 | executable | test_executable |         let result = unsafe { compiled(&mut ctx, value) }; |
| tests/jit_immediate_values.rs | 184 | executable | test_executable |         assert_eq!(unsafe { compiled(&mut ctx) }, 0); |
| tests/jit_safety_contract_checker.rs | 162 | non_executable | test_comment_or_string |     assert!(stdout.contains(""Checked 0 executable unsafe boundaries"")); |
| tests/jit_short_circuit.rs | 155 | executable | test_executable |             assert_eq!(unsafe { compiled(&mut ctx) }, 0); |
| tests/jit_short_circuit.rs | 174 | executable | test_executable |         let result = unsafe { compiled(&mut ctx, argument) }; |
| tests/json_serialization_profile.rs | 41 | non_executable | test_comment_or_string | unsafe impl GlobalAlloc for CountingAllocator { |
| tests/json_serialization_profile.rs | 42 | executable | test_executable |     unsafe fn alloc(&self, layout: Layout) -> *mut u8 { |
| tests/json_serialization_profile.rs | 45 | executable | test_executable |         unsafe { System.alloc(layout) } |
| tests/json_serialization_profile.rs | 47 | executable | test_executable |     unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 { |
| tests/json_serialization_profile.rs | 50 | executable | test_executable |         unsafe { System.alloc_zeroed(layout) } |
| tests/json_serialization_profile.rs | 52 | executable | test_executable |     unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) { |
| tests/json_serialization_profile.rs | 54 | executable | test_executable |         unsafe { System.dealloc(ptr, layout) } |
| tests/json_serialization_profile.rs | 56 | executable | test_executable |     unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 { |
| tests/json_serialization_profile.rs | 59 | executable | test_executable |         unsafe { System.realloc(ptr, layout, size) } |
| tests/native_call_transfer.rs | 41 | non_executable | test_comment_or_string | unsafe impl GlobalAlloc for CountingAllocator { |
| tests/native_call_transfer.rs | 42 | executable | test_executable |     unsafe fn alloc(&self, layout: Layout) -> *mut u8 { |
| tests/native_call_transfer.rs | 45 | executable | test_executable |         unsafe { System.alloc(layout) } |
| tests/native_call_transfer.rs | 47 | executable | test_executable |     unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 { |
| tests/native_call_transfer.rs | 50 | executable | test_executable |         unsafe { System.alloc_zeroed(layout) } |
| tests/native_call_transfer.rs | 52 | executable | test_executable |     unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) { |
| tests/native_call_transfer.rs | 54 | executable | test_executable |         unsafe { System.dealloc(ptr, layout) } |
| tests/native_call_transfer.rs | 56 | executable | test_executable |     unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 { |
| tests/native_call_transfer.rs | 59 | executable | test_executable |         unsafe { System.realloc(ptr, layout, size) } |
| tests/native_call_transfer.rs | 133 | executable | test_executable |                 unsafe { |
| tests/native_call_transfer.rs | 169 | executable | test_executable |     unsafe { |
| tests/native_call_transfer.rs | 185 | executable | test_executable |         unsafe { |
| tests/native_call_transfer.rs | 196 | executable | test_executable |     unsafe { |
| tests/native_call_transfer.rs | 229 | executable | test_executable |             assert_eq!(unsafe { jit_call_function(&mut context, std::ptr::null(), 1) }, 0); |
| tests/native_read_allocation.rs | 46 | non_executable | test_comment_or_string | unsafe impl GlobalAlloc for CountingAllocator { |
| tests/native_read_allocation.rs | 47 | executable | test_executable |     unsafe fn alloc(&self, layout: Layout) -> *mut u8 { |
| tests/native_read_allocation.rs | 50 | executable | test_executable |         unsafe { System.alloc(layout) } |
| tests/native_read_allocation.rs | 52 | executable | test_executable |     unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 { |
| tests/native_read_allocation.rs | 55 | executable | test_executable |         unsafe { System.alloc_zeroed(layout) } |
| tests/native_read_allocation.rs | 57 | executable | test_executable |     unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) { |
| tests/native_read_allocation.rs | 59 | executable | test_executable |         unsafe { System.dealloc(ptr, layout) } |
| tests/native_read_allocation.rs | 61 | executable | test_executable |     unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 { |
| tests/native_read_allocation.rs | 64 | executable | test_executable |         unsafe { System.realloc(ptr, layout, size) } |
| tests/native_read_allocation.rs | 77 | executable | test_executable |             unsafe { |
| tests/process_lifetime_contracts.rs | 125 | executable | test_executable |                     unsafe { WaitForSingleObject(grandchild.0, 5000) }, |
| tests/process_lifetime_contracts.rs | 145 | executable | test_executable |             unsafe { |
| tests/process_lifetime_contracts.rs | 159 | executable | test_executable |                         unsafe { OpenProcess(PROCESS_SYNCHRONIZE \| PROCESS_TERMINATE, 0, pid) }; |
| tests/process_lifetime_contracts.rs | 215 | executable | test_executable |                     unsafe { WaitForSingleObject(process.0, 5000) }, |
| tests/runtime_security.rs | 323 | non_executable | test_comment_or_string |         ""expected unsafe traversal error, got: {}"", |
| tests/scalar_append_allocation.rs | 46 | non_executable | test_comment_or_string | unsafe impl GlobalAlloc for CountingAllocator { |
| tests/scalar_append_allocation.rs | 47 | executable | test_executable |     unsafe fn alloc(&self, layout: Layout) -> *mut u8 { |
| tests/scalar_append_allocation.rs | 50 | executable | test_executable |         unsafe { System.alloc(layout) } |
| tests/scalar_append_allocation.rs | 52 | executable | test_executable |     unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 { |
| tests/scalar_append_allocation.rs | 55 | executable | test_executable |         unsafe { System.alloc_zeroed(layout) } |
| tests/scalar_append_allocation.rs | 57 | executable | test_executable |     unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) { |
| tests/scalar_append_allocation.rs | 59 | executable | test_executable |         unsafe { System.dealloc(ptr, layout) } |
| tests/scalar_append_allocation.rs | 61 | executable | test_executable |     unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 { |
| tests/scalar_append_allocation.rs | 64 | executable | test_executable |         unsafe { System.realloc(ptr, layout, size) } |
| tests/scalar_append_allocation.rs | 77 | executable | test_executable |         unsafe { |
| tests/unsafe_safety_gate_contract.rs | 14 | non_executable | test_comment_or_string |         .expect(""failed to run unsafe safety gate help""); |
| tests/unsafe_safety_gate_contract.rs | 29 | non_executable | test_comment_or_string |         .expect(""failed to run unsafe safety gate dry-run""); |
| tests/unsafe_safety_gate_contract.rs | 56 | non_executable | test_comment_or_string |         .expect(""failed to run unsafe safety gate unknown-arg check""); |
