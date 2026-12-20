# Kujo Windows deallocation patch

Based on crates.io cranelift-jit 0.113.1, archive SHA-256
`f74630af581f32b99c8f4e06ee45799383ecc0795e3ff8aa86b7584bb2d643fd`.
The extracted library, manifest, tests and license are unchanged except
for src/memory.rs. This copy omits packaging metadata and the nested lockfile.

The original Windows PtrLen reserves pages through VirtualAlloc without
a destructor. Clearing the allocation list therefore leaves published
code executable even after explicit free_memory. Release each non-null
reservation exactly once on owner drop. Log failure without unwinding a
destructor. Normal JITModule destruction still intentionally forgets its
published allocations. Callers must retire native entries before explicit
teardown. The Kujo VM owns that boundary. Run the isolated
vm_drop_revokes_its_executable_entry test on Windows before upgrading or
removing this patch. Review upstream for an equivalent fix on every bump.
