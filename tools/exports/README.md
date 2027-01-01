# Experimental native exports

Kujo functions previously had no general C export builder. Run
`tools/exports/test` for the reduced stateful counter example. Build trusted
source with `tools/exports/build program.kujo output` after caching Cargo
dependencies with `cargo build --locked --no-default-features --lib`.
The builder emits the bridge source, lock, dependency tree and debug dynamic
and static libraries. Use a separate CARGO_TARGET_DIR for concurrent builds.
The generated crate disables default features, including database and JIT.
The library embeds source and runs it with Kujo's bytecode VM on first use.

Large declaration-only libraries can compile in smaller batches on first
use. The host proposes boundaries at unindented function declarations
after 512 KiB. The lexer and parser must accept every complete section,
and the AST must contain only function definitions or exported functions.
Each function already compiles separately and top-level function bodies
resolve globals when called. The VM installs definitions in source order
after all batches compile. No partial module becomes visible on error.

An invalid boundary, mixed top-level statements or any compiler failure
selects ordinary whole-program compilation. In those cases speculative
compilation can add startup work. The target size is not a hard limit
on function size or memory. Run `tools/exports/test-batches --dynamic-only
/absolute/path/to/libkujo.rlib` with the release dependency directory next
to the rlib to exercise forward calls, redefinitions, whole-program
fallback and a malformed final declaration.

A declaration `// @abi accumulate -1 i32` exports a C int function named
accumulate with one int argument and fallback -1. Types include i32, handle
(opaque pointer token, never dereferenced), utf8 (NUL terminated), span
(pointer and signed int byte count, negative for NUL terminated), out
(pointer to handle), and tail (pointer to a pointer into the first span).
The caller must supply valid readable input and writable, nonaliasing output
pointers unless a profile explicitly permits aliasing. Null input text
maps to null. Positive lengths must
describe readable memory. Invalid UTF-8 in a text input selects the fallback. Output slots
may be null. The Kujo function takes prior state (initially null), followed
by inputs, and returns [next state, int result, ...integer outputs] with
tail offsets in bytes. A bad result shape or conversion selects the fallback.

The default profile has one instance per calling thread. Never pass its handles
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

## Public constant character arrays

When a C consumer needs the same address from an array symbol and a
function, declare both exports in the source.

```kujo
// @abi palette_label cstr
// @abi palette_title 0 ->cstr:palette_label
export func palette_title(state) { return [state,"Artist palette 1.2"] }
```

The C declarations are `extern const char palette_label[];` and
`extern const char *palette_title(void);`. The generator compiles the
literal into one immutable array with a trailing NUL. The C accessor
returns the array address directly and does not initialize the VM. The
pointer is shared by all threads and valid until library unload. Do not
modify or free it. A record can reference `fn:palette_title`. Array names
are rejected in function slots.

The accessor directive must be followed immediately by the exact
single-line function form above, with the parameter named `state`. Its
value must be unescaped printable ASCII, at most 8192 bytes. Quotes,
backslashes, interpolation and expressions are rejected. Each array
requires one public zero-argument accessor with status 0. This restricted
form ensures the generated constant and ordinary Kujo calls use the same
literal. Run `tools/exports/test` to check the example through the linker
and a function table. The `--dynamic-only /path/to/libkujo.rlib` variant
uses an existing lean Kujo build.

## Buffers and ownership

The counter fixture also tests a binary label cache. The previous bridge
accepted NUL-delimited text only, could not return stable data addresses
and had no foreign buffer lifetime mechanism. `tools/exports/test` now
covers embedded zero bytes, independent output slots, transient copies,
rejected and replaced inputs, disposal and a binary64 calculation.

- `f64` and `->f64` pass a C double and a Kujo float.
- `->buffer` takes fallback 0 and no out parameters. Return
  `[state, bytes_or_string_or_null, owner, index]` with two signed integer
  keys. Null returns NULL. Otherwise the read-only address has a trailing
  zero and remains stable until different content replaces that key, its
  owner is invalidated, or the thread exits.
- `handle slot lease:-1` expands to an opaque owner, signed int slot,
  byte pointer, signed int byte count and a pointer-sized release callback.
  `leasez:-1` also accepts a negative count for NUL-terminated input.
  Kujo receives owner, slot and copied bytes (or null). The declaration
  chooses the reserved integer tag for copy-only inputs. Null callback
  pointers also require no release. Other callbacks must implement
  `void release(void*)`. A successful zero status replaces the slot's
  lease, releasing its previous input. A failed call releases the rejected
  non-null input. A plain `slot` without a new lease also replaces the
  previous lease on success.
- Use `handle slot-clear:8` when an operation both removes the old
  resource and returns a particular nonzero i32 status (8 here). Status
  zero still replaces the slot. On the declared error the wrapper removes
  the previous lease before releasing the rejected input. Other errors
  preserve the old lease. This includes sentinel inputs from bounded
  imports. Return a distinct status if the previous value is retained.
  The declaration must agree with how the program updates its own state.
  See `paint_replace` in `counter.kujo`.
- Use `invalidate`, `unlease` or `dispose` in place of the first handle to
  clear output storage, release all input leases or do both respectively
  after invocation, independent of its status. The caller must dispose
  owners before thread teardown and before unloading any callback code.
- `handle takeleases` accepts two owner tokens and requires an integer
  status with a nonzero fallback. On zero status, transfer all input
  leases from the first owner to the second by slot. Displaced destination
  leases, including slots absent at the source, are released in ascending
  slot order after publishing the move. Release callbacks may re-enter.
  Equal tokens consume all leases on that owner. Failure preserves both
  sets. Output buffers remain separate. This operation transfers lifetime
  obligations only. The Kujo function moves the corresponding values.
  Callbacks must not throw, unwind, jump or reenter. No cross-thread use in the default profile.
  The pointer-sized function representation is tested on Intel macOS only.

## Callback vectors and owner metadata

`->handle` returns an opaque pointer token from an integer. A
`->retained` result works like `->buffer` with a separate lifetime that
survives `invalidate` until disposal or replacement. Both require fallback 0.

A `vectors` input expands to a callback and its opaque context. The
signature is `int (*)(void *, int, char **, char **)`. The right array
sets the count. The left argument can be an array of the same length or
`null` for an absent vector. For example, `[state, [null, ["R","G","B"],3]]`
passes a count of three, a null left pointer and three channel names.
An empty left array still requires an empty right array. Nullable entries
in either array are private NUL-terminated copies or null pointers valid
during this callback only. Kujo receives three trailing arguments,
a callback-present flag, a continuation (initially null) and the previous
return code (initially 0). Return `[state, [left, right, continuation]]`
to yield or the regular result to finish. The bridge commits state and
releases the VM borrow before calling foreign code, allowing a nested
same-thread invocation. Only yield when the callback is present. Handle
its status in Kujo and keep continuations bounded. Foreign code must
return normally. This facility does not authorize reentry during release
callbacks. The counter test traverses paired color labels, reenters
the exported scale operation and returns an early-stop code.

## Registered handle visitors

The brush example in counter.kujo registers a nullable `visitor` input
after an initial owner handle. Its C type is void (*)(void *, int, void **).
The Kujo function receives zero for null or a thread-local token. A zero
status installs the pointer. Keep the foreign code valid until successful
`forget` on the owner, which removes its entries and output buffers.
Repeated registration of the same address and owner reuses the token.
Do not reuse a token after forgetting its owner or outside its instance.

Put `dispatch` before the native parameters to allow the exported function
to yield [state, [visitorToken, contextHandle, argumentHandles]]. The bridge
calls the registered visitor outside the VM borrow and resumes the Kujo
function named by appending _resume with updated state and contextHandle.
Use fresh argument handles. Their pinned output buffers expire at visitor
return. Visitors may reenter the same instance and must return normally.
A continuation can yield again. Kujo owns termination and context cleanup.

For cooperative scheduling, return [state, ["yield", contextHandle, []]].
The bridge publishes state and releases the VM borrow before yielding
the thread to the scheduler. It then calls the ordinary continuation with
the latest state. With `dispatch_status` the status is zero. No visitor
is required. Payloads must be empty. Call guards remain held, so another
entry must be able to run without acquiring a conflicting guard. Scheduling
is advisory. This does not guarantee fairness or a time bound. A caller
that requires interruption must inspect state at each continuation.

`->void` discards the Kujo status on return. The input forms `copy:-1`,
`copyz:-1` and `copy16z:-1` take the same pointer, signed byte length and
release arguments as `lease`, `leasez` and `lease16z`, respectively. For
`copy16z`, a negative length scans through the first complete zero 16-bit
unit and excludes that terminator. A nonnegative length copies exactly
that many bytes, including embedded zeros or an odd final byte.

The copied value can outlive the call. A supplied release function runs
once for a non-null input before the export returns, including on argument
conversion failure. No lease is stored. A null release pointer or the
declared integer sentinel suppresses release. See `copy_glyph` for a
non-default sentinel and a release callback that changes the source.

## Sharing an exported instance

An explicit `// @shared` line in trusted source selects one library-wide
instance and shared registries. The brush test registers on the main thread
and dispatches, reenters and releases an input on a worker. A mutex protects
VM state during each invocation. It is released across visitor callbacks.
Callers must serialize access to a given owner across the entire operation,
including suspended calls, borrowed pointers and disposal. Do not rely on
a thread exit to release resources. Release all leases and forget all owners
before unloading. Release callbacks must tolerate execution on the thread
that replaces or disposes the value. Shared selection does not make other
thread-affine native APIs portable.

Within a vectors export, yield [state, [visitorToken, contextHandle,
[argumentHandles, continuation]]] to dispatch a registered visitor before
or between vector calls. The next invocation receives the continuation
and status zero. The visitor and vector callbacks have separate lifetimes.
The brush_labels example sends one brush event followed by a color label.

## Text notifications and decisions

Use `tagged_notice` when a notification needs an object pointer and a
signed tag in addition to the user pointer and text. The nullable callback
has signature `void(void*, void*, int, const char*)`. Yield
`[state, [token, continuationHandle, [userHandle, objectHandle, tag, text]]]`.
The callback may re-enter the library. Both handles are opaque. The
NUL-free UTF-8 string lives through callback return. Invalid payloads or
tags outside signed 32-bit range fail before calling native code.
Like other void callbacks this resumes with the continuation alone, or
with a trailing zero status under `dispatch_status`. See `request_swatch`.

The same event shape with `tagged_notice16` calls
`void(void*, void*, int, const void*)` with a native-endian UTF-16
string. The pointer is aligned for 16-bit units and includes a zero
terminator. It remains valid until the callback returns. Interior NUL
characters are rejected before dispatch. See set_palette16.

The meter and interval examples in `counter.kujo` register nullable callbacks.
Use the following payloads in the argument array of a visitor event.

| Descriptor | C callback | Payload |
| --- | --- | --- |
| `measured_notice` | `void(void*, const char*, uint64_t)` | `[user,text,amount]` |
| `paired_notice` | `void(void*, int, const char*, const char*, int64_t)` | `[user,tag,first,second,value]` |
| `range_notice` | `void(void*, void*, int32_t, const char*, const char*, int64_t, int64_t)` | `[user,object,tag,first,second,start,end]` |
| `named_u32x3` | `unsigned int(void*, const char*, unsigned int, unsigned int, unsigned int)` | `[user,name,a,b,c]` |
| `named_status` | `int(void*, void*, const char*, int)` | `[user,object,name,count]` |

Strings must be NUL-free UTF-8. Their storage lasts through callback
return, including reentry. Amount accepts nonnegative signed Kujo integers
through INT64_MAX. Value and both interval endpoints accept the full
signed 64-bit range. The host preserves endpoint order. Tag and
count must fit signed 32 bits. Invalid arguments select the fallback
without invoking the callback. The three notices resume like other void
callbacks. The `named_status` callback resumes with the signed return value.

