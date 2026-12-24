//! A bounded, effect-free map prefix for string transformations. Resolve implicit
//! locals once, then reuse slots instead of constructing a VM frame per string.
//! Nothing escapes a failed row. The regular VM handles that row and the tail.
use super::*;
use crate::bytecode::MutationBinding;
use crate::interpreter::native_functions::collections;

pub(super) fn prefix(vm: &VM, func: &Value, rows: &[Value], out: &mut Vec<Value>) {
    let _ = evaluate::<false>(vm, func, rows.iter().map(as_text), out, None);
}

// Only the pure, bounded subset can write directly to private JSON. A miss
// drops all bytes. No ordinary VM callback can run until speculation ends.
pub(super) fn encode(vm: &VM, func: &Value, rows: &[Value]) -> Option<String> {
    evaluate::<true>(vm, func, rows.iter().map(as_text), &mut Vec::new(), None)
}

fn as_text(v: &Value) -> Option<&str> {
    if let Value::Str(s) = v {
        Some(s.as_str())
    } else {
        None
    }
}

// Keep scratch space independent of batch length. A long individual
// string can exceed the page target, but is never split across callbacks.
// Only ASCII syntax splits UTF-8 spans. Leave raw controls (including
// pretty-printed whitespace) and unicode escapes to the full decoder.
const PAGE_ROWS: usize = 1024;
const PAGE_BYTES: usize = 64 << 10;
fn compact_pages(
    input: &str,
    mut page: impl FnMut(&str, &[usize], usize) -> Option<()>,
) -> Option<()> {
    let mut rest = input.strip_prefix("[\"")?;
    let mut text = String::with_capacity(input.len().min(PAGE_BYTES));
    let mut offsets = [0usize; PAGE_ROWS + 1];
    let mut count = 0;
    loop {
        // Scan once for either JSON syntax or an illegal raw control.
        let end = json_special(rest.as_bytes())?;
        if rest.as_bytes()[end] < 32 {
            return None;
        }
        text.push_str(&rest[..end]);
        let term = rest.as_bytes()[end];
        rest = &rest[end + 1..];
        if term == b'"' {
            count += 1;
            offsets[count] = text.len();
            if rest == "]" {
                return page(&text, &offsets[..=count], input.len());
            }
            if count == PAGE_ROWS || text.len() >= PAGE_BYTES {
                page(&text, &offsets[..=count], input.len() - rest.len())?;
                text.clear();
                count = 0;
            }
            rest = rest.strip_prefix(", \"").or_else(|| rest.strip_prefix(",\""))?;
        } else {
            text.push(match rest.as_bytes().first()? {
                b'n' => '\n',
                b'r' => '\r',
                b't' => '\t',
                b'"' => '"',
                b'\\' => '\\',
                b'/' => '/',
                b'b' => '\x08',
                b'f' => '\x0c',
                _ => return None,
            });
            rest = &rest[1..];
        }
    }
}

// Escaped strings borrow serde_json's reusable scratch buffer only until
// visit_str returns. Pack them into one stable allocation before evaluating.
pub(super) fn encode_strings(vm: &VM, func: &Value, input: &str, dest: &str) -> Option<String> {
    use serde::de::{DeserializeSeed, Deserializer, SeqAccess, Visitor};
    struct Rows(usize);
    struct Field<'a>(&'a mut String);

    impl<'de> DeserializeSeed<'de> for Field<'_> {
        type Value = ();
        fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<(), D::Error> {
            d.deserialize_str(self)
        }
    }
    impl<'de> Visitor<'de> for Field<'_> {
        type Value = ();
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("a string")
        }
        fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<(), E> {
            self.0.push_str(value);
            Ok(())
        }
    }
    impl<'de> Visitor<'de> for Rows {
        type Value = (String, Vec<usize>);
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("an array of strings")
        }
        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
            let mut text = String::with_capacity(self.0.min(8 << 20));
            let mut offsets = vec![0];
            while seq.next_element_seed(Field(&mut text))?.is_some() {
                offsets.push(text.len());
            }
            Ok((text, offsets))
        }
    }
    // Each plan borrows just one page. Only its private output survives
    // across pages. A late syntax miss must discard even completed pages.
    let mut json = Vec::new();
    let mut failed = false;
    let decoded = compact_pages(input, |text, offsets, consumed| {
        let count = (offsets.len() - 1).saturating_mul(input.len()).div_ceil(consumed);
        let rows = offsets.windows(2).map(|w| text.get(w[0]..w[1]));
        if evaluate_page::<true>(vm, func, rows, &mut Vec::new(), Some(dest), &mut json, count)
            .is_none()
        {
            failed = true;
            return None;
        }
        Some(())
    });
    if failed {
        return None;
    }
    if decoded.is_some() {
        json.push(b']');
        return String::from_utf8(json).ok();
    }
    drop(json);
    let mut decoder = serde_json::Deserializer::from_str(input);
    let (text, offsets) = decoder.deserialize_seq(Rows(input.len())).ok()?;
    decoder.end().ok()?;
    let rows = offsets.windows(2).map(|w| text.get(w[0]..w[1]));
    evaluate::<true>(vm, func, rows, &mut Vec::new(), Some(dest))
}

// Most fields have ASCII boundaries. Fall back to Unicode whitespace
// semantics if trimming exposes a non-ASCII edge (including NBSP).
#[inline]
fn trim_field(mut s: &str) -> &str {
    while let [b' ' | 9..=13, ..] = s.as_bytes() {
        s = &s[1..];
    }
    while let [.., b' ' | 9..=13] = s.as_bytes() {
        s = &s[..s.len() - 1];
    }
    match s.as_bytes() {
        [128..=255, ..] | [.., 128..=255] => s.trim(),
        _ => s,
    }
}

fn evaluate<'a, const JSON: bool>(
    vm: &VM,
    func: &'a Value,
    rows: impl ExactSizeIterator<Item = Option<&'a str>>,
    out: &mut Vec<Value>,
    pending: Option<&str>,
) -> Option<String> {
    let mut json = Vec::new();
    let count = rows.len();
    evaluate_page::<JSON>(vm, func, rows, out, pending, &mut json, count)?;
    if JSON {
        json.push(b']');
        String::from_utf8(json).ok()
    } else {
        None
    }
}

fn reserve_output(json: &mut Vec<u8>, estimate: usize) {
    let target = estimate.saturating_add(estimate / 8).min(8 << 20);
    json.reserve_exact(target.saturating_sub(json.len()));
}

