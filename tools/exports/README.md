# Experimental native exports

Kujo functions previously had no general C export builder. Run
`tools/exports/test` for the reduced stateful counter example. Build trusted
source with `tools/exports/build program.kujo output` after caching Cargo
dependencies with `cargo build --locked --no-default-features --lib`.
The builder emits the bridge source, lock, dependency tree and debug dynamic
and static libraries. Use a separate CARGO_TARGET_DIR for concurrent builds.
The generated crate disables default features, including database and JIT.
The library embeds source and runs it with Kujo's bytecode VM on first use.

A declaration `// @abi accumulate -1 i32` exports a C int function named
accumulate with one int argument and fallback -1. Types include i32, handle
(opaque pointer token, never dereferenced), utf8 (NUL terminated), span
(pointer and signed int byte count, negative for NUL terminated), out
(pointer to handle), and tail (pointer to a pointer into the first span).
The caller must supply valid readable input and writable, nonaliasing output
pointers for the call. Null input text maps to null. Positive lengths must
describe readable memory. Invalid UTF-8 selects the fallback. Output slots
may be null. The Kujo function takes prior state (initially null), followed
by inputs, and returns [next state, int result, ...integer outputs] with
tail offsets in bytes. A bad result shape or conversion selects the fallback.

This prototype has one instance per calling thread. Never pass handles
between threads. Recursive entry fails. It does not isolate untrusted code,
recover from process aborts or support unloading with live instances.
The C declaration must match the generated signature. Only tested on Intel macOS.

An optional third argument supplies a self-contained Kujo command source,
compiled into the adjacent embedded executable. The VM compiles bytecode
without the optional optimizer to keep debug statistics off host stderr.
For macOS static clients, link the archive with -Wl,-dead_strip -liconv.
The unrelated counter is tested through the dynamic route.
Add ->i64 after the fallback code to return a signed 64-bit integer.
Use i64 for signed 64-bit input parameters. These map directly to Kujo integers without floating-point conversion.