The nullable `named_u32x3` visitor takes three Kujo integers in 0 through
4294967295. The bridge checks each argument before the call. The return
value resumes as a nonnegative Kujo integer in the same range. Use an
`->i64` export when forwarding the full result directly to a C caller.
The palette example in `counter.kujo` exercises the full unsigned range,
invalid channels, a NUL in the label, reentry and callback removal.

A nullable `notice` callback has signature `void(void*, const char*)`.
Yield [state, [token, continuationHandle, [userHandle, text]]] to send a
notification. A nullable `filter4` callback returns int and takes a void
pointer, an int and four const char pointers. Yield with payload
[userHandle, tag, a, b, c, d]. Each field may be null, a string or
a byte buffer. Bytes are copied without UTF-8 conversion. A zero anywhere
in a string or byte buffer selects the export fallback before calling the
filter. A null field supplies a null pointer. An empty field supplies a
pointer to a terminator. The pointers live only during the callback.
The filter status follows the continuation handle in the resume function or becomes
the status input when using vectors. Tokens distinguish callback signatures.
Registration returning a handle installs the callback regardless of the
previous handle returned. Integer registrations still require status zero.
Release all registrations via forget. See set_printer and set_filter in
counter.kujo for replacement, null and signed-status examples.

A `bytespan` expands to the same `const char *, int` pair as `span`.
It copies raw bytes into a Kujo bytes value without decoding UTF-8.
A negative count reads up to the first NUL. A nonnegative count stops
at the bound or the first NUL, whichever comes first. Zero returns an
empty buffer without reading the pointer. A null pointer always gives
Kujo null. For binary data containing zeros, use `bytes:N` instead.

`boundedspan` takes the same native arguments as `bytespan` and passes
`[bytes_or_null, declared_count, ends_in_nul]` to Kujo. The copied bytes
still stop before the first NUL. **A non-null pointer with a positive count
must provide the entire declared range of readable bytes**, even when
an earlier NUL is present. The boolean reports whether the last declared
byte is zero. It is false for a null pointer or a nonpositive count.
Negative counts require a NUL-terminated input. Zero reads no bytes.
Keep using `bytespan` when only the prefix through the first NUL is readable.

A tail output uses the first preceding `span`, `bytespan`, `boundedspan`
or `units16span` argument.
Return a byte offset within the original input or at its end. The
`next_ink` test passes invalid UTF-8 followed by a separate text span
and verifies the tail still points inside the first input. The result type
and dispatch modifiers consume no native arguments. The next_color test
checks a span, an opaque output and the exact position of the tail pointer.

`optional_tail` has the same native pointer type and offset convention as
`tail`. It leaves the destination untouched on entry and when the Kujo
result field is null or a negative integer. Zero writes the original input
pointer. Use an i32 status with a direct call or `dispatch_status` with
pointer and optional tail outputs.

A progress callback has type int(void*,int). Yield [state, [token,
continuationHandle, [userHandle, count]]]. Use dispatch_status instead
of dispatch for operations which need a uniform two-argument resume
signature after state. It supplies status zero after void calls and the
returned integer for a progress or filter result. The percentage test
passes an opaque owner and a progress count to C and checks the response.

The `units16span` descriptor expands to a pointer and signed int byte
bound. It passes one raw Kujo byte buffer, preserving byte order. A
negative bound requires a complete 16-bit zero terminator. Otherwise
the caller provides readable bytes up to the first complete zero unit
or the byte bound, whichever comes first. The copy excludes the terminator
and preserves an odd final byte without inspecting a byte beyond the bound.
A null pointer gives Kujo null. An unaligned pointer is valid. A `tail`
offset counts bytes, including any odd final byte. The `next_glyph` test
places a short terminated input and an odd-length input against a guard page.

The units16 argument copies bytes through, but excluding, a zero 16-bit
unit. The caller supplies a valid pointer through that terminator or null.
The lease16z form follows leasez ownership, with a byte count and two-byte
termination for negative lengths. Positive counts copy exactly that many
bytes, including zeros. These forms preserve byte order. The Kujo caller
selects an encoding and validates the content. The label test covers
unaligned reads, explicit lengths, internal zeros and replacement releases.

A nullable `pair_bytes` registration accepts a callback of type
`int(void*, int, const void*, int, const void*)`. Dispatch with
`[state,[token,continuation,[user,left,right]]]` and two Kujo strings
or two byte buffers. Mixed pairs are rejected. Lengths count UTF-8 bytes
for strings and raw bytes for buffers, including embedded zeros. Both
addresses are even and non-null, including for empty inputs. Pointers
remain valid only during this call, including nested calls. The resume
function receives the signed C result. See the swatch matcher in
`counter.kujo` and `test` for registration, reentry and removal.

A nullable `finalizer` callback has type `void(void*)`. Dispatch with
`[state,[token,owner,[]]]` and a unique nonzero owner. The callback can
reenter another export with result kind `->workspace`. That export returns
`[state,owner,byte_count]` for an authorized active owner or a zero owner
to return NULL. The first positive request (up to 8 MiB) obtains zeroed
u128-aligned storage. Later requests return that original address without
resizing. A nonpositive request only looks up an existing allocation.
The caller must respect the original size, serialize access and dispatch
the finalizer exactly once. On return the bridge releases the allocation
and every borrowed pointer expires. The canvas test covers these lifetimes.

A nullable `destructor` accepts the same C signature, `void(void*)`, for
an opaque caller-owned resource. Dispatch with
`[state,[token,continuation,[pointer]]]`. The callback receives the pointer
and the Kujo resume function receives the independent continuation handle.
The host never reads the resource or releases workspace storage on this
path. Keep the callback code live until the owner is forgotten. The Kujo
program controls when to dispatch and must avoid releasing a pointer twice.

The canvas test models a pointer that also names a live workspace. On
ed345fd2, passing this pointer as a `finalizer` context called the function
once and erased that workspace. A label attached to a canvas needs an
independent lifetime. The test releases the label, checks that the same
workspace is still reachable, then finalizes the canvas separately.

## Caller-owned buffers

Retained slots cannot return two independent mutable copies or let callers
resize one after the original owner has closed. The counter fixture tests
both operations, failed resize, embedded non-UTF-8 input, and release from
another thread. Run `tools/exports/test` with the cached lean dependencies.

- `->owned` returns a fresh mutable pointer from `[state, string_or_bytes]`.
  One zero byte follows the data. A null value returns a null pointer.
  With one `out64` on a direct export, use `[state, bytes_or_null, length]`.
  A non-null packet requires its exact length, with no added terminator.
  An empty packet returns null. Null can report a required length or signed
  error sentinel. Invalid packets publish neither state nor allocation,
  and leave the optional length output initialized to zero.
- `->resize` returns a mutable pointer from `[state, address, byte_count]`.
  Address zero allocates. Size zero releases. A negative count or failed
  reservation returns null and leaves the previous allocation live.
  Growth preserves existing bytes and zeroes new words. Sizes are rounded
  up to eight bytes. Apply application limits before requesting memory.
- `extent` accepts a pointer and passes its rounded allocation size to Kujo.
  `release_owned` on a void export passes the pointer as a handle and
  releases it after a successful zero result. Null release is harmless.
- `zbytes` copies an unsigned byte string up to the first zero.
  `zbytes:1` bounds the copy by the i32 at declaration argument index 1
  (zero-based, before expansion). Negative limits copy no bytes. Null
  pointers give null. Supply readable bytes through the terminator or limit.

Allocation records are shared within one loaded library. Only supply live
pointers returned by that library or null. Release each allocation once,
before unloading. Never concurrently use and resize or release a pointer.
A successful resize invalidates the old pointer. These functions do not
replace the process allocator or manage pointers from other libraries.
Trusted native callers remain responsible for pointer validity and limits.

## Bounded wide input lengths

The original lease descriptor takes a signed 32-bit count. Callers with
unsigned 64-bit lengths need a check before narrowing or reading memory.
`lease64:-1:32` and `copy64:-1:32` accept a data pointer, uint64_t count
and release callback. The signed tag denotes the transient-copy sentinel.
The final number is the application byte limit, up to INT32_MAX. A null
pointer supplies null. Other inputs deliver bytes or the integer -1 when
over limit. Handle that rejection in Kujo, including in void callbacks.
On rejection, return a nonzero status for leased inputs so the new lease
is released without replacing the prior slot. The `u8` descriptor accepts
an unsigned byte. The counter test exercises both ownership paths, 255
and UINT64_MAX with a three-byte fixture.

### Variable argument exports

Rust 1.96 rejects definitions of C variadic functions with E0658.
For declarations ending in `varargs` or `valist`, the generator emits
variadic.c and exports.txt. The target C compiler implements va_start,
va_copy, typed va_arg and va_end. The build adds the resulting object to
the archive and links the dynamic library using the public symbol list.
The packaged archive route targets Intel macOS. On Linux x86-64,
`tools/exports/test --dynamic-only /absolute/path/to/libkujo.rlib` links
the generated variadic C into the probe against the lean shared library.
It exercises the variadic calls and does not certify a Linux package.

See variadic.kujo and tools/exports/test. An exported function named
tally_types receives the fixed inputs without state and supplies the list
of promoted types before tally receives state, fixed inputs and a value
array. A non-array rejects the call. At most 4096 entries are accepted.
Use i32, u32, long, ulong, i64, u64, f64, ptr, utf8 or take. The 64-bit
types use long long. Unsigned high bits survive as signed integer bits.
The caller must provide exactly the requested types and enough arguments.
An incorrect descriptor is unsafe. The types function must be pure.
A valist export copies the input cursor and leaves the original untouched.

The utf8 descriptor reads a terminated string. ["utf8",n] limits the read
to n bytes and ["utf8_at",i] uses earlier argument i as the limit. Negative
limits require termination. A take descriptor consumes an owned NUL-terminated
buffer from this library, including when a later argument fails. Invalid
UTF-8 selects the fallback. With `->write i32 destination`, the caller
supplies a capacity and writable pointer. Kujo receives the capacity,
omitting the pointer, and returns [state,text]. The bridge writes at most
capacity minus one bytes plus a zero terminator when capacity is positive.
The temporary allocation is freed before return. A failed call returns null.

For direct `varargs` and `valist` calls, `take_sized` consumes a live
`char *` from this library and supplies `[text,capacity_bytes]` to Kujo.
Text ends at the first NUL. Capacity is the whole allocation, including
space for the terminator and any spare bytes. A typed null gives Kujo
null. Transfer each allocation only once, even when passing a copied
argument list.

An `->owned` handler can return `[state,[text,slot]]` to reuse a taken
allocation. Supply a string and the zero-based index of a non-null
`take_sized` in the complete plan, counting synthetic and output entries.
For example, `join_pigments` selects slot 3 in
`["native_le","take_sized","out32","take_sized"]` and appends an
output array reporting the original capacity. If the string and its NUL
fit, the returned address and capacity stay the same. Growth follows
the pool limit and eight-byte rounding. Only the returned pointer
remains live. Release it once. A bad slot or failed growth returns NULL,
leaves integer outputs unchanged and releases all consumed allocations.

The chars and chars_at descriptor pairs count complete UTF-8 scalars.
The utf8_abs_at and chars_abs_at forms use the absolute value of a prior
signed int, with INT_MIN indicating a terminated string. The caller must
provide readable complete characters up to the specified count or a NUL.

The Darwin link omits debug maps (-Wl,-S). Without it, nm -ap showed
OSO entries with absolute scratch archive paths. Two identical archives
linked in different directories gave different image hashes. The test
relinks from another directory and requires byte-identical libraries.

### Owned allocation totals and target byte order

The sole input descriptor `owned_bytes` adds no foreign argument. Kujo
receives a signed integer equal to the sum of `extent` values for all
live owned blocks in the library, across threads. The snapshot holds the
ownership mutex to read the maintained total, then releases it before VM
dispatch. Shrinking a block changes its reported logical size even when
its backing Vec keeps extra capacity. VM heap, borrowed buffers, unmetered workspaces
and allocator metadata are outside this counter. See `paint_total` in
`counter.kujo` and `tools/exports/test`.

