use kujo::{
    compiler::Compiler,
    interpreter::{Environment, Value},
    parser::Parser,
    vm::VM,
};
use std::{
    cell::RefCell,
    sync::{Arc, Mutex},
};

// Read one byte at a time for bounded inputs. A caller may supply a
// short terminated string even when the upper bound is much larger.
unsafe fn zbytes(p: *const u8, limit: Option<i32>) -> Option<Value> {
    if p.is_null() {
        return Some(Value::Null);
    }
    let mut n = 0;
    let end = limit.map_or(isize::MAX as usize, |count| count.max(0) as usize);
    while n < end && unsafe { p.add(n).read() } != 0 {
        n += 1;
    }
    Some(Value::Bytes(unsafe { std::slice::from_raw_parts(p, n) }.to_vec().into()))
}

// Unlike zbytes alone, this descriptor requires the entire positive span
// to be readable, even when the copied prefix ends at an earlier zero.
unsafe fn boundedspan(p: *const u8, n: i32) -> Option<Value> {
    let terminated = !p.is_null() && n > 0 && unsafe { p.add(n as usize - 1).read() } == 0;
    let bytes = unsafe { zbytes(p, (n >= 0).then_some(n))? };
    Some(Value::Array(vec![bytes, Value::Int(i64::from(n)), Value::Bool(terminated)].into()))
}

// The caller provides n readable bytes for a positive in-range count.
// Zero includes rejected counts and must never inspect the pointer.
unsafe fn copy_bytes(p: *const u8, n: i32) -> Option<Value> {
    let n = usize::try_from(n).ok()?;
    let mut bytes = Vec::new();
    if n != 0 {
        if p.is_null() { return None; }
        bytes.try_reserve_exact(n).ok()?;
        bytes.extend_from_slice(unsafe { std::slice::from_raw_parts(p, n) });
    }
    Some(Value::bytes(bytes))
}

unsafe fn text(p: *const i8, n: i32) -> Option<Value> {
    if p.is_null() {
        return Some(Value::Null);
    }
    let bytes = if n < 0 {
        unsafe { std::ffi::CStr::from_ptr(p.cast()).to_bytes() }
    } else {
        unsafe { std::slice::from_raw_parts(p.cast::<u8>(), n as usize) }
            .split(|b| *b == 0)
            .next()?
    };
    Some(Value::Str(std::str::from_utf8(bytes).ok()?.to_owned().into()))
}

// The caller supplies an aligned, null-terminated array of readable
// C strings. Copy before entering the VM so re-entry may free the array.
unsafe fn text_vector(p: *const *const i8) -> Option<Value> {
    if p.is_null() {
        return Some(Value::Null);
    }
    let mut entries = Vec::new();
    loop {
        let item = unsafe { p.add(entries.len()).read() };
        if item.is_null() {
            return Some(Value::Array(entries.into()));
        }
        entries.try_reserve(1).ok()?;
        entries.push(unsafe { text(item, -1)? });
    }
}

// The caller supplies count*width readable, aligned pointer slots and
// complete C strings. There is no sentinel after the final slot.
unsafe fn counted_text_vector(
    p: *const *const i8,
    count: i32,
    width: usize,
    max: i32,
) -> Option<Value> {
    if !(0..=max).contains(&count) || (count != 0 && p.is_null()) {
        return None;
    }
    let len = usize::try_from(count).ok()?.checked_mul(width)?;
    std::alloc::Layout::array::<*const i8>(len).ok()?;
    let mut entries = Vec::new();
    entries.try_reserve_exact(len).ok()?;
    for i in 0..len {
        let item = unsafe { p.add(i).read() };
        if item.is_null() {
            return None;
        }
        entries.push(unsafe { text(item, -1)? });
    }
    Some(Value::Array(entries.into()))
}

// Only a generated foreign entry may introduce a retained native address.
// Kujo sees a snapshot and a non-reused token. Publication and borrowing
// validate the owner, live token and range before touching native storage.
struct ExportRegion {
    valid: bool,
    address: usize,
    capacity: usize,
    owner: Option<i64>,
    owned: bool,
    writable: bool,
    grow: bool,
}
static REGIONS: Mutex<std::collections::BTreeMap<i64, ExportRegion>> =
    Mutex::new(std::collections::BTreeMap::new());
struct IncomingRegion(i64, Value);
impl Drop for IncomingRegion {
    fn drop(&mut self) {
        if let Ok(mut map) = REGIONS.lock() {
            if map.get(&self.0).is_some_and(|r| r.owner.is_none()) {
                map.remove(&self.0);
            }
        }
    }
}
unsafe fn incoming_region(ptr: *mut u8, used: i64, capacity: i64) -> Option<IncomingRegion> {
    static NEXT: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(1);
    use std::sync::atomic::Ordering::Relaxed;
    let key = NEXT.fetch_update(Relaxed, Relaxed, |n| n.checked_add(1)).ok()?;
    let address = ptr as usize;
    let Value::Int(extent) = owned_extent(address)? else { return None };
    let managed = extent != 0 || ptr.is_null();
    let valid = used >= 0
        && used <= capacity
        && (capacity == 0 || !ptr.is_null())
        && (!managed || capacity <= extent);
    let data = if !valid || used > 8388608 {
        Value::Null
    } else if used == 0 {
        Value::bytes(Vec::new())
    } else {
        // Caller guarantees the input prefix is initialized and readable.
        Value::bytes(unsafe { std::slice::from_raw_parts(ptr, used as usize) }.to_vec())
    };
    let packet = Value::Array(vec![Value::Int(key), data, Value::Bool(managed)].into());
    REGIONS.lock().ok()?.insert(
        key,
        ExportRegion {
            valid: valid && used <= 8388608,
            address,
            capacity: if valid { capacity as usize } else { 0 },
            owner: None,
            owned: false,
            writable: false,
            grow: false,
        },
    );
    Some(IncomingRegion(key, packet))
}
fn region_command(name: &str, owner: i64, args: &[Value]) -> Option<Option<i64>> {
    let mut map = REGIONS.lock().ok()?;
    let [Value::Int(key), tail @ ..] = args else { return None };
    let Some(r) = map.get_mut(key) else { return Some(Some(-1)) };
    match (name, tail) {
        ("region_keep", [Value::Bool(owned), Value::Bool(write), Value::Bool(grow)])
            if r.valid && r.owner.is_none() && owner != 0 =>
        {
            if *grow && !*owned {
                return Some(Some(-1));
            }
            if *owned && r.address != 0 && matches!(owned_extent(r.address)?, Value::Int(0)) {
                return Some(Some(-1));
            }
            r.owner = Some(owner);
            r.owned = *owned;
            r.writable = *write;
            r.grow = *grow;
            Some(Some(0))
        }
        ("region_reject", [Value::Bool(release)]) if r.owner.is_none() => {
            if *release {
                owned_resize(r.address, 0, None)?;
            }
            map.remove(key);
            Some(Some(0))
        }
        ("region_release", []) if r.owner == Some(owner) => {
            if r.owned {
                owned_resize(r.address, 0, None)?;
            }
            map.remove(key);
            Some(None)
        }
        ("region_write", [Value::Int(bound), Value::Bytes(data)])
            if r.owner == Some(*bound) && r.writable =>
        {
            if data.len() > r.capacity {
                if !r.grow {
                    return Some(Some(-1));
                }
                let Some(new) = owned_resize(r.address, i64::try_from(data.len()).ok()?, None)
                else {
                    return Some(Some(-2));
                };
                r.address = new as usize;
                r.capacity = data.len();
            }
            if !data.is_empty() {
                // The foreign caller grants exclusive write access until release.
                unsafe {
                    std::ptr::copy_nonoverlapping(data.as_ptr(), r.address as *mut u8, data.len())
                };
            }
            Some(Some(0))
        }
        _ => Some(Some(-1)),
    }
}
fn region_pointer(value: &[Value], len: i64) -> Option<i64> {
    let [Value::Str(tag), Value::Int(owner), Value::Int(key)] = value else { return None };
    let map = REGIONS.lock().ok()?;
    let r = map.get(key)?;
    if tag.as_ref() != "region"
        || r.owner != Some(*owner)
        || usize::try_from(len).ok()? > r.capacity
    {
        return None;
    }
    Some(r.address as i64)
}
// Declaration-only scripts install globals in source order. Each function
// has its own compiler and resolves other top-level functions at call time.
// Keep all bytecode private until every part parses and compiles. A proposed
// cut inside a block or comment fails validation and retries the full source.
fn function_batches(source: &str) -> Option<Vec<kujo::bytecode::BytecodeChunk>> {
    use kujo::ast::Stmt;
    const TARGET: usize = 512 * 1024;
    if source.len() <= TARGET {
        return None;
    }
    let mut chunks = Vec::new();
    let mut start = 0;
    let cuts = source.match_indices('\n').filter_map(|(i, _)| {
        let next = &source[i + 1..];
        (next.starts_with("func ") || next.starts_with("export func ")).then_some(i + 1)
    });
    for end in cuts.chain(std::iter::once(source.len())) {
        if end < source.len() && end - start < TARGET {
            continue;
        }
        if start == 0 && end == source.len() {
            return None;
        }
        let tokens = kujo::lexer::tokenize_with_file(&source[start..end], None).ok()?;
        let parsed = Parser::new(tokens).parse_with_diagnostics();
        if !parsed.diagnostics.is_empty() || !parsed.stmts.iter().all(|s| match s {
            Stmt::FuncDef { .. } => true,
            Stmt::Export { stmt } => matches!(stmt.as_ref(), Stmt::FuncDef { .. }),
            _ => false,
        }) {
            return None;
        }
        drop(parsed.ast_spans);
        chunks.push(Compiler::new().compile_with_optimization(&parsed.stmts, false).ok()?);
        start = end;
    }
    Some(chunks)
}

fn program_chunks(source: &str) -> Option<Vec<kujo::bytecode::BytecodeChunk>> {
    if let Some(chunks) = function_batches(source) {
        return Some(chunks);
    }
    let tokens = kujo::lexer::tokenize_with_file(source, None).ok()?;
    let parsed = Parser::new(tokens).parse_with_diagnostics();
    if !parsed.diagnostics.is_empty() {
        return None;
    }
    drop(parsed.ast_spans);
    Some(vec![Compiler::new().compile_with_optimization(&parsed.stmts, false).ok()?])
}

struct Instance {
    vm: VM,
    globals: Arc<Mutex<Environment>>,
    state: Value,
}
impl Instance {
    fn new() -> Option<Self> {
        let chunks = program_chunks(SOURCE)?;
        let mut vm = VM::new();
        vm.set_jit_enabled(false);
        let mut env = Environment::new();
        for (k, v) in kujo::builtins::get_builtins() {
            env.set(k, v);
        }
        env.set("null".into(), Value::Null);
        let globals = Arc::new(Mutex::new(env));
        vm.set_globals(globals.clone());
        for chunk in chunks {
            vm.execute(chunk).ok()?;
        }
        Some(Self { vm, globals, state: Value::Null })
    }
}
export_state! {static INSTANCE:RefCell<Option<Instance>>=const{RefCell::new(None)};}
// Keep the allocating methods with the storage across moves, consumption
// by formatters and changes to the configured heap.
enum OwnedBlock {
    Native(Vec<u64>),
    Custom { heap: HeapMethods, address: usize, bytes: usize },
}

impl Drop for OwnedBlock {
    fn drop(&mut self) {
        if let Self::Custom { heap, address, .. } = self {
            heap.release(*address);
        }
    }
}

impl std::ops::Deref for OwnedBlock {
    type Target = [u64];
    fn deref(&self) -> &[u64] {
        match self {
            Self::Native(data) => data,
            // HeapMethods supplies aligned, initialized words until release.
            Self::Custom { address, bytes, .. } => unsafe {
                std::slice::from_raw_parts(*address as *const u64, *bytes / 8)
            },
        }
    }
}

impl OwnedBlock {
    fn len(&self) -> usize {
        match self {
            Self::Native(data) => data.len(),
            Self::Custom { bytes, .. } => *bytes / 8,
        }
    }

    fn as_mut_ptr(&mut self) -> *mut u64 {
        match self {
            Self::Native(data) => data.as_mut_ptr(),
            Self::Custom { address, .. } => *address as *mut u64,
        }
    }

    fn resize(&mut self, requested: usize) -> Option<()> {
        let words = requested.checked_add(7)? / 8;
        match self {
            Self::Native(data) => {
                if words > data.len() {
                    data.try_reserve_exact(words - data.len()).ok()?;
                }
                data.resize(words, 0);
            }
            Self::Custom { heap, address, bytes } => {
                (*address, *bytes) = heap.grow(*address, *bytes, requested)?;
            }
        }
        Some(())
    }
}

struct OwnedPool {
    bound: u64,
    private: std::collections::BTreeMap<i64, Vec<u64>>,
    blocks: std::collections::BTreeMap<usize, OwnedBlock>,
    bytes: usize,
    retained: usize,
    workspaces: usize,
    peaks: [usize; 3],
}

impl OwnedPool {
    fn retire(&mut self, key: i64) {
        if let Some(data) = self.private.remove(&key) {
            self.bytes -= data.len() * 8;
        }
    }
    fn record_peak(&mut self, bytes: usize) {
        self.peaks[0] = self.peaks[0].max(self.bytes.saturating_add(self.retained));
        self.peaks[1] = self.peaks[1].max(self.blocks.len() + self.private.len() + self.workspaces);
        self.peaks[2] = self.peaks[2].max(bytes);
    }
    fn remove(&mut self, key: &usize) -> Option<OwnedBlock> {
        let data = self.blocks.remove(key)?;
        self.bytes -= data.len() * 8;
        Some(data)
    }
}

static OWNED: Mutex<OwnedPool> = Mutex::new(OwnedPool {
    bound: u64::MAX,
    private: std::collections::BTreeMap::new(),
    blocks: std::collections::BTreeMap::new(),
    bytes: 0,
    retained: 0,
    workspaces: 0,
    peaks: [0; 3],
});

fn owned_except(key: i64) -> Option<Value> {
    let pool = OWNED.lock().ok()?;
    let omitted = pool.private.get(&key).map_or(0, |data| data.len()*8);
    Some(Value::Int(i64::try_from(pool.bytes.checked_sub(omitted)?).ok()?))
}

// Measure collection and text payloads reachable from all selected roots
// together. Inline scalars occupy their parent slots. Exclude the temporary
// roots slice, Arc headers, allocator overhead, spare hash buckets, and
// opaque runtime values (including functions and external resources).
fn retained_payload(roots: &[Value]) -> Option<i64> {
    use std::collections::HashSet;
    use std::mem::size_of;

    // All roots stay live throughout the walk, so addresses cannot be reused.
    fn first<T: ?Sized>(seen: &mut HashSet<*const ()>, data: &Arc<T>) -> bool {
        seen.insert(Arc::as_ptr(data).cast::<()>())
    }
    fn storage<T>(items: &Vec<T>) -> Option<usize> {
        items.capacity().checked_mul(size_of::<T>())
    }
    let mut seen = HashSet::new();
    let mut pending: Vec<_> = roots.iter().collect();
    let mut total = 0usize;
    while let Some(value) = pending.pop() {
        let bytes = match value {
            Value::Str(s) | Value::Secret(s) if first(&mut seen, s) => s.capacity(),
            Value::Bytes(v) if first(&mut seen, v) => storage(v)?,
            Value::Array(v) | Value::DenseIntDict(v) if first(&mut seen, v) => {
                pending.extend(v.iter());
                storage(v)?
            }
            Value::DenseIntDictInt(v) if first(&mut seen, v) => storage(v)?,
            Value::DenseIntDictIntFull(v) if first(&mut seen, v) => storage(v)?,
            Value::FixedDict { keys, values } => {
                if first(&mut seen, keys) {
                    total = total.checked_add(storage(keys)?)?;
                    for key in keys.iter() {
                        if first(&mut seen, key) {
                            total = total.checked_add(key.len())?;
                        }
                    }
                }
                if !first(&mut seen, values) { continue; }
                pending.extend(values.iter());
                storage(values)?
            }
            Value::Dict(map) if first(&mut seen, map) => {
                for (key, item) in map.iter() {
                    if first(&mut seen, key) {
                        total = total.checked_add(key.len())?;
                    }
                    pending.push(item);
                }
                map.len().checked_mul(size_of::<(Arc<str>, Value)>())?
            }
            Value::IntDict(map) if first(&mut seen, map) => {
                pending.extend(map.values());
                map.len().checked_mul(size_of::<(i64, Value)>())?
            }
            Value::Set(v) => {
                pending.extend(v.iter());
                storage(v)?
            }
            _ => continue,
        };
        total = total.checked_add(bytes)?;
    }
    i64::try_from(total).ok()
}

fn observe_payload(host: &mut Instance, selector: &str) -> Option<()> {
    let function = host.globals.lock().ok()?.get(selector)?;
    let Value::Array(roots) = host.vm.call_bytecode_function_from_interpreter(
        function, vec![host.state.clone()]
    ).ok()? else { return None };
    let bytes = usize::try_from(retained_payload(&roots)?).ok()?;
    let mut pool = OWNED.lock().ok()?;
    pool.retained = bytes;
    pool.record_peak(0);
    Some(())
}