fn evaluate_page<'a, const JSON: bool>(
    vm: &VM,
    func: &'a Value,
    rows: impl ExactSizeIterator<Item = Option<&'a str>>,
    out: &mut Vec<Value>,
    pending: Option<&str>,
    json: &mut Vec<u8>,
    estimated_rows: usize,
) -> Option<()> {
    if rows.len() == 0
        || vm.interpreter.task_cancellation.is_some()
        || measurement::is_enabled()
        || std::env::var_os("DEBUG_VM").is_some()
    {
        return None;
    }
    let Value::BytecodeFunction { chunk, captured, .. } = func else { return None };
    if !captured.is_empty()
        || chunk.lexical_self.is_some()
        || chunk.is_async
        || chunk.is_generator
        || chunk.local_count > 128
        || chunk.instructions.len() > 512
        || chunk.call_metadata().has_try
    {
        return None;
    }
    let [(Some(param), false)] = chunk.parameter_bindings() else { return None };
    let Some(mut plan) = Plan::new(chunk) else { return None };
    // The fused JSON source is a real global in the ordinary execution.
    // Never hide an assignment to it inside a callback.
    if pending.is_some_and(|n| plan.names.contains(&n)) {
        return None;
    }
    let _depth = runtime_limits::CallbackBridgeGuard::enter().ok()?;
    let count = rows.len();
    let first = json.is_empty();
    plan.json = std::mem::take(json);
    if JSON && first {
        plan.json.reserve(count.min(64) * 96);
        plan.json.push(b'[');
    }
    // Private globals cannot change during this effect-free prefix. Shared
    // VMs must still check bindings at every row boundary.
    let private = vm.private_globals();
    for (i, row) in rows.enumerate() {
        let row = row?;
        // Only local values and pure builtins are used while holding the
        // snapshot lock. Do not retain a guard across rows or during fallback.
        let _guard = if i == 0 || !private {
            let env = vm.globals.try_lock().ok()?;
            if env.has_live_capture()
                || plan.names.iter().any(|n| env.contains_binding(n))
                || plan
                    .natives
                    .iter()
                    .any(|n| !env.module_native_is_unshadowed(n) && env.contains_binding(n))
            {
                return None;
            }
            Some(env)
        } else {
            None
        };
        if JSON && (i != 0 || !first) {
            plan.json.push(b',');
        }
        let result = plan.run::<JSON>(*param, row)?;
        // Estimate output from the first page of rows instead of copying
        // multi-megabyte buffers through repeated geometric growth.
        if JSON && first && i == 63 && estimated_rows > 64 {
            let used = plan.json.len();
            let estimate = used.saturating_mul(estimated_rows).div_ceil(64);
            reserve_output(&mut plan.json, estimate);
        }
        if !JSON {
            out.push(result);
        }
    }
    *json = plan.json;
    Some(())
}

// Slices borrow the immutable input or constant pool. A range in the
// per-row parts buffer always refers to one split, even after later splits.
// Array snapshots carry a length: stale aliases must take normal VM fallback.
#[derive(Clone, Copy)]
enum Slot<'a> {
    Empty,
    Text(&'a str),
    Int(i64),
    Bool(bool),
    Parts(usize, usize),
    Output(usize),
    Record,
}

// Use the same bounded byte scan for split expressions and loop inputs.
// A single-byte UTF-8 separator is ASCII, so each match is a char boundary.
fn split_fields<'a>(
    parts: &mut Vec<(&'a str, &'a str, &'a str)>,
    text: &'a str,
    delimiter: &'a str,
) -> Option<Slot<'a>> {
    let lo = parts.len();
    if let [byte] = delimiter.as_bytes() {
        let mut start = 0;
        for end in memchr::memchr_iter(*byte, text.as_bytes()) {
            if parts.len() >= 4095 {
                return None;
            }
            parts.push((&text[start..end], text, delimiter));
            start = end + 1;
        }
        if parts.len() >= 4096 {
            return None;
        }
        parts.push((&text[start..], text, delimiter));
    } else {
        for field in text.split(delimiter) {
            if parts.len() >= 4096 {
                return None;
            }
            parts.push((field, text, delimiter));
        }
    }
    Some(Slot::Parts(lo, parts.len()))
}

impl Slot<'_> {
    fn scalar(self, cache: &mut [Option<Arc<String>>; 64]) -> Option<Value> {
        Some(match self {
            Self::Text(s) if s.len() <= 96 => {
                let bytes = s.as_bytes();
                let index = (s.len() * 7
                    + bytes.first().copied().unwrap_or(0) as usize
                    + bytes.last().copied().unwrap_or(0) as usize)
                    % cache.len();
                let cell = &mut cache[index];
                if !cell.as_ref().is_some_and(|old| old.as_str() == s) {
                    *cell = Some(Arc::new(s.to_owned()));
                }
                Value::Str(cell.as_ref()?.clone())
            }
            Self::Text(s) => Value::str(s.to_owned()),
            Self::Int(n) => Value::Int(n),
            Self::Bool(b) => Value::Bool(b),
            _ => return None,
        })
    }
}

// Local superinstructions keep the original instruction indices. A branch
// into the middle still executes that instruction normally. Never combine
// across a branch or an unresolved (possibly shadowed) native call.
#[derive(Clone, Copy)]
enum Quick {
    Normal,
    Output(usize),
    Next(usize, usize, usize, usize),
    NextNonempty(usize, usize, usize, usize),
    Increment(usize, i64),
    Trim(usize, usize),
    TrimAt(usize, usize, usize),
    LengthTest(usize, i64, bool),
    EmptyTest(usize, bool),
    Copy(usize, usize),
    Literal(usize, usize),
    Split(usize, usize, usize),
    Partition(usize),
    SplitLoop(usize, usize, usize, usize),
    TrimJoinedSuffix(usize, usize, usize, usize),
    AppendFields(usize, usize, usize, usize),
}
fn lower(c: &BytecodeChunk, slots: &[usize]) -> Vec<Quick> {
    use OpCode::*;
    let code = &c.instructions;
    let local = |i: usize| match code.get(i)? {
        LoadLocal(s) | DefineLocal(s) | StoreLocal(s) => Some(*s),
        LoadVar(_) | StoreVar(_) if slots[i] != usize::MAX => Some(slots[i]),
        _ => None,
    };
    let native = |i: usize, n: &str| {
        slots[i] == usize::MAX && matches!(&code[i],LoadGlobal(k)|LoadVar(k) if k==n)
    };
    let mut quick = vec![Quick::Normal; code.len()];
    for i in 0..code.len() {
        if let [MakeArray(0), StoreVar(_) | StoreLocal(_) | DefineLocal(_), Pop, ..] = &code[i..] {
            if let Some(dest) = local(i + 1) {
                quick[i] = Quick::Output(dest);
                continue;
            }
        }
        if let [LoadConst(k), StoreVar(_) | StoreLocal(_) | DefineLocal(_), Pop, ..] = &code[i..] {
            if let Some(dest) = local(i + 1) {
                quick[i] = Quick::Literal(*k, dest);
                continue;
            }
        }
        let Some(src) = local(i) else { continue };
        if !matches!(code[i], LoadVar(_) | LoadLocal(_)) {
            continue;
        }
        let tail = &code[i + 1..];
        let store = |j: usize| matches!(code[j], StoreLocal(_) | DefineLocal(_) | StoreVar(_));
        quick[i] = match tail {
            [StoreVar(_) | StoreLocal(_) | DefineLocal(_), Pop, ..] => {
                let Some(dest) = local(i + 1) else { continue };
                Quick::Copy(src, dest)
            }
            // split already returns an iterable array. Consume the checked
            // normalization and zero index stores without stack round trips.
            [LoadConst(k), _, Call(2), _, Call(1), StoreLocal(iter), Pop, LoadConst(zero), StoreLocal(index), Pop, ..]
                if native(i + 2, "split")
                    && native(i + 4, "__vm_for_iterable")
                    && matches!(c.constants.get(*zero), Some(Constant::Int(0))) =>
            {
                Quick::SplitLoop(src, *k, *iter, *index)
            }
            [LoadConst(k), _, Call(2), _, Pop, ..] if native(i + 2, "split") && store(i + 4) => {
                let Some(dest) = local(i + 4) else { continue };
                Quick::Split(src, *k, dest)
            }
            // join(slice(parts, start, len(parts)), original_separator)
            // is one contiguous suffix. Keep the original byte offsets.
            [LoadConst(start), LoadVar(_) | LoadLocal(_), _, Call(1), _, Call(3), LoadConst(sep), _, Call(2), _, Call(1), _, Pop, ..]
                if local(i + 2) == Some(src)
                    && native(i + 3, "len")
                    && native(i + 5, "slice")
                    && native(i + 8, "join")
                    && native(i + 10, "trim")
                    && store(i + 12) =>
            {
                let (Some(dest), Some(Constant::Int(start))) =
                    (local(i + 12), c.constants.get(*start))
                else {
                    continue;
                };
                let Ok(start) = usize::try_from(*start) else { continue };
                Quick::TrimJoinedSuffix(src, start, *sep, dest)
            }
            // A pair of local text fields can be encoded directly at a
            // checked append. Reject different targets and unsorted keys.
            [LoadLocal(_) | LoadVar(_), LoadLocal(_) | LoadVar(_), MakeDictWithKeys(keys), _, TryAppendAssign(MutationBinding::Named(target), end), ..]
                if matches!(&code[i],LoadVar(name) if name==target)
                    && (native(i + 4, "push") || native(i + 4, "append"))
                    && keys.len() == 2
                    && keys[0] < keys[1] =>
            {
                let (Some(a), Some(b)) = (local(i + 1), local(i + 2)) else { continue };
                Quick::AppendFields(src, a, b, *end)
            }
            [LoadLocal(_) | LoadVar(_), ForNext(end), _, Pop, ..] if store(i + 3) => {
                let (Some(index), Some(dest)) = (local(i + 1), local(i + 3)) else { continue };
                Quick::Next(src, index, dest, *end)
            }
            [LoadConst(k), Add, _, Pop, ..] if store(i + 3) && local(i + 3) == Some(src) => {
                let Some(Constant::Int(n)) = c.constants.get(*k) else { continue };
                Quick::Increment(src, *n)
            }
            [_, Call(1), _, Pop, ..] if native(i + 1, "trim") && store(i + 3) => {
                let Some(dest) = local(i + 3) else { continue };
                Quick::Trim(src, dest)
            }
            [LoadConst(k), IndexGet, _, Call(1), _, Pop, ..]
                if native(i + 3, "trim") && store(i + 5) =>
            {
                let Some(Constant::Int(n)) = c.constants.get(*k) else { continue };
                let (Ok(idx), Some(dest)) = (usize::try_from(*n), local(i + 5)) else { continue };
                Quick::TrimAt(src, idx, dest)
            }
            [_, Call(1), LoadConst(k), cmp @ (Equal | GreaterThan), ..] if native(i + 1, "len") => {
                let Some(Constant::Int(n)) = c.constants.get(*k) else { continue };
                Quick::LengthTest(src, *n, matches!(cmp, Equal))
            }
            [LoadConst(k), cmp @ (Equal | NotEqual), ..] if matches!(c.constants.get(*k),Some(Constant::String(s)) if s.is_empty()) => {
                Quick::EmptyTest(src, matches!(cmp, Equal))
            }
            _ => Quick::Normal,
        };
    }
    // Fuse only a complete, empty else path back to this loop, with
    // distinct iterator/index storage. Other branch entry points stay valid.
    for i in 0..code.len().saturating_sub(14) {
        let Quick::Next(iter, index, raw, _) = quick[i] else { continue };
        let Quick::Trim(source, clean) = quick[i + 5] else { continue };
        let Quick::EmptyTest(test, false) = quick[i + 10] else { continue };
        let [JumpIfFalse(skip), Pop, ..] = &code[i + 13..] else { continue };
        if source == raw
            && test == clean
            && iter != index
            && ![iter, index].contains(&raw)
            && ![iter, index].contains(&clean)
            && matches!(code.get(*skip), Some(Pop))
            && matches!(quick.get(skip + 1), Some(Quick::Increment(slot, 1)) if *slot == index)
            && matches!(code.get(skip + 6), Some(JumpBack(target)) if *target == i)
        {
            quick[i] = Quick::NextNonempty(iter, index, raw, clean);
        }
    }
    quick
}