A variadic type plan may emit `native_le` for a boolean indicating whether
the compilation target is little-endian. This synthetic item occupies a
position in the Kujo argument list without consuming any foreign argument.
The byte_position test checks the target property and the following argument.

### Typed output slots

For direct functions returning an i32 status, use `out32` for a C
`int32_t *` and `outbuf` for `const unsigned char **`. Never use `out`
for an int destination. It stores a pointer, which can be wider than an
int. Both new output types accept null destinations and add no Kujo input.
Return one field for every slot in declaration order, even when omitted
by the caller. An out32 field must fit the signed 32-bit range. For
outbuf supply `[text_or_bytes_or_null, owner, index]` with integer keys.
Non-null bytes have an extra trailing zero and may include internal zeros.
Use distinct owner/index pairs, including across retained return values.
Pointers stay valid until the slot is replaced or the owner disposed.
Callers must synchronize concurrent replacement and access. A null
destination suppresses the store but still processes the returned field.

The bridge checks status, widths, tuple shape and duplicate output buffer
keys before replacing buffers. Invalid results leave caller slots zeroed
and return the declared fallback. The swatch_info example in counter.kujo
and its C client in test cover adjacent integer sentinels, exact extrema,
null destinations, UTF-8, binary zeros and rejected replacements.

For a smaller generator regression check after building the lean crate,
run `tools/exports/test --dynamic-only "$PWD/target/debug/libkujo.rlib"`.
It runs the unrelated C client and counter with the supplied library.
Static linking still requires the full test command.

### Editable bytes and variadic procedures

A normal handle identifies an object without passing its memory into
Kujo. Use `editbuf` instead to accept changes to a previously returned
`->buffer` in that handle's non-retained slot zero. This one C handle
supplies two Kujo arguments, the token and a bytes snapshot (null when
there is no live slot). Foreign edits may cover only the returned data
bytes. The extra trailing zero is excluded. An empty buffer is distinct
from an absent slot. Embedded zeros survive. The bridge copies input
arguments before unpinning, so an input can point into the old buffer.

Only use this convention with a dedicated slot and serialized access
to the handle. The caller must stop accessing the old pointer before
invoking another method on that object. Never free a borrowed address.
Return a new buffer to make data available again. Use dispose when
retiring an owner that can still hold pinned buffers. This protocol
does not grant access to arbitrary foreign memory.

Both `varargs` and `valist` support `->void` procedures. The Kujo
function still returns a state and integer status. The C caller gets
no result. On Darwin the dynamic-only test includes an editable tile
with internal zeros, two positions of editbuf, both variadic forms,
and reuse of the caller's original va_list.

## Waiting outside a shared VM

On db5768e5 the shared VM guard covers each Kujo invocation. Waiting for
a lock inside one invocation would block another thread from entering
Kujo to release it. A `synchronize` export now yields one operation. The
generated bridge drops the VM guard before starting that operation. It
re-enters only after dropping the lock registry guard and resumes against
the latest shared state. There is no foreign pointer dereference.

```kujo
// @shared
// @abi new_gate 0 ->handle synchronize i32
export func new_gate(state,recursive) {
    return [state,["new",0,recursive != 0]]
}
export func new_gate_resume(state,handle) { return [state,handle] }

// @abi take_gate -1 synchronize handle
export func take_gate(state,gate) { return [state,["enter",gate,false]] }
export func take_gate_resume(state,ok) { return [state,ok] }
```

Use this form only with `// @shared`. Inputs may be `i32`, `i64` and
`handle`. Results may be `i32`, `i64`, `->handle` or `->void`. An immediate
`[state,integer]` skips the operation and the continuation. Otherwise use
`[state,[operation,key,recursive]]` with an integer key and Boolean mode.

| Operation | Key | Result passed to resume |
| --- | --- | --- |
| new | zero | Fresh lock handle |
| open | positive name | Same handle for repeated opens with the same mode |
| enter | handle | 1 after acquisition, blocking for a different owner |
| try | handle | 1 on immediate acquisition |
| held | handle | 1 if the calling thread owns it |
| waiting | handle | Current number of blocked callers |
| leave | handle | 1 after releasing one level of ownership |
| free | handle | 1 after removing an idle lock with no waiters |

Zero indicates a failed operation or false predicate. Only new and open
accept a true recursive flag. Re-entering a nonrecursive lock from the
same thread fails immediately. A conflicting mode for an existing name
fails. Tokens are pointer-width positive integers above 65535 and are
never recycled in one library instance. Named opens do not add references.
Coordinate their final release. After free, opening the same name creates
a fresh handle. A released or unknown handle cannot affect an existing lock.

An acquired lock spans calls. Balance each successful enter or try with
leave on the same thread, including errors. No fairness, dead-owner recovery,
thread cancellation or automatic release on a failing resume is provided.
Use simple, total continuations. Join all workers and free lock handles
before unloading. Multiple exports can interleave between yield and resume.
Keep per-call state out of unprotected shared scratch slots.

The palette in `counter.kujo` and `test` exercises concurrent named opens,
four blocked workers, recursive depth, wrong-thread checks, unrelated
operations during waits, stale handles and a balanced final release.
Run `tools/exports/test --dynamic-only "$PWD/target/debug/libkujo.rlib"`
after building the lean library.

## Retiring visitors during dispatch

A temporary callback owner can expire inside an exported call. On
46eebe19, only a later C call with a `forget` argument could unregister
the owner's callbacks. The progress-listener example failed when it tried
to end a subscription from a continuation.

A trusted Kujo function can now yield `[state,["retire",owner,[]]]` to
remove all registered visitors for that owner. The vector form is
`[state,["retire",owner,[[],cursor]]]`. Both resume like a void callback.
The action is idempotent. It does not invoke a destructor, clear borrowed
buffers, release leases or dispose of workspace storage. Finish all pending
calls using these tokens first. Serialize registration and retirement for
a given owner, including during re-entry. Retiring a token cannot cancel
a callback that has already started. The progress example in `counter.kujo`
tests both forms and verifies that stale tokens cannot invoke foreign code.

### Owned memory samples

Previously a caller could measure only live bytes and miss short-lived
allocations. A final synthetic `owned_sample` on direct exports appends
a snapshot of live bytes, peak bytes, live blocks, peak blocks, zero and
largest successful byte request. The VM first calls `<name>_reset` with
state and the ordinary i32 inputs. The returned integer mask selects
which maxima to reset after sampling (1 bytes, 2 blocks, 4 request).
Values outside 0 through 7 fail before sampling. Sampling and reset are
atomic under the ownership mutex. A later VM failure does not undo a reset.
Use a side-effect-free selector. Two VM calls can interleave with other
threads. The snapshot describes the instant the pool lock was held.
The sample excludes other heap allocations and the VM itself.

`out64` writes a signed 64-bit output to an optional caller-provided
destination. Like out32, it starts at zero. The paint_metrics fixture
covers growth, shrink, failed resize, independent resets and a worker
thread releasing the final block. Run `tools/exports/test --dynamic-only`
with an absolute lean rlib path on Intel macOS.
### Deferred integer outputs

For a direct i32-status export, `optout32` accepts a C `void *` without
exposing the address to Kujo. Like `out32`, the destination adds no input
and consumes one return field. Unlike `out32`, it is never initialized.
A null field skips the store, as does an invalid result tuple or null
destination. An integer field requests a signed 32-bit native-endian
store after tuple validation, regardless of status. The caller must supply
four writable bytes for any operation that can request a store. Alignment
is optional. The temperature test covers unsupported modes, invalid width,
unaligned storage and the full signed range.

An i32 `dispatch_status` export may also return a sequence of optional
`optout32` values. The continuation returns the final tuple. Callback
requests leave the destinations untouched, and the host validates every
field before storing any of them. The `measure_pair` example checks null
destinations, a nonzero final status and an invalid second reading.

Sampled calls may use `optout32` and `optcount64`. The latter accepts
a nonnegative signed 64-bit count or null to preserve the destination.
A negative count fails validation before either optional output is written.
See paint_counts for untouched sentinel and mixed width checks.

## Opaque resource leases

The byte leases on 7def5e44 require a readable byte span and its length.
A device token such as the paint fixture's (void*)17 has no readable
representation. To retain it across calls, declare `handle slot opaque
zbytes release` or `handle opaque release`. The first handle is the
owner. The optional signed slot defaults to zero. The opaque pointer
arrives in Kujo as an integer handle and is never read. A final nullable
C callback of type `void (*)(void*)` belongs to the bridge. It does not
add a Kujo parameter. Integer and string inputs may occur between the
pointer and the final callback.

A successful zero status replaces the owner's previous lease for that
slot. A failed call releases the rejected token and leaves the previous
lease intact. A non-null callback also runs for a null opaque token.
Byte leases retain their existing null and sentinel rules. Use valid
callbacks only and keep them loaded until release. A direct `unlease` or
`dispose` clears all slots owned by the first handle. To drop leases for
temporary owners from a continuation, yield
`[state,["unlease",context,[owner1,owner2]]]`. The vector equivalent
uses `[[owner1,owner2],cursor]` as the payload. Owners are processed in
order. Callbacks run outside the VM and registry guards and may re-enter.
Release each temporary owner before reusing its handle.

### Variadic integer outputs

Direct `varargs` and `valist` plans can interleave `out32` descriptors with
inputs. Each consumes an `int *` and passes a presence boolean to Kujo.
When the plan includes outputs, append one array to the normal result.
For example, `swatch_marks` in `variadic.kujo` uses
`["out32","i32","out32"]` and returns `[state,label,[start,end]]`.
Without outputs, keep the original result shape.

Supply exactly one signed 32-bit integer or null per output in plan order.
Null skips a write and is required for a typed null pointer. All values
and the main result must validate before any output is written. The
integer destinations may alias each other. The last non-skipped value
wins. Keep them separate from the text destination. Truncation and zero
capacity in `->write_z` still publish valid integer outputs. A null text
result suppresses writes.

This form supports direct `->i32`, `->i64`, `->void`, `->owned`, `->write`
and `->write_z` exports. `noticeargs` excludes these outputs.

For `->void dispatch` with `varargs` or `valist`, append the array only
to the initial reply, either `[state,event,outputs]` or `[state,0,outputs]`.
An invalid array prevents all writes and suppresses the callback. The
callback sees the writes immediately and can change those destinations.
Resumption uses the ordinary two-field reply and never repeats the writes.
See `mark_edges` and `mark_edges_list` in `variadic.kujo`.

For i32 status functions ending
in `varargs32`, the plan may consume one `out32` argument. The caller
must supply an int pointer or a typed null where the plan requests it.
The VM receives a presence boolean and returns [state, status, value].
A null value leaves storage untouched. A signed i32 value is written
only after result validation, when a destination exists. Other values
and duplicate destinations fail. A plan with no out32 reads no pointer.
The generated C uses va_arg with int* rather than guessing a pointer
type. The tint_adjust fixture covers all these cases.

The varargs64 profile accepts a single out64 destination of type
`unsigned long long *`. Its Kujo argument indicates whether the pointer
is non-null. A validated signed 64-bit result supplies the output bits
on success. A null pointer or an error leaves storage untouched.
The varargs32 and varargs64 profiles reject the other width's output
tag. See the palette_mask fixture for typed null and high-bit examples.

### Immutable callback records

A handle alone cannot describe a C interface containing a version,
name and callable entrypoints. A trusted source may declare
`// @record PAINT i32:2 i32:8 null str:ochre fn:paint_channel`. The
generator emits a constant with C field order and alignment. i32
fields are signed native integers. The remaining fields are pointers.
Strings are NUL-terminated UTF-8 tokens without whitespace. null is a
null data pointer. fn refers to a nonvariadic `// @entry` function
with the usual ABI descriptors. It can be called through the table but
is omitted from the public symbol list.