// Refresh under the same lock order as committed transitions. A first
// read before the instance exists has no graph to measure.
fn refresh_payload(selector: &str) -> Option<()> {
    INSTANCE.with(|cell| {
        let mut slot = cell.try_borrow_mut().ok()?;
        if let Some(host) = slot.as_mut() { observe_payload(host, selector)?; }
        Some(())
    })
}

fn owned_bytes() -> Option<Value> {
    let pool = OWNED.lock().ok()?;
    Some(Value::Int(i64::try_from(pool.bytes.checked_add(pool.retained)?).ok()?))
}

// Capture and reset under the allocation lock. No VM or foreign callback
// executes while the pool is borrowed.
fn owned_sample(mask: i64) -> Option<Value> {
    if !(0..=7).contains(&mask) { return None; }
    let mut pool = OWNED.lock().ok()?;
    let current = [pool.bytes.checked_add(pool.retained)?, pool.blocks.len() + pool.private.len() + pool.workspaces, 0];
    let mut sample = Vec::with_capacity(6);
    for (i, n) in current.into_iter().enumerate() {
        sample.push(Value::Int(i64::try_from(n).ok()?));
        sample.push(Value::Int(i64::try_from(pool.peaks[i]).ok()?));
        if mask & (1 << i) != 0 { pool.peaks[i] = n; }
    }
    Some(Value::Array(sample.into()))
}


fn owned_extent(address: usize) -> Option<Value> {
    let pool = OWNED.lock().ok()?;
    let bytes = match pool.blocks.get(&address) {
        Some(OwnedBlock::Custom { heap, .. }) => heap.size(address),
        Some(OwnedBlock::Native(data)) => data.len() * 8,
        None => 0,
    };
    Some(Value::Int(bytes as i64))
}

fn owned_resize(address: usize, length: i64, initial: Option<&[u8]>) -> Option<i64> {
    resize_block(address, length, initial, false, false)
}

// The strict default admits exactly the charged word count. Classed calls
// may gain padding only from the validated, compile-time allocation schedule.
// Always charge the full extent on success, including to future strict calls.
fn allocation_shape(bytes: usize, classed: bool) -> Option<(usize, usize)> {
    let request = bytes.checked_add(7)? & !7;
    let step = if classed {
        POOL_CLASSES.iter().find(|(limit, _)| request <= *limit).map_or(8, |c| c.1)
    } else {
        8
    };
    let extent = request.checked_add(step - 1)? & !(step - 1);
    Some((request, extent / 8))
}

// An unchanged word-rounded request is a no-op at every size. Only
// actual shrinks depend on the declared allocation classes.
fn retain_extent(before: usize, request: usize, words: usize) -> bool {
    if request == 0 { return false; }
    if request == before { return true; }
    request < before
        && POOL_CLASSES.last().is_some_and(|c| before <= c.0)
        && words * 8 > before / 2
}

fn resize_block(
    address: usize, length: i64, initial: Option<&[u8]>, classed: bool, retain_half: bool,
) -> Option<i64> {
    let bytes = usize::try_from(length).ok()?;
    let (request, words) = allocation_shape(bytes, classed)?;
    let heap = if address == 0 && request != 0 { active_heap() } else { None };
    let mut pool = OWNED.lock().ok()?;
    let before = pool.blocks.get(&address).map_or(0, |v| v.len() * 8);
    if words == 0 {
        let released = pool.remove(&address);
        drop(pool);
        drop(released);
        return Some(0);
    }
    let custom = heap.is_some() || matches!(pool.blocks.get(&address), Some(OwnedBlock::Custom { .. }));
    let words = if custom { request / 8 } else { words };
    if !custom && retain_half && retain_extent(before, request, words) {
        if request != before { pool.record_peak(bytes); }
        return Some(address as i64);
    }
    // Test the growth under the same lock as the allocation. Lowering
    // the bound never invalidates a live block or prevents a shrink.
    let after = pool.bytes.checked_sub(before)?.checked_add(words.checked_mul(8)?)?;
    let admission = pool.bytes.checked_sub(before)?.checked_add(request)?;
    if after > pool.bytes && u64::try_from(admission.checked_add(pool.retained)?).ok()? > pool.bound {
        return None;
    }
    let mut block = if address == 0 { None } else { Some(pool.blocks.remove(&address)?) };
    // Reserve growth while the allocator runs outside the pool lock. A
    // failed realloc leaves both the old pointer and its charge intact.
    if custom {
        let reserved = request.max(before);
        pool.bytes += reserved - before;
        drop(pool);
        let success = if let Some(heap) = heap {
            block = heap.allocate(bytes).map(|(address, bytes)| OwnedBlock::Custom { heap, address, bytes });
            block.is_some()
        } else {
            block.as_mut()?.resize(bytes).is_some()
        };
        pool = OWNED.lock().ok()?;
        pool.bytes -= reserved - before;
        if !success {
            if let Some(old) = block { pool.blocks.insert(address, old); }
            return None;
        }
    } else {
        let data = block.get_or_insert_with(|| OwnedBlock::Native(Vec::new()));
        if data.resize(words * 8).is_none() {
            if address != 0 { pool.blocks.insert(address, block?); }
            return None;
        }
    }
    let mut data = block?;
    if let Some(src) = initial {
        // Fresh binary packets use the full extent. Strings reserve a trailing NUL.
        assert_eq!(address, 0);
        assert!(src.len() <= bytes);
        unsafe {
            std::ptr::copy_nonoverlapping(src.as_ptr(), data.as_mut_ptr().cast::<u8>(), src.len());
        }
    }
    let key = data.as_mut_ptr() as usize;
    pool.bytes = pool.bytes - before + data.len() * 8;
    pool.blocks.insert(key, data);
    pool.record_peak(bytes);
    Some(key as i64)
}

// Private capacity shares the owned allocation budget, but remains
// unreachable by address until the producer publishes a completed value.
fn reserve_private(key: i64, n: i64, retire: i64, classed: bool) -> Option<bool> {
    resize_private(key, n, retire, classed, false, false)
}

fn resize_private(key: i64, n: i64, retire: i64, classed: bool, preserve: bool, retain_half: bool) -> Option<bool> {
    let bytes = usize::try_from(n).ok()?;
    let (request, words) = allocation_shape(bytes, classed)?;
    if (key == 0 && words > 0) || (retire != 0 && retire == key) {
        return None;
    }
    let mut pool = OWNED.lock().ok()?;
    let before = pool.private.get(&key).map_or(0, |v| v.len() * 8);
    let remaining = pool.bytes.checked_sub(before)?;
    let admission = remaining.checked_add(request)?;
    remaining.checked_add(words.checked_mul(8)?)?;
    if retain_half && retain_extent(before, request, words) {
        pool.retire(retire);
        if request != before { pool.record_peak(bytes); }
        return Some(true);
    }
    let mut data = pool.private.remove(&key).unwrap_or_default();
    pool.bytes -= before;
    pool.retire(retire);
    if words > data.len()
        && (admission.checked_add(pool.retained).is_none_or(|n| n as u64 > pool.bound)
            || data.try_reserve_exact(words - data.len()).is_err())
    {
        // Legacy reservations are destructive. Resize can instead roll
        // back both the private extent and the producer's state.
        if preserve && before != 0 {
            pool.private.insert(key, data);
            pool.bytes += before;
        }
        return Some(false);
    }
    if words != 0 {
        data.resize(words, 0);
        pool.private.insert(key, data);
        pool.bytes += words * 8;
        pool.record_peak(bytes);
    }
    Some(true)
}

fn take_private(key: i64, payload: &Value, retire: i64) -> Option<i64> {
    if retire != 0 && retire == key { return None; }
    let mut pool = OWNED.lock().ok()?;
    let src: &[u8] = match payload {
        Value::Null => {
            pool.retire(key);
            pool.retire(retire);
            return Some(0);
        }
        Value::Bytes(b) => b,
        Value::Str(s) => s.as_bytes(),
        _ => return None,
    };
    if src.len() >= pool.private.get(&key)?.len() * 8 { return None; }
    let mut data = pool.private.remove(&key)?;
    // Capacity has already been charged. Never resize during handoff.
    let ptr = data.as_mut_ptr().cast::<u8>();
    unsafe {
        std::ptr::copy_nonoverlapping(src.as_ptr(), ptr, src.len());
        ptr.add(src.len()).write(0);
    }
    pool.retire(retire);
    pool.blocks.insert(ptr as usize, OwnedBlock::Native(data));
    Some(ptr as usize as i64)
}

// Hide consumed addresses immediately, but keep each block charged as a
// workspace until it is discarded or transferred back to the caller.
#[derive(Default)]
struct TakenBlocks(std::collections::BTreeMap<usize, OwnedBlock>);

impl TakenBlocks {
    fn take(&mut self, slot: usize, address: usize) -> Option<&[u64]> {
        let mut pool = OWNED.lock().ok()?;
        let block = pool.blocks.remove(&address)?;
        pool.workspaces += 1;
        self.0.insert(slot, block);
        self.0.get(&slot).map(|block| &**block)
    }

    fn discard(&mut self) {
        if self.0.is_empty() { return; }
        if let Ok(mut pool) = OWNED.lock() {
            for block in self.0.values() {
                pool.bytes -= block.len() * 8;
                pool.workspaces -= 1;
            }
            drop(pool);
            self.0.clear();
        }
    }

    fn reuse(&mut self, fields: &[Value]) -> Option<i64> {
        let [Value::Str(text), Value::Int(index)] = fields else { return None };
        let mut block = self.0.remove(&usize::try_from(*index).ok()?)?;
        self.discard();
        let mut pool = OWNED.lock().ok()?;
        pool.bytes -= block.len() * 8;
        pool.workspaces -= 1;
        let size = text.len().checked_add(1)?;
        let (_, words) = allocation_shape(size, false)?;
        let after = pool.bytes.checked_add(words.max(block.len()).checked_mul(8)?)?;
        let growth = words > block.len();
        if growth {
            if u64::try_from(after.checked_add(pool.retained)?).ok()? > pool.bound { return None; }
            if matches!(block, OwnedBlock::Custom { .. }) {
                pool.bytes = after;
                drop(pool);
                let result = block.resize(size);
                pool = OWNED.lock().ok()?;
                pool.bytes -= words * 8;
                result?;
            } else {
                block.resize(words * 8)?;
            }
        }
        let ptr = block.as_mut_ptr().cast::<u8>();
        unsafe {
            std::ptr::copy_nonoverlapping(text.as_bytes().as_ptr(), ptr, text.len());
            ptr.add(text.len()).write(0);
        }
        pool.bytes += block.len() * 8;
        pool.blocks.insert(ptr as usize, block);
        if growth { pool.record_peak(size); }
        Some(ptr as usize as i64)
    }
}

impl Drop for TakenBlocks {
    fn drop(&mut self) { self.discard(); }
}

// Only native code holds the destinations. Validate the complete suffix
// before changing state, allocating a result, or writing any caller memory.
#[derive(Default)]
struct OrderedOutputs {
    pointers: Vec<*mut i32>,
    staged: Vec<Option<i32>>,
    taken: TakenBlocks,
}

impl OrderedOutputs {
    // Repeated destinations are intentional. The last non-skipped value wins.
    unsafe fn publish(self) {
        for (ptr, value) in self.pointers.into_iter().zip(self.staged) {
            if let Some(n) = value { unsafe { ptr.write_unaligned(n); } }
        }
    }

    fn stage(&mut self, result: &mut Arc<Vec<Value>>) -> Option<()> {
        if self.pointers.is_empty() { return Some(()); }
        let Value::Array(fields) = Arc::make_mut(result).pop()? else { return None };
        if fields.len() != self.pointers.len() { return None; }
        for (pointer, field) in self.pointers.iter().zip(fields.iter()) {
            self.staged.push(match field {
                Value::Null => None,
                Value::Int(n) if !pointer.is_null() => Some(i32::try_from(*n).ok()?),
                _ => return None,
            });
        }
        Some(())
    }
}

fn invoke_once(
    name: &str,
    args: Vec<Value>,
    outputs: usize,
    kind: &str,
    pair: Option<&mut Option<(Value, Value, Value)>>,
) -> Option<(i64, Vec<i64>)> {
    invoke_ordered(name, args, outputs, kind, pair, &mut OrderedOutputs::default())
}