// Retain all original entry points for branches into a lowered sequence.
// A trim followed by an empty check can branch from the borrowed slice.
#[inline]
fn store_trimmed<'a>(
    quick: &[Quick],
    code: &[OpCode],
    ip: &mut usize,
    locals: &mut [Slot<'a>],
    stack: &mut Vec<Slot<'a>>,
    dest: usize,
    text: &'a str,
) -> Option<()> {
    let value = trim_field(text);
    *locals.get_mut(dest)? = Slot::Text(value);
    if let Some(&Quick::EmptyTest(s, eq)) = quick.get(*ip) {
        if s == dest {
            *ip += 3;
            branch(code, ip, stack, value.is_empty() == eq);
            // A conditional assignment often copies the trimmed value.
            // Only follow the actual successor, retaining other entry points.
            if let Some(&Quick::Copy(from, to)) = quick.get(*ip) {
                if from == dest {
                    *locals.get_mut(to)? = Slot::Text(value);
                    *ip += 3;
                }
            }
        }
    }
    Some(())
}

#[inline]
fn branch(code: &[OpCode], ip: &mut usize, stack: &mut Vec<Slot<'_>>, yes: bool) {
    if let Some([OpCode::JumpIfFalse(end), OpCode::Pop, ..]) = code.get(*ip..) {
        if matches!(code.get(*end), Some(OpCode::Pop)) {
            *ip = if yes { *ip + 2 } else { *end + 1 };
            return;
        }
    }
    stack.push(Slot::Bool(yes));
}

// A word test can have false positives from borrowing across lanes.
// Resolve the precise byte before slicing, including on UTF-8 boundaries.
#[inline]
fn json_special(bytes: &[u8]) -> Option<usize> {
    let special = |b: &u8| matches!(*b, 0..=31 | b'"' | b'\\');
    let (blocks, tail) = bytes.as_chunks::<8>();
    for (i, block) in blocks.iter().enumerate() {
        let x = u64::from_ne_bytes(*block);
        let lt = |v: u64, n: u64| v.wrapping_sub(n) & !v;
        let q = x ^ 0x2222_2222_2222_2222;
        let slash = x ^ 0x5c5c_5c5c_5c5c_5c5c;
        if (lt(x, 0x2020_2020_2020_2020)
            | lt(q, 0x0101_0101_0101_0101)
            | lt(slash, 0x0101_0101_0101_0101))
            & 0x8080_8080_8080_8080
            != 0
        {
            if let Some(j) = block.iter().position(special) {
                return Some(i * 8 + j);
            }
        }
    }
    tail.iter().position(special).map(|j| blocks.len() * 8 + j)
}

#[inline]
fn append_text(buf: &mut Vec<u8>, s: &str) -> Option<()> {
    if json_special(s.as_bytes()).is_some() {
        return serde_json::to_writer(buf, s).ok();
    }
    buf.push(b'"');
    buf.extend_from_slice(s.as_bytes());
    buf.push(b'"');
    Some(())
}

type Layout<'a> = Option<(&'a [Arc<str>], Vec<Vec<u8>>)>;
fn prefixes<'a, 'b>(layout: &'b mut Layout<'a>, keys: &'a [Arc<str>]) -> Option<&'b [Vec<u8>]> {
    if layout.is_none() {
        if !keys.windows(2).all(|p| p[0] < p[1]) {
            return None;
        }
        let mut prefixes = Vec::with_capacity(keys.len());
        for (i, key) in keys.iter().enumerate() {
            let mut bytes = vec![if i == 0 { b'{' } else { b',' }];
            serde_json::to_writer(&mut bytes, key.as_ref()).ok()?;
            bytes.push(b':');
            prefixes.push(bytes);
        }
        *layout = Some((keys, prefixes));
    }
    let (expected, prefixes) = layout.as_ref()?;
    if !std::ptr::eq(*expected, keys) {
        return None;
    }
    Some(prefixes)
}

// A guarded first field and a rejoined remainder need just one search.
// Match data flow and both successors of every branch. Keep the original
// instructions intact for other entry points and ordinary VM fallback.
struct Partition<'a> {
    source: usize,
    separator: u8,
    fields: usize,
    default: &'a str,
    key: usize,
    head: usize,
    tail: usize,
    end: usize,
}