A synthetic `record:PAINT` input supplies the stable record address to
Kujo without consuming a caller argument. The foreign consumer must use
the correct structure and function signatures, treat all fields as
read-only and keep the library loaded. This is for targets with matching
data and function pointer layout. Intel macOS is tested by paint_table
in tools/exports/test. The generator rejects missing entrypoints.

### Exact byte buffers

Use `bytes:N:MAX` for a caller-owned read-only buffer with a separate
i32 byte count at zero-based descriptor index N. MAX is a nonnegative
i32 literal. For example, `handle bytes:2:3 i32 i32` calls Kujo with
(state, handle, data, count, offset). The bridge copies exactly count
bytes before entering Kujo, preserving embedded zeros. It retains no
pointer and takes no destructor. The caller must provide that many
readable bytes. A null pointer with a positive in-range count selects
the declared fallback. Zero bytes need no pointer.

The matching output descriptor `fill:N:MAX` uses the same count rules.
For either bounded descriptor a negative count or a count above MAX
gives Kujo the original signed count and an empty input or zero output
capacity. No pointer is accessed. Check the count before using the
buffer and return an application error with empty output for invalid
sizes. Nonempty output at zero capacity selects the fallback.
See sample_pixels and bounded_pixels in counter.kujo.

### Counted UTF-8 vectors

Use `utf8v:N:WIDTH:MAX` for a `const char *const *` with a separate i32
row count at zero-based descriptor index N. WIDTH is a positive number
of strings per row. MAX is a nonnegative i32 row limit. Kujo receives
the original count and a flat array of copied strings in input order.
For example, `i32 utf8v:0:2:2` accepts up to two pairs.

The caller supplies exactly count × WIDTH readable, aligned pointer
slots. Each must point to a complete NUL-terminated UTF-8 string.
The bridge reads no trailing pointer. Zero rows yield an empty array
even when the pointer is null. A negative or oversized count selects
the declared fallback before reading the vector. A missing nonempty
vector, null entry or invalid UTF-8 also selects the fallback. Plain
`utf8v` still reads a null-terminated vector. See `palette_swatches`
in counter.kujo and its guard-page test.

### Caller-owned byte and floating-point outputs

Use `fill:N` once in a direct i32 or void export, where N is the
zero-based descriptor index of an i32 capacity argument. A capacity
may follow the destination. Return [state, status, bytes]. Neither
the caller's memory nor the new state is published if the length
exceeds capacity or the result is malformed. A negative capacity or
nonzero capacity with null destination selects the fallback without
executing the function. The caller owns the writable range and must
supply its true length. No NUL is added. See paint_pixels for sentinels,
embedded zero, invalid sizes and exact fit. The `outdouble` descriptor
on an i32 status export writes a validated floating-point result to
an optional double pointer. See paint_ratio.

`outkey` behaves like `out` and also supplies the destination address as
an opaque key. This supports caller-owned objects whose first field is
a pointer to an immutable method table. The caller must supply a
properly aligned writable pointer slot and keep the object stable until
close. The paint_open example checks null and successful publication.

## Polling a caller-owned state object

In 45ab6ab3, the `progress` visitor requires a separate signed integer
count. A callback of type `int (*)(void *)` needs its own calling
convention. Declare it with `poll` and yield `[state,[token,context,[user]]]`.
Kujo receives the signed C result in the resume function and controls
when to poll and how to interpret it. The host passes user data through
without dereferencing it and releases the VM guard during the callback.
Use zero to represent an absent callback and forget the owner before
unloading its code. The paint fixture tests re-entry, state mutation,
a negative result and a null callback.

### Owned string output alongside status

Use one `outowned` in a direct or `vectors` export returning an i32 status
when a C client needs a writable string that outlives the call. A borrowed
`outbuf` slot can change on the next call. An `outowned` string remains
valid until released through the library's ordinary `release_owned` export.

```kujo
// @abi paint_report -71 vectors outowned
export func paint_report(state,enabled,cursor,status) {
    if !enabled { return [state,0,null] }
    if cursor == null { return [state,[["red"],["R"],1]] }
    if status != 0 { return [state,status,"cancelled"] }
    return [state,0,"painted"]
}
```

The C argument is a nullable `char **`. It adds no Kujo input. Include
one field in the final result tuple even when the caller passes NULL.
Intermediate vector events keep their usual shape. A string supplies
UTF-8 bytes and a final zero, including a fresh one-byte payload for an
empty string. Null and integer zero both produce a null pointer. A null
destination skips allocation. Values can accompany nonzero statuses.
The caller owns each returned string independently and must release it
even after an application error. Pass a writable output slot distinct
from all other arguments. The bridge clears it on entry and checks the
full result tuple before allocating. Malformed tuples return the declared
fallback. The paint_caption and paint_report probes in `tools/exports/test`
cover optional destinations, callback cancellation, simultaneous outputs,
mutation, release, allocation accounting and invalid results.

A `retained_key` input accepts a const byte pointer and passes the
`[owner,index]` pair of a live retained slot to Kujo. Null, interior,
foreign and non-retained addresses produce null. Lookup compares exact
addresses on the calling thread without dereferencing foreign memory.
It is linear in pinned slots. Callers must obey the original lifetime.
After disposal or replacement an address can be reused.

Use `->void dispose_retained` as the entire signature of a direct export
to retire an owner through a retained byte pointer. Kujo receives the
same key or null as for `retained_key`. Return `[state,0]` to accept a live
key after removing its owner from the application state. A nonzero
integer declines disposal. A null key, a malformed result or an invocation
failure releases nothing. The status stays internal to the bridge.

On success, the bridge retires all borrowed and retained buffers for the
resolved owner, then releases that owner's input leases outside the VM
and storage guards. It never frees the input pointer separately. Keep
owner tokens unique and serialize access through the end of disposal.
Do not use returned pointers after disposal. See `palette_dispose` in
counter.kujo for a collection whose title can retire its other labels.

A `tagged_event` callback has signature
`int (*)(unsigned, void *, void *, void *)`. Dispatch items are
`[tag,user,object,payload]`. A null payload passes NULL, a string passes
a temporary NUL-terminated UTF-8 copy and an integer passes an aligned
temporary int64_t address. Both copies expire at callback return. The
observer's integer return is ignored. Like a notice, it resumes without
a status unless the entry declares dispatch_status. The meter example in
counter.kujo exercises all three payload forms.

### Static initializers

A record's `fn:` fields can refer to public ABI symbols as well as private
entries. For a variadic export the address is the actual generated C
entry point. The `initializer:TABLE` input interns a caller-supplied
`int (*)(void *,char **,const void *)` callback with a declared immutable
record. `initializer_key:TABLE` only looks up a previously supplied pair.
Null and unknown lookups return zero. Tokens are interned for the module
lifetime. Use only static callbacks that remain loaded for that lifetime.

A dispatch event `[token,context,[]]` invokes the initializer outside the
VM lock and resumes with context, integer status and nullable UTF-8 message.
The message must be null or a NUL-terminated allocation from this module's
owned pool. The bridge consumes the allocation even on success. The colors
fixture exercises reentry via public function pointers, identity and message
ownership. The application controls registration order and cancellation.

### Trusted native modules

Only a generated library containing an explicit `// @modules TABLE`
declaration can dispatch a native module load. This grants arbitrary
native code execution, including library constructors, with process
privileges. It must never be offered to untrusted callers. It is not
a VM builtin and is unavailable to ordinary scripts. Host code must
validate policy before dispatch and trust the module and every path
searched by its platform loader.

A dispatch event `["module_load",context,[owner,paths,symbols]]` takes
ordered lists of NUL-free strings. The host opens the first available
library with local visibility and invokes the first resolved initializer
with owner, owned message output and TABLE. Only request symbols with
the initializer signature above. A single response array contains phase
(0 invoked, 1 open failed, 2 symbol unavailable), image token, callback
status and nullable message. A successful open without a matching symbol
is closed immediately. Otherwise release the token after all callbacks
and users of the image have retired using
`["module_close",owner,[token]]`. Wrong owner and double release fail.
Neither initializer nor teardown holds the registry lock. A token omitted
from release pins its library. Native code that retains callbacks beyond
the owner lifetime must remain resident. Darwin tested, Linux unverified.

An i32 export using dispatch may return one `outowned` string. Only
the final return allocates caller storage. The module test covers a
discarded error, transfer of a message through reentry and caller release.

### Retained byte regions

A trusted dispatch export may use one `region:U:C` pointer with i64 used
and capacity arguments at zero-based positions U and C. The VM receives
`[token, snapshot, managed]`. A null snapshot means invalid bounds or a
prefix over 8 MiB. A managed address belongs to this library's owned pool
or is null with zero capacity. Tokens expire on return unless retained.

The foreign caller guarantees a readable prefix and a stable, exclusive
range through release. Writable grants require the entire capacity to be
writable. Never free, move or alias a retained allocation independently.
Only use managed, independently releasable allocations for ownership
transfer. Serialize all calls affecting a region, including release.
These declarations grant native memory authority to trusted programs.

- Dispatch `["region_keep",owner,[token,owned,writable,grow]]` with three
  booleans and nonzero owner. Growth requires ownership. Reject an input
  with `["region_reject",owner,[token,release]]` to optionally free it.
- `["region_write",context,[token,owner,bytes]]` checks the grant and
  capacity before copying. A successful resize can move the allocation.
  Success returns 0, a rejected operation -1, and failed growth -2.
- `["region_release",owner,[token]]` revokes the grant and frees an owned
  allocation. Successful release resumes with no value (0 on dispatch_status).
- A direct owned result with out64 can return
  `[state,["region",owner,token],length]` for a borrowed pointer. It is valid
  only until growth or release and must never be freed by the recipient.

The palette fixture exercises readonly and short regions, sentinel bytes,
owner mismatch, zero-length start, growth, borrowing and release accounting.

### Cleanup on rejected registration

An i32 dispatch entry can use `eager_destructor` in place of `destructor`
to invoke a just-supplied callback before returning. The provisional
token is valid only during this synchronous call on the registering
thread. A zero return retains it under the owner as usual. An error
discards the provisional grant and leaves earlier registrations intact.
Kujo explicitly decides when to dispatch a cleanup and what data it owns.
The palette example checks rejection, callback reentry, stale token
refusal, acceptance and preservation after a repeated rejection.

### Linked public records

A shared library can declare one pointer-sized `link` in a record.
Plain `link` starts null. Use `link:WHITE` to point at another static
record before the first call. Initial chains must be acyclic. Members
must have identical field kinds in order, including the link position.
Integer values, labels and callback names may differ.
A shared direct i32 export with `relink:INK record:WHITE` takes no C
arguments. Kujo receives the two static addresses after state and returns
`[state, code, order]`. This supports restoring a list of defaults. The
order may only include named static records and addresses retained by
the same list. Unknown, duplicate or removed addresses fail before
publication. The ordinary lifetime rules for retained records apply.

For lazy initialization, a shared `->handle utf8 relink:INK record:WHITE`
lookup receives a copied name followed by the static addresses after state.
Return `[state, address, order]` to publish the initial order and select
one of its members, or `[state, address, null]` to select a retained or
declared static record without writing any links or changing callbacks.
Zero means no match in either case. An invalid address rejects the whole
result before any state or link changes.

A direct i32 export whose first descriptor is `node:INK:2` takes a
pointer to a writable INK layout and passes its opaque address, the
UTF-8 string at field 2 and the static record address to Kujo. Null
provides address zero and a null name. Additional arguments may be
integer scalars or synthetic records of the same layout. For example,
`node:INK:2 i32 record:WHITE` takes a pointer and an integer from C.
Kujo receives `(state,item,label,base,mode,white)`. The function returns
`[state, code, ordered_addresses]`.