fn invoke_ordered(
    name: &str,
    mut args: Vec<Value>,
    outputs: usize,
    kind: &str,
    pair: Option<&mut Option<(Value, Value, Value)>>,
    ordered: &mut OrderedOutputs,
) -> Option<(i64, Vec<i64>)> {
    let mut retired = None;
    let call = |host: &mut Instance| {
        let function = host.globals.lock().ok()?.get(name)?;
        // Snapshot room under the same host serialization as the setter.
        // Never hold the pool lock while executing the caller's policy.
        let heap_arg = if kind=="heap_control" {
            match args.last() {
                Some(Value::Array(items)) => match items.as_slice() {
                    [Value::Int(p)] => Some(*p), _ => None,
                }, _ => None,
            }
        } else {None};
        let kind = if let Some(inner) = kind.strip_prefix("copy_room:") {
            let Value::Bool(copy) = args.pop()? else { return None };
            if copy && matches!(args.get(2), Some(Value::Bytes(_))) {
                let room = {
                    let pool = OWNED.lock().ok()?;
                    pool.bound.saturating_sub(pool.bytes.checked_add(pool.retained)? as u64)
                };
                let value = std::mem::replace(&mut args[2], Value::Null);
                args[2] = Value::Array(vec![value, Value::Int(room.min(i64::MAX as u64) as i64)].into());
            }
            inner
        } else { kind };
        args.insert(0, host.state.clone());
        let Value::Array(mut result) =
            host.vm.call_bytecode_function_from_interpreter(function, args).ok()?
        else {
            return None;
        };
        let kind = if kind=="heap_control" {
            if let [_,Value::Int(0),Value::Str(action),Value::Int(p)] = result.as_slice() {
                if Some(*p)!=heap_arg {return None}
                unsafe {control_heap(action.as_str(),*p as usize)?};
                Arc::make_mut(&mut result).truncate(2);
            }
            "i32"
        } else {kind};
        let kind = if let Some(inner) = kind.strip_prefix("measure:") {
            for (index, field) in Arc::make_mut(&mut result).iter_mut().enumerate().skip(1) {
                let Value::Array(marker) = field else { continue };
                let (tag, roots, mask) = match marker.as_slice() {
                    [Value::Str(tag), Value::Array(roots)] => (tag, roots, i64::MAX),
                    [Value::Str(tag), Value::Array(roots), Value::Int(mask)] if *mask >= 0 => (tag, roots, *mask),
                    _ => return None,
                };
                if tag.as_str() != "retained_bytes" { return None; }
                let count = retained_payload(roots)? & mask;
                if index == 1 && inner == "i32" { i32::try_from(count).ok()?; }
                *field = Value::Int(count);
            }
            inner
        } else { kind };
        ordered.stage(&mut result)?;
        if kind != "owned" || !matches!(result.as_slice(), [_, Value::Array(_)]) {
            ordered.taken.discard();
        }
        let returning = kind.strip_prefix("release_slot:");
        let kind = returning.unwrap_or(kind);
        let mut release = None;
        let normal = if kind == "i32" { 2 } else { 4 };
        if returning.is_some() && result.len() == normal + 1 {
            let Value::Int(owner) = Arc::make_mut(&mut result).pop()? else { return None };
            release = Some(owner);
        }
        if let Some(slot) = pair {
            if let [state, Value::Array(event)] = result.as_slice() {
                if event.len() != 3 {
                    return None;
                }
                if !ordered.pointers.is_empty()
                    && !matches!(event.as_slice(), [_, Value::Int(_), Value::Array(_)])
                {
                    return None;
                }
                *slot = Some((event[0].clone(), event[1].clone(), event[2].clone()));
                host.state = state.clone();
                return Some((0, Vec::new()));
            }
        }
        if let Some(spec) = kind.strip_prefix("pool_bound:") {
            let (width, key) = match spec.split_once(':') {
                Some((width, slot)) => (width, slot.parse::<i64>().ok()?),
                None => (spec, 0),
            };
            let [state, Value::Int(code), Value::Int(limit)] = result.as_slice() else {
                return None;
            };
            if width == "i32" {
                i32::try_from(*code).ok()?;
            }
            if *limit != -1 {
                let bound = u64::try_from(*limit).ok()?;
                let mut pool = OWNED.lock().ok()?;
                if key != 0 { pool.retire(key); }
                pool.bound = bound;
            }
            host.state = state.clone();
            return Some((*code, Vec::new()));
        }
        if matches!(kind, "private_resize" | "private_class" | "private_keep") {
            let [state, Value::Int(code), Value::Int(key), Value::Int(n),
                 failure, Value::Int(error)] = result.as_slice()
            else { return None; };
            i32::try_from(*code).ok()?;
            i32::try_from(*error).ok()?;
            let ok = resize_private(*key, *n, 0, kind != "private_resize", true, kind == "private_keep")?;
            host.state = if ok { state } else { failure }.clone();
            return Some((if ok { *code } else { *error }, Vec::new()));
        }
        if matches!(kind, "pool_reserve" | "class_reserve") {
            let [state, Value::Int(code), Value::Int(key), Value::Int(n),
                 failure, Value::Int(error), Value::Int(retire)] = result.as_slice()
            else { return None; };
            let ok = reserve_private(*key, *n, *retire, kind == "class_reserve")?;
            if !ok { ordered.staged.clear(); }
            host.state = if ok { state } else { failure }.clone();
            return Some((if ok { *code } else { *error }, Vec::new()));
        }
        if kind == "pool_take" {
            let [state, value, Value::Int(key), Value::Int(retire)] = result.as_slice()
            else { return None; };
            let ptr = take_private(*key, value, *retire)?;
            host.state = state.clone();
            return Some((ptr, Vec::new()));
        }
        if kind == "owned_length" {
            let [state, payload, Value::Int(length)] = result.as_slice() else {
                return None;
            };
            if outputs != 1 {
                return None;
            }
            let ptr = match payload {
                Value::Array(v) => region_pointer(v.as_slice(), *length)?,
                Value::Null => 0,
                Value::Bytes(src) if usize::try_from(*length).ok()? == src.len() => {
                    owned_resize(0, *length, Some(src))?
                }
                _ => return None,
            };
            host.state = state.clone();
            return Some((ptr, vec![*length]));
        }
        if matches!(kind, "owned" | "write" | "resize" | "class_resize" | "retain_resize") {
            if outputs != 0 {
                return None;
            }
            let ptr = match (kind, result.as_slice()) {
                ("owned", [_, Value::Array(fields)]) => ordered.taken.reuse(fields)?,
                ("owned" | "write", [_, Value::Null]) => 0,
                ("owned" | "write", [_, value]) => {
                    let src: &[u8] = match value {
                        Value::Bytes(b) => b,
                        Value::Str(s) => s.as_bytes(),
                        _ => return None,
                    };
                    owned_resize(0, i64::try_from(src.len()).ok()?.checked_add(1)?, Some(src))?
                }
                ("resize" | "class_resize" | "retain_resize", [_, Value::Int(address), Value::Int(length)]) => {
                    resize_block(*address as usize, *length, None, kind != "resize", kind == "retain_resize")?
                }
                _ => return None,
            };
            host.state = result[0].clone();
            return Some((ptr, Vec::new()));
        }
        if matches!(kind, "workspace" | "class_workspace") {
            if outputs != 0 { return None; }
            let [state, Value::Int(owner), Value::Int(length), tail @ ..] = result.as_slice() else {
                return None;
            };
            let (metered, failure) = match (kind, tail) {
                ("workspace", []) => (false, state),
                ("class_workspace", [Value::Bool(metered), error]) => (*metered, error),
                _ => return None,
            };
            let ptr = workspace(*owner, *length, metered);
            host.state = if ptr == 0 && *length > 0 { failure } else { state }.clone();
            return Some((ptr, Vec::new()));
        }
        if matches!(kind,"buffer" | "retained" | "loan_buffer") {
            if result.len() != 4 || outputs != 0 {
                return None;
            }
            let ptr = match (&result[1],kind) {
                (Value::Array(view),"loan_buffer") => with_loan(view, |lease, _| lease.data as i64)?,
                _ => pin_buffer(&result,kind=="retained")?,
            };
            host.state = result[0].clone();
            retired = release.and_then(detach_callback);
            return Some((ptr, Vec::new()));
        }
        if kind == "retire_input" {
            let (state, status, flags) = match result.as_slice() {
                [state, Value::Int(status)] => (state, i32::try_from(*status).ok()?, Vec::new()),
                [state, Value::Int(0), Value::Bool(true)] => (state, 0, vec![1]),
                _ => return None,
            };
            host.state = state.clone();
            return Some((i64::from(status), flags));
        }
        if result.len() != outputs + 2 {
            return None;
        }
        let code = match result[1] {
            Value::Int(n) if kind != "f64" => n,
            Value::Float(n) if kind == "f64" => n.to_bits() as i64,
            _ => return None,
        };
        if kind == "i32" && !ordered.pointers.is_empty() {
            i32::try_from(code).ok()?;
        }
        if let Some(layout) = kind.strip_prefix("outputs:") {
            i32::try_from(code).ok()?;
            let values = typed_outputs(layout, &result[2..], || {
                host.state = result[0].clone();
            })?;
            return Some((code, values));
        }
        let values = result[2..]
            .iter()
            .map(|v| match v {
                Value::Int(n) => Some(*n),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()?;
        host.state = result[0].clone();
        retired = release.and_then(detach_callback);
        Some((code, values))
    };
    let output = INSTANCE.with(|cell| {
        let mut slot = cell.try_borrow_mut().ok()?;
        if slot.is_none() { *slot = Instance::new(); }
        let host = slot.as_mut()?;
        let result = call(host);
        if result.is_some() {
            if let Some(selector) = payload_selector(name) {
                // Telemetry must not change a committed result or its outputs.
                let _ = observe_payload(host, selector);
            }
        }
        result
    });
    // Publish the independent output and unlock both stores before reentry.
    drop(retired);
    output
}

fn detach_callback(owner: i64) -> Option<Lease> {
    LEASES.with(|cell| {
        let mut leases = cell.borrow_mut();
        let current = leases.get(&(owner, 0))?;
        if current.loan.is_some() || !current.needs_release() { return None; }
        leases.remove(&(owner, 0))
    })
}

// Stable allocations and foreign releases are local to this library/thread.
// Never hold a RefCell borrow while invoking a foreign release callback.
type Key = (i64, i64);
struct Lease {
    snapshot: Option<OwnedBlock>,
    loan: Option<(i64, usize)>,
    data: usize,
    release: usize,
    copy_tag: Option<isize>,
}
// A non-owning slot is opt-in. Keep addresses exclusively in the host.
// The foreign producer promises an immutable range until slot retirement.
static LOANS_LIVE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static LOAN_SERIAL: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(1);

unsafe fn loan_input(
    lease: &mut Lease,
    selector: &str,
    name: &str,
    owner: i64,
    count: i64,
    bound: i32,
    unit: usize,
    prefix: bool,
    managed: bool,
    option: i64,
) -> Option<Option<Value>> {
    if (lease.release != 0 && !(managed && lease.needs_release()))
        || lease.data == 0
        || owner == 0
        || count > i64::from(bound)
        || (count < 0 && unit == 0)
    {
        return Some(None);
    }
    let accept = INSTANCE.with(|cell| {
        let mut slot = cell.try_borrow_mut().ok()?;
        if slot.is_none() {
            *slot = Instance::new();
        }
        let host = slot.as_mut()?;
        let fun = host.globals.lock().ok()?.get(selector)?;
        let mut args = vec![
            host.state.clone(),
            Value::Int(owner),
            Value::Str(name.to_owned().into()),
            Value::Int(count),
            Value::Int(option),
        ];
        if prefix {
            // A negative two-byte scan guarantees one readable unit,
            // including the terminator of an empty sequence.
            let bytes = if count >= 2 || (count < 0 && unit == 2) {
                unsafe { std::slice::from_raw_parts(lease.data as *const u8, 2) }.to_vec()
            } else { Vec::new() };
            args.push(Value::Bytes(Arc::new(bytes)));
            if managed { args.push(Value::Bool(lease.needs_release())); }
        }
        let Value::Bool(enabled) = host
            .vm
            .call_bytecode_function_from_interpreter(fun, args)
            .ok()?
        else {
            return None;
        };
        Some(enabled)
    })?;
    if !accept {
        return Some(None);
    }
    let len = if count < 0 && unit == 2 {
        unsafe { measure_pairs(lease.data as *const u8)? }
    } else if count < 0 {
        unsafe { std::ffi::CStr::from_ptr(lease.data as *const i8) }
            .to_bytes()
            .len()
    } else {
        usize::try_from(count).ok()?
    };
    let serial = LOAN_SERIAL
        .fetch_update(
            std::sync::atomic::Ordering::Relaxed,
            std::sync::atomic::Ordering::Relaxed,
            |n| n.checked_add(1),
        )
        .ok()?;
    LOANS_LIVE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    lease.loan = Some((serial, len));
    let marker = Value::Array(
        vec![
            Value::Int(owner),
            Value::Int(serial),
            Value::Int(i64::try_from(len).ok()?),
        ]
        .into(),
    );
    let mut view = vec![marker, Value::Bool(count < 0)];
    if managed { view.push(Value::Bool(lease.needs_release())); }
    Some(Some(Value::Array(view.into())))
}

fn with_loan<T>(tag: &[Value], read: impl FnOnce(&Lease, usize) -> T) -> Option<T> {
    let [Value::Int(owner), Value::Int(serial), Value::Int(n)] = tag else {
        return None;
    };
    LEASES.with(|cell| {
        let leases = cell.borrow();
        let lease = leases.get(&(*owner, 0))?;
        let len = usize::try_from(*n).ok()?;
        if lease.loan != Some((*serial, len)) {
            return None;
        }
        Some(read(lease, len))
    })
}

fn resolve_loan(selector: &str, name: &str, args: &[Value]) -> Option<()> {
    if LOANS_LIVE.load(std::sync::atomic::Ordering::Relaxed) == 0 {
        return Some(());
    }
    INSTANCE.with(|cell| {
        let mut slot = cell.try_borrow_mut().ok()?;
        let host = slot.as_mut()?;
        let fun = host.globals.lock().ok()?.get(selector)?;
        let argv = vec![
            host.state.clone(),
            Value::Str(name.to_owned().into()),
            Value::Array(args.to_vec().into()),
        ];
        let request = host
            .vm
            .call_bytecode_function_from_interpreter(fun, argv)
            .ok()?;
        if matches!(request, Value::Null) {
            return Some(());
        }
        let Value::Array(packet) = &request else {
            return None;
        };
        let Value::Array(view) = packet.as_slice().first()? else {
            return None;
        };
        let copy = with_loan(view, |lease, n| {
            // The locked, matched live slot is the only address source.
            let bytes = unsafe { std::slice::from_raw_parts(lease.data as *const u8, n) };
            Value::Bytes(Arc::new(bytes.to_vec()))
        })?;
        let resume = host
            .globals
            .lock()
            .ok()?
            .get(&format!("{selector}_resume"))?;
        let argv = vec![host.state.clone(), request.clone(), copy];
        let Value::Array(answer) = host
            .vm
            .call_bytecode_function_from_interpreter(resume, argv)
            .ok()?
        else {
            return None;
        };
        let [state] = answer.as_slice() else {
            return None;
        };
        // Retire only a callback-backed view after the verified resume.
        // Its slot still owns the callback until release_slot or cleanup.
        // Static views keep their original lifetime.
        let [Value::Int(owner), Value::Int(serial), Value::Int(n)] = view.as_slice() else {
            return None;
        };
        LEASES.with(|cell| {
            let mut slots = cell.borrow_mut();
            let current = slots.get_mut(&(*owner, 0))?;
            if current.loan != Some((*serial, usize::try_from(*n).ok()?)) { return None; }
            if current.needs_release() {
                current.loan = None;
                LOANS_LIVE.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
            }
            Some(())
        })?;
        host.state = state.clone();
        Some(())
    })
}

impl Lease {
    fn needs_release(&self) -> bool {
        self.release != 0 && match self.copy_tag {
            Some(tag) => self.data != 0 && self.release as isize != tag,
            None => true, // A foreign resource may intentionally use a null token.
        }
    }
}
impl Drop for Lease {
    fn drop(&mut self) {
        if self.loan.is_some() {
            LOANS_LIVE.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
        }
        if self.needs_release() {
            // SAFETY: caller promises a valid void(void*) or declared sentinel.
            let release: unsafe extern "C" fn(*mut u8) =
                unsafe { std::mem::transmute(self.release) };
            unsafe { release(self.data as *mut u8) };
        }
    }
}
impl Lease {
    unsafe fn copy(&self, n: i32, terminated: bool) -> Option<Value> {
        if self.data == 0 {
            return Some(Value::Null);
        }
        let data = if n < 0 && terminated {
            unsafe { std::ffi::CStr::from_ptr(self.data as *const i8).to_bytes() }
        } else {
            unsafe { std::slice::from_raw_parts(self.data as *const u8, usize::try_from(n).ok()?) }
        };
        Some(Value::Bytes(Arc::new(data.to_vec())))
    }
}
export_state! {
    static LEASES:RefCell<std::collections::BTreeMap<Key,Lease>> = const {RefCell::new(std::collections::BTreeMap::new())};
    static BUFFERS:RefCell<std::collections::BTreeMap<(i64,i64,bool),Box<[u8]>>> = const {RefCell::new(std::collections::BTreeMap::new())};
}
fn replace_lease(key: Key, next: Option<Lease>) {
    let old = LEASES.with(|cell| {
        let mut map = cell.borrow_mut();
        if let Some(item) = next {
            if item.needs_release() || item.loan.is_some() || item.snapshot.is_some() {
                return map.insert(key, item);
            }
        }
        map.remove(&key)
    });
    drop(old);
}
fn clear_leases(owner: i64) {
    let old = LEASES.with(|cell| {
        let mut map = cell.borrow_mut();
        let keys: Vec<_> =
            map.range((owner, i64::MIN)..=(owner, i64::MAX)).map(|(k, _)| *k).collect();
        keys.into_iter().filter_map(|k| map.remove(&k)).collect::<Vec<_>>()
    });
    drop(old);
}
// Publish the entire move before a displaced lease can call back into
// this library. An owner taking its own slots consumes them.
fn take_leases(source: i64, destination: i64) {
    let retired = LEASES.with(|cell| {
        let mut map = cell.borrow_mut();
        let keys: Vec<_> = map.range((destination, i64::MIN)..=(destination, i64::MAX))
            .map(|(key, _)| *key).collect();
        let old: Vec<_> = keys.into_iter().filter_map(|key| map.remove(&key)).collect();
        if source != destination {
            let slots: Vec<_> = map.range((source, i64::MIN)..=(source, i64::MAX))
                .map(|(key, _)| key.1).collect();
            for slot in slots {
                if let Some(lease) = map.remove(&(source, slot)) {
                    map.insert((destination, slot), lease);
                }
            }
        }
        old
    });
    for lease in retired { drop(lease); }
}
// Recover slot identity without reading memory through a caller pointer.
fn retained_key(pointer: *const u8) -> Value {
    BUFFERS.with(|cell| {
        for (&(owner, index, retained), data) in cell.borrow().iter() {
            if retained && data.as_ptr() == pointer {
                return Value::Array(vec![Value::Int(owner), Value::Int(index)].into());
            }
        }
        Value::Null
    })
}

fn clear_buffers(owner: i64, all: bool) {
    BUFFERS.with(|cell| cell.borrow_mut().retain(|k, _| k.0 != owner || (!all && k.2)));
}
// Foreign callers may edit the live bytes of the designated slot. Keep
// the pin in place until the bridge has copied all other call arguments.
fn edited_bytes(owner: i64) -> Value {
    BUFFERS.with(|cell| {
        let buffers = cell.borrow();
        match buffers.get(&(owner, 0, false)) {
            Some(bytes) if !bytes.is_empty() => {
                Value::Bytes(bytes[..bytes.len() - 1].to_vec().into())
            }
            _ => Value::Null,
        }
    })
}
// Check the entire tuple before replacing any previously returned address.
fn string_cell(item: &Value) -> Option<Option<&[u8]>> {
    match item {
        Value::Null => Some(None),
        Value::Str(s) => Some(Some(s.as_bytes())),
        Value::Bytes(b) => Some(Some(b.as_slice())),
        _ => None,
    }
}

// One allocation holds an aligned, NULL-terminated pointer array followed
// by the writable string payloads. Null cells occupy only a pointer slot.
fn owned_strings(items: &[Value], discard: bool) -> Option<i64> {
    let head = items.len().checked_add(1)?.checked_mul(std::mem::size_of::<usize>())?;
    let mut size = head;
    for item in items {
        if let Some(bytes) = string_cell(item)? {
            size = size.checked_add(bytes.len())?.checked_add(1)?;
        }
    }
    if discard { return Some(0); }
    let address = owned_resize(0, i64::try_from(size).ok()?, None)?;
    let base = address as usize as *mut u8;
    let mut offset = head;
    for (i, item) in items.iter().enumerate() {
        if let Some(bytes) = string_cell(item)? {
            // SAFETY: the newly allocated zeroed block is private until
            // return. The checked first pass reserves all pointer slots,
            // each payload and terminator. No foreign memory is read.
            unsafe {
                let cell = base.add(offset);
                base.cast::<*mut u8>().add(i).write_unaligned(cell);
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), cell, bytes.len());
            }
            offset += bytes.len() + 1;
        }
    }
    Some(address)
}