impl<'a> Partition<'a> {
    fn detect(c: &'a BytecodeChunk, q: &[Quick], i: usize) -> Option<Self> {
        use OpCode::*;
        let code = &c.instructions;
        let string = |k: usize| match c.constants.get(k)? {
            Constant::String(s) => Some(s.as_str()),
            _ => None,
        };
        // Each if leaves a Pop on both edges and a jump over the else arm.
        let arms = |test: usize| {
            let [JumpIfFalse(other), Pop, ..] = code.get(test..)? else { return None };
            let Jump(end) = code.get(other.checked_sub(1)?)? else { return None };
            matches!(code.get(*other), Some(Pop)).then_some((test + 2, other + 1, *end))
        };
        let Quick::Split(source, sep, fields) = q[i] else { return None };
        let [separator] = string(sep)?.as_bytes() else { return None };
        let Quick::Literal(k, key) = *q.get(i + 6)? else { return None };
        let Quick::LengthTest(a, 1, false) = *q.get(i + 9)? else { return None };
        let (read, empty, end) = arms(i + 14)?;
        let Quick::TrimAt(b, 0, head) = *q.get(read)? else { return None };
        let Quick::EmptyTest(h, false) = *q.get(read + 7)? else { return None };
        let (assign, skip, size) = arms(read + 10)?;
        let Quick::Copy(from, to) = *q.get(assign)? else { return None };
        let Quick::LengthTest(d, 2, true) = *q.get(size)? else { return None };
        let (single, many, done) = arms(size + 5)?;
        let Quick::TrimAt(e, 1, tail) = *q.get(single)? else { return None };
        let Quick::TrimJoinedSuffix(f, 1, join, out) = *q.get(many)? else { return None };
        if empty != end
            || skip != size
            || assign + 5 != size
            || single + 9 != many
            // The compiler may thread the single-field jump through
            // the outer branch's final jump to the same continuation.
            || many + 16 != end
            || (done != end && done != many + 14)
            || string(join)? != string(sep)?
            || [a, b, d, e, f] != [fields; 5]
            || h != head
            || from != head
            || to != key
            || tail != out
            || fields == key
            || fields == head
            || head == key
        {
            return None;
        }
        Some(Self {
            source,
            separator: *separator,
            fields,
            default: string(k)?,
            key,
            head,
            tail,
            end,
        })
    }