Only the base record, explicit synthetic members, incoming node and nodes
retained in the last successful order can be linked. Declare every static
member needed on a first call or after removal. An initial link alone
does not authorize the target. Duplicate, stale and invented addresses
fail before any state or pointer is published. The host never follows
caller-supplied links. The program decides membership and ordering.
Callers must provide valid aligned writable records and terminated names,
serialize all access to link fields and keep each node alive until omitted.
Removing a node leaves its own link unspecified. See the ink-list test.

### Terminated string vectors

A single `utf8` argument can describe one string. Use `utf8v` for
`const char *const *` inputs such as a list of color names. A null base
maps to Kujo null. A pointer to a null first element maps to an empty
array. Empty strings remain elements. The first null pointer ends the
array. Each preceding element must point to readable NUL-terminated
UTF-8. Invalid UTF-8 selects the export fallback before invoking Kujo.
The caller must keep the aligned pointer array and all strings readable
through conversion. Kujo owns the copied strings and retains no caller
addresses. This is a trusted native interface. Missing terminators or
invalid native pointers violate the caller contract.

Run `tools/exports/test --dynamic-only /absolute/path/to/libkujo.rlib`
to exercise the independent palette client and existing callback tests.

### Callback fields in native records

A single callback parameter cannot describe plugins that supply a record
of operations. An i32 export with a leading owner handle may now accept
`callbacks:factory@1,poll@3`. Each decimal offset counts pointer-sized
words from the start of the record. The caller guarantees alignment,
readable fields and the exact function signatures. The generator reads
only the specified fields. The VM receives the record address followed
by the tokens in declaration order as one array. A null record produces
all zeroes. Null fields have token zero. Within one record, repeated pointers with
the same declared signature share a token, including on the first call.
The generator compares pending callbacks before publishing any of them.
The brush_identity fixture checks two matching slots and a distinct one.
Successful registration copies
the callbacks into the owner's existing visitor registry. Their code must
remain loaded until the owner forgets them. The record itself may expire.

The factory signature is
`int(void *,void *,int,const char *const *,void **,char **)`.
Dispatch `[token,continuation,[owner,user,strings]]` with the registered
owner. The callback gets the two handles, count, a temporary UTF-8 vector
with a trailing null pointer, and initially null object and error outputs.
Strings cannot contain NUL. A non-null error must be a terminated string
from the export library's owned allocator and transfers ownership to it.
The resume function receives state, continuation and one array of status, the opaque
object address and the copied error or null. Kujo decides when to invoke
cleanup. The brush test in `tools/exports/test --dynamic-only` checks
missing slots, owner mismatch, reentry, vector lifetime and object identity.

### Temporary callback records

Some plugins take a writable request containing pointers to nested arrays.
A factory only handles strings and an opaque object. Use the `frame@N`
signature inside a callbacks declaration for `int(void *, void *)`. Dispatch
`[token,continuation,[owner,object,bytes,links,outputs]]`. The owner must
match registration. The callback receives the object and an eight-byte
aligned temporary copy of 1 byte to 8 MiB. Each link is a pair
of byte offsets, first a pointer-aligned slot and then its target within
the copy. Each output is an inclusive byte range in ascending order.
The host rejects duplicate slots, invalid bounds, overlapping output ranges,
outputs covering links, and more than 4096 links or ranges per invocation.

The record layout, field alignment, capacity of nested arrays and callback
lifetime are the trusted caller's responsibility. Keep all output bytes
initialized, excluding padding from output ranges. Do not retain pointers.
A reentrant export can accept `framekey` to resolve the exact active base
on that thread to `[owner,continuation]`. Unknown or expired pointers map
to null without dereferencing. Resume receives the continuation and
`[status,bytes]` with only declared outputs copied and all other bytes
zeroed. The independent swatch client in `tools/exports/test` exercises
pointer relocation, invalid bounds, owner checks, reentry and expiration.

For a callback that returns a NUL-terminated byte string from the
host allocation pool, append a sixth payload field
`[pointer_offset, transfer_flag_offset]`. Both output fields start
zeroed, must be disjoint from each other and links, and must fit the
frame with native pointer and four-byte integer alignment respectively.
Keep the address out of the ordinary output ranges. The continuation
receives a third result, either null, copied bytes up to the first NUL,
or false for an unknown address or missing terminator. Only exact live
pool keys are recognized. The host never reads through the supplied
address. A nonzero flag transfers ownership, releasing the block after
inspection even if unterminated or the callback returned a failure code.
Zero leaves the allocation with the producer.

The swatch example exercises borrowed, transferred, empty, malformed,
and non-UTF-8 results and validates the existing five-field dispatch.

To forward a plugin-owned label without reading it, opt in with
`[pointer_offset, transfer_flag_offset, batch_token]`. The last item
must select a registered batch callback of the same owner. Output ranges
cannot include the pointer. Normal pool and transfer rules still apply.
For a successful callback with a non-pool address and a zero transfer
flag, the third result is an opaque single-element array. Supply this
array unchanged as the batch label. The host passes the original pointer
to that callback without inspecting or freeing the plugin's storage.

The plugin must keep storage valid through the last callback. Frame
storage and pool interiors are rejected. The receipt works only in
its originating registry for the designated owner and batch. Comparing,
serializing or rebuilding its bytes cannot establish identity. The host
keeps weak references, sweeps expired entries on insertion in batches
and rejects further borrows at 65,536 live entries per registry. Forgetting
or retiring the owner removes its receipts. No registry lock spans a
plugin call. See the pigment catalog in `counter.kujo` and `test`.

### Observing a writable buffer

An `editbuf` input ends the old pointer's lifetime. That is unsafe for a
getter when its caller may continue editing the same bytes afterwards.
Use `viewbuf` for a non-mutating getter. It supplies the same owner and
snapshot without removing the original pin. The getter must neither
resize nor replace the slot. Returning the unchanged snapshot in the
same slot preserves its address. Serialized access and the other
`editbuf` rules still apply. The tile example calls a length getter,
checks the live address, edits another pixel and then grows the tile.

### Object callback slots

Some native plugin records return objects with methods. The existing
factory takes a fixed argument vector and cannot express these methods.
A callbacks declaration also accepts the following signatures. Each event
uses `[token,continuation,[owner,object,...]]`. The owner must match the
original registration. The object and callback code must remain valid
throughout dispatch. Kujo determines when to invoke cleanup.

* `child` calls `int(void *,void **)`. Success with a non-null child
  requires an aligned writable first pointer in the child, reserved for
  the parent. The host fills it before returning [status, child] to Kujo.
* `number` calls `int(void *,int64_t *)` and returns [status, number].
* `field` calls `int(void *,void *,int)` with an extra opaque target
  and signed index. It returns the callback status.
* `object_name` calls `int(void *,const char *)`. Send
  `[token,continuation,[owner,object,name]]` with a UTF-8 string.
  The host rejects null and embedded NUL before dispatch. The terminated
  name stays valid through reentry and expires when the callback returns.
  The continuation receives the signed callback status. Registration
  lasts until the owner forgets its callbacks and is independent of
  replacement of a `stored_named_predicate` on the same owner.
* `vector_i64` calls `int(void *,int,void **,int64_t *)` with a temporary
  handle array and zero-initialized signed output. Pass just the array
  after the object. An empty array supplies count zero and a null pointer.
  The array and output expire on return. Kujo receives [status, number].
* `vector_i64_message` uses the same function signature and arguments as
  `vector_i64`. It requires a non-null, aligned object whose first fields
  follow this C layout.

  ```c
  struct message_prefix {
      void *reserved;
      int tag;
      char *message;
  };
  ```

  The plugin must keep the object live through dispatch and provide
  exclusive access to the initialized, writable message field on return.
  Kujo receives `[status, number, message]` for every callback status.
  A null field yields null. A pointer to the start of a separate block
  from this library's owned allocator transfers the block to the host.
  The host clears the field, copies text up to the first NUL, and releases
  the block. Invalid UTF-8 uses replacement characters. A block without
  a terminator is still consumed and yields null. Foreign and interior
  pointers yield null and stay in the field. The host never reads or
  frees their targets. Plain `vector_i64` keeps its object opaque and
  receives a distinct token even for the same function pointer.
* `batch` calls `int(void *,int,const char *,int,void **)` with a tag,
  nullable UTF-8 name, count and temporary handle array. The event supplies
  tag, name and handle array. A plain name and the array expire on return.
  For a label that must survive the call, pass `[bytes, owner, slot]`
  instead of a plain name. The byte string cannot contain NUL. It uses
  the same NUL-terminated retained buffer as a `->retained` export. Reserve
  a distinct slot and keep its owner live until the last use by the
  plugin. Replacing the slot or disposing the owner invalidates the label.
  An empty array yields count zero and a null pointer.

The palette example in `tools/exports/test` exercises owner mismatch,
failed creation, linkage, reentry, integer range and signed output.
Run `tools/exports/test-object-name --dynamic-only /absolute/path/to/libkujo.rlib`
for the object naming example.

### Resolving a visitor at runtime

At revision `3a9efada`, object callback slots could return a child or a
number. A plugin selecting a named operation also needs to return a typed
function pointer and a separate user handle. Declare a `resolver@N` slot
for the following C signature, where N is the pointer-sized word offset.

```c
typedef void (*visitor)(void *context, int count, void **arguments);
int lookup(void *object, int tag, const char *label,
           visitor *operation, void **user);
```

The palette example in `counter.kujo` registers `callbacks:resolver@0`.
It sends `[token, continuation, [owner, palette, tag, label]]` from
`palette_lookup`. The owner must match the registration. The tag must fit
a signed 32-bit integer. The non-null UTF-8 label cannot contain a NUL
byte and expires on return. Both output slots start null.

The continuation receives `[status, visitorToken, userHandle]`. A zero
status or null visitor clears both returned handles. Other statuses
preserve the signed result. The host interns a returned visitor under the
same owner. Two matches may share a token and carry different user handles.
`palette_stamp` subsequently dispatches `[visitorToken, userHandle,
argumentHandles]` through the existing visitor interface.

The plugin owns the code and user data. Keep them valid through the last
dispatch and forget the owner before unloading the plugin. As with other
visitors, serialize access per owner and allow synchronous reentry. If
the resolver forgets its registration during lookup, the bridge rejects
the result and the export returns its declared failure value. See
`check_resolver` in `tools/exports/test` for the C caller and failure cases.

### Recursive guards for shared exports

A shared module can add `// @guard percentage palette_keys 0` to select
recursive named locks for a whole call, including foreign callbacks. The
exported Kujo selector receives the current state and an array of opaque
handle tokens at the specified zero-based argument positions. It must be
pure and return an array of positive integer lock names, or [] for no lock.
Use unique names that cannot be reassigned to another live resource.
Names share the namespace of the synchronize open operation.

The bridge sorts and deduplicates names and releases the VM while waiting.
It checks the selection again before invoking a guarded operation. Selection
failure uses the declared failure return. A trailing `retire` on an i32
operation retires its locks on a zero return. This is for final destruction
only. Existing waiters fail, and a later open gets a new token. Guards are
released on every return and unwind. Callers still own foreign pointer
lifetimes and must avoid cycles between callbacks acquiring different locks.
The palette test checks ownership inside a callback, recursive entry,
retirement, and rejection of thread-local guarded declarations.

For deferred release use `retire_if:palette_unused` in place of `retire`.
On each completed i32 invocation, including nonzero status, the named pure
selector receives post-call state and the sorted unique keys still held by
this call. It returns the keys whose owners have ended. An empty guard set
skips the selector. Invalid results or keys outside the set retain all
locks for ordinary release. Other keys retain their original identity.

For an opt-in selector, `// @guard_live palette_watch_keys 0 0` declares
the array path containing active registrations. Missing array indices or
an empty array at that path mean no guards apply. Other values fall back
to the ordinary selector. Maintain this index atomically with registration
and removal. Never use this shortcut for resources outside that index.
The palette fixture exercises absent, empty and active registrations.