fn typed_outputs(layout: &str, fields: &[Value], commit: impl FnOnce()) -> Option<Vec<i64>> {
    // A packet reports a signed byte count, plus a separately owned
    // binary allocation. Validate both fields even for discarded outputs.
    if matches!(layout, "ir" | "iz" | "ro" | "zo") {
        let (n, data) = match (layout, fields) {
            ("ir" | "iz", [Value::Int(n), data]) => (n, data),
            ("ro" | "zo", [data, Value::Int(n)]) => (n, data),
            _ => return None,
        };
        let count = usize::try_from(i32::try_from(*n).ok()?).ok()?;
        let payload: &[u8] = match data {
            Value::Null if count == 0 => &[],
            Value::Bytes(bytes) if bytes.len() == count => bytes,
            _ => return None,
        };
        let ptr = if matches!(layout, "ir" | "ro") && count != 0 {
            owned_resize(0, *n, Some(payload))?
        } else { 0 };
        commit();
        return Some(match layout {
            "ro" => vec![ptr, *n],
            "zo" => vec![0, i64::MIN],
            _ => vec![*n, ptr],
        });
    }
    if layout.len() != fields.len() {
        return None;
    }
    let mut keys = std::collections::BTreeSet::new();
    let mut values = Vec::with_capacity(fields.len());
    let mut vector = None;
    let mut string_present = false;
    let mut owned = None;
    for (tag, field) in layout.bytes().zip(fields) {
        let value = match (tag, field) {
            (b'a' | b'x', Value::Null | Value::Int(0)) => 0,
            (b'x', Value::Str(_)) => { string_present = true; 0 }
            (b'a', Value::Str(text)) => {
                string_present = true;
                owned = Some((values.len(), text.as_bytes()));
                0
            }
            (b'v' | b'y', Value::Null) => 0,
            (b'v' | b'y', Value::Array(items)) => {
                for item in items.iter() { string_cell(item)?; }
                vector = Some((values.len(), items.as_slice(), tag == b'y'));
                0
            }
            (b'd', Value::Float(n)) => n.to_bits() as i64,
            (b'f', Value::Int(n)) if matches!(*n, 0 | 1) => *n,
            (b'n', Value::Null) => -1,
            (b'n', Value::Int(n)) if *n >= 0 => *n,
            (b'o', Value::Null) => i64::MIN,
            (b'i' | b'o', Value::Int(n)) => i64::from(i32::try_from(*n).ok()?),
            (b't', Value::Null) => -1,
            (b'p' | b'q' | b't', Value::Int(n)) => *n,
            (b'b', Value::Array(item)) => {
                let [Value::Null | Value::Str(_) | Value::Bytes(_), Value::Int(owner), Value::Int(slot)] =
                    item.as_slice() else { return None };
                if !keys.insert((*owner, *slot)) {
                    return None;
                }
                0
            }
            _ => return None,
        };
        values.push(value);
    }
    // A valid completed operation may have invoked external callbacks.
    // Retain its state even if the output allocation subsequently fails.
    if vector.is_some() && string_present { return None; }
    commit();
    if let Some((index, items, discard)) = vector {
        values[index] = owned_strings(items, discard)?;
    }
    if let Some((index, bytes)) = owned {
        let size = i64::try_from(bytes.len()).ok()?.checked_add(1)?;
        values[index] = owned_resize(0, size, Some(bytes))?;
    }
    for ((value, field), tag) in values.iter_mut().zip(fields).zip(layout.bytes()) {
        if tag != b'b' { continue; }
        if let Value::Array(item) = field {
            *value = pin_data(&item[0], &item[1], &item[2], true)?;
        }
    }
    Some(values)
}
fn pin_buffer(result: &[Value], retained: bool) -> Option<i64> {
    pin_data(&result[1], &result[2], &result[3], retained)
}
fn pin_data(value: &Value, owner: &Value, index: &Value, retained: bool) -> Option<i64> {
    let (Value::Int(owner), Value::Int(index)) = (owner, index) else { return None };
    let data: &[u8] = match value {
        Value::Null => return Some(0),
        Value::Bytes(bytes) => bytes,
        Value::Str(s) => s.as_bytes(),
        _ => return None,
    };
    BUFFERS.with(|cell| {
        let mut buffers = cell.borrow_mut();
        let entry = buffers.entry((*owner, *index, retained)).or_default();
        if entry.len() != data.len() + 1 || &entry[..data.len()] != data {
            let mut bytes = data.to_vec();
            bytes.push(0);
            *entry = bytes.into_boxed_slice();
        }
        Some(entry.as_mut_ptr() as usize as i64)
    })
}

type PairCallback =
    unsafe extern "C" fn(*mut std::ffi::c_void, i32, *mut *mut i8, *mut *mut i8) -> i32;

fn vector_data(value: &Value) -> Option<Vec<Option<Vec<u8>>>> {
    let Value::Array(items) = value else { return None };
    items
        .iter()
        .map(|v| {
            let mut bytes = match v {
                Value::Null => return Some(None),
                Value::Bytes(b) => b.to_vec(),
                Value::Str(s) => s.as_bytes().to_vec(),
                _ => return None,
            };
            bytes.push(0);
            Some(Some(bytes))
        })
        .collect()
}
fn vector_ptrs(data: &mut [Option<Vec<u8>>]) -> Vec<*mut i8> {
    data.iter_mut()
        .map(|s| s.as_mut().map_or(std::ptr::null_mut(), |v| v.as_mut_ptr().cast()))
        .collect()
}

// The VM yields before the foreign call. Keep continuation data on this
// invocation's stack so nested callers can safely use the updated state.
fn invoke_vectors(
    name: &str,
    args: Vec<Value>,
    outputs: usize,
    kind: &str,
    callback: Option<PairCallback>,
    context: *mut std::ffi::c_void,
) -> Option<(i64, Vec<i64>)> {
    let mut resume = Value::Null;
    let mut status = Value::Int(0);
    loop {
        let mut inputs = args.clone();
        inputs.push(Value::Bool(callback.is_some()));
        inputs.push(resume);
        inputs.push(status);
        let mut pair = None;
        let result = invoke_once(name, inputs, outputs, kind, Some(&mut pair))?;
        let Some((left, right, next)) = pair else { return Some(result) };
        if let (Value::Int(ctx), Value::Array(payload)) = (&right, &next) {
            let [Value::Array(handles), cursor] = payload.as_slice() else { return None };
            status = visitor_answer(&left, *ctx, handles.as_slice())?.unwrap_or(Value::Int(0));
            resume = cursor.clone();
            continue;
        }
        let mut b = vector_data(&right)?;
        let width = i32::try_from(b.len()).ok()?;
        // An absent vector differs from a present vector of null entries.
        // Keep the owned copies and pointer tables alive across reentry.
        let mut a;
        let mut ap;
        let values = if matches!(left, Value::Null) {
            std::ptr::null_mut()
        } else {
            a = vector_data(&left)?;
            if a.len() != b.len() {
                return None;
            }
            ap = vector_ptrs(&mut a);
            ap.as_mut_ptr()
        };
        let mut bp = vector_ptrs(&mut b);
        status = Value::Int(unsafe { callback?(context, width, values, bp.as_mut_ptr()) } as i64);
        resume = next;
    }
}

type PairBytes = unsafe extern "C" fn(
    *mut std::ffi::c_void,
    i32,
    *const std::ffi::c_void,
    i32,
    *const std::ffi::c_void,
) -> i32;
type Finalizer = unsafe extern "C" fn(*mut std::ffi::c_void);
export_state! {
    static WORKSPACES: RefCell<std::collections::BTreeMap<i64,(Vec<u128>,usize)>> = const {RefCell::new(std::collections::BTreeMap::new())};
}
fn workspace(owner: i64, bytes: i64, metered: bool) -> i64 {
    if owner == 0 {
        return 0;
    }
    WORKSPACES.with(|store| {
        let mut blocks = store.borrow_mut();
        if let Some((block, _)) = blocks.get_mut(&owner) {
            return block.as_mut_ptr() as usize as i64;
        }
        if !(1..=8388608).contains(&bytes) {
            return 0;
        }
        let Some((request, extent)) = allocation_shape(bytes as usize, metered) else { return 0 };
        // Keep the original alignment even where the schedule ends at 8.
        let words = extent.div_ceil(2);
        let charge = if metered { words * 16 } else { 0 };
        let mut guard = if metered {
            let Ok(pool) = OWNED.lock() else { return 0 };
            if pool.bytes.checked_add(request).and_then(|n| n.checked_add(pool.retained)).is_none_or(|n| n as u64 > pool.bound)
                || pool.bytes.checked_add(charge).is_none() { return 0; }
            Some(pool)
        } else { None };
        let mut block = Vec::new();
        if block.try_reserve_exact(words).is_err() {
            return 0;
        }
        block.resize(words, 0u128);
        let pointer = block.as_mut_ptr() as usize as i64;
        blocks.insert(owner, (block, charge));
        if let Some(ref mut pool) = guard {
            pool.bytes += charge;
            pool.workspaces += 1;
            pool.record_peak(bytes as usize);
        }
        pointer
    })
}
type NativeObject = *mut std::ffi::c_void;
type Child = unsafe extern "C" fn(NativeObject, *mut NativeObject) -> i32;
type Number = unsafe extern "C" fn(NativeObject, *mut i64) -> i32;
type OwnerInt = Number;
type OwnerReal = unsafe extern "C" fn(NativeObject, *mut f64) -> i32;
type OwnerStep = unsafe extern "C" fn(NativeObject, i32) -> i32;
type OwnerFill = unsafe extern "C" fn(NativeObject, i32, *mut u8) -> i32;
type Field = unsafe extern "C" fn(NativeObject, NativeObject, i32) -> i32;
type ObjectName = unsafe extern "C" fn(NativeObject, *const i8) -> i32;
type VectorI64 = unsafe extern "C" fn(NativeObject, i32, *mut NativeObject, *mut i64) -> i32;
type VectorI64Message = VectorI64;
#[repr(C)]
struct MessagePrefix {
    reserved: NativeObject,
    tag: i32,
    message: *mut i8,
}
type Batch = unsafe extern "C" fn(NativeObject, i32, *const i8, i32, *mut NativeObject) -> i32;
type Resolver = unsafe extern "C" fn(
    NativeObject, i32, *const i8, *mut Option<Visitor>, *mut NativeObject,
) -> i32;
type Frame = unsafe extern "C" fn(*mut std::ffi::c_void, *mut std::ffi::c_void) -> i32;
type Factory = unsafe extern "C" fn(
    *mut std::ffi::c_void, *mut std::ffi::c_void, i32, *const *const i8,
    *mut *mut std::ffi::c_void, *mut *mut i8,
) -> i32;
type Probe = unsafe extern "C" fn(*mut std::ffi::c_void, *const i8, i32, *mut i32) -> i32;
type Remove = unsafe extern "C" fn(NativeObject, *const i8, i32) -> i32;
type Scoped = unsafe extern "C" fn(*mut std::ffi::c_void, *const i8, *mut std::ffi::c_void, i32, *mut i32) -> i32;
#[repr(C)]
struct ScopedOps {
    version: i32,
    release: Option<Poll>,
}
type Expand = unsafe extern "C" fn(*mut std::ffi::c_void, *const i8, i32, *mut i8) -> i32;
type Poll = unsafe extern "C" fn(*mut std::ffi::c_void) -> i32;
type Progress = unsafe extern "C" fn(*mut std::ffi::c_void, i32) -> i32;
type Initializer = unsafe extern "C" fn(*mut std::ffi::c_void, *mut *mut i8, *const std::ffi::c_void) -> i32;
type ByteSource = unsafe extern "C" fn(NativeObject, NativeObject, *mut i32) -> i32;
type ByteSink = unsafe extern "C" fn(NativeObject, *const std::ffi::c_void, i32) -> i32;
type ObjectPredicate = unsafe extern "C" fn(NativeObject, NativeObject) -> i32;
type NamedPredicate = unsafe extern "C" fn(NativeObject, *const i8) -> i32;
type TaggedObject = unsafe extern "C" fn(NativeObject, i32, NativeObject) -> i32;
type TaggedEvent =
    unsafe extern "C" fn(u32, *mut std::ffi::c_void, *mut std::ffi::c_void, *mut std::ffi::c_void) -> i32;
type TaggedNotice =
    unsafe extern "C" fn(*mut std::ffi::c_void, *mut std::ffi::c_void, i32, *const i8);
type TaggedNotice16 =
    unsafe extern "C" fn(NativeObject, NativeObject, i32, *const std::ffi::c_void);
