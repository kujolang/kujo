# Unsafe Inventory

Generated: 2026-12-23
Command: bash scripts/generate_unsafe_inventory.sh

## Summary

- Total matches: 67
- Executable matches: 11
- Non-executable matches: 56
- Unknown classifications: 0

Executable matches include declarations and attributes. See UNSAFE_INVENTORY.json for columns and construct kinds.

## Rows

| Path | Line | Kind | Classification | Text |
| --- | ---: | --- | --- | --- |
| scripts/unsafe-inventory/src/main.rs | 54 | non_executable | scripts_comment_or_string |         let kind = if word(Some(token), "unsafe") { |
| scripts/unsafe-inventory/src/main.rs | 125 | non_executable | scripts_comment_or_string |         return Err("unclassified unsafe tokens in source".into()); |
| scripts/unsafe-inventory/src/main.rs | 157 | non_executable | scripts_comment_or_string |         return Err("unsafe source sites remain".into()); |
| scripts/unsafe-inventory/src/main.rs | 176 | non_executable | scripts_comment_or_string |                 r#"#[cfg(any())] unsafe extern "C" fn f() { unsafe /* gap */ {} unsafe {} } |
| scripts/unsafe-inventory/src/main.rs | 177 | non_executable | scripts_comment_or_string |             unsafe impl T for A {} unsafe trait T {} unsafe extern "C" {} |
| scripts/unsafe-inventory/src/main.rs | 178 | non_executable | scripts_comment_or_string |             type F = unsafe fn(); macro_rules! m { () => { unsafe {} } }"# |
| scripts/unsafe-inventory/src/main.rs | 188 | non_executable | scripts_comment_or_string |                 r#"#[unsafe(no_mangle)] #[export_name = "a"] #[cfg_attr(test,link_section="a")] fn f(no_mangle: u8) {}"# |
| scripts/unsafe-inventory/src/main.rs | 196 | non_executable | scripts_comment_or_string |         assert!(kinds(r#"/* unsafe {} */ let r#unsafe = "unsafe fn"; // unsafe"#).is_empty()); |
| scripts/unsafe-inventory/src/report.rs | 37 | non_executable | scripts_comment_or_string |             } else if line.split(\|c: char\| !c.is_alphanumeric() && c != '_').any(\|w\| w == "unsafe") |
| scripts/unsafe-inventory/tests/gate.rs | 17 | non_executable | scripts_comment_or_string |         fs::write(root.join("src/jit.rs"), "fn main() {} // unsafe {}").unwrap(); |
| scripts/unsafe-inventory/tests/gate.rs | 19 | non_executable | scripts_comment_or_string |             Command::new(env!("CARGO_BIN_EXE_kujo-unsafe-inventory")) |
| scripts/unsafe-inventory/tests/gate.rs | 27 | non_executable | scripts_comment_or_string |         fs::write(&new_file, "macro_rules! m { () => { unsafe {} } }").unwrap(); |
| src/interpreter/native_functions/compression.rs | 241 | non_executable | src_comment_or_string |         writer.write_all(b"unsafe").unwrap(); |
| src/interpreter/native_functions/confined_write_windows.rs | 46 | executable | src_executable |     let result = unsafe { |
| src/interpreter/native_functions/confined_write_windows.rs | 65 | executable | src_executable |         return Err(io::Error::from_raw_os_error(unsafe { RtlNtStatusToDosError(result) } as i32)); |
| src/interpreter/native_functions/crypto.rs | 2370 | non_executable | src_comment_or_string |         fs::write(&invalid_path, b"unsafe \r\n").unwrap(); |
| src/interpreter/native_functions/io.rs | 759 | non_executable | src_comment_or_string |                                     "Refusing unsafe private spool directory '{}' (must be a directory without group/other write permission)", |
| src/interpreter/native_functions/io.rs | 1573 | non_executable | src_comment_or_string |             matches!(refused, Value::Error(message) if message.contains("unsafe private spool directory")) |
| src/interpreter/native_functions/pdf.rs | 658 | non_executable | src_comment_or_string |                         "unsupported or unsafe pdf HTML attribute '{key}' on '{name}'" |
| src/interpreter/native_functions/pdf.rs | 1098 | non_executable | src_comment_or_string |             "<p onclick=\"steal()\">unsafe</p>", |
| src/interpreter/native_functions/pdf.rs | 1099 | non_executable | src_comment_or_string |             "<p style=\"background:url(https://attacker.test/x)\">unsafe</p>", |
| src/interpreter/native_functions/pdf.rs | 1102 | non_executable | src_comment_or_string |             let error = render_html(html).expect_err("unsafe HTML must fail closed"); |
| src/interpreter/native_functions/pdf.rs | 1105 | non_executable | src_comment_or_string |                     \|\| error.contains("unsafe") |
| src/interpreter/native_functions/tls.rs | 758 | non_executable | src_comment_or_string |             &[plain, string_value("unsafe")], |
| src/jit.rs | 61 | executable | jit_executable |     unsafe { std::mem::transmute(code_ptr) } |
| src/jit.rs | 69 | executable | jit_executable |     unsafe { std::mem::transmute(code_ptr) } |
| src/jit.rs | 291 | executable | jit_executable | pub type CompiledFn = unsafe extern "C" fn(&mut VMContext) -> i64; |
| src/jit.rs | 296 | executable | jit_executable | pub type CompiledFnWithArg = unsafe extern "C" fn(&mut VMContext, i64) -> i64; |
| src/jit.rs | 298 | non_executable | jit_comment_or_string | /// Invoke a compiled JIT function through one audited unsafe boundary. |
| src/jit.rs | 315 | executable | jit_executable |     let status = unsafe { compiled_fn(ctx) }; |
| src/jit.rs | 319 | non_executable | jit_comment_or_string | /// Invoke a single-argument compiled JIT function through one audited unsafe boundary. |
| src/jit.rs | 340 | executable | jit_executable |     let status = unsafe { compiled_fn(ctx, arg) }; |
| src/jit.rs | 9216 | executable | jit_executable |     pub(crate) unsafe fn free_vm_owned_memory(self) { |
| src/jit.rs | 9220 | executable | jit_executable |         unsafe { self.module.free_memory() }; |
| src/module.rs | 1043 | non_executable | src_comment_or_string |             "expected unsafe traversal error, got: {}", |
| src/upgrade.rs | 269 | non_executable | src_comment_or_string |             return Err("unsafe ZIP entry".into()); |
| src/upgrade.rs | 288 | non_executable | src_comment_or_string |                 return Err("unsafe, duplicate, or oversized TAR entry".into()); |
| src/upgrade.rs | 504 | non_executable | src_comment_or_string |         return Err("unsafe upgrade lock path".into()); |
| src/upgrade/tests.rs | 499 | non_executable | src_comment_or_string |     archive.extend(tar_bytes(&[("../unsafe", b"evil", b'0')])); |
| src/vm.rs | 433 | executable | vm_executable |             unsafe { compiler.free_vm_owned_memory() }; |
| tests/benchmark_publication_policy_contract.rs | 58 | non_executable | tests_comment_or_string |             "retired launch-unsafe artifact should stay removed: {path}" |
| tests/generated_artifact_freshness_contract.rs | 150 | non_executable | tests_comment_or_string |     let output_md = temp_dir.join("unsafe.md"); |
| tests/generated_artifact_freshness_contract.rs | 151 | non_executable | tests_comment_or_string |     let output_csv = temp_dir.join("unsafe.csv"); |
| tests/jit_safety_contract_checker.rs | 18 | non_executable | tests_comment_or_string | const MALFORMED_CONTRACT: &str = r#"pub unsafe extern "C" fn jit_ffi(ptr: *mut i64) -> i64 { |
| tests/jit_safety_contract_checker.rs | 21 | non_executable | tests_comment_or_string |     unsafe { *ptr } |
| tests/jit_safety_contract_checker.rs | 25 | non_executable | tests_comment_or_string | const MISSING_CONTRACT: &str = r#"pub unsafe extern "C" fn jit_ffi(ptr: *mut i64) -> i64 { |
| tests/jit_safety_contract_checker.rs | 26 | non_executable | tests_comment_or_string |     unsafe { *ptr } |
| tests/jit_safety_contract_checker.rs | 30 | non_executable | tests_comment_or_string | const TYPE_ALIAS_ONLY: &str = r#"pub type CompiledFn = unsafe extern "C" fn(*mut i64) -> i64; |
| tests/jit_safety_contract_checker.rs | 38 | non_executable | tests_comment_or_string | pub unsafe extern "C" fn jit_ffi(ptr: *mut i64) -> i64 { |
| tests/jit_safety_contract_checker.rs | 42 | non_executable | tests_comment_or_string |     unsafe { *ptr } |
| tests/jit_safety_contract_checker.rs | 49 | non_executable | tests_comment_or_string |     unsafe { *raw } |
| tests/jit_safety_contract_checker.rs | 53 | non_executable | tests_comment_or_string | const WRONG_HEADINGS: &str = r#"pub unsafe extern "C" fn jit_ffi(ptr: *mut i64) -> i64 { |
| tests/jit_safety_contract_checker.rs | 57 | non_executable | tests_comment_or_string |     unsafe { *ptr } |
| tests/jit_safety_contract_checker.rs | 178 | non_executable | tests_comment_or_string |     assert!(stdout.contains("Checked 0 executable unsafe boundaries")); |
| tests/runtime_security.rs | 323 | non_executable | tests_comment_or_string |         "expected unsafe traversal error, got: {}", |
| tests/unsafe_inventory_contract.rs | 35 | non_executable | tests_comment_or_string |         .expect("failed to execute unsafe inventory script"); |
| tests/unsafe_inventory_contract.rs | 39 | non_executable | tests_comment_or_string |         "unsafe inventory script should succeed: stdout={} stderr={}", |
| tests/unsafe_inventory_contract.rs | 44 | non_executable | tests_comment_or_string |     let markdown = fs::read_to_string(&output_md).expect("unsafe inventory markdown should exist"); |
| tests/unsafe_inventory_contract.rs | 50 | non_executable | tests_comment_or_string |     let csv = fs::read_to_string(&output_csv).expect("unsafe inventory csv should exist"); |
| tests/unsafe_inventory_contract.rs | 75 | non_executable | tests_comment_or_string |             .expect("failed to execute unsafe inventory script"); |
| tests/unsafe_inventory_contract.rs | 79 | non_executable | tests_comment_or_string |             "unsafe inventory script should succeed: stdout={} stderr={}", |
| tests/unsafe_inventory_contract.rs | 112 | non_executable | tests_comment_or_string |         .expect("failed to execute unsafe inventory script"); |
| tests/unsafe_inventory_contract.rs | 116 | non_executable | tests_comment_or_string |         "unsafe inventory script should succeed: stdout={} stderr={}", |
| tests/unsafe_safety_gate_contract.rs | 14 | non_executable | tests_comment_or_string |         .expect("failed to run unsafe safety gate help"); |
| tests/unsafe_safety_gate_contract.rs | 29 | non_executable | tests_comment_or_string |         .expect("failed to run unsafe safety gate dry-run"); |
| tests/unsafe_safety_gate_contract.rs | 41 | non_executable | tests_comment_or_string |         "[dry-run] cargo run --locked --manifest-path scripts/unsafe-inventory/Cargo.toml -- --check", |
| tests/unsafe_safety_gate_contract.rs | 57 | non_executable | tests_comment_or_string |         .expect("failed to run unsafe safety gate unknown-arg check"); |