A linked record may expose declared fields with
`node:TINT:2:scalar@0,expand@3`. Field numbers count C structure members
from zero, including padding-free consecutive integers individually.
After the usual address, label and base arguments Kujo receives the i32
field and a callback token (zero for null). The caller supplies a matching
`int (*)(void *,const char *,int,char *)` function at the declared fn field.
Dispatch `[token,context,[address,input,capacity]]` to resume with context,
status and UTF-8 text. Invalid or unterminated output becomes null.
The zeroed temporary output holds 1 through 8388608 bytes. Neither pointer
argument for text survives the call. Removing the member retires the token.
See the tint example in counter.kujo.

A `scoped@4` field binds `int (*)(void *,const char *,void *,int,int *)`.
Dispatch with [address,input,byteSize,flags]. Storage is zeroed, aligned
for u128 and limited to 8 through 8388608 bytes. Its first pointer must
stay null or identify a live C record starting with an int and an
`int (*release)(void *)`. Release runs once even on constructor failure
while the object and input remain live. The continuation receives context,
constructor status and [outputInteger,releaseStatusOrNull]. These callbacks
are trusted native code. Do not retain either temporary pointer.

### Retained callback objects

A fifth event argument on a scoped constructor opts into retention.
Use [address,input,byteSize,flags,probeToken]. Supply zero for no probe
or a token from a linked record field declared with `probe@N` and type
`int (*)(void *,const char *,int,int *)` on the same owner. The resume
arguments are context, status and [outputInteger,objectId]. An installed
release method runs immediately on constructor error. On success, the
caller must eventually dispatch `["retained",context,[objectId,"release"]]`.
Removing a registration prevents new construction through its tokens.
Keep the native owner, code, and method table live through final release.

The first word of the zeroed object must point to a C table with the
RetainedOps prefix defined in host.rs. Only call methods the provider
implements. Supported actions after the id include release, size,
lock and unlock with an i32, read with byte count and i64 offset,
and probe with a UTF-8 name and i32. Each resumes with context and
[status,value]. Read buffers are initialized and limited to 8 MiB.
A token is unavailable during an active call and retired on release.
The constructor label and object storage remain stable across callbacks.
See tint_keep and tint_end for a color sample retained after unlinking.

A retained constructor or child constructor can replace the input string
with `[bytes,offset,owner,slot]` to carry a structured label. The complete
packet must fit 8 MiB, contain a NUL-terminated UTF-8 string at the given
nonnegative byte offset and use a nonzero owner. Bytes before and after
the string are opaque. The foreign callback receives a stable pointer to
the string within the copy. The caller is responsible for any additional
format and extent requirements of the trusted native consumer.

A `label_or_retained` input accepts that exact pointer as `[owner,slot]`
during construction, normal use and release, even across reentrant calls.
Otherwise it acts like `retained_key`. Ordinary `retained_key` and
`dispose_retained` inputs never acquire authority from structured labels.
Tags end when a constructor fails or the object is released. Neither the
tag nor the retained bytes transfer ownership to the consumer.

For owner-level removal, append a sixth argument to the constructor event,
`[address,input,byteSize,flags,probeToken,removeToken]`. Use zero to omit
either token. The `remove@N` field has signature
`int (*)(void *,const char *,int)` and must belong to the registered owner.
An optional seventh argument supplies an `expand@N` token from the same
owner. Pass zero for no expansion. The shorter forms are unchanged.

For versioned provider records with a leading signed 32-bit version,
`out64@5:2,outdouble@4:1` selects two optional owner methods. The number
after `@` is the zero-based record field and the final positive integer
is its minimum version. A missing method or lower version supplies token
zero. The generated reader checks the version before accessing the field.
Only the declared output fields receive this check. The caller must supply
all other fields read by the declaration, including the writable link.
Each referenced entry must declare `handle out64` or `handle outdouble`
respectively. Native methods take the registered owner pointer and a
pointer to a zero-initialized `int64_t` or `double`, and return an int.

Append both tokens to the seven-argument retained constructor packet in
integer, floating-point order. Use zero for either omitted token. The
runtime validates owner and signature before construction. Retained
children inherit the same callbacks. Each output pointer is valid only
during its call. Both actions preserve a nonzero native status and the
output value. The spectrometer example in `counter.kujo` reads gain
and a sample count above 2^53 after the registration has been removed.

Retained objects also accept these actions. Each returns `[status,value]`.

| Action following the object id | Value and constraints |
| --- | --- |
| `"out64"` | Signed 64-bit owner output. An absent method returns `[0,null]`. |
| `"outdouble"` | Floating-point owner output. An absent method returns `[0,null]`. |
| `"write",bytes,offset` | Null. The immutable byte buffer is valid for this call, with an 8 MiB limit. The nonnegative offset and exclusive end must fit signed 64-bit integers. |
| `"truncate",length` | Null. Length is a nonnegative signed 64-bit integer. |
| `"sync",flags` | Null. Flags must fit a signed 32-bit integer. |
| `"child",name,byteSize,flags` | A new independent object id, or zero on constructor error. Uses the retained constructor, owner, probe, remove and expand callbacks. Storage must be at least the parent size and at most 8 MiB. |
| `"child_info",name,byteSize,flags` | The same construction with value `[childId,actualFlags]`. The second element is the signed 32-bit output written by the constructor, initially zero. Inspect the returned flags before using a requested capability. |
| `"linked_child",name,byteSize,flags` | Like child, with an identity link from the exact child label pointer to the parent storage. A `label_parent` input passes this borrowed address as an integer during construction and through release, or zero for unknown labels. The link expires on construction failure or release of either object. Never retain or dereference an expired address. |
| `"linked_child_deferred",name,byteSize,flags` | Same link and successful construction as `linked_child`. On failure the status remains nonzero. If the constructor installed a release method, the value is a positive cleanup id. If it installed no table, the value is zero. |
| `"expand",input,capacity` | UTF-8 text or null. Uses the same zeroed output buffer and 1 through 8388608 byte limit as direct expansion. Invalid UTF-8 and missing terminators produce null while preserving callback status. |
| `"remove",name,flags` | Null. Calls the retained owner callback with a temporary NUL-terminated UTF-8 name and signed 32-bit flags. |

By default an installed release method runs immediately on failed construction.
Use `linked_child_deferred` when an outer operation must finish before cleanup.
On failure the caller must release each nonzero cleanup id exactly once,
even when the release method itself reports an error. The only permitted
action on that id is `["release"]`. Other actions select the export fallback
and leave cleanup pending. Label identity survives until release, with the
parent link expiring earlier if the parent is released. The spectrometer
fixture checks immediate and deferred cleanup of a failed sample, missing
methods and an unrelated successful reading after release.

Each successful
child needs its own release, even after the parent is released. Keep all native
owners, method tables and code live until the last child is released. Unlinking
the original record retires registration tokens while existing objects retain
their callbacks. Other missing methods, stale ids and invalid arguments select the
export fallback. The tint fixture in `tools/exports/test` covers these lifetimes,
binary data, large offsets, nested release and callback status propagation.

### Writable string vectors

An i32 status export can use one `outstrings` argument for a nullable
`char ***`. Return a Kujo array of strings, bytes and nulls in its
corresponding output field. Each string or byte payload gains a final zero.
The vector has a trailing null pointer. Supply a separate count when
interior null cells are possible. An empty array transfers a non-null
vector of length zero, and null transfers no allocation. A null destination
checks the complete array without allocating. Optional `outowned` can
report an error instead of a vector. Supply at most one non-null payload.

Release the original vector once using a `release_owned` export. The
strings and slots share its lifetime and must never be resized or freed
separately. The bridge validates sizes and field types before transfer.

Place `continuations` before the inputs to resume registered visitor events
on the invocation stack without adding a foreign callback argument. As
with `vectors`, the Kujo function receives three extra inputs. The callback
flag is false, followed by the continuation (initially null) and visitor
status (initially zero). See `paint_palette` in counter.kujo for an example.

### Limiting caller-owned storage

A shared direct integer export can put `pool_bound` before its integer
arguments or sole `owned_bytes` descriptor. Return
`[state, result, maximum_live_bytes]`. Previously a snapshot could observe
usage but could not atomically admit concurrent growth. The pool now
checks rounded live bytes under its allocation lock on every growth.
The bound is inclusive. Zero denies all growth, -1 leaves the bound
unchanged, and other negatives reject the call without changing state.
A lower bound leaves existing allocations valid and permits shrinking.
Failed growth preserves the old block. This limits logical extents of
caller-owned blocks only. It excludes retained capacity, borrowed buffers,
VM data, and other process memory. The paint fixture in `test` exercises
both result widths, saturation, failed resize, release and reset.

### Variadic notification slots

A shared integer export ending in `noticeargs` may request one
`code_notice` in its type plan. It consumes a C callback of type
`void (*)(void *, int, const char *)`. The Kujo handler receives a token.
A zero return installs the callback for that declaration, replacing the
old slot. A typed null clears it. Other status codes preserve the old
slot. The caller must keep code and context live until replacement and
until outstanding calls finish. Only use trusted ABI declarations and
callers with the declared argument types.

For `noticeargs` and `->void dispatch ... varargs`, the type planner
receives state before the fixed arguments. It can return an empty plan
to consume nothing. Dispatch a registered token with context pointer,
integer and text or bytes. Both forms must exclude interior NULs. Bytes
can end in an incomplete UTF-8 sequence. The bridge adds a trailing zero
and keeps the data alive through callback return.
See the marker examples in variadic.kujo and the Darwin C fixture in test.

### Owned binary output with status

For a direct i32 export, declare the output pair `out32 outpacket`
to receive an `int *` byte count and a `void **` destination. The Kujo
result is `[state,status,count,bytes]`. The count must exactly match the
byte payload, including embedded zeroes. Zero length permits null and
produces a null pointer. A null destination still validates the pair but
does not allocate. A mismatch or allocation failure leaves both outputs
cleared and returns the declaration fallback. For nonempty data the
caller owns a writable copy until release through `release_owned`.
No terminator is appended. Use distinct writable output slots. This
pair cannot be combined with additional outputs or continuations.
See paint_palette_bytes in counter.kujo and the dynamic client in test.

### Bounded pointer and count pairs

The experimental exports generator previously supported terminated spans
or bytes with an earlier count. Neither preserves embedded zero bytes
when the count follows the pointer. Use `rawpair:4` for a pointer followed
by a signed 32-bit count. Kujo receives the copied bytes and original count.
Negative and excessive counts deliver null without reading memory. A zero
count accepts a null pointer. Positive counts in range require readable
storage. `textpair:4` additionally accepts a negative count for a terminated
input, reading through the first zero or at most five bytes. Check the
returned length for overflow. The positive bound must be below INT_MAX.

`exchange32:0:3` reads and optionally replaces a caller-owned signed 32-bit
integer only if argument zero is the i32 selector 3. Otherwise the input is
null and the address is ignored. A null output value leaves storage intact.
The selected non-null pointer must be readable and writable for the call.
See paint_swatches and tools/exports/test for an unrelated palette example.

When multiple selectors exchange the same integer type, list their
signed decimal values separated by commas. For example,
`exchange32:0:3,5` accepts selector 3 or 5 and ignores 4. The generator
validates each value as an i32 before emitting the match.

An optional third field lists output-only integer selectors. With
`exchange32:0:3:5,7`, selector 3 exchanges an integer as above. Selectors
5 and 7 pass null to Kujo and may store a returned integer without reading
the caller’s buffer. Other selectors leave it untouched. A null result or
pointer skips the store. The two lists must be disjoint.

For a direct status export with just one output, a fourth field can
select an owned UTF-8 string. In `exchange32:0:1:2:9` the C caller passes
an int pointer for selectors 1 and 2 and a char double pointer for 9.
Use a void pointer parameter in the public declaration. Selector 9 passes
null into Kujo. Return a string to transfer an allocation to the caller
or null to leave the destination unchanged. A null destination discards
the result without allocating. Release a returned string via the same
library's `release_owned` operation. The selector must be disjoint from
both integer lists. The paint_label fixture checks the three operations,
unknown selectors, null destinations and pool accounting.