type MeasuredNotice = unsafe extern "C" fn(NativeObject, *const i8, u64);
type RangeNotice = unsafe extern "C" fn(
    NativeObject, NativeObject, i32, *const i8, *const i8, i64, i64,
);
type PairedNotice = unsafe extern "C" fn(NativeObject, i32, *const i8, *const i8, i64);
type NamedU32x3 = unsafe extern "C" fn(NativeObject, *const i8, u32, u32, u32) -> u32;
type NamedStatus = unsafe extern "C" fn(NativeObject, NativeObject, *const i8, i32) -> i32;
type CodeNotice = unsafe extern "C" fn(NativeObject, i32, *const i8);
type Notice = unsafe extern "C" fn(*mut std::ffi::c_void, *const i8);
type Filter4 = unsafe extern "C" fn(
    *mut std::ffi::c_void,
    i32,
    *const i8,
    *const i8,
    *const i8,
    *const i8,
) -> i32;
#[derive(Clone, Copy)]
enum Registered {
    Visitor(Visitor),
    MeasuredNotice(MeasuredNotice),
    RangeNotice(RangeNotice),
    PairedNotice(PairedNotice),
    NamedU32x3(NamedU32x3),
    NamedStatus(NamedStatus),
    CodeNotice(CodeNotice),
    Notice(Notice),
    Initializer(Initializer, usize),
    ByteSource(ByteSource),
    ByteSink(ByteSink),
    ObjectPredicate(ObjectPredicate),
    NamedPredicate(NamedPredicate),
    TaggedObject(TaggedObject),
    TaggedEvent(TaggedEvent),
    TaggedNotice(TaggedNotice),
    TaggedNotice16(TaggedNotice16),
    PairBytes(PairBytes),
    Child(Child),
    Number(Number),
    Field(Field),
    ObjectName(ObjectName),
    VectorI64(VectorI64),
    VectorI64Message(VectorI64Message),
    Batch(Batch),
    Resolver(Resolver),
    Frame(Frame),
    Factory(Factory),
    Probe(Probe),
    Remove(Remove),
    Scoped(Scoped),
    Expand(Expand),
    OwnerInt(OwnerInt),
    OwnerReal(OwnerReal),
    OwnerStep(OwnerStep),
    OwnerFill(OwnerFill),
    Poll(Poll),
    Progress(Progress),
    Finalizer(Finalizer),
    Destructor(Finalizer),
    Filter4(Filter4),
}
impl Registered {
    fn same(self, other: Self) -> bool {
        match (self, other) {
            (Self::Visitor(a), Self::Visitor(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::Initializer(a, x), Self::Initializer(b, y)) => x == y && std::ptr::fn_addr_eq(a, b),
            (Self::TaggedEvent(a), Self::TaggedEvent(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::TaggedNotice16(a), Self::TaggedNotice16(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::TaggedNotice(a), Self::TaggedNotice(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::MeasuredNotice(a), Self::MeasuredNotice(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::RangeNotice(a), Self::RangeNotice(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::PairedNotice(a), Self::PairedNotice(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::NamedU32x3(a), Self::NamedU32x3(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::NamedStatus(a), Self::NamedStatus(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::CodeNotice(a), Self::CodeNotice(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::Notice(a), Self::Notice(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::PairBytes(a), Self::PairBytes(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::Destructor(a), Self::Destructor(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::Finalizer(a), Self::Finalizer(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::Child(a), Self::Child(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::Number(a), Self::Number(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::Field(a), Self::Field(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::ObjectName(a), Self::ObjectName(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::VectorI64(a), Self::VectorI64(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::VectorI64Message(a), Self::VectorI64Message(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::Batch(a), Self::Batch(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::Resolver(a), Self::Resolver(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::Frame(a), Self::Frame(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::Factory(a), Self::Factory(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::Probe(a), Self::Probe(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::Remove(a), Self::Remove(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::Scoped(a), Self::Scoped(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::Expand(a), Self::Expand(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::OwnerInt(a), Self::OwnerInt(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::OwnerReal(a), Self::OwnerReal(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::OwnerStep(a), Self::OwnerStep(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::OwnerFill(a), Self::OwnerFill(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::Poll(a), Self::Poll(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::Progress(a), Self::Progress(b)) => std::ptr::fn_addr_eq(a, b),
            (Self::Filter4(a), Self::Filter4(b)) => std::ptr::fn_addr_eq(a, b),
            _ => false,
        }
    }
}
type Visitor = unsafe extern "C" fn(*mut std::ffi::c_void, i32, *mut *mut std::ffi::c_void);
export_state! {
    static VISITORS: RefCell<std::collections::BTreeMap<i64,(i64,Registered)>> = const {RefCell::new(std::collections::BTreeMap::new())};
    static NEXT_VISITOR: std::cell::Cell<i64> = const {std::cell::Cell::new(0)};
}
// During a synchronous registration, a caller may need to reclaim a
// rejected payload. Never expose provisional callbacks to other threads
// or overwrite a prior registration on a nested or failed call.
std::thread_local! {
    static CALL_VISITORS: RefCell<Vec<(i64, Registered)>> = const { RefCell::new(Vec::new()) };
}
struct CallVisitor(i64);
impl CallVisitor {
    fn enter(token: i64, callback: Option<Registered>) -> Option<Self> {
        if let Some(cb @ (Registered::Destructor(_) | Registered::ObjectPredicate(_) | Registered::ByteSource(_) | Registered::ByteSink(_) | Registered::NamedPredicate(_) | Registered::TaggedObject(_))) = callback {
            CALL_VISITORS.with(|stack| stack.borrow_mut().push((token, cb)));
        } else if token != 0 {
            return None;
        }
        Some(Self(token))
    }
}
impl Drop for CallVisitor {
    fn drop(&mut self) {
        if self.0 != 0 {
            CALL_VISITORS.with(|stack| {
                let entry = stack.borrow_mut().pop();
                debug_assert_eq!(entry.map(|e| e.0), Some(self.0));
            });
        }
    }
}
fn visitor_token(owner: i64, callback: Option<Registered>) -> Option<i64> {
    let Some(callback) = callback else { return Some(0) };
    if let Some(id) = VISITORS.with(|map| {
        map.borrow()
            .iter()
            .find_map(|(&id, &(key, f))| (key == owner && f.same(callback)).then_some(id))
    }) {
        return Some(id);
    }
    NEXT_VISITOR.with(|counter| {
        let id = counter.get().checked_add(1)?;
        counter.set(id);
        Some(id)
    })
}
// Intern each static initializer once. Applications control the active
// list in Kujo. Lookup-only arguments never publish an unknown callback.
fn initializer_token(entry: Option<Initializer>, table: usize, register: bool) -> Option<i64> {
    let Some(entry) = entry else { return Some(0) };
    let callback = Registered::Initializer(entry, table);
    VISITORS.with(|cell| {
        let mut slots = cell.borrow_mut();
        for (&id, &(_, other)) in slots.iter() {
            if callback.same(other) { return Some(id); }
        }
        if !register { return Some(0); }
        let id = NEXT_VISITOR.with(|counter| {
            let next = counter.get().checked_add(1)?;
            counter.set(next);
            Some(next)
        })?;
        slots.insert(id, (0, callback));
        Some(id)
    })
}

// Copy and consume only messages returned from this module's owned pool.
// No string scan crosses the allocation, even for an invalid result.
fn take_message(pointer: *mut i8) -> Option<Value> {
    if pointer.is_null() { return Some(Value::Null); }
    let block = OWNED.lock().ok()?.remove(&(pointer as usize))?;
    message_text(&block)
}
fn message_text(block: &[u64]) -> Option<Value> {
    let bytes = unsafe { std::slice::from_raw_parts(block.as_ptr().cast::<u8>(), block.len() * 8) };
    let end = bytes.iter().position(|byte| *byte == 0)?;
    Some(Value::Str(String::from_utf8_lossy(&bytes[..end]).into_owned().into()))
}
// The opted-in plugin keeps a writable prefix alive after the call. Read
// only its message field. A foreign address is just a failed pool lookup.
unsafe fn take_object_message(object: *mut MessagePrefix) -> Option<Value> {
    let slot = unsafe { std::ptr::addr_of_mut!((*object).message) };
    let address = unsafe { slot.read() } as usize;
    if address == 0 { return None; }
    let mut pool = OWNED.lock().ok()?;
    // Never transfer the object's own storage, even for a malformed reply.
    let words = pool.blocks.get(&address)?.len();
    if (object as usize).wrapping_sub(address) < words * 8 { return None; }
    let block = pool.remove(&address)?;
    drop(pool);
    unsafe { slot.write(std::ptr::null_mut()) };
    message_text(&block)
}
// Frame addresses are meaningful only on the calling thread during
// dispatch. No native pointer is dereferenced to perform a lookup.
std::thread_local! {
    static ACTIVE_FRAMES: RefCell<Vec<(usize,i64,i64)>> = const { RefCell::new(Vec::new()) };
}
fn frame_key(address: usize) -> Value {
    ACTIVE_FRAMES.with(|stack| {
        stack.borrow().iter().rev().find_map(|&(ptr, owner, key)| {
            (ptr == address).then(|| Value::Array(vec![Value::Int(owner), Value::Int(key)].into()))
        }).unwrap_or(Value::Null)
    })
}
struct ActiveFrame;
impl Drop for ActiveFrame {
    fn drop(&mut self) {
        ACTIVE_FRAMES.with(|stack| { stack.borrow_mut().pop(); });
    }
}
// The plugin owns the address. Only the original VM value and its clones
// can carry the borrow. Recreating the bytes does not recreate identity.
struct FrameBorrow {
    witness: std::sync::Weak<Vec<u8>>,
    owner: i64,
    batch: i64,
    address: usize,
}
export_state! {
    static FRAME_BORROWS: RefCell<std::collections::BTreeMap<usize,FrameBorrow>> =
        const {RefCell::new(std::collections::BTreeMap::new())};
}
fn forget_visitors(owner: i64) {
    VISITORS.with(|m| m.borrow_mut().retain(|_, (key, _)| *key != owner));
    FRAME_BORROWS.with(|m| m.borrow_mut().retain(|_, item| item.owner != owner));
}
fn batch_registered(owner: i64, batch: i64) -> bool {
    VISITORS.with(|cell| matches!(cell.borrow().get(&batch),
        Some((key, Registered::Batch(_))) if *key == owner))
}
fn frame_borrow(owner: i64, batch: i64, address: usize) -> Option<Value> {
    if !batch_registered(owner, batch) { return None; }
    FRAME_BORROWS.with(|cell| {
        let mut map = cell.borrow_mut();
        if map.len() >= 65536 || map.len() % 256 == 255 {
            map.retain(|_, item| item.witness.strong_count() != 0);
        }
        if map.len() >= 65536 { return None; }
        let key = Arc::new(Vec::new());
        map.insert(Arc::as_ptr(&key) as usize, FrameBorrow {
            witness: Arc::downgrade(&key), owner, batch, address,
        });
        Some(Value::Array(vec![Value::Bytes(key)].into()))
    })
}
fn frame_address(owner: i64, batch: i64, key: &Arc<Vec<u8>>) -> Option<*const i8> {
    FRAME_BORROWS.with(|cell| {
        let map = cell.borrow();
        let item = map.get(&(Arc::as_ptr(key) as usize))?;
        if item.owner != owner || item.batch != batch ||
            !Arc::ptr_eq(key, &item.witness.upgrade()?) { return None; }
        Some(item.address as *const i8)
    })
}
fn frame_range(pair: &Value, size: usize) -> Option<(usize,usize)> {
    let Value::Array(pair) = pair else { return None };
    frame_offsets(pair.as_slice(),size)
}
fn frame_offsets(pair: &[Value], size: usize) -> Option<(usize,usize)> {
    let [Value::Int(a),Value::Int(b)] = pair else { return None };
    let a = usize::try_from(*a).ok()?;
    let b = usize::try_from(*b).ok()?;
    (a < size && b < size).then_some((a,b))
}
fn dispatch_frame(callback: Frame, owner: i64, ctx: i64, items: &[Value]) -> Option<Value> {
    let [Value::Int(key), Value::Int(object), Value::Bytes(input),
         Value::Array(links), Value::Array(outputs), extra @ ..] = items else { return None };
    let n = input.len();
    if owner != *key || n == 0 || n > 8*1024*1024 || links.len() > 4096 || outputs.len() > 4096 {
        return None;
    }
    let mut words = vec![0u64; n.div_ceil(8)];
    let base = words.as_mut_ptr().cast::<u8>();
    unsafe { std::ptr::copy_nonoverlapping(input.as_ptr(), base, n) };
    let width = std::mem::size_of::<usize>();
    let mut fields = std::collections::BTreeSet::new();
    for pair in links.iter() {
        let (slot,target) = frame_range(pair,n)?;
        if slot % width != 0 || slot + width > n || !fields.insert(slot) { return None; }
        unsafe { base.add(slot).cast::<*mut u8>().write(base.add(target)) };
    }
    // Copy only declared initialized outputs. Never copy padding or
    // automatic relocations back to the VM.
    let mut spans = Vec::new();
    let mut end = 0;
    for pair in outputs.iter() {
        let (start,last) = frame_range(pair,n)?;
        if start < end || last < start || fields.range(start.saturating_sub(width-1)..=last).next().is_some() {
            return None;
        }
        end = last+1;
        spans.push((start,end-start));
    }
    let capture = match extra {
        [] => None,
        [Value::Array(pair)] => {
            let (offsets, batch) = match pair.as_slice() {
                [_,_,Value::Int(id)] if batch_registered(owner,*id) => (&pair[..2],Some(*id)),
                [_,_] => (pair.as_slice(),None),
                _ => return None,
            };
            let (slot, flag) = frame_offsets(offsets, n)?;
            if batch.is_some() && spans.iter().any(|&(start,len)| start < slot + width && slot < start + len) {
                return None;
            }
            if slot % width != 0 || flag % 4 != 0 || slot + width > n || flag + 4 > n
                || (slot < flag + 4 && flag < slot + width)
                || fields.iter().any(|&p| {
                    (p < slot + width && slot < p + width) || (p < flag + 4 && flag < p + width)
                })
                || input[slot..slot + width].iter().chain(&input[flag..flag + 4]).any(|&b| b != 0)
            {
                return None;
            }
            Some((slot, flag, batch))
        }
        _ => return None,
    };
    ACTIVE_FRAMES.with(|stack| stack.borrow_mut().push((base as usize,owner,ctx)));
    let guard = ActiveFrame;
    let code = unsafe { callback(*object as usize as *mut _,base.cast()) };
    drop(guard);
    let mut result = vec![0u8;n];
    for (start,len) in spans {
        unsafe { std::ptr::copy_nonoverlapping(base.add(start),result.as_mut_ptr().add(start),len) };
    }
    let mut reply = vec![Value::Int(i64::from(code)), Value::Bytes(result.into())];
    if let Some((slot, flag, batch)) = capture {
        // Both fields are aligned and within the initialized frame. Treat
        // the address as an opaque pool key, never as a readable pointer.
        let address = unsafe { base.add(slot).cast::<usize>().read() };
        let transfer = unsafe { base.add(flag).cast::<i32>().read() } != 0;
        let text = if address == 0 {
            Value::Null
        } else {
            let mut pool = OWNED.lock().ok()?;
            let foreign = batch.is_some() && !transfer && code == 0
                && !pool.blocks.contains_key(&address)
                && address.wrapping_sub(base as usize) >= words.len() * 8
                && !pool.blocks.range(..=address).next_back()
                    .is_some_and(|(start,data)| address - *start < data.len() * 8);
            let value = pool.blocks.get(&address).and_then(|data| {
                // Blocks contain initialized words and remain locked while copied.
                let bytes = unsafe {
                    std::slice::from_raw_parts(data.as_ptr().cast::<u8>(), data.len() * 8)
                };
                let end = bytes.iter().position(|&b| b == 0)?;
                Some(Value::Bytes(bytes[..end].to_vec().into()))
            });
            let released = if transfer { pool.remove(&address) } else { None };
            drop(pool);
            drop(released);
            if foreign {
                frame_borrow(owner,batch?,address).unwrap_or(Value::Bool(false))
            } else {
                value.unwrap_or(Value::Bool(false))
            }
        };
        reply.push(text);
    }
    Some(Value::Array(reply.into()))
}
fn object_handles(handles: &[Value]) -> Option<Vec<NativeObject>> {
    handles.iter().map(|item| match item {
        Value::Int(h) => Some(*h as usize as NativeObject),
        _ => None,
    }).collect()
}
// Object methods are invoked without retaining a borrow of the registry.
// The native plugin owns each object and all of its backing storage.
fn object_method(owner: i64, token: i64, callback: Registered, items: &[Value]) -> Option<Value> {
    let [Value::Int(address), args @ ..] = items else { return None };
    let object = *address as usize as NativeObject;
    let (rc, value) = match (callback, args) {
        (Registered::Child(open), []) => {
            let mut child = std::ptr::null_mut();
            let status = unsafe { open(object, &mut child) };
            if status == 0 && !child.is_null() {
                // The child convention reserves its first word for its parent.
                unsafe { child.cast::<NativeObject>().write(object) };
            }
            (status, child as usize as i64)
        }
        (Registered::Number(read), []) => {
            let mut number = 0;
            let status = unsafe { read(object, &mut number) };
            (status, number)
        }
        (Registered::Field(get), [Value::Int(target), Value::Int(index)]) => {
            let status = unsafe {
                get(object, *target as usize as NativeObject, i32::try_from(*index).ok()?)
            };
            return Some(Value::Int(i64::from(status)));
        }
        (Registered::ObjectName(send), [Value::Str(name)]) => {
            let name = std::ffi::CString::new(name.as_bytes()).ok()?;
            let status = unsafe { send(object, name.as_ptr()) };
            return Some(Value::Int(i64::from(status)));
        }
        (Registered::VectorI64(send) | Registered::VectorI64Message(send), [Value::Array(handles)]) => {
            let with_message = matches!(callback, Registered::VectorI64Message(_));
            let prefix = object.cast::<MessagePrefix>();
            if with_message && (prefix.is_null() || !prefix.is_aligned()) { return None; }
            let n = i32::try_from(handles.len()).ok()?;
            let mut pointers = object_handles(handles)?;
            let ptr = if n == 0 { std::ptr::null_mut() } else { pointers.as_mut_ptr() };
            let mut number = 0;
            let status = unsafe { send(object, n, ptr, &mut number) };
            if with_message {
                let message = unsafe { take_object_message(prefix) }.unwrap_or(Value::Null);
                return Some(Value::Array(vec![
                    Value::Int(i64::from(status)), Value::Int(number), message,
                ].into()));
            }
            (status, number)
        }
        (Registered::Batch(send), [Value::Int(tag), label, Value::Array(handles)]) => {
            let temporary;
            let name = match label {
                Value::Null => std::ptr::null(),
                Value::Str(s) => {
                    temporary = std::ffi::CString::new(s.as_bytes()).ok()?;
                    temporary.as_ptr().cast()
                }
                Value::Array(parts) if parts.len()==1 => {
                    let Value::Bytes(key) = &parts[0] else { return None };
                    frame_address(owner, token, key)?
                }
                Value::Array(parts) => {
                    let [data @ Value::Bytes(bytes), owner, index] = parts.as_slice() else { return None };
                    if bytes.contains(&0) { return None; }
                    pin_data(data, owner, index, true)? as usize as *const i8
                }
                _ => return None,
            };
            let mut pointers = object_handles(handles)?;
            let n = i32::try_from(pointers.len()).ok()?;
            let ptr = if n == 0 { std::ptr::null_mut() } else { pointers.as_mut_ptr() };
            let status = unsafe { send(object, i32::try_from(*tag).ok()?, name, n, ptr) };
            return Some(Value::Int(i64::from(status)));
        }
        _ => return None,
    };
    Some(Value::Array(vec![Value::Int(i64::from(rc)), Value::Int(value)].into()))
}
// A resolver can reenter the host, even to forget its own registration.
// Publish only a typed visitor under the still-live original owner. The
// returned user pointer is opaque and is never dereferenced by the host.
fn resolve_visitor(token: i64, owner: i64, lookup: Resolver, args: &[Value]) -> Option<Value> {
    let [Value::Int(object), Value::Int(tag), Value::Str(label)] = args else { return None };
    let tag = i32::try_from(*tag).ok()?;
    let label = std::ffi::CString::new(label.as_bytes()).ok()?;
    let mut function = None;
    let mut user = std::ptr::null_mut();
    let status = unsafe {
        lookup(*object as usize as NativeObject, tag, label.as_ptr().cast(), &mut function, &mut user)
    };
    let visitor = function.filter(|_| status != 0).map(Registered::Visitor);
    let id = visitor_token(owner, visitor)?;
    VISITORS.with(|map| {
        let mut slots = map.borrow_mut();
        let (key, original) = slots.get(&token).copied()?;
        if key != owner || !original.same(Registered::Resolver(lookup)) { return None; }
        if let Some(callback) = visitor {
            slots.insert(id, (owner, callback));
        } else {
            user = std::ptr::null_mut();
        }
        Some(Value::Array(vec![
            Value::Int(i64::from(status)), Value::Int(id), Value::Int(user as usize as i64),
        ].into()))
    })
}

fn visitor_answer(id: &Value, ctx: i64, items: &[Value]) -> Option<Option<Value>> {
    // A continuation token is independent of the registered record owner.
    if let (Value::Int(token), [Value::Int(owner), Value::Int(size)]) = (id, items) {
        let slot = VISITORS.with(|map| map.borrow().get(token).copied());
        if let Some((key, Registered::OwnerFill(read))) = slot {
            if key != *owner || !(1..=8_388_608).contains(size) { return None; }
            let mut data = vec![0u8; *size as usize];
            let rc = unsafe { read(key as usize as NativeObject, *size as i32, data.as_mut_ptr()) };
            return Some(Some(Value::Array(vec![Value::Int(i64::from(rc)), Value::Bytes(data.into())].into())));
        }
    }
    if let (Value::Int(token), [Value::Int(value)]) = (id, items) {
        let slot = VISITORS.with(|map| map.borrow().get(token).copied());
        if let Some((owner, Registered::OwnerStep(step))) = slot {
            if owner != ctx { return None; }
            let code = unsafe { step(owner as usize as NativeObject, i32::try_from(*value).ok()?) };
            return Some(Some(Value::Int(i64::from(code))));
        }
    }
    if let (Value::Int(token), [Value::Int(user), Value::Int(capacity)]) = (id, items) {
        let source = CALL_VISITORS.with(|stack| {
            stack.borrow().iter().rev().find(|e| e.0 == *token).map(|e| e.1)
        }).or_else(|| VISITORS.with(|map| {
            let (owner, cb) = map.borrow().get(token).copied()?;
            if owner == ctx { Some(cb) } else { None }
        }));
        if let Some(Registered::ByteSource(read)) = source {
            if !(1..=8_388_608).contains(capacity) { return None; }
            let mut count = *capacity as i32;
            let mut bytes = vec![0u8; count as usize];
            let rc = unsafe { read(*user as usize as *mut _, bytes.as_mut_ptr().cast(), &mut count) };
            if rc != 0 {
                bytes.clear();
            } else {
                let n = usize::try_from(count).ok()?;
                if n > bytes.len() { return None; }
                bytes.truncate(n);
            }
            return Some(Some(Value::Array(vec![Value::Int(i64::from(rc)), Value::Bytes(bytes.into())].into())));
        }
    }
    if matches!(id,Value::Str(action) if action.as_ref()=="retained") {
        return Some(Some(retained_action(ctx,items)?));
    }
    if let (Value::Int(token), [Value::Int(owner), args @ ..]) = (id,items) {
        let cb = VISITORS.with(|map| map.borrow().get(token).copied());
        if let Some((key, Registered::Resolver(lookup))) = cb {
            if key != *owner { return None; }
            return Some(Some(resolve_visitor(*token, *owner, lookup, args)?));
        }
        if let Some((key, method @ (Registered::Child(_) | Registered::Number(_)
            | Registered::Field(_) | Registered::ObjectName(_) | Registered::VectorI64(_)
            | Registered::VectorI64Message(_) | Registered::Batch(_)))) = cb {
            if key != *owner { return None; }
            return Some(Some(object_method(*owner,*token,method,args)?));
        }
    }
    if let Value::Int(token) = id {
        if matches!(items.len(), 5 | 6) {
            let cb = VISITORS.with(|map| map.borrow().get(token).copied());
            if let Some((owner,Registered::Frame(callback))) = cb {
                return Some(Some(dispatch_frame(callback,owner,ctx,items)?));
            }
        }
    }
    if let (Value::Int(token), [Value::Int(owner), Value::Int(user), Value::Array(argv)]) =
        (id, items)
    {
        let cb = VISITORS.with(|map| map.borrow().get(token).copied());
        if let Some((key, Registered::Factory(start))) = cb {
            if key != *owner { return None; }
            let count = i32::try_from(argv.len()).ok()?;
            let words = argv.iter().map(|arg| {
                let Value::Str(s) = arg else { return None };
                std::ffi::CString::new(s.as_bytes()).ok()
            }).collect::<Option<Vec<_>>>()?;
            let mut pointers: Vec<*const i8> = words.iter().map(|s| s.as_ptr().cast()).collect();
            pointers.push(std::ptr::null());
            let mut object = std::ptr::null_mut();
            let mut message = std::ptr::null_mut();
            let rc = unsafe {
                start(*owner as usize as *mut _, *user as usize as *mut _, count,
                      pointers.as_ptr(), &mut object, &mut message)
            };
            return Some(Some(Value::Array(vec![Value::Int(i64::from(rc)),
                Value::Int(object as usize as i64), take_message(message)?].into())));
        }
    }
    visitor_value(id, ctx, items)
}
fn invoke_visitors(
    name: &str,
    args: Vec<Value>,
    outputs: usize,
    kind: &str,
    force_status: Option<()>,
    mut ordered: Option<OrderedOutputs>,
) -> Option<(i64, Vec<i64>)> {
    let continuation = format!("{name}_resume");
    let mut entry = name;
    let mut inputs = args;
    loop {
        let mut event = None;
        // Only the initial result carries a suffix. Publish after the VM
        // borrow ends and before reentry can change the same destinations.
        let result = if let Some(mut slots) = ordered.take() {
            let result = invoke_ordered(entry, inputs, outputs, kind, Some(&mut event), &mut slots)?;
            unsafe { slots.publish(); }
            result
        } else {
            invoke_once(entry, inputs, outputs, kind, Some(&mut event))?
        };
        let Some((id, Value::Int(ctx), Value::Array(items))) = event else {
            return if event.is_none() { Some(result) } else { None };
        };
        if let (Value::Int(token), [Value::Int(owner), input @ (Value::Str(_) | Value::Array(_)), Value::Int(size), Value::Int(flags), Value::Int(probe), extra @ ..]) =
            (&id, items.as_slice())
        {
            let slot = VISITORS.with(|map| map.borrow().get(token).copied());
            if let Some((key, Registered::Scoped(create))) = slot {
                if *owner != key { return None; }
                let inspect = if *probe == 0 { None } else {
                    let (origin, Registered::Probe(fun)) =
                        VISITORS.with(|map| map.borrow().get(probe).copied())? else { return None };
                    if origin != key { return None; }
                    Some(fun)
                };
                let (remove_id, expand_id, integer_id, real_id) = match extra {
                    [] => (0, 0, 0, 0),
                    [Value::Int(remove)] => (*remove, 0, 0, 0),
                    [Value::Int(remove), Value::Int(expand)] => (*remove, *expand, 0, 0),
                    [Value::Int(remove), Value::Int(expand), Value::Int(integer), Value::Int(real)] =>
                        (*remove, *expand, *integer, *real),
                    _ => return None,
                };
                let remove = if remove_id == 0 { None } else {
                    let (origin, Registered::Remove(fun)) =
                        VISITORS.with(|map| map.borrow().get(&remove_id).copied())? else { return None };
                    if origin != key { return None; }
                    Some(fun)
                };
                let expand = if expand_id == 0 { None } else {
                    let (origin, Registered::Expand(fun)) =
                        VISITORS.with(|map| map.borrow().get(&expand_id).copied())? else { return None };
                    if origin != key { return None; }
                    Some(fun)
                };
                let integer = if integer_id == 0 { None } else {
                    let (origin, Registered::OwnerInt(fun)) =
                        VISITORS.with(|map| map.borrow().get(&integer_id).copied())? else { return None };
                    if origin != key { return None; }
                    Some(fun)
                };
                let real = if real_id == 0 { None } else {
                    let (origin, Registered::OwnerReal(fun)) =
                        VISITORS.with(|map| map.borrow().get(&real_id).copied())? else { return None };
                    if origin != key { return None; }
                    Some(fun)
                };
                let Value::Array(packet) = retained_create(create,key,input,*size,*flags,inspect,remove,expand,(integer,real),0,false)? else { return None };
                let [rc,actual,id] = packet.as_slice() else { return None };
                entry = &continuation;
                inputs = vec![Value::Int(ctx), rc.clone(), Value::Array(vec![actual.clone(),id.clone()].into())];
                continue;
            }
        }
        if let (Value::Int(token), [Value::Int(owner), Value::Str(input), Value::Int(size), Value::Int(flags)]) =
            (&id, items.as_slice())
        {
            let slot = VISITORS.with(|map| map.borrow().get(token).copied());
            if let Some((key, Registered::Scoped(create))) = slot {
                if *owner != key || !(8..=8_388_608).contains(size) { return None; }
                let mut label = std::ffi::CString::new(input.as_bytes()).ok()?.into_bytes_with_nul();
                label.extend_from_slice(&[0; 3]);
                let mut storage = vec![0u128; (*size as usize).div_ceil(16)];
                let object = storage.as_mut_ptr().cast();
                let mut actual = 0;
                let rc = unsafe {
                    create(key as usize as *mut _, label.as_ptr().cast(), object,
                           i32::try_from(*flags).ok()?, &mut actual)
                };
                let ops = unsafe { object.cast::<*const ScopedOps>().read() };
                let released = if ops.is_null() { Value::Null } else {
                    let end = unsafe { (*ops).release }?;
                    Value::Int(i64::from(unsafe { end(object) }))
                };
                entry = &continuation;
                inputs = vec![Value::Int(ctx), Value::Int(i64::from(rc)),
                    Value::Array(vec![Value::Int(i64::from(actual)),released].into())];
                continue;
            }
        }
        if let (Value::Int(token), [Value::Int(owner), Value::Str(input), Value::Int(size)]) =
            (&id, items.as_slice())
        {
            let slot = VISITORS.with(|map| map.borrow().get(token).copied());
            if let Some((key, Registered::Expand(expand))) = slot {
                if *owner != key { return None; }
                let (rc, output) = expand_text(expand, key, input, *size)?;
                entry = &continuation;
                inputs = vec![Value::Int(ctx), Value::Int(i64::from(rc)), output];
                continue;
            }
        }
        if let (Value::Int(token), []) = (&id, items.as_slice()) {
            let cb = VISITORS.with(|map| map.borrow().get(token).copied());
            if let Some((_, Registered::Initializer(start, table))) = cb {
                let mut message = std::ptr::null_mut();
                let rc = unsafe { start(ctx as usize as *mut _, &mut message, table as *const _) };
                entry = &continuation;
                inputs = vec![Value::Int(ctx), Value::Int(i64::from(rc)), take_message(message)?];
                continue;
            }
        }
        let answer = visitor_answer(&id, ctx, items.as_slice())?;
        entry = &continuation;
        inputs = vec![Value::Int(ctx)];
        if let Some(code) = answer.or(force_status.map(|_| Value::Int(0))) {
            inputs.push(code);
        }
    }
}

fn call_visitor(action: &Value, ctx: i64, items: &[Value]) -> Option<Option<i64>> {
    // invoke_once published the new state and released the VM borrow.
    // Keep the export's outer guards, just as for a foreign callback.
    if matches!(action, Value::Str(name) if name.as_ref() == "yield") {
        if !items.is_empty() { return None; }
        std::thread::yield_now();
        return Some(None);
    }
    if let Value::Str(name) = action {
        if name.as_ref() == "class_reserve" {
            let [Value::Int(key), Value::Int(size)] = items else { return None };
            if POOL_CLASSES.is_empty() { return None; }
            return Some(Some(i64::from(reserve_private(*key, *size, 0, true)?)));
        }
        if name.starts_with("region_") {return region_command(name,ctx,items)}
    }
    // A transient owner can end inside a continuation, with no later
    // native call that could carry it as a forget argument. Do not clear
    // unrelated workspace, leases, or buffers when retiring visitors.
    if matches!(action, Value::Str(name) if name.as_ref() == "retire") && items.is_empty() {
        forget_visitors(ctx);
        return Some(None);
    }
    if matches!(action, Value::Str(name) if name.as_ref() == "unlease") {
        // Validate the whole batch before invoking any release callbacks.
        if !items.iter().all(|v| matches!(v, Value::Int(_))) { return None; }
        for item in items {
            if let Value::Int(owner) = item { clear_leases(*owner); }
        }
        return Some(None);
    }
    let Value::Int(id) = action else { return None };
    let callback = VISITORS.with(|map| map.borrow().get(id).map(|entry| entry.1))
        .or_else(|| CALL_VISITORS.with(|stack| {
            stack.borrow().iter().rev().find(|e| e.0 == *id).map(|e| e.1)
        }))?;
    let callback = match callback {
        Registered::PairBytes(compare) => {
            let [Value::Int(user), a, b] = items else { return None };
            let (a, b): (&[u8], &[u8]) = match (a, b) {
                (Value::Str(a), Value::Str(b)) => (a.as_bytes(), b.as_bytes()),
                (Value::Bytes(a), Value::Bytes(b)) => (a, b),
                _ => return None,
            };
            // Keep input owners live across re-entry. Vec<u8> doesn't promise
            // even alignment, and its empty dangling address may be odd.
            fn aligned(data: &[u8], copy: &mut Vec<u16>) -> *const std::ffi::c_void {
                if data.is_empty() {
                    return (&0u16 as *const u16).cast();
                }
                if data.as_ptr().align_offset(2) == 0 {
                    return data.as_ptr().cast();
                }
                copy.extend(data.chunks(2).map(|pair| {
                    u16::from_ne_bytes([pair[0], pair.get(1).copied().unwrap_or(0)])
                }));
                copy.as_ptr().cast()
            }
            let (n, m) = (i32::try_from(a.len()).ok()?, i32::try_from(b.len()).ok()?);
            let (mut left, mut right) = (Vec::new(), Vec::new());
            let status = unsafe {
                compare(
                    *user as usize as *mut _,
                    n,
                    aligned(a, &mut left),
                    m,
                    aligned(b, &mut right),
                )
            };
            return Some(Some(i64::from(status)));
        }
        Registered::Destructor(release) => {
            let [Value::Int(data)] = items else { return None };
            // A caller-owned pointer may coincide with a workspace key.
            // Only a Finalizer event owns and removes that workspace.
            unsafe { release(*data as usize as *mut _) };
            return Some(None);
        }
        Registered::Finalizer(end) => {
            if !items.is_empty() {
                return None;
            }
            // The callback may re-enter the library to access its storage.
            unsafe { end(ctx as usize as *mut _) };
            if let Some((_, charge)) = WORKSPACES.with(|store| store.borrow_mut().remove(&ctx)) {
                if charge > 0 {
                    let mut pool = OWNED.lock().ok()?;
                    pool.bytes -= charge;
                    pool.workspaces -= 1;
                }
            }
            return Some(None);
        }
        Registered::Poll(check) => {
            let [Value::Int(user)] = items else { return None };
            return Some(Some(i64::from(unsafe { check(*user as usize as *mut _) })));
        }
        Registered::Progress(check) => {
            let [Value::Int(user), Value::Int(count)] = items else { return None };
            return Some(Some(i64::from(unsafe {
                check(*user as usize as *mut _, i32::try_from(*count).ok()?)
            })));
        }
        Registered::Child(_) | Registered::Number(_) | Registered::Field(_)
        | Registered::ObjectName(_) | Registered::VectorI64(_) | Registered::VectorI64Message(_)
        | Registered::Batch(_)
        | Registered::Resolver(_) => return None,
        Registered::ByteSource(_) | Registered::OwnerInt(_) | Registered::OwnerReal(_) | Registered::OwnerStep(_) | Registered::OwnerFill(_) | Registered::Remove(_) | Registered::Probe(_) | Registered::Scoped(_) | Registered::Expand(_) | Registered::Frame(_) | Registered::Factory(_) | Registered::Initializer(_, _) => return None,
        Registered::ByteSink(send) => {
            let [Value::Int(user), Value::Bytes(data)] = items else { return None };
            let length = i32::try_from(data.len()).ok()?;
            // The immutable value is held by this frame across reentry.
            let rc = unsafe { send(*user as usize as *mut _, data.as_ptr().cast(), length) };
            return Some(Some(i64::from(rc)));
        }
        Registered::ObjectPredicate(test) => {
            let [Value::Int(user), Value::Int(object)] = items else { return None };
            let rc = unsafe { test(*user as usize as *mut _, *object as usize as *mut _) };
            return Some(Some(i64::from(rc)));
        }
        Registered::NamedPredicate(test) => {
            let [Value::Int(user), Value::Str(label)] = items else { return None };
            let label = std::ffi::CString::new(label.as_bytes()).ok()?;
            let rc = unsafe { test(*user as usize as *mut _, label.as_ptr()) };
            return Some(Some(i64::from(rc)));
        }
        Registered::TaggedObject(test) => {
            let [Value::Int(user), Value::Int(tag), Value::Int(object)] = items else { return None };
            let tag = i32::try_from(*tag).ok()?;
            let rc = unsafe { test(*user as usize as *mut _, tag, *object as usize as *mut _) };
            return Some(Some(i64::from(rc)));
        }
        Registered::TaggedEvent(send) => {
            let [Value::Int(tag), Value::Int(user), Value::Int(object), payload] = items else {
                return None;
            };
            let mut text;
            let mut number;
            let data = match payload {
                Value::Null => std::ptr::null_mut(),
                Value::Str(s) => {
                    text = std::ffi::CString::new(s.as_bytes()).ok()?.into_bytes_with_nul();
                    text.as_mut_ptr().cast()
                }
                Value::Int(n) => {
                    number = *n;
                    std::ptr::addr_of_mut!(number).cast()
                }
                _ => return None,
            };
            let tag = u32::try_from(*tag).ok()?;
            unsafe { send(tag, *user as usize as *mut _, *object as usize as *mut _, data) };
            return Some(None);
        }
        Registered::TaggedNotice(send) => {
            let [Value::Int(user), Value::Int(object), Value::Int(tag), Value::Str(text)] = items
            else {
                return None;
            };
            let message = std::ffi::CString::new(text.as_bytes()).ok()?;
            let tag = i32::try_from(*tag).ok()?;
            unsafe {
                send(*user as usize as *mut _, *object as usize as *mut _, tag, message.as_ptr())
            };
            return Some(None);
        }
        Registered::TaggedNotice16(send) => {
            let [Value::Int(user), Value::Int(object), Value::Int(tag), Value::Str(text)] = items
            else {
                return None;
            };
            let tag = i32::try_from(*tag).ok()?;
            if text.as_bytes().contains(&0) { return None; }
            let mut units = Vec::new();
            units.try_reserve_exact(text.len().checked_add(1)?).ok()?;
            units.extend(text.encode_utf16());
            units.push(0);
            unsafe {
                send(*user as usize as *mut _, *object as usize as *mut _, tag, units.as_ptr().cast())
            };
            return Some(None);
        }
        Registered::MeasuredNotice(send) => {
            let [Value::Int(user), Value::Str(text), Value::Int(amount)] = items else {
                return None;
            };
            let message = std::ffi::CString::new(text.as_bytes()).ok()?;
            let amount = u64::try_from(*amount).ok()?;
            unsafe { send(*user as usize as *mut _, message.as_ptr(), amount) };
            return Some(None);
        }
        Registered::RangeNotice(send) => {
            let [Value::Int(user), Value::Int(owner), Value::Int(tag), Value::Str(a),
                Value::Str(b), Value::Int(start), Value::Int(end)] = items
            else { return None; };
            let tag = i32::try_from(*tag).ok()?;
            let first = std::ffi::CString::new(a.as_bytes()).ok()?;
            let second = std::ffi::CString::new(b.as_bytes()).ok()?;
            unsafe {
                send(*user as usize as *mut _, *owner as usize as *mut _, tag,
                    first.as_ptr(), second.as_ptr(), *start, *end)
            };
            return Some(None);
        }
        Registered::PairedNotice(send) => {
            let [Value::Int(user), Value::Int(tag), Value::Str(a), Value::Str(b), Value::Int(n)] = items
            else { return None; };
            let first = std::ffi::CString::new(a.as_bytes()).ok()?;
            let second = std::ffi::CString::new(b.as_bytes()).ok()?;
            let tag = i32::try_from(*tag).ok()?;
            unsafe { send(*user as usize as *mut _, tag, first.as_ptr(), second.as_ptr(), *n) };
            return Some(None);
        }
        Registered::NamedU32x3(check) => {
            let [Value::Int(user), Value::Str(text), Value::Int(a), Value::Int(b), Value::Int(c)] = items
            else { return None; };
            let a = u32::try_from(*a).ok()?;
            let b = u32::try_from(*b).ok()?;
            let c = u32::try_from(*c).ok()?;
            let name = std::ffi::CString::new(text.as_bytes()).ok()?;
            let status = unsafe { check(*user as usize as NativeObject, name.as_ptr(), a, b, c) };
            return Some(Some(i64::from(status)));
        }
        Registered::NamedStatus(check) => {
            let [Value::Int(user), Value::Int(object), Value::Str(text), Value::Int(n)] = items
            else { return None; };
            let name = std::ffi::CString::new(text.as_bytes()).ok()?;
            let count = i32::try_from(*n).ok()?;
            let status = unsafe {
                check(*user as usize as *mut _, *object as usize as *mut _, name.as_ptr(), count)
            };
            return Some(Some(i64::from(status)));
        }
        Registered::CodeNotice(send) => {
            let [Value::Int(user), Value::Int(code), text] = items else { return None };
            // A byte-limited message may end inside a UTF-8 sequence.
            let bytes = match text {
                Value::Str(s) => s.as_bytes(),
                Value::Bytes(b) => b.as_slice(),
                _ => return None,
            };
            let message = std::ffi::CString::new(bytes).ok()?;
            unsafe { send(*user as usize as NativeObject, i32::try_from(*code).ok()?, message.as_ptr()) };
            return Some(None);
        }
        Registered::Notice(send) => {
            let [Value::Int(user), Value::Str(text)] = items else { return None };
            let message = std::ffi::CString::new(text.as_bytes()).ok()?;
            unsafe { send(*user as usize as *mut _, message.as_ptr()) };
            return Some(None);
        }
        Registered::Filter4(filter) => {
            let [Value::Int(user), Value::Int(tag), fields @ ..] = items else { return None };
            if fields.len() != 4 {
                return None;
            }
            let strings = fields
                .iter()
                .map(|v| match v {
                    Value::Null => Some(None),
                    Value::Str(s) => Some(Some(std::ffi::CString::new(s.as_bytes()).ok()?)),
                    Value::Bytes(b) => Some(Some(std::ffi::CString::new(b.as_slice()).ok()?)),
                    _ => None,
                })
                .collect::<Option<Vec<_>>>()?;
            let arg = |i: usize| strings[i].as_ref().map_or(std::ptr::null(), |s| s.as_ptr());
            let status = unsafe {
                filter(
                    *user as usize as *mut _,
                    i32::try_from(*tag).ok()?,
                    arg(0),
                    arg(1),
                    arg(2),
                    arg(3),
                )
            };
            return Some(Some(i64::from(status)));
        }
        Registered::Visitor(visit) => visit,
    };
    let mut handles = items
        .iter()
        .map(|v| match v {
            Value::Int(h) => Some(*h as usize as *mut std::ffi::c_void),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    // No VM or registry borrow crosses a call into a registered visitor.
    unsafe {
        callback(ctx as usize as *mut _, i32::try_from(handles.len()).ok()?, handles.as_mut_ptr())
    };
    for handle in items.iter() {
        if let Value::Int(owner) = handle {
            clear_buffers(*owner, true)
        }
    }
    Some(None)
}

// The caller supplies readable bytes through a complete zero code unit
// for negative lengths. Preserve byte order and permit unaligned inputs.
unsafe fn measure_pairs(data: *const u8) -> Option<usize> {
    let mut offset = 0usize;
    while unsafe { data.add(offset).cast::<u16>().read_unaligned() } != 0 {
        offset = offset.checked_add(2)?;
    }
    Some(offset)
}

unsafe fn units16(data: *const u8, n: i32) -> Option<Value> {
    if data.is_null() {
        return Some(Value::Null);
    }
    let len = if n < 0 {
        unsafe { measure_pairs(data)? }
    } else {
        usize::try_from(n).ok()?
    };
    let bytes = unsafe { std::slice::from_raw_parts(data, len) };
    Some(Value::Bytes(Arc::new(bytes.to_vec())))
}

// A bounded string may end before the supplied byte limit. Never read
// the other half of an odd final byte. Exact-length leases still use
// units16 directly, including any embedded zero units.
unsafe fn units16span(data: *const u8, n: i32) -> Option<Value> {
    if !data.is_null() && n > 0 {
        let mut offset = 0usize;
        while offset + 1 < n as usize {
            if unsafe { data.add(offset).cast::<u16>().read_unaligned() } == 0 {
                return unsafe { units16(data, offset as i32) };
            }
            offset += 2;
        }
    }
    unsafe { units16(data, n) }
}

// For a caller-owned slice, validate the result and byte count before
// changing either foreign storage or Kujo state. No address enters Kujo.
unsafe fn invoke_fill(
    name: &str,
    mut args: Vec<Value>,
    _: usize,
    kind: &str,
    dest: *mut u8,
    capacity: i32,
    ordered: &mut OrderedOutputs,
) -> Option<(i64, Vec<i64>)> {
    let terminated = kind == "write_z";
    let capacity = if terminated { capacity.max(0) as usize } else { usize::try_from(capacity).ok()? };
    if capacity != 0 && dest.is_null() { return None; }
    INSTANCE.with(|cell| {
        let mut slot = cell.try_borrow_mut().ok()?;
        if slot.is_none() { *slot = Instance::new(); }
        let host = slot.as_mut()?;
        let function = host.globals.lock().ok()?.get(name)?;
        args.insert(0, host.state.clone());
        let Value::Array(mut result) =
            host.vm.call_bytecode_function_from_interpreter(function, args).ok()?
        else { return None; };
        ordered.stage(&mut result)?;
        if terminated {
            let [state, payload] = result.as_slice() else { return None; };
            let bytes: &[u8] = match payload {
                Value::Bytes(b) => b,
                Value::Str(s) => s.as_bytes(),
                _ => return None,
            };
            if capacity > 0 {
                let n = bytes.len().min(capacity - 1);
                // All foreign inputs are snapshotted. Output is a borrowed
                // native destination, never an exposed VM allocation.
                unsafe {
                    std::ptr::copy_nonoverlapping(bytes.as_ptr(), dest, n);
                    dest.add(n).write(0);
                }
            }
            host.state = state.clone();
            return Some((dest as usize as i64, Vec::new()));
        }
        let [state, Value::Int(code), Value::Bytes(bytes)] = result.as_slice()
            else { return None; };
        i32::try_from(*code).ok()?;
        if bytes.len() > capacity { return None; }
        if !bytes.is_empty() {
            unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), dest, bytes.len()); }
        }
        host.state = state.clone();
        Some((*code, Vec::new()))
    })
}
// Generated host support for a trusted constructor with a caller-owned
// instance and a method table. Only the constructor supplies native pointers.
// A retained object and its immutable label stay at stable addresses until
// explicit release. The plugin must keep the method table and code live.
#[repr(C)]
struct RetainedOps {
    version: i32,
    release: Option<Poll>,
    read: Option<unsafe extern "C" fn(NativeObject, NativeObject, i32, i64) -> i32>,
    write: Option<unsafe extern "C" fn(NativeObject, *const std::ffi::c_void, i32, i64) -> i32>,
    truncate: Option<unsafe extern "C" fn(NativeObject, i64) -> i32>,
    sync: Option<Progress>,
    size: Option<Number>,
    lock: Option<Progress>,
    unlock: Option<Progress>,
}

struct RetainedObject {
    // A constructor failure can install just the common release prefix.
    // Never treat this storage as a live object or forward other actions.
    cleanup_only: Option<Poll>,
    storage: Vec<u128>,
    _label: Vec<u8>,
    label_offset: usize,
    key: i64,
    create: Scoped,
    size: i64,
    probe: Option<Probe>,
    remove: Option<Remove>,
    expand: Option<Expand>,
    outputs: (Option<OwnerInt>, Option<OwnerReal>),
}

export_state! {
    static RETAINED_OBJECTS: RefCell<std::collections::BTreeMap<i64, RetainedObject>> =
        const { RefCell::new(std::collections::BTreeMap::new()) };
}

export_state! {
    static LABEL_PARENTS: RefCell<std::collections::BTreeMap<usize, usize>> =
        const { RefCell::new(std::collections::BTreeMap::new()) };
}

// Identity only. Never read a caller-provided address or compare label text.
fn label_parent(label: *const u8) -> Value {
    let parent = LABEL_PARENTS.with(|links| links.borrow().get(&(label as usize)).copied());
    Value::Int(parent.unwrap_or_default() as i64)
}

// A failed constructor can exit through several paths after calling the
// plugin. Retire its address before the label allocation can be reused.
struct PendingLabel(usize);
impl Drop for PendingLabel {
    fn drop(&mut self) {
        if self.0 != 0 {
            LABEL_PARENTS.with(|links| links.borrow_mut().remove(&self.0));
            LABEL_TAGS.with(|tags| tags.borrow_mut().remove(&self.0));
        }
    }
}

// Only exact, live callback label addresses carry an optional application
// identity. Keep them separate from owned buffer keys and disposal.
export_state! {
    static LABEL_TAGS: RefCell<std::collections::BTreeMap<usize, (i64, i64)>> =
        const { RefCell::new(std::collections::BTreeMap::new()) };
}

fn label_or_retained(pointer: *const u8) -> Value {
    match LABEL_TAGS.with(|tags| tags.borrow().get(&(pointer as usize)).copied()) {
        Some((owner, slot)) => Value::Array(vec![Value::Int(owner), Value::Int(slot)].into()),
        None => retained_key(pointer),
    }
}

fn retained_packet(input: &Value) -> Option<(Vec<u8>, usize, Option<(i64, i64)>)> {
    if let Value::Str(text) = input {
        return Some((retained_label(text)?, 0, None));
    }
    let Value::Array(fields) = input else { return None };
    let [Value::Bytes(bytes), Value::Int(at), Value::Int(owner), Value::Int(slot)] =
        fields.as_slice() else { return None };
    if bytes.len() > 8_388_608 || *owner == 0 { return None; }
    let offset = usize::try_from(*at).ok()?;
    let rest = bytes.get(offset..)?;
    let end = rest.iter().position(|&b| b == 0)?;
    std::str::from_utf8(&rest[..end]).ok()?;
    let mut packet = Vec::new();
    packet.try_reserve_exact(bytes.len()).ok()?;
    packet.extend_from_slice(bytes);
    Some((packet, offset, Some((*owner, *slot))))
}

fn retained_label(input: &str) -> Option<Vec<u8>> {
    if input.len() > 8_388_608 || input.as_bytes().contains(&0) {
        return None;
    }
    let mut label = Vec::new();
    label.try_reserve_exact(input.len() + 4).ok()?;
    label.extend_from_slice(input.as_bytes());
    label.extend_from_slice(&[0; 4]);
    Some(label)
}

// Both direct and retained calls use temporary buffers. The registered
// callback must respect the capacity and cannot retain either address.
fn expand_text(expand: Expand, key: i64, input: &str, size: i64) -> Option<(i32, Value)> {
    if !(1..=8_388_608).contains(&size) { return None; }
    let input = std::ffi::CString::new(input.as_bytes()).ok()?;
    let mut buf = vec![0u8; size as usize];
    let rc = unsafe {
        expand(key as usize as NativeObject, input.as_ptr().cast(), size as i32,
               buf.as_mut_ptr().cast())
    };
    let output = buf.iter().position(|&b| b == 0)
        .and_then(|end| std::str::from_utf8(&buf[..end]).ok())
        .map_or(Value::Null, |s| Value::Str(s.to_owned().into()));
    Some((rc, output))
}

fn retained_create(
    create: Scoped,
    key: i64,
    input: &Value,
    size: i64,
    flags: i64,
    probe: Option<Probe>,
    remove: Option<Remove>,
    expand: Option<Expand>,
    outputs: (Option<OwnerInt>, Option<OwnerReal>),
    parent: usize,
    defer_failure: bool,
) -> Option<Value> {
    use std::sync::atomic::{AtomicI64, Ordering::Relaxed};
    static NEXT: AtomicI64 = AtomicI64::new(1);
    if key == 0 || !(8..=8_388_608).contains(&size) {
        return None;
    }
    let flags = i32::try_from(flags).ok()?;
    let (label, label_offset, tag) = retained_packet(input)?;
    let pointer = label[label_offset..].as_ptr();
    let mut pending = PendingLabel(0);
    if let Some(identity) = tag {
        pending.0 = pointer as usize;
        LABEL_TAGS.with(|tags| tags.borrow_mut().insert(pending.0, identity));
    }
    if parent != 0 {
        pending.0 = pointer as usize;
        LABEL_PARENTS.with(|links| links.borrow_mut().insert(pending.0, parent));
    }
    let words = (size as usize).div_ceil(16);
    let mut storage = Vec::new();
    storage.try_reserve_exact(words).ok()?;
    storage.resize(words, 0u128);
    let object = storage.as_mut_ptr().cast::<std::ffi::c_void>();
    // Reserve the identity before foreign code can reenter or allocate a
    // child. Exhaustion cannot strand a successfully constructed object.
    let token = NEXT.fetch_update(Relaxed, Relaxed, |n| n.checked_add(1)).ok()?;
    let mut actual = 0;
    // SAFETY: the registered owner, signature and object extent come from
    // the trusted native declaration. The first word starts out null.
    let rc = unsafe {
        create(key as usize as NativeObject, pointer.cast(), object, flags, &mut actual)
    };
    let table = unsafe { object.cast::<*const RetainedOps>().read() };
    let mut id = 0;
    if !table.is_null() {
        // A failed constructor may install only the common release prefix.
        let release = unsafe { (*table).release }?;
        if (rc != 0 && !defer_failure) || (rc == 0 && unsafe { (*table).version } < 1) {
            unsafe { release(object) };
            if rc == 0 {
                return None;
            }
        } else {
            let cleanup_only = (rc != 0).then_some(release);
            let instance = RetainedObject { cleanup_only, storage, _label: label, label_offset, key, create, size, probe, remove, expand, outputs };
            RETAINED_OBJECTS.with(|cell| cell.borrow_mut().insert(token, instance));
            pending.0 = 0;
            id = token;
        }
    } else if rc == 0 {
        return None;
    }
    Some(Value::Array(
        vec![Value::Int(i64::from(rc)), Value::Int(i64::from(actual)), Value::Int(id)].into(),
    ))
}

fn retained_action(_ctx: i64, items: &[Value]) -> Option<Value> {
    let [Value::Int(id), Value::Str(action), args @ ..] = items else { return None };
    // Remove the slot across the call. Neither a nested release nor a
    // concurrent operation can borrow its storage. Unrelated calls can run.
    let mut entry = RETAINED_OBJECTS.with(|cell| cell.borrow_mut().remove(id))?;
    let result = retained_invoke(&mut entry, action.as_ref(), args);
    if action.as_ref() != "release" || !args.is_empty() {
        RETAINED_OBJECTS.with(|cell| cell.borrow_mut().insert(*id, entry));
    } else {
        let label = entry._label[entry.label_offset..].as_ptr() as usize;
        LABEL_TAGS.with(|tags| tags.borrow_mut().remove(&label));
        let owner = entry.storage.as_ptr() as usize;
        LABEL_PARENTS.with(|links| {
            links.borrow_mut().retain(|&child, parent| child != label && *parent != owner);
        });
    }
    result
}

fn retained_invoke(entry: &mut RetainedObject, action: &str, args: &[Value]) -> Option<Value> {
    let object = entry.storage.as_mut_ptr().cast::<std::ffi::c_void>();
    if let Some(end) = entry.cleanup_only {
        if action != "release" || !args.is_empty() {
            return None;
        }
        // SAFETY: the caller retains the release method and label until
        // this single dispatch. The token is absent across reentry.
        let status = unsafe { end(object) };
        return Some(Value::Array(vec![Value::Int(i64::from(status)), Value::Null].into()));
    }
    // SAFETY: the successful constructor installed a live method table.
    // The plugin owns the table and guarantees each non-null signature.
    let table = unsafe { object.cast::<*const RetainedOps>().read() };
    if table.is_null() {
        return None;
    }
    let (rc, result) = match (action, args) {
        ("release", []) => {
            let end = unsafe { (*table).release }?;
            (unsafe { end(object) }, Value::Null)
        }
        ("size", []) => {
            let size = unsafe { (*table).size }?;
            let mut length = 0;
            (unsafe { size(object, &mut length) }, Value::Int(length))
        }
        ("lock" | "unlock", [Value::Int(level)]) => {
            let change = if action == "lock" {
                unsafe { (*table).lock }
            } else {
                unsafe { (*table).unlock }
            }?;
            (unsafe { change(object, i32::try_from(*level).ok()?) }, Value::Null)
        }
        ("read", [Value::Int(count), Value::Int(offset)]) => {
            if !(0..=8_388_608).contains(count) || *offset < 0 {
                return None;
            }
            offset.checked_add(*count)?;
            let read = unsafe { (*table).read }?;
            let mut data = Vec::<u8>::new();
            data.try_reserve_exact(*count as usize).ok()?;
            data.resize(*count as usize, 0);
            let rc = unsafe { read(object, data.as_mut_ptr().cast(), *count as i32, *offset) };
            (rc, Value::bytes(data))
        }
        ("write", [Value::Bytes(data), Value::Int(offset)]) => {
            if data.len() > 8_388_608 || *offset < 0 {
                return None;
            }
            offset.checked_add(data.len() as i64)?;
            let write = unsafe { (*table).write }?;
            // The event owns the immutable input until the call returns.
            let rc = unsafe { write(object, data.as_ptr().cast(), data.len() as i32, *offset) };
            (rc, Value::Null)
        }
        ("truncate", [Value::Int(length)]) if *length >= 0 => {
            let truncate = unsafe { (*table).truncate }?;
            (unsafe { truncate(object, *length) }, Value::Null)
        }
        ("sync", [Value::Int(flags)]) => {
            let sync = unsafe { (*table).sync }?;
            (unsafe { sync(object, i32::try_from(*flags).ok()?) }, Value::Null)
        }
        ("child" | "child_info" | "linked_child" | "linked_child_deferred", [name @ (Value::Str(_) | Value::Array(_)), Value::Int(size), Value::Int(flags)]) if *size >= entry.size => {
            // Reuse only the verified callbacks retained by this parent.
            // No live registration or new foreign address is required.
            let Value::Array(packet) = retained_create(
                entry.create, entry.key, name, *size, *flags, entry.probe, entry.remove, entry.expand, entry.outputs,
                if matches!(action, "linked_child" | "linked_child_deferred") { object as usize } else { 0 },
                action == "linked_child_deferred",
            )? else { return None };
            let [status, actual, child] = packet.as_slice() else { return None };
            let value = if action == "child_info" {
                Value::Array(vec![child.clone(), actual.clone()].into())
            } else {
                child.clone()
            };
            return Some(Value::Array(vec![status.clone(), value].into()));
        }
        ("out64", []) => match entry.outputs.0 {
            Some(read) => {
                let mut output = 0;
                let rc = unsafe { read(entry.key as usize as NativeObject, &mut output) };
                (rc, Value::Int(output))
            }
            None => (0, Value::Null),
        },
        ("outdouble", []) => match entry.outputs.1 {
            Some(read) => {
                let mut output = 0.0;
                let rc = unsafe { read(entry.key as usize as NativeObject, &mut output) };
                (rc, Value::Float(output))
            }
            None => (0, Value::Null),
        },
        ("expand", [Value::Str(input), Value::Int(size)]) => {
            expand_text(entry.expand?, entry.key, input, *size)?
        }
        ("remove", [Value::Str(name), Value::Int(flags)]) => {
            let remove = entry.remove?;
            let label = retained_label(name)?;
            let flags = i32::try_from(*flags).ok()?;
            let rc = unsafe { remove(entry.key as usize as NativeObject, label.as_ptr().cast(), flags) };
            (rc, Value::Null)
        }
        ("probe", [Value::Str(name), Value::Int(flags)]) => {
            let probe = entry.probe?;
            let label = retained_label(name)?;
            let flags = i32::try_from(*flags).ok()?;
            let mut output = 0;
            let rc = unsafe {
                probe(entry.key as usize as NativeObject, label.as_ptr().cast(), flags, &mut output)
            };
            (rc, Value::Int(i64::from(output)))
        }
        _ => return None,
    };
    Some(Value::Array(vec![Value::Int(i64::from(rc)), result].into()))
}

// Optional one-shot owner call. No VM or visitor-map borrow crosses the
// foreign invocation. The continuation sees the state after any reentry.
unsafe fn invoke_yield_fill(
    name: &str, mut args: Vec<Value>, _: usize, _: &str, dest: *mut u8, capacity: i32,
) -> Option<(i64, Vec<i64>)> {
    args.push(Value::Bool(!dest.is_null()));
    let mut entry = name.to_owned();
    for pass in 0..2 {
        let event = INSTANCE.with(|cell| {
            let mut slot = cell.try_borrow_mut().ok()?;
            if slot.is_none() { *slot = Instance::new(); }
            let host = slot.as_mut()?;
            let function = host.globals.lock().ok()?.get(&entry)?;
            let mut inputs = args.clone();
            inputs.insert(0, host.state.clone());
            let Value::Array(result) =
                host.vm.call_bytecode_function_from_interpreter(function, inputs).ok()?
            else { return None; };
            match result.as_slice() {
                [state, Value::Int(code), Value::Bytes(bytes)] => {
                    i32::try_from(*code).ok()?;
                    if bytes.len() > capacity.max(0) as usize { return None; }
                    if !bytes.is_empty() {
                        if dest.is_null() { return None; }
                        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), dest, bytes.len()); }
                    }
                    host.state = state.clone();
                    Some(Ok(*code))
                }
                [state, Value::Int(token), Value::Int(owner), Value::Int(size)]
                    if pass == 0 && (1..=8_388_608).contains(size) => {
                    let (key, Registered::OwnerFill(callback)) =
                        VISITORS.with(|map| map.borrow().get(token).copied())? else { return None; };
                    if key != *owner { return None; }
                    host.state = state.clone();
                    Some(Err((callback, key, *size as i32)))
                }
                _ => None,
            }
        })?;
        match event {
            Ok(code) => return Some((code, Vec::new())),
            Err((callback, owner, size)) => {
                let mut buf = vec![0u8; size as usize];
                let code = unsafe { callback(owner as usize as NativeObject, size, buf.as_mut_ptr()) };
                args.push(Value::Int(i64::from(code)));
                args.push(Value::Bytes(buf.into()));
                entry.push_str("_resume");
            }
        }
    }
    None
}

// Optional allocator for native public blocks. The caller owns the code
// and context through shutdown and the last release. Hooks must not reenter
// this pool. The VM and its private containers use Rust's own allocator.
type HeapPtr = *mut std::ffi::c_void;
#[derive(Clone,Copy)]
#[repr(C)]
struct HeapMethods {
    alloc: Option<unsafe extern "C" fn(i32)->HeapPtr>,
    free: Option<unsafe extern "C" fn(HeapPtr)>,
    resize: Option<unsafe extern "C" fn(HeapPtr,i32)->HeapPtr>,
    size_of: Option<unsafe extern "C" fn(HeapPtr)->i32>,
    round: Option<unsafe extern "C" fn(i32)->i32>,
    start: Option<unsafe extern "C" fn(HeapPtr)->i32>,
    stop: Option<unsafe extern "C" fn(HeapPtr)>,
    context: usize,
}

extern "C" fn heap_round(n:i32)->i32 {
    if n<=0 { return 0; }
    n.checked_add(7).map_or(0,|v|v & !7)
}
fn heap_layout(n:i32)->Option<std::alloc::Layout> {
    if n<=0 { return None; }
    std::alloc::Layout::from_size_align(n as usize + 8,8).ok()
}
unsafe extern "C" fn heap_alloc(n:i32)->HeapPtr {
    let Some(layout)=heap_layout(n) else {return std::ptr::null_mut()};
    let p=unsafe {std::alloc::alloc(layout)};
    if p.is_null() {return p.cast()}
    unsafe {p.cast::<i32>().write(n);p.add(8).cast()}
}
unsafe extern "C" fn heap_size(p:HeapPtr)->i32 {
    if p.is_null() {return 0}
    unsafe {p.cast::<u8>().sub(8).cast::<i32>().read()}
}
unsafe extern "C" fn heap_release(p:HeapPtr) {
    if let Some(layout)=heap_layout(unsafe{heap_size(p)}) {
        unsafe {std::alloc::dealloc(p.cast::<u8>().sub(8),layout)}
    }
}
unsafe extern "C" fn heap_resize(p:HeapPtr,n:i32)->HeapPtr {
    if p.is_null() {return unsafe{heap_alloc(n)}}
    let Some(layout)=heap_layout(unsafe{heap_size(p)}) else {return std::ptr::null_mut()};
    let Some(next)=heap_layout(n) else {return std::ptr::null_mut()};
    let q=unsafe {std::alloc::realloc(p.cast::<u8>().sub(8),layout,next.size())};
    if q.is_null() {return q.cast()}
    unsafe {q.cast::<i32>().write(n);q.add(8).cast()}
}
extern "C" fn heap_begin(_:HeapPtr)->i32 {0}
extern "C" fn heap_end(_:HeapPtr) {}
const BASE_HEAP:HeapMethods=HeapMethods {
    alloc:Some(heap_alloc),free:Some(heap_release),resize:Some(heap_resize),
    size_of:Some(heap_size),round:Some(heap_round),start:Some(heap_begin),
    stop:Some(heap_end),context:0,
};
impl HeapMethods {
    fn request(self,n:usize)->Option<i32> {
        let count=i32::try_from(n).ok()?;
        let rounded=unsafe{self.round?(count)};
        (rounded>=count && rounded%8==0).then_some(rounded)
    }
    fn size(self,address:usize)->usize {
        unsafe {self.size_of.unwrap()(address as HeapPtr).max(0) as usize}
    }
    fn allocate(self,n:usize)->Option<(usize,usize)> {
        let request=self.request(n)?;
        let p=unsafe{self.alloc?(request)};
        if p.is_null() {return None}
        let bytes=self.size(p as usize);
        if bytes<n || bytes%8!=0 || p as usize%8!=0 { self.release(p as usize);return None }
        unsafe {p.cast::<u8>().write_bytes(0,bytes)}
        Some((p as usize,bytes))
    }
    fn grow(self,ptr:usize,old:usize,n:usize)->Option<(usize,usize)> {
        let request=self.request(n)?;
        if old==request as usize {return Some((ptr,old))}
        let p=unsafe{self.resize?(ptr as HeapPtr,request)};
        if p.is_null() {return None}
        // A successful resize consumes ptr. A broken native allocator
        // cannot be rolled back after returning an invalid new block.
        let bytes=self.size(p as usize);
        if bytes<n || bytes%8!=0 || p as usize%8!=0 {std::process::abort()}
        if bytes>old {unsafe{p.cast::<u8>().add(old).write_bytes(0,bytes-old)}}
        Some((p as usize,bytes))
    }
    fn release(self,ptr:usize) {unsafe{self.free.unwrap()(ptr as HeapPtr)}}
}
static HEAP_TABLE:Mutex<(Option<HeapMethods>,bool)>=Mutex::new((None,false));
static HEAP_ON:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
fn active_heap()->Option<HeapMethods> {
    if !HEAP_ON.load(std::sync::atomic::Ordering::Acquire) {return None}
    HEAP_TABLE.lock().ok()?.0
}
fn start_heap()->Option<i32> {
    let mut table=HEAP_TABLE.lock().ok()?;
    if table.1 {return Some(0)}
    if let Some(methods)=table.0 {
        let code=unsafe{methods.start?(methods.context as HeapPtr)};
        if code!=0 {return Some(code)}
        HEAP_ON.store(true,std::sync::atomic::Ordering::Release);
    }
    table.1=true;
    Some(0)
}
fn stop_heap()->Option<()> {
    // The caller must quiesce setters before shutdown. Never stop a
    // generation with native snapshots still committed to shared slots.
    if LEASES.with(|cell| cell.borrow().values().any(|item| item.snapshot.is_some())) {
        return None;
    }
    let mut table=HEAP_TABLE.lock().ok()?;
    if table.1 {
        HEAP_ON.store(false,std::sync::atomic::Ordering::Release);
        if let Some(methods)=table.0 {
            if let Some(stop)=methods.stop {unsafe{stop(methods.context as HeapPtr)}}
        }
        table.1=false;
    }
    Some(())
}
unsafe fn control_heap(action:&str,address:usize)->Option<()> {
    if address==0 {return None}
    let mut table=HEAP_TABLE.lock().ok()?;
    if table.1 {return None}
    let ptr=address as *mut HeapMethods;
    match action {
        "read"=>unsafe {ptr.write_unaligned(table.0.unwrap_or(BASE_HEAP))},
        "install"=>{
            let m=unsafe{ptr.read_unaligned()};
            m.alloc?;m.free?;m.resize?;m.size_of?;m.round?;m.start?;
            // Restoring the built-in table returns to native storage classes.
            let original=m.alloc.map(|f|f as usize)==BASE_HEAP.alloc.map(|f|f as usize)
                && m.free.map(|f|f as usize)==BASE_HEAP.free.map(|f|f as usize)
                && m.resize.map(|f|f as usize)==BASE_HEAP.resize.map(|f|f as usize)
                && m.size_of.map(|f|f as usize)==BASE_HEAP.size_of.map(|f|f as usize)
                && m.round.map(|f|f as usize)==BASE_HEAP.round.map(|f|f as usize)
                && m.start.map(|f|f as usize)==BASE_HEAP.start.map(|f|f as usize)
                && m.stop.map(|f|f as usize)==BASE_HEAP.stop.map(|f|f as usize)
                && m.context==0;
            table.0=(!original).then_some(m);
        }
        _=>return None,
    }
    Some(())
}

// Snapshot the caller's input in a scoped native block before decoding it
// into a VM value. The native address never escapes into Kujo. Native
// refusal is an explicit input so the owner can enforce error precedence.
unsafe fn heap_input(heap: HeapMethods, p: *const u8, n: i32, mode: &str, retain: Option<&mut Lease>) -> Option<Value> {
    let mut terminated = false;
    let len = match mode {
        "utf8" => unsafe { std::ffi::CStr::from_ptr(p.cast()).to_bytes().len() },
        "boundedspan" => {
            terminated = n > 0 && unsafe { p.add(n as usize - 1).read() } == 0;
            let mut end = 0;
            while (n < 0 || end < n as usize) && unsafe { p.add(end).read() } != 0 {
                end += 1;
            }
            end
        }
        "units16span" if n >= 0 => {
            let mut i = 0;
            while i + 1 < n as usize && unsafe { p.add(i).cast::<u16>().read_unaligned() } != 0 {
                i += 2;
            }
            if i + 1 < n as usize { i } else { n as usize }
        }
        "units16" | "units16span" | "lease16z" if n < 0 => unsafe { measure_pairs(p)? },
        "leasez" if n < 0 => unsafe { std::ffi::CStr::from_ptr(p.cast()).to_bytes().len() },
        _ => usize::try_from(n).ok()?,
    };
    let suffix = match mode {
        "utf8" | "boundedspan" | "leasez" => 1,
        "units16" | "units16span" | "lease16z" => 2,
        _ => 0,
    };
    let Some((address, bytes)) = heap.allocate(len.checked_add(suffix)?.max(1)) else {
        return Some(Value::dict([("heap_failed".into(),Value::Int(i64::try_from(len).ok()?))].into_iter().collect()));
    };
    let mut snapshot = OwnedBlock::Custom {heap, address, bytes};
    let dest = snapshot.as_mut_ptr().cast::<u8>();
    unsafe { std::ptr::copy_nonoverlapping(p, dest, len); }
    let payload = unsafe { std::slice::from_raw_parts(dest, len) };
    if mode == "utf8" {
        return Some(Value::Str(std::str::from_utf8(payload).ok()?.to_owned().into()));
    }
    let value = Value::bytes(payload.to_vec());
    if let Some(lease) = retain {
        // Staged with the lease. The wrapper commits the slot only on success.
        lease.snapshot = Some(snapshot);
    }
    if mode == "boundedspan" {
        return Some(Value::Array(vec![value, Value::Int(i64::from(n)), Value::Bool(terminated)].into()));
    }
    Some(value)
}