    #[inline]
    fn execute(&self, locals: &mut [Slot<'a>]) -> Option<usize> {
        let Slot::Text(text) = *locals.get(self.source)? else { return None };
        // Any subsequent observation of the unmaterialized array must bail.
        *locals.get_mut(self.fields)? = Slot::Empty;
        *locals.get_mut(self.key)? = Slot::Text(self.default);
        if let Some(at) = memchr::memchr(self.separator, text.as_bytes()) {
            let head = trim_field(&text[..at]);
            *locals.get_mut(self.head)? = Slot::Text(head);
            if !head.is_empty() {
                *locals.get_mut(self.key)? = Slot::Text(head);
            }
            *locals.get_mut(self.tail)? = Slot::Text(trim_field(&text[at + 1..]));
        }
        Some(self.end)
    }
}

struct Plan<'a> {
    quick: Vec<Quick>,
    partitions: Vec<Partition<'a>>,
    chunk: &'a BytecodeChunk,
    names: Vec<&'a str>,
    natives: Vec<&'a str>,
    slots: Vec<usize>,
    locals: Vec<Slot<'a>>,
    stack: Vec<Slot<'a>>,
    cache: [Option<Arc<String>>; 64],
    json: Vec<u8>,
    layout: Layout<'a>,
    // Both keys and the escaped first field of a two-column object.
    // Scoped to one immutable key layout and one evaluation.
    headers: [Option<(&'a str, Vec<u8>)>; 16],
    parts: Vec<(&'a str, &'a str, &'a str)>,
}

impl<'a> Plan<'a> {
    fn new(chunk: &'a BytecodeChunk) -> Option<Self> {
        let mut names = Vec::new();
        let mut natives = Vec::new();
        let code = &chunk.instructions;
        // Restrict speculation to string pipelines. Never specialize scalar
        // arithmetic callbacks that are eligible for native compilation.
        if !code
            .iter()
            .any(|op| matches!(op,OpCode::LoadVar(n)|OpCode::LoadGlobal(n) if n=="split"))
        {
            return None;
        }
        for op in code {
            if let OpCode::StoreVar(n) = op {
                if Interpreter::is_builtin_name(n) || n == &chunk.params[0] {
                    return None;
                }
                if !names.contains(&n.as_str()) {
                    names.push(n.as_str())
                }
            }
        }
        let mut slots = vec![0; code.len()];
        for (i, op) in code.iter().enumerate() {
            match op {
                OpCode::StoreVar(n) | OpCode::LoadVar(n) if names.contains(&n.as_str()) => {
                    slots[i] = chunk.local_count + names.iter().position(|s| *s == n.as_str())?;
                }
                OpCode::LoadVar(n) | OpCode::LoadGlobal(n) => {
                    if !matches!(
                        n.as_str(),
                        "trim"
                            | "split"
                            | "join"
                            | "slice"
                            | "len"
                            | "push"
                            | "append"
                            | "__vm_for_iterable"
                    ) || !Interpreter::is_builtin_name(n)
                        || !Interpreter::native_function_capabilities(n).is_empty()
                        || n == &chunk.params[0]
                    {
                        return None;
                    }
                    if !natives.contains(&n.as_str()) {
                        natives.push(n.as_str())
                    }
                    slots[i] = usize::MAX;
                }
                OpCode::StoreLocal(s)
                    if chunk
                        .local_binding_kinds
                        .get(*s)
                        .is_some_and(|k| *k != BytecodeBindingKind::Mutable) =>
                {
                    return None
                }
                _ => {}
            }
        }
        let locals = vec![Slot::Empty; chunk.local_count + names.len()];
        let mut quick = lower(chunk, &slots);
        let mut partitions = Vec::new();
        for i in 0..quick.len() {
            if let Some(plan) = Partition::detect(chunk, &quick, i) {
                quick[i] = Quick::Partition(partitions.len());
                partitions.push(plan);
            }
        }
        Some(Self {
            chunk,
            names,
            natives,
            quick,
            partitions,
            slots,
            locals,
            stack: Vec::with_capacity(12),
            cache: std::array::from_fn(|_| None),
            parts: Vec::new(),
            json: Vec::new(),
            layout: None,
            headers: std::array::from_fn(|_| None),
        })
    }

    fn run<const JSON: bool>(&mut self, param: usize, row: &'a str) -> Option<Value> {
        use OpCode::*;
        let c = self.chunk;
        let code = &c.instructions;
        let stack = &mut self.stack;
        let locals = &mut self.locals;
        let parts = &mut self.parts;
        parts.clear();
        let mut output = None;
        let mut emitted = 0;
        let mut record = None;
        locals.fill(Slot::Empty);
        *locals.get_mut(param)? = Slot::Text(row);
        stack.clear();
        // A length guard often jumps straight to a trimmed field read.
        // Follow the actual successor and reuse the validated range.
        let guard = |ip: &mut usize,
                     locals: &mut [Slot<'a>],
                     stack: &mut Vec<Slot<'a>>,
                     s: usize,
                     n: i64,
                     eq: bool,
                     fields: &[(&'a str, &'a str, &'a str)]| {
            let len = fields.len() as i64;
            branch(code, ip, stack, if eq { len == n } else { len > n });
            if let Some(&Quick::TrimAt(from, index, to)) = self.quick.get(*ip) {
                if from == s {
                    *ip += 7;
                    store_trimmed(&self.quick, code, ip, locals, stack, to, fields.get(index)?.0)?;
                }
            }
            Some(())
        };
        let mut ip = 0;
        // Bound speculative work even for an unrecognized or long loop.
        let mut steps = 0;
        while steps < 2048 {
            steps += 1;
            let pos = ip;
            let op = code.get(pos)?;
            ip += 1;
            if record.is_some() && !matches!(op, LoadGlobal(_) | LoadVar(_) | Return) {
                return None;
            }
            match self.quick[pos] {
                Quick::Normal => {}
                Quick::Output(dest) => {
                    if output.is_some() {
                        return None;
                    }
                    if JSON {
                        self.json.push(b'[');
                    }
                    output = Some(Vec::new());
                    *locals.get_mut(dest)? = Slot::Output(0);
                    ip += 2;
                    continue;
                }
                Quick::Copy(src, dest) => {
                    let value = *locals.get(src)?;
                    if matches!(value, Slot::Empty) {
                        return None;
                    }
                    *locals.get_mut(dest)? = value;
                    ip += 2;
                    continue;
                }
                Quick::Literal(k, dest) => {
                    *locals.get_mut(dest)? = match c.constants.get(k)? {
                        Constant::String(v) => Slot::Text(v),
                        Constant::Int(v) => Slot::Int(*v),
                        _ => return None,
                    };
                    ip += 2;
                    continue;
                }
                Quick::SplitLoop(src, k, iter, index) => {
                    let (Slot::Text(t), Constant::String(delimiter)) =
                        (*locals.get(src)?, c.constants.get(k)?)
                    else {
                        return None;
                    };
                    *locals.get_mut(iter)? = split_fields(parts, t, delimiter)?;
                    *locals.get_mut(index)? = Slot::Int(0);
                    ip += 10;
                    continue;
                }
                Quick::Partition(index) => {
                    ip = self.partitions.get(index)?.execute(locals)?;
                    continue;
                }
                Quick::Split(src, k, dest) => {
                    let (Slot::Text(t), Constant::String(delimiter)) =
                        (*locals.get(src)?, c.constants.get(k)?)
                    else {
                        return None;
                    };
                    let lo = parts.len();
                    *locals.get_mut(dest)? = split_fields(parts, t, delimiter)?;
                    ip += 5;
                    // Consume a following default assignment and length guard
                    // without re-entering dispatch. Never skip a write to dest.
                    if let Some(&Quick::Literal(k, d)) = self.quick.get(ip) {
                        if let Some(Constant::String(value)) = c.constants.get(k) {
                            *locals.get_mut(d)? = Slot::Text(value);
                            ip += 3;
                        }
                    }
                    if let Some(&Quick::LengthTest(s, n, eq)) = self.quick.get(ip) {
                        if s == dest {
                            let Slot::Parts(_, hi) = *locals.get(dest)? else { return None };
                            ip += 5;
                            guard(&mut ip, locals, stack, s, n, eq, &parts[lo..hi])?;
                        }
                    }
                    continue;
                }
                Quick::TrimJoinedSuffix(src, start, k, dest) => {
                    let (Slot::Parts(lo, hi), Constant::String(sep)) =
                        (*locals.get(src)?, c.constants.get(k)?)
                    else {
                        return None;
                    };
                    let text = if start >= hi - lo {
                        ""
                    } else {
                        let (first, source, delim) = parts[lo + start];
                        if delim != sep.as_str() {
                            return None;
                        }
                        let last = parts[hi - 1].0;
                        let from =
                            (first.as_ptr() as usize).checked_sub(source.as_ptr() as usize)?;
                        let to = (last.as_ptr() as usize).checked_sub(source.as_ptr() as usize)?
                            + last.len();
                        trim_field(source.get(from..to)?)
                    };
                    *locals.get_mut(dest)? = Slot::Text(text);
                    ip += 13;
                    continue;
                }
                Quick::AppendFields(src, a, b, end) if JSON => {
                    let (Slot::Output(n), Slot::Text(x), Slot::Text(y)) =
                        (*locals.get(src)?, *locals.get(a)?, *locals.get(b)?)
                    else {
                        return None;
                    };
                    if n != emitted || record.is_some() {
                        return None;
                    }
                    let MakeDictWithKeys(keys) = code.get(pos + 3)? else { return None };
                    let prefixes = prefixes(&mut self.layout, keys)?;
                    if emitted != 0 {
                        self.json.push(b',');
                    }
                    if x.len() <= 32 && prefixes[0].len() + prefixes[1].len() <= 128 {
                        // Verify by content even on hash collisions. A miss writes
                        // straight into the output and retains only the small header.
                        let bytes = x.as_bytes();
                        let index = (7 * bytes.len()
                            + usize::from(bytes.first().copied().unwrap_or(0))
                            + usize::from(bytes.last().copied().unwrap_or(0)))
                            & 15;
                        let header = &mut self.headers[index];
                        if let Some((_, bytes)) = header.as_ref().filter(|(key, _)| *key == x) {
                            self.json.extend_from_slice(bytes);
                        } else {
                            let start = self.json.len();
                            self.json.extend_from_slice(&prefixes[0]);
                            serde_json::to_writer(&mut self.json, x).ok()?;
                            self.json.extend_from_slice(&prefixes[1]);
                            let mut bytes = header.take().map(|(_, b)| b).unwrap_or_default();
                            bytes.clear();
                            bytes.extend_from_slice(&self.json[start..]);
                            *header = Some((x, bytes));
                        }
                    } else {
                        self.json.extend_from_slice(&prefixes[0]);
                        serde_json::to_writer(&mut self.json, x).ok()?;
                        self.json.extend_from_slice(&prefixes[1]);
                    }
                    append_text(&mut self.json, y)?;
                    self.json.push(b'}');
                    emitted += 1;
                    *locals.get_mut(src)? = Slot::Output(emitted);
                    ip = end;
                    // A conditional append can jump directly to its loop
                    // increment. Keep both original entry points executable.
                    if let Some(Jump(target)) = code.get(ip) {
                        steps += 1;
                        ip = *target;
                    }
                    if let Some(&Quick::Increment(slot, delta)) = self.quick.get(ip) {
                        if let Some(JumpBack(target)) = code.get(ip + 5) {
                            steps += 1;
                            let Slot::Int(index) = locals.get_mut(slot)? else { return None };
                            *index = index.checked_add(delta)?;
                            ip = *target;
                        }
                    }
                    continue;
                }
                Quick::AppendFields(..) => {}
                Quick::NextNonempty(iter, index, raw, clean) => {
                    let (Slot::Parts(lo, hi), Slot::Int(mut i)) =
                        (*locals.get(iter)?, *locals.get(index)?)
                    else {
                        return None;
                    };
                    let ForNext(end) = code.get(pos + 2)? else { return None };
                    loop {
                        let Some(item) = parts[lo..hi].get(usize::try_from(i).ok()?) else {
                            ip = *end;
                            break;
                        };
                        let trimmed = trim_field(item.0);
                        *locals.get_mut(raw)? = Slot::Text(item.0);
                        *locals.get_mut(clean)? = Slot::Text(trimmed);
                        if !trimmed.is_empty() {
                            ip = pos + 15;
                            break;
                        }
                        // Charge the increment and following Next separately.
                        steps += 2;
                        if steps > 2048 {
                            return None;
                        }
                        i = i.checked_add(1)?;
                    }
                    *locals.get_mut(index)? = Slot::Int(i);
                    // The successor can be either the loop body or its exit.
                    // Execute only the checked operation at the selected PC,
                    // after publishing the final index and charging its step.
                    if let Some(&Quick::Partition(id)) = self.quick.get(ip) {
                        steps += 1;
                        if steps > 2048 {
                            return None;
                        }
                        ip = self.partitions.get(id)?.execute(locals)?;
                    }
                    continue;
                }
                Quick::Next(a, b, d, end) => {
                    let (Slot::Parts(lo, hi), Slot::Int(i)) = (*locals.get(a)?, *locals.get(b)?)
                    else {
                        return None;
                    };
                    if let Some(item) = parts[lo..hi].get(usize::try_from(i).ok()?) {
                        *locals.get_mut(d)? = Slot::Text(item.0);
                        ip += 4;
                        if let Some(&Quick::Trim(src, dest)) = self.quick.get(ip) {
                            if src == d {
                                ip += 5;
                                store_trimmed(
                                    &self.quick,
                                    code,
                                    &mut ip,
                                    locals,
                                    stack,
                                    dest,
                                    item.0,
                                )?;
                            }
                        }
                    } else {
                        ip = end;
                    }
                    continue;
                }
                Quick::Increment(s, n) => {
                    let Slot::Int(v) = locals.get_mut(s)? else { return None };
                    *v = v.checked_add(n)?;
                    ip += 4;
                    if let Some(JumpBack(target) | Jump(target)) = code.get(ip) {
                        ip = *target;
                    }
                    continue;
                }
                Quick::Trim(s, d) => {
                    let Slot::Text(t) = *locals.get(s)? else { return None };
                    ip += 4;
                    store_trimmed(&self.quick, code, &mut ip, locals, stack, d, t)?;
                    continue;
                }
                Quick::TrimAt(s, k, d) => {
                    let Slot::Parts(lo, hi) = *locals.get(s)? else { return None };
                    ip += 6;
                    store_trimmed(
                        &self.quick,
                        code,
                        &mut ip,
                        locals,
                        stack,
                        d,
                        parts[lo..hi].get(k)?.0,
                    )?;
                    continue;
                }
                Quick::LengthTest(s, n, eq) => {
                    let Slot::Parts(lo, hi) = *locals.get(s)? else { return None };
                    ip += 4;
                    guard(&mut ip, locals, stack, s, n, eq, &parts[lo..hi])?;
                    continue;
                }
                Quick::EmptyTest(s, eq) => {
                    let Slot::Text(t) = *locals.get(s)? else { return None };
                    ip += 2;
                    branch(code, &mut ip, stack, t.is_empty() == eq);
                    continue;
                }
            }
            match op {
                LoadConst(k) => stack.push(match c.constants.get(*k)? {
                    Constant::String(text) => Slot::Text(text),
                    Constant::Int(n) => Slot::Int(*n),
                    _ => return None,
                }),
                LoadLocal(_) | LoadVar(_) if self.slots[pos] != usize::MAX => {
                    let slot = if let LoadLocal(i) = op { *i } else { self.slots[pos] };
                    let value = locals.get(slot)?;
                    if matches!(value, Slot::Empty) {
                        return None;
                    }
                    stack.push(*value);
                }
                StoreVar(_) | DefineLocal(_) | StoreLocal(_) => {
                    let slot = match op {
                        DefineLocal(i) | StoreLocal(i) => *i,
                        _ => self.slots[pos],
                    };
                    if !matches!(code.get(ip), Some(Pop)) {
                        return None;
                    }
                    ip += 1;
                    *locals.get_mut(slot)? = stack.pop()?;
                }
                LoadVar(n) | LoadGlobal(n) => {
                    if matches!(n.as_str(), "push" | "append") {
                        let TryAppendAssign(binding, end) = code.get(ip)? else { return None };
                        let slot = match binding {
                            MutationBinding::Named(key) => {
                                c.local_count
                                    + self.names.iter().position(|s| *s == key.as_str())?
                            }
                            MutationBinding::Local(k)
                                if c.local_binding_kinds.get(*k)
                                    == Some(&BytecodeBindingKind::Mutable) =>
                            {
                                *k
                            }
                            _ => return None,
                        };
                        // Only a freshly constructed scalar record can be appended.
                        // It has fixed depth, and must be consumed immediately.
                        let (Slot::Record, Slot::Output(len)) = (stack.pop()?, stack.pop()?) else {
                            return None;
                        };
                        let dest = locals.get_mut(slot)?;
                        let values: &mut Vec<Value> = output.as_mut()?;
                        if !matches!(*dest,Slot::Output(n) if n == len && len == emitted) {
                            return None;
                        }
                        let item = record.take()?;
                        if !JSON {
                            values.push(item);
                        }
                        emitted += 1;
                        *dest = Slot::Output(len + 1);
                        ip = *end;
                        continue;
                    }
                    let Call(argc) = code.get(ip)? else { return None };
                    ip += 1;
                    let base = stack.len().checked_sub(*argc)?;
                    let args = &stack[base..];
                    let value = match (n.as_str(), args) {
                        ("__vm_for_iterable", [Slot::Parts(..)]) => continue,
                        ("len", [Slot::Parts(lo, hi)]) => Slot::Int((hi - lo) as i64),
                        ("trim", [Slot::Text(text)]) => Slot::Text(text.trim()),
                        ("split", [Slot::Text(text), Slot::Text(delim)]) => {
                            split_fields(parts, text, delim)?
                        }
                        ("slice", [Slot::Parts(start, end), Slot::Int(a), Slot::Int(b)]) => {
                            let (lo, hi) = collections::normalize_slice_bounds(end - start, *a, *b);
                            Slot::Parts(start + lo, start + hi)
                        }
                        ("join", [Slot::Parts(lo, hi), Slot::Text(separator)]) => {
                            if lo == hi {
                                Slot::Text("")
                            } else {
                                let (first, source, delimiter) = parts[*lo];
                                if delimiter != *separator {
                                    return None;
                                }
                                // Joining a contiguous slice by its own separator
                                // recovers the original text, including empty fields.
                                let last = parts[hi - 1].0;
                                let from = (first.as_ptr() as usize)
                                    .checked_sub(source.as_ptr() as usize)?;
                                let to = (last.as_ptr() as usize)
                                    .checked_sub(source.as_ptr() as usize)?
                                    + last.len();
                                Slot::Text(source.get(from..to)?)
                            }
                        }
                        _ => return None,
                    };
                    stack.truncate(base);
                    stack.push(value);
                }
                MakeArray(0) if output.is_none() => {
                    if JSON {
                        self.json.push(b'[');
                    }
                    output = Some(Vec::new());
                    stack.push(Slot::Output(0));
                }
                MakeDictWithKeys(keys) if record.is_none() => {
                    let base = stack.len().checked_sub(keys.len())?;
                    if JSON {
                        // Exactly one accumulator and an immediate append are
                        // required. Never publish a discarded or stale record.
                        if output.is_none() || keys.is_empty() || keys.len() > 16 {
                            return None;
                        }
                        let prefixes = prefixes(&mut self.layout, keys)?;
                        if emitted != 0 {
                            self.json.push(b',');
                        }
                        for (prefix, field) in prefixes.iter().zip(&stack[base..]) {
                            self.json.extend_from_slice(prefix);
                            match field {
                                Slot::Text(v) => serde_json::to_writer(&mut self.json, v).ok()?,
                                Slot::Int(v) => serde_json::to_writer(&mut self.json, v).ok()?,
                                Slot::Bool(v) => serde_json::to_writer(&mut self.json, v).ok()?,
                                _ => return None,
                            }
                        }
                        self.json.push(b'}');
                        record = Some(Value::Null);
                    } else {
                        let values = stack[base..]
                            .iter()
                            .copied()
                            .map(|v| v.scalar(&mut self.cache))
                            .collect::<Option<Vec<_>>>()?;
                        record =
                            Some(Value::FixedDict { keys: keys.clone(), values: Arc::new(values) });
                    }
                    stack.truncate(base);
                    stack.push(Slot::Record);
                }
                IndexGet | IndexGetInPlace(_) => {
                    let Slot::Int(idx) = stack.pop()? else { return None };
                    let obj =
                        if let IndexGetInPlace(s) = op { *locals.get(*s)? } else { stack.pop()? };
                    let Slot::Parts(lo, hi) = obj else { return None };
                    stack.push(Slot::Text(parts[lo..hi].get(usize::try_from(idx).ok()?)?.0));
                }
                ForNext(end) => {
                    let (Slot::Int(i), Slot::Parts(lo, hi)) = (stack.pop()?, stack.pop()?) else {
                        return None;
                    };
                    if let Some(v) = parts[lo..hi].get(usize::try_from(i).ok()?) {
                        stack.push(Slot::Text(v.0))
                    } else {
                        ip = *end
                    }
                }
                Equal | NotEqual => {
                    let equal = match (stack.pop()?, stack.pop()?) {
                        (Slot::Int(a), Slot::Int(b)) => a == b,
                        (Slot::Text(a), Slot::Text(b)) => a == b,
                        _ => return None,
                    };
                    stack.push(Slot::Bool(equal == matches!(op, Equal)));
                }
                Add | GreaterThan => {
                    let (Slot::Int(b), Slot::Int(a)) = (stack.pop()?, stack.pop()?) else {
                        return None;
                    };
                    stack.push(if matches!(op, Add) {
                        Slot::Int(a.checked_add(b)?)
                    } else {
                        Slot::Bool(a > b)
                    });
                }
                JumpIfFalse(end) => {
                    let Slot::Bool(truth) = stack.last()? else { return None };
                    if !truth {
                        ip = *end
                    }
                }
                Jump(end) | JumpBack(end) => ip = *end,
                Pop => {
                    stack.pop()?;
                }
                Return => {
                    if JSON && output.is_none() && record.is_none() {
                        // A borrowed scalar has no array prefix to close. Escape
                        // it before the next row reuses the current input.
                        match stack.pop()? {
                            Slot::Text(v) => serde_json::to_writer(&mut self.json, v).ok()?,
                            Slot::Int(v) => serde_json::to_writer(&mut self.json, &v).ok()?,
                            Slot::Bool(v) => serde_json::to_writer(&mut self.json, &v).ok()?,
                            _ => return None,
                        }
                        return Some(Value::Null);
                    }
                    if JSON {
                        if !matches!(stack.pop()?,Slot::Output(n) if n == emitted)
                            || record.is_some()
                        {
                            return None;
                        }
                        self.json.push(b']');
                        return Some(Value::Null);
                    }
                    return match stack.pop()? {
                        Slot::Output(n) => output.filter(|v| v.len() == n).map(Value::array),
                        Slot::Record => record,
                        other => other.scalar(&mut self.cache),
                    };
                }
                _ => return None,
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compact_strings(input: &str) -> Option<(String, Vec<usize>)> {
        let mut text = String::new();
        let mut offsets = vec![0];
        compact_pages(input, |page, ends, _| {
            offsets.extend(ends[1..].iter().map(|n| n + text.len()));
            text.push_str(page);
            Some(())
        })?;
        Some((text, offsets))
    }

    #[test]
    fn map_bridge_json_scan_matches_scalar_at_every_alignment() {
        for len in 1..=33 {
            let mut bytes = vec![0xc3; len];
            for i in 0..len {
                for b in 0..=255 {
                    bytes[i] = b;
                    let expected = bytes.iter().position(|&v| v < 32 || v == b'"' || v == b'\\');
                    assert_eq!(json_special(&bytes), expected);
                }
                bytes[i] = 0xc3;
            }
        }
    }

    #[test]
    fn map_bridge_compact_strings_match_serde() {
        for raw in [r#"["","猫","x\\\"y","a\/b","\r\n\t\b\f"]"#, r#"["a", "b", ""]"#] {
            let (text, offsets) = compact_strings(raw).unwrap();
            let rows: Vec<_> = offsets.windows(2).map(|w| &text[w[0]..w[1]]).collect();
            assert_eq!(rows, serde_json::from_str::<Vec<String>>(raw).unwrap());
            // Corrupt every position in turn. Every accepted mutation
            // must still be valid JSON with the same decoded string values.
            for i in 0..raw.len() {
                for byte in [0, 1, 9, 10, 31, 32, b'"', b'\\', b']', b',', b'u', 127] {
                    let mut b = raw.as_bytes().to_vec();
                    b[i] = byte;
                    let Ok(s) = std::str::from_utf8(&b) else { continue };
                    if let Some((buf, idx)) = compact_strings(s) {
                        let actual: Vec<_> = idx.windows(2).map(|w| &buf[w[0]..w[1]]).collect();
                        assert_eq!(actual, serde_json::from_str::<Vec<String>>(s).unwrap());
                    }
                }
            }
        }
        for other in [r#"["\u0061"]"#, r#"["x",]"#, r#"["x"]0"#, r#"["x\"#] {
            assert!(compact_strings(other).is_none());
        }
    }

    #[test]
    fn map_bridge_split_boundaries_and_budget() {
        for sep in [":", "🌱", ""] {
            let mut parts = Vec::new();
            let text = ":a::🌱🌱b:";
            split_fields(&mut parts, text, sep).unwrap();
            assert_eq!(
                parts.iter().map(|p| p.0).collect::<Vec<_>>(),
                text.split(sep).collect::<Vec<_>>()
            );
        }
        let text = ":".repeat(4095);
        let mut parts = Vec::new();
        assert!(split_fields(&mut parts, &text, ":").is_some());
        assert_eq!(parts.len(), 4096);
        assert!(split_fields(&mut parts, "", ":").is_none());
    }

    #[test]
    fn map_bridge_string_blocks_match_json_escaping() {
        for pad in 0..16 {
            for byte in 0..=127u8 {
                for suffix in ["", "a🌱λ東京", "\\\n\""] {
                    let text = format!("{}{}{}", "a".repeat(pad), char::from(byte), suffix);
                    let mut bytes = Vec::new();
                    append_text(&mut bytes, &text).unwrap();
                    assert_eq!(bytes, serde_json::to_vec(&text).unwrap());
                }
            }
        }
    }

    #[test]
    fn map_bridge_borrowed_slices_keep_delimiters_and_fall_back_on_mismatch() {
        for (delimiter, expected) in [("🌱", Some("🌱b🌱")), ("-", None)] {
            let source = format!(
                r#"func tail(s) {{
                pieces := split(s, "🌱")
                return join(slice(pieces, 1, len(pieces)), "{delimiter}")
            }}
            return tail"#
            );
            let mut vm = VM::new();
            let ast = crate::parser::Parser::new(crate::lexer::tokenize(&source).unwrap()).parse();
            let f = vm.execute(crate::compiler::Compiler::new().compile(&ast).unwrap()).unwrap();
            let mut out = vec![];
            prefix(&vm, &f, &[Value::str("a🌱🌱b🌱".into())], &mut out);
            let batch = serde_json::to_string(&["a🌱🌱b🌱", "z🌱quote\"\n"]).unwrap();
            assert_eq!(
                encode_strings(&vm, &f, &batch, "input"),
                expected.map(|s| serde_json::to_string(&[s, "quote\"\n"]).unwrap())
            );
            match expected {
                Some(s) => assert!(matches!(&out[..],[Value::Str(v)] if v.as_str()==s)),
                None => assert!(out.is_empty()),
            }
        }
    }

    #[test]
    fn map_bridge_string_slots_preserve_output_and_stop_before_shadowed_calls() {
        let src = r#"func fields(input) {
            result := []
            for token in split(input, ";") {
                clean := trim(token)
                if clean != "" {
                    bits := split(clean, "=")
                    key := "default"
                    if len(bits) > 1 {
                        first := trim(bits[0])
                        if first != "" { key = first }
                        if len(bits) == 2 { clean = trim(bits[1]) }
                        else { clean = trim(join(slice(bits,1,len(bits)),"=")) }
                    }
                    result = push(result, {"key":key,"value":clean})
                }
            }
            return result
        }
        return fields"#;
        let mut vm = VM::new();
        let ast = crate::parser::Parser::new(crate::lexer::tokenize(src).unwrap()).parse();
        let program = crate::compiler::Compiler::new().compile(&ast).unwrap();
        let f = vm.execute(program).unwrap();
        let inputs =
            [Value::str(" a = b=c ; ;🌱= 4 ".into()), Value::str("solo".into()), Value::Int(3)];
        let mut out = Vec::new();
        prefix(&vm, &f, &inputs, &mut out);
        let Value::BytecodeFunction { chunk, .. } = &f else { panic!() };
        assert_eq!(out.len(), 2, "{:?}", chunk.instructions);
        assert!(Plan::new(chunk).unwrap().quick.iter().any(|q| matches!(q, Quick::Output(..))));
        assert!(
            Plan::new(chunk).unwrap().quick.iter().any(|q| matches!(q, Quick::SplitLoop(..))),
            "{:?}",
            chunk.instructions
        );
        assert_eq!(Plan::new(chunk).unwrap().partitions.len(), 1, "{:?}", chunk.instructions);
        let actual = crate::builtins::to_json(&Value::array(out)).unwrap();
        assert_eq!(encode(&vm, &f, &inputs[..2]).as_deref(), Some(actual.as_str()));
        assert!(encode(&vm, &f, &inputs).is_none());
        assert!(
            Plan::new(chunk).unwrap().quick.iter().any(|q| matches!(q, Quick::NextNonempty(..))),
            "{:?}",
            chunk.instructions
        );
        let mixed = [Value::str("= ; a=1==2 ;猫=🌱;solo; b=; =z".into())];
        assert_eq!(
            encode(&vm, &f, &mixed).as_deref(),
            Some(
                r#"[[{"key":"default","value":""},{"key":"a","value":"1==2"},{"key":"猫","value":"🌱"},{"key":"default","value":"solo"},{"key":"b","value":""},{"key":"default","value":"z"}]]"#
            )
        );
        for (before, after) in
            [("len(bits) == 2", "len(bits) == 3"), (r#"len(bits)),"=""#, r#"len(bits)),"-""#)]
        {
            let changed = src.replace(before, after);
            assert_ne!(src, changed);
            let ast = crate::parser::Parser::new(crate::lexer::tokenize(&changed).unwrap()).parse();
            let other =
                VM::new().execute(crate::compiler::Compiler::new().compile(&ast).unwrap()).unwrap();
            let Value::BytecodeFunction { chunk, .. } = &other else { panic!() };
            assert!(Plan::new(chunk).unwrap().partitions.is_empty());
        }
        // Include enough iterations to cross the speculative step limit.
        // Both a nonempty body and an empty body must stop before publishing.
        let long = [Value::str("k=v;".repeat(1100))];
        assert!(encode(&vm, &f, &long).is_none());
        for size in [1, 2, 17, 111] {
            let rows = [Value::str(" ; k=x=y; solo; ;;".repeat(size))];
            // A literal oracle stays independent of both instruction
            // dispatch and the lower step budget of ordinary record creation.
            let pair = r#"{"key":"k","value":"x=y"},{"key":"default","value":"solo"}"#;
            let expected = format!("[[{}]]", vec![pair; size].join(","));
            assert_eq!(encode(&vm, &f, &rows).unwrap(), expected);
        }
        let blank_rows = vec![Value::str(" ; ; ;".into()), Value::str(";;x=y; ; ;z=q;;".into())];
        assert_eq!(
            encode(&vm, &f, &blank_rows).as_deref(),
            Some(r#"[[],[{"key":"x","value":"y"},{"key":"z","value":"q"}]]"#)
        );
        assert!(encode(&vm, &f, &[Value::str(";".repeat(1500))]).is_none());
        // Equal-length labels with the same edge bytes collide in the header cache.
        let labels = ["aba=x;aca=y;aba=z", "aca=q;aca=r;aba=s", "é=λ;é=🐕"];
        let values: Vec<_> = labels.iter().map(|s| Value::str(s.to_string())).collect();
        let mut reference = Vec::new();
        prefix(&vm, &f, &values, &mut reference);
        assert_eq!(reference.len(), labels.len());
        assert_eq!(
            encode(&vm, &f, &values).unwrap(),
            crate::builtins::to_json(&Value::array(reference)).unwrap()
        );
        let mut pages = vec!["a=one".to_owned(); PAGE_ROWS];
        pages.push("猫".repeat(PAGE_BYTES / 3 + 1));
        pages.push("b=last".to_owned());
        let batch = serde_json::to_string(&pages).unwrap();
        let all: Vec<_> = pages.into_iter().map(Value::str).collect();
        let reference = encode(&vm, &f, &all).unwrap();
        assert_eq!(encode_strings(&vm, &f, &batch, "data").unwrap(), reference);
        let late_escape = batch.replace("last", r"l\u0061st");
        assert_eq!(encode_strings(&vm, &f, &late_escape, "data").unwrap(), reference);
        assert!(encode_strings(&vm, &f, &batch.replace("last", r"\q"), "data").is_none());
        let rows = serde_json::to_string(&[" a = b=c ; ;🌱= 4 ", "solo"]).unwrap();
        for invalid in [r#"["a",42]"#, r#"["a"] null"#, r#"["a","#, r#"["\ud800"]"#] {
            assert!(encode_strings(&vm, &f, invalid, "data").is_none());
        }
        for field in ["", " \t\r\n", " \u{b}a\u{c}", " \u{a0}x\u{2003} ", "🐕  ", "🦀 λ"] {
            assert_eq!(trim_field(field), field.trim());
        }
        assert_eq!(encode_strings(&vm, &f, &rows, "data").as_deref(), Some(actual.as_str()));
        assert!(encode_strings(&vm, &f, &rows, "clean").is_none());
        let escaped = vec![" λ=🐕=; =\\ ; ; ;é=\" ".to_string(), String::new()];
        let escaped = serde_json::to_string(&escaped).unwrap();
        let json = encode_strings(&vm, &f, &escaped, "data").unwrap();
        assert_eq!(
            json,
            r#"[[{"key":"λ","value":"🐕="},{"key":"default","value":"\\"},{"key":"é","value":"\""}],[]]"#
        );
        let mut script = VM::new();
        script.chunk.instructions = vec![OpCode::LoadVar("to_json".into()), OpCode::Call(1)];
        let args = [Value::array(vec![inputs[0].clone(); 32]), f.clone()];
        let Some(Value::Str(json)) = script.try_map_json(&args) else {
            panic!("expected pure fusion")
        };
        let expected = crate::builtins::parse_json(&actual).unwrap();
        let Value::Array(expected) = expected else { panic!() };
        assert_eq!(
            json.as_str(),
            crate::builtins::to_json(&Value::array(vec![expected[0].clone(); 32])).unwrap()
        );
        assert_eq!(script.ip, 2);
        script.ip = 0;
        script.globals.lock().unwrap().define("to_json".into(), Value::Int(1));
        assert!(script.try_map_json(&args).is_none());
        assert_eq!(script.ip, 0);
        assert_eq!(
            actual,
            r#"[[{"key":"a","value":"b=c"},{"key":"🌱","value":"4"}],[{"key":"default","value":"solo"}]]"#
        );
        for name in ["clean", "trim"] {
            let vm = VM::new();
            vm.globals.lock().unwrap().define(name.into(), Value::Int(1));
            let mut out = Vec::new();
            prefix(&vm, &f, &inputs, &mut out);
            assert!(out.is_empty());
        }
    }
}