### Synchronous visitor lifetime

Use `named_predicate` and `tagged_object` after an initial handle in a
dispatch export for callbacks valid only until the export returns.
Persistent visitor slots have owner lifetime and would outlive caller
storage here. Call-local tokens use the same thread-local stack and
scope guard as provisional destructors. A null callback maps to token
zero. No token is installed in the owner's persistent map. Nested calls
push independent slots. Normal return, early failure and unwinding drop
the slots in reverse order.

A named predicate receives `int (*)(void *, const char *)` with payload
`[user,label]`. The checked C string remains live through the call.
A tagged object receives `int (*)(void *, int, void *)` with payload
`[user,tag,object]`. The two handles are opaque and the tag must fit i32.
Both pass the signed return value to the Kujo continuation. Callers own
the pointed-to objects. See paint_choose and paint_expired for the two
callback shapes, a negative result, null functions and expired tokens.

For an optional address followed by a signed length, use
`optoutpacket optout32` as the only output pair on an i32 direct or
visitor export. Return [state, status, bytes_or_null, byte_count].
The bridge validates both values on completion even after callback
resumption. If either destination is absent it leaves both untouched
and allocates nothing. Otherwise it initializes both to zero and
returns an owned copy for nonempty bytes. Free it using release_owned.
The paint_tint_packet fixture checks callbacks, malformed counts,
embedded zeroes and all four destination combinations.

The scoped `byte_sink` parameter on a `continuations handle` export
accepts an int callback with a user pointer, const void pointer and int
byte count. Send [token, owner, [[user, bytes], cursor]]. The caller
may read the exact binary span during the callback. The host keeps the
bytes alive through reentry and forwards the signed status unchanged.
The token expires on return. paint_send checks repeated delivery, embedded
zeros, a null callback and a negative stop status.

Use `object_predicate` on a dispatch_status export when the second
callback argument is an opaque object. Dispatch [token, owner, [user,
object]]. Both pointer values are borrowed and the callback returns a
signed int. The paint_brush test checks distinct pointers and null and
expired callback handling.

A continuations export may take a scoped `byte_source` even in its first
argument. Emit [token, context, [[user, capacity], cursor]] for a callback
of type int(void *, void *, int *). Capacity must be 1 through 8388608.
The borrowed buffer starts zeroed. The count starts at capacity. A signed
nonzero status discards any bytes. Success requires a count from zero to
capacity and returns just that prefix. Resume receives [status, bytes].
paint_read verifies short and empty reads, embedded NULs, signed failure,
and invalid lengths. Native callbacks must respect the supplied capacity.

A `stored_named_predicate` on a handle-first status or void export persists a
name callback beyond its registration call. Success replaces the owner's
previous name predicate, or clears it for a null pointer. Failure leaves
it intact. A successful forget retires the owner's callbacks. The
paint_register_label fixture exercises replacement, rejection, clearing
and stale tokens. Use named_predicate for call-scoped ownership.

Use `out stored_byte_source` to attach a reader to the handle returned by
a successful constructor. The source token is usable only with the same
owner in a subsequent continuation. A `forget_if` export takes one handle
and returns [state, status, retire]. Integer 1 releases the callbacks and
buffers even when reporting a prior failure. Integer 0 keeps them for a
refused close. No other flag is valid. The paint_reader fixture checks
owner isolation, rejected close, nonzero final status and token expiry.

Continuation exports may combine scoped name, opaque-object and tagged
predicates with byte sources and an optional owned packet. paint_read_label
checks that an input buffer survives a second callback and that signed
status is preserved when the caller discards the output.

### Single-slot inputs

A direct void export can declare `slot0` as the first pointer argument
when the caller supplies no slot index. It passes the owner to Kujo and
uses slot zero. A leased byte input arrives as `[payload, needs_release]`
with integer 1 only for a live callback. The payload follows the ordinary
indexed byte lease rules. As for indexed inputs, a zero internal status replaces
the previous lease or clears it if no lease is supplied. When a leased
input returns -1, dispose the rejected input and then retire the old lease.
Other nonzero statuses keep the old lease and dispose the rejected input. The caller sees
a void return. See paint_single_input and paint_erase for replacement, refusal
and conditional release. Dispose the owner before unloading callback code.

### Private reservations and owned string handoff

For direct shared exports, `pool_reserve` after `->handle`, `->void` or
`->i64` uses a Kujo result of
`[state, code, key, byte_count, error_state, error_code, retire]`.
Nonzero signed keys address private, unexposed storage in one namespace
per library. The caller must use unique keys and explicitly retire them.
Zero length releases storage, including on an absent key. Key zero
is allowed only for zero length. A nonzero `retire` also releases a
different slot, on either success or allocation failure. Growth checks the
shared owned-pool bound before any retirement. Failure destroys the old
reservation and commits the supplied error state and code. Count, bytes
and peak samples include reservations. The actual C allocator addresses
are never accepted as private identifiers by the release/resize APIs.

`->owned pool_take` accepts `[state, text_or_bytes_or_null, key, retire]`.
The payload plus one trailing zero must fit the reserved eight-byte-rounded
extent. Oversize or absent storage fails without publishing the new state or
retiring storage. A null payload discards the reservation and returns NULL.
Success moves an already charged block into ordinary caller ownership,
even under a subsequently lowered bound. The optional sibling slot is
retired on success. There is no growth or request for a new block on
handoff. Neither effect bounds VM temporaries or host metadata.

### Persistent private capacity

A direct shared export returning i32 may use `pool_resize`. Its result
is `[state, code, key, byte_count, error_state, error_code]`. Both codes
must fit i32. Growth uses the shared pool bound. If admission or allocation
fails, the old private block stays charged and the caller receives the
error state and code. No second key is retired. A zero byte count releases
the block. A zero key with a zero count requests no allocation change.
This is separate from `pool_reserve`, which discards the old block on
failed growth. The modifiers `pool_resize classed` and
`pool_resize classed retain_half` follow the same size classes and
small-shrink policy as address-based resize.

For an export without foreign arguments, `pool_bound owned_except:KEY`
passes the total owned bytes excluding a single named private reservation.
KEY is a nonzero signed 64-bit integer. An update with a nonnegative
bound retires that key and installs the new bound together under the
allocator lock. Returning -1 in the bound field leaves both unchanged.
The caller must coordinate lifecycle transitions with all other users.
Use this for a library-owned workspace that must survive a refused
teardown and be discarded on successful teardown. The palette example
in `counter.kujo` tests this with a second, independent reservation.

### Opting in to allocator size classes

A shared library may declare one static schedule in its Kujo source, for
example `// @pool_classes 64:32 256:64`. Opt in with `->resize classed`,
`pool_reserve classed`, `->workspace classed` or a `class_reserve` visitor. Limits are increasing,
inclusive byte counts. Each step must be a power of two from 8 through
4096 and divide both endpoints of its interval. The last interval ends
at the final limit. Larger requests use the regular eight-byte step.

On growth, these exports check the existing pool bound using the request
rounded to eight bytes, after subtracting the previous block's full
extent. The allocator rounds the admitted request up to the selected
class step. Its full extent counts immediately for subsequent allocations,
extent queries and peak usage. A classed allocation can therefore exceed
the bound by its padding (at most step minus eight bytes). For example,
under a bound of 8, a fresh 1-byte request with the schedule above gets
32 bytes, and further growth fails until enough storage is freed. This
policy is for interoperability with allocators whose usable sizes exceed
their admission sizes. Use the default strict policy when that overshoot
is unacceptable. No caller supplies a runtime class, credit or exemption.
Unmarked calls keep their original eight-byte sizing and bound check.

For a shared resize export, the optional spelling
`->resize classed retain_half` keeps an existing block on small shrinks.
When the old extent is within the declared schedule, the word-rounded
request fits the old extent, and its destination class is strictly
larger than half the old extent, no storage is released. The entire
old extent remains charged. Exact half shrinks to the destination class.
For both address-based and private resizes with `retain_half`, a positive
request that rounds to the old extent in eight-byte units returns immediately
without recording a new peak request, even above the last class limit.
For example, a 313-byte request keeps a 320-byte block above a 256-byte
class limit. Zero releases, growth, failures,
and ordinary classed or strict exports keep their usual behavior.

### Bounded direct destinations

Use `->write_z i32 destination utf8 varargs` or the equivalent `valist`
form for a direct call returning a borrowed, zero-terminated destination.
The handler gets the capacity, input string and collected arguments after
the state. The destination pointer never enters Kujo. On a successful
`[state,text]` or `[state,bytes]` result, the bridge copies at most
capacity minus one bytes (including interior zeros), appends a final zero
and returns the original pointer. Truncation is byte-based. A nonpositive
capacity performs no write. For positive capacity the pointer must be
writable for that many bytes. A null destination with positive capacity
or invalid result returns null and does not commit state. Variadic inputs
are collected before result handling, including any ownership transfers.

This form uses no owned pool block and can still write when that pool is
full. It does not limit the VM's own allocation of argument or result
values. Existing `->write` retains its temporary block and first-zero
truncation semantics. See label_direct and label_list in variadic.kujo.

### Resumable reservations and metered callback storage

A visitor may emit `["class_reserve", context, [key, size]]` with a
declared pool class schedule. Its continuation receives the context and
1 on success or 0 on allocation failure. Key and size follow the private
pool rules, including destructive growth failure and release on zero.
The key namespace is shared with direct reservations. The producer owns
the key and must retire it on every applicable exit. The reservation
ends before resuming the VM on release. No pool lock spans a callback.

A shared `->workspace classed` export returns
`[state, owner, byteCount, metered, failureState]`. The boolean controls
accounting on the first positive request. Unmetered allocations retain
ordinary workspace behavior. Metered allocations consume the shared pool
under the class admission rule with final storage rounded to a multiple
of 16 for alignment. A positive request returning NULL selects failureState.
Lookup with zero bytes leaves state unchanged by failure. A live workspace
keeps its address, size and charging policy through subsequent lookups
until its finalizer returns. The existing 8 MiB maximum remains in force.
The palette test exercises a denied strip, mixed live charges, lookup
under a lowered limit and cleanup by both continuation and finalizer.

### Borrowed immutable byte slots

`// @lend choose strip_label strip_colors` opts specific shared, direct
`->void slot0` exports into borrowing. Use a single `lease`, `leasez` or
bounded `lease64` input, optionally followed by one u8. The foreign caller
must guarantee an immutable source range until the slot is replaced,
cleared or retired. Synchronize these operations with all users of the
returned address. Ownership never transfers. Release callbacks and
copy sentinels retain their previous semantics. NULL, an absent owner
and over-limit inputs use the existing path.

For an eligible input without a release callback the host evaluates
`choose(state, owner, exportName, count, option)`. This pure selector
receives zero for an absent option. Return false for ordinary copying.
True gives the setter `[[marker, scanned], 1]` in place of the usual
`[bytes, tracked]`. The marker contains an opaque owner, generation and
byte count. It contains no data address. Scanned means a negative signed
length required searching for the terminator. A successful call installs
the marker in slot zero. Return it as the buffer field of `->loan_buffer`
to expose the original const pointer to the caller. This checks the
complete marker against the live slot and returns NULL for stale or
altered markers. Regular byte results still use ordinary buffer pinning.

`// @resolve read_strip strip_red` declares a direct scalar-argument
consumer. While loans exist, `read_strip(state, exportName, arguments)`
may return null to proceed, or `[marker, ...]` to request materialization.
The host copies only the range recorded in the matched slot, then calls
`read_strip_resume(state, request, bytes)` before the consumer. Return
`[updatedState]`. Invalid requests fail closed. The original slot stays
live until explicitly cleared, even if the consumer retains the copy.
Selectors and resolvers must be pure and must not call other exports.
Release and replace use the same slot rules as other leases. The palette
fixture exercises terminated input, explicit binary lengths, rejection,
wrong owner or extent, conversion, replacement and stale lookup.

### Retiring callback storage after conversion

A direct shared getter with return kind i32, buffer or loan_buffer can
opt into `release_slot` before its scalar arguments. Append an owner
handle to the usual result array to release a callback-backed slot zero.
Omit the handle to keep existing storage. The host publishes the result,
detaches the selected slot, then releases the VM and lease locks before
running the callback. The returned data must have its own lifetime by
then. The callback may reenter the library. A missing slot or a borrowed
immutable input cannot cause a release callback through this operation.

A void setter may use `scan_flag slot0 leasez:-1` to append a third
boolean to its input packet. True means the caller supplied a negative
length and requested terminator scanning. The usual two-field packet is
unchanged for existing declarations. The palette caption fixture checks
conversion, repeat reads, delayed release, reentry and negative cases.

### Borrowing immutable paired bytes

Use `// @lend_pair selector setter` for an explicitly selected shared
`slot0 lease16z:-1` or bounded `slot0 lease64:-1:MAX` setter. The pure
selector takes the same five inputs as `@lend` plus a byte buffer holding
the first two bytes in wire order. A counted input shorter than two
bytes yields an empty buffer. For a negative lease16z length the caller
guarantees readable pairs up to and including a zero pair, so even an
empty sequence supplies two bytes. A successful borrow counts complete
unaligned pairs through the first zero pair and omits it from the
recorded byte extent. Positive counts always denote bytes. The optional
`scan_flag` applies to lease16z as well as leasez.

Only immutable storage with no release callback can be borrowed. NULL,
oversized, transient, callback-owned and declined inputs follow ordinary
setter handling. Existing marker identity, retirement and materialization
checks apply unchanged. The strip_pairs fixture tests interleaved zero
bytes, prefix rejection, counted and terminated forms, mandatory copying
and a subsequent read after materialization.

### Holding a callback-owned pair until conversion

The shared `// @lend_managed_pair selector setter` declaration additionally
allows a slot-zero producer to retain a range with a real release callback.
Its caller must keep the bytes immutable and readable until that callback
runs. The selector receives the same arguments as `@lend_pair` plus a final
boolean indicating a callback-owned range. A successful loan passes
`[marker, scanned, callbackOwned]` as the input payload. A copy sentinel
still forces copying. Ordinary `@lend` and `@lend_pair` never borrow an
input carrying a release callback.

Replacement or cleanup releases the slot once. A `release_slot` getter
cannot retire an unresolved loan. To release after conversion, resolve
the exact active marker, publish independent bytes in the resume hook,
then request retirement with the owner in the getter result. A successful
resume invalidates the callback-backed marker before the getter runs.
The slot holds the callback until retirement, which runs outside the VM
and slot locks. A second lookup of the stale marker fails even during
reentry. The ink fixture covers early release refusal, replacement,
destructive callback reentry and repeated conversion.

### Ending a lease after an input conversion

A shared i32 setter with a handle, a slot-clear parameter and a leasez,
lease16z or lease64 input may opt into `retire_input` immediately before
`handle`. An optional trailing u8 is supported. The normal [state, status]
reply retains the input on success. Returning [state, 0, true] means that
the setter has made an independent copy. After publishing the state the
bridge clears the prior slot, runs its release callback, then releases
the new input before returning. No release runs with the lease store
borrowed. The paint_replace fixture checks both orders and final cleanup.

### Signed integer record method

In a linked record declaration, `step@3` takes field 3 as a method with
the C signature `int (*)(void *, int)`. Its default entry must declare
`handle i32`. The Kujo registration function receives an opaque token
(zero for a null method). With `dispatch_status`, return the event
`[token, record_address, [value]]`. The continuation receives the signed
result. Dispatch checks the registered owner and the signed 32-bit input
range. Replacing or unlinking the record retires its previous method.
The caller keeps the record and callback alive through all in-flight
calls. See set_shade and adjust_shade in counter.kujo.

### Retained payload measurements

A direct integer export may place `measure` before its argument types
(see `swatch_measure` and `swatch_out`). A numeric return or output can
then supply `["retained_bytes", roots]` instead of an integer. The host
walks the selected values together, counting shared Arc storage once per
measurement. An optional third nonnegative integer masks the byte count
before the normal result conversion. Invalid markers retain the usual output initialization and fail before result
publication. Plain integer results remain unchanged.

The metric sums Vec and String capacity, occupied dictionary slots and
text key bytes. Inline scalars occupy their parent slots. The roots list
itself, allocation headers, unused hash buckets, VM globals, opaque
resources and the native owned pool are excluded. This snapshot is an
estimate of retained payload. It does not instrument allocations, enforce
a budget or measure peak RSS. Traversal uses temporary storage proportional
to the reachable collection graph. Ordinary exports skip the traversal.

### Sampling retained payload across calls

Shared programs may specify `// @observe selector entry1 entry2` for
committed calls through the ordinary dispatcher, including their resume
functions. A selector takes the current state and returns an array of
roots. Use one consistent projection across the program. The projection
must be deterministic, have no effects and never invoke foreign code.
The host walks its graph once, deduplicating shared storage. It replaces
the previous retained estimate under the pool lock. An invalid selector
result leaves the prior estimate in effect without undoing the call.

`// @observe_read selector getter` refreshes the estimate just before an
owned_bytes or owned_sample export reads the pool. Invalid refreshes
take the ordinary failure path. Unmarked calls have no graph walk.
See the pigment store, replace, payload and drop example. Byte totals,
byte peaks and new pool growth admission include the latest estimate.
Counts, request sizes, disposal and owned_except still concern actual
pool blocks. Observations do not reserve memory or bound the VM heap.
Transient allocations between observations may be missed. Selectors
and traversal execute under the instance lock, so avoid placing them
on high-frequency calls without measuring the cost.

### Registered output buffers

A linked node method declared as `fill@3` must have the layout
`handle i32 fill:1`. Its callback receives the registered owner, a signed
length, and a writable buffer for that invocation only. The ordinary
`fill:N` export rejects a negative size or a positive size with a null
destination before invoking Kujo. To handle these inputs in Kujo, use
`i32 yield_fill:0` with an i32 or void result, as in `test-owner-fill`.

The initial handler receives state, the original count and a destination
presence boolean. Return `[state, code, bytes]` to finish or return
`[state, token, owner, size]` to call one registered method. Size must be
1 through 8388608. The host checks method identity and owner, commits
the yielded state, releases its VM borrow, then calls the method on a
zero-filled buffer. The handler named with the suffix `_resume` receives
current state after reentry, count, presence, callback result and the
full temporary byte buffer. Only a terminal result is allowed here.
The caller must keep its destination live throughout reentry. Empty bytes
are legal for absent or nonpositive destinations. Invalid returns use
the export fallback without writing the destination. Yielded state and
any nested mutations are retained. No callback pointer enters Kujo.

A status dispatcher may also issue a registered fill as
`[state, [token, context, [owner, size]]]`. The context passed back to
the dispatcher's resume handler is independent of the method owner.
Only the token's registered owner is accepted. The same 1–8388608 byte
bound and zero initialization apply. The answer is the pair
`[method_status, buffer]`. See the read_palette checks in test-owner-fill.

### Copy-only lease capacity

A shared numbered setter may put `copy_room` before `retire_input` or
directly before `handle`. The signature requires a slot-clear argument
and a lease, leasez, lease16z or bounded lease64 input. A trailing u8 is
optional. This does not change the foreign signature.

When the caller supplies the declaration's copy tag and the imported
value is bytes, the Kujo setter receives `[bytes, remaining]` instead of
the bare payload. Other inputs retain their ordinary representation,
including null and an oversized import sentinel. Remaining is the inclusive
pool bound minus owned and observed resident bytes, clamped to zero through
the maximum signed 64-bit integer. The bridge reads it under the host's
serialization immediately before the setter and releases the pool lock
before running Kujo. This snapshot does not reserve space, account for
transient marshaling allocations or impose a process memory limit.
The application decides whether to retain a copy. The existing observer
can account for the resulting state without a separate reservation.

A slot may also declare multiple distinct nonzero i32 clear statuses,
for example `slot-clear:8,12`. Each drops the old lease on that error.
Other nonzero statuses preserve it. Invalid and repeated codes are
generation errors. See paint_chip in counter.kujo and the unrelated
palette client in tools/exports/test for copy rejection, callback cleanup,
static inputs, both clear codes and successful retry.

### Native public-block allocator (experimental)

Shared exports may declare `heap_control i32 noticeargs`. A selector
returning `["ptr"]` consumes a pointer to a native table. Return
`[state,0,"read",items[0]]` to copy out the table or
`[state,0,"install",items[0]]` to copy it in. Other operations keep the
normal two-element result. The caller provides a valid non-null table
with the following C layout, in order:

```c
struct methods {
    void *(*alloc)(int);
    void (*release)(void *);
    void *(*resize)(void *, int);
    int (*size)(void *);
    int (*roundup)(int);
    int (*start)(void *);
    void (*stop)(void *);
    void *context;
};
```

Hooks are trusted native code. Keep context and code valid through the
last release and shutdown. Only stop may be null. Callers must serialize
configuration and shutdown against every user. Do not reenter pool or
lifecycle operations from a hook. Supply aligned blocks and sizes in
multiples of eight. Roundup receives the original positive request.
Allocation and successful resize must yield at least the rounded size.
A failed resize must return null and leave the original block untouched.
Returning an invalid address or extent on successful resize can terminate
the process because ownership has already transferred.

Mark entry points with `heap_start` before other modifiers. Initialization
is idempotent and retryable on error. Direct integer exports return the
hook error, resize exports return null. Successful `heap_stop` integer
exports retire an initialized generation. Configuration survives shutdown.
Restoring the original table restores normal native allocation classes.

Public blocks created by resize and owned return operations track their
own allocator, including through formatter transfers. This facility does
not redirect private workspaces, VM values, byte imports or Rust containers.
It is not a process-wide memory limit. Exercise an unrelated ink buffer with
`tools/exports/test-heap --dynamic-only /absolute/path/to/libkujo.rlib`.

### Allocator-backed input snapshots

Use `heap_input` after optional `heap_start` and before dispatch or
`copy_room` on shared integer exports. It selects the first string in
`utf8 out` or `units16 out`, the span in `handle boundedspan` or
`handle units16span`, or a numbered copy-tagged lease. With a custom
allocator active, snapshot the readable payload in an aligned native
block, convert that snapshot to the normal VM input, then release the
block. The VM owns its converted value separately. The snapshot incurs
one extra copy and temporary storage, including terminator space for
strings. A refused snapshot replaces that argument with
`{"heap_failed": byte_count}` so the Kujo handler can apply its own
error rules and retire resources. Null inputs, borrowed leases, rejected
oversized 64-bit counts and the normal allocator keep the existing path.

The ink fixture in `test-heap` checks success, refusal and release for
UTF-8, bounded bytes and numbered copies. The host does not route VM
allocations or retained values through the application allocator.

Use `heap_slot` instead of `heap_input` for numbered copy-tagged leases
when the native snapshot must live with the slot. A successful setter
transfers that block to the slot. Replacement, clearing and owner retirement
drop it, and a slot transfer moves it without reallocating. Rejected inputs
drop the staged snapshot and honor the setter's declared clear statuses.
A conversion that requests immediate retirement also drops the snapshot.
The VM still owns a separate converted value. Budget for both copies and
for the brief overlap of old and new blocks during replacement. This does
not change borrowed buffers, custom destructors or ordinary heap_input.
See ink_hold in heap.kujo and run test-heap with the lean library.
Quiesce setters and retire all retained snapshots before stopping the heap.
If a successful stop handler leaves a snapshot installed, the wrapper
returns its declared failure value and does not call the allocator stop hook.
