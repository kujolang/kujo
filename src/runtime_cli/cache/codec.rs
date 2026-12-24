//! Closed, little-endian wire subset. Unsupported code stays on the source path.
//! No Arc internals, process identities, dispatch tables or native pointers cross runs.
use crate::bytecode::{
    BytecodeBindingKind as Kind, BytecodeChunk as Chunk, CaptureSource as Capture, Constant,
    MutationBinding as Binding, OpCode as Op,
};

pub(in crate::runtime_cli) const MAX_BYTES: usize = 2 << 20;
const MAX_ITEMS: usize = 131072;

struct Reader<'a> {
    rest: &'a [u8],
    budget: usize,
}
impl Reader<'_> {
    fn take(&mut self, n: usize) -> Option<&[u8]> {
        let (head, rest) = self.rest.split_at_checked(n)?;
        self.rest = rest;
        Some(head)
    }
    fn tag(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }
    fn count(&mut self) -> Option<usize> {
        let n = usize::read(self)?;
        self.budget = self.budget.checked_sub(n)?;
        Some(n)
    }
}

trait Wire: Sized {
    fn write(&self, out: &mut Vec<u8>) -> Option<()>;
    fn read(input: &mut Reader<'_>) -> Option<Self>;
}

impl Wire for usize {
    fn write(&self, out: &mut Vec<u8>) -> Option<()> {
        out.extend(u32::try_from(*self).ok()?.to_le_bytes());
        Some(())
    }
    fn read(input: &mut Reader<'_>) -> Option<Self> {
        Some(u32::from_le_bytes(input.take(4)?.try_into().ok()?) as usize)
    }
}

impl Wire for String {
    fn write(&self, out: &mut Vec<u8>) -> Option<()> {
        self.len().write(out)?;
        out.extend(self.as_bytes());
        Some(())
    }
    fn read(input: &mut Reader<'_>) -> Option<Self> {
        let n = usize::read(input)?;
        Some(std::str::from_utf8(input.take(n)?).ok()?.to_owned())
    }
}

impl<T: Wire> Wire for Option<T> {
    fn write(&self, out: &mut Vec<u8>) -> Option<()> {
        out.push(self.is_some() as u8);
        if let Some(v) = self {
            v.write(out)?;
        }
        Some(())
    }
    fn read(input: &mut Reader<'_>) -> Option<Self> {
        match input.tag()? {
            0 => Some(None),
            1 => Some(Some(T::read(input)?)),
            _ => None,
        }
    }
}

impl<T: Wire> Wire for Vec<T> {
    fn write(&self, out: &mut Vec<u8>) -> Option<()> {
        self.len().write(out)?;
        for item in self {
            if out.len() > MAX_BYTES {
                return None;
            }
            item.write(out)?;
        }
        Some(())
    }
    fn read(input: &mut Reader<'_>) -> Option<Self> {
        let n = input.count()?;
        let mut items = Vec::with_capacity(n);
        for _ in 0..n {
            items.push(T::read(input)?);
        }
        Some(items)
    }
}

// Explicit tags are independent of enum layout. Decoding and encoding share a schema.
macro_rules! schema {
    ($name:ident { $($tag:literal => $variant:ident $(($($arg:ident),+))?),+ $(,)? }) => {
        impl Wire for $name {
            fn write(&self, out: &mut Vec<u8>) -> Option<()> {
                #[allow(unreachable_patterns)]
                match self {
                    $(Self::$variant $(($($arg),+))? => {
                        out.push($tag);
                        $($($arg.write(out)?;)+)?
                    })+
                    _ => return None,
                }
                Some(())
            }
            fn read(input: &mut Reader<'_>) -> Option<Self> {
                match input.tag()? {
                    $($tag => Some(Self::$variant $(($(schema!(@field input $arg)),+))?),)+
                    _ => None,
                }
            }
        }
    };
    (@field $input:ident $arg:ident) => { Wire::read($input)? };
}

schema!(Kind { 0 => Mutable, 1 => LetImmutable, 2 => Const });
schema!(Binding { 0 => Local(slot), 1 => Named(name) });
schema!(Capture { 0 => Local(slot), 1 => Upvalue(slot), 2 => Named(name), 3 => Environment(name,kind) });
schema!(Op {
    0 => LoadConst(i), 1 => LoadVar(n), 2 => LoadCapture(i), 3 => StoreCapture(i),
    4 => LoadLocal(i), 5 => LoadGlobal(n), 6 => StoreVar(n), 7 => StoreLocal(i),
    8 => DefineLocal(i), 9 => StoreGlobal(n), 10 => DefineGlobal(n,k),
    11 => EnsureMutableGlobalForMutation(n), 12 => Pop, 13 => Dup, 14 => Swap,
    15 => Add, 16 => AddInPlace(i), 17 => Sub, 18 => Mul, 19 => Div, 20 => Mod,
    21 => Negate, 22 => Equal, 23 => NotEqual, 24 => LessThan, 25 => GreaterThan,
    26 => LessEqual, 27 => GreaterEqual, 28 => Not, 29 => And, 30 => Or,
    31 => Jump(i), 32 => JumpIfFalse(i), 33 => JumpIfTrue(i), 34 => JumpBack(i),
    35 => Call(i), 36 => Return, 37 => ReturnNone, 38 => MakeClosure(i),
    39 => MakeArray(i), 40 => IndexGet, 41 => IndexSet, 42 => IndexGetInPlace(i),
    43 => IndexSetInPlace(i), 44 => TryAppendAssign(b,i), 45 => ReleaseRebindLocal(i,n),
    46 => ReleaseDeadLocal(i), 47 => PushScope, 48 => PopScope, 49 => Nop,
    50 => UpdateBindingPath(b,p), 51 => CallNative(name,n),
});

fn put(c: &Chunk, out: &mut Vec<u8>, depth: usize) -> Option<()> {
    if depth > 32
        || c.is_async
        || c.is_generator
        || !c.exception_handlers.is_empty()
        || c.local_count != c.local_names.len()
    {
        return None;
    }
    c.name.write(out)?;
    c.params.write(out)?;
    c.local_names.write(out)?;
    c.local_binding_kinds.write(out)?;
    c.upvalues.write(out)?;
    c.capture_sources.write(out)?;
    c.lexical_self.write(out)?;
    c.instructions.write(out)?;
    let mut spans: Vec<_> = c.source_map.iter().collect();
    spans.sort_unstable_by_key(|(i, _)| **i);
    spans.len().write(out)?;
    for (pc, (line, col)) in spans {
        pc.write(out)?;
        line.write(out)?;
        col.write(out)?;
    }
    c.constants.len().write(out)?;
    for v in &c.constants {
        if out.len() > MAX_BYTES {
            return None;
        }
        match v {
            Constant::Int(n) => {
                out.push(0);
                out.extend(n.to_le_bytes());
            }
            Constant::Float(n) => {
                out.push(1);
                out.extend(n.to_le_bytes());
            }
            Constant::String(s) => {
                out.push(2);
                s.write(out)?;
            }
            Constant::Bool(b) => out.push(3 + *b as u8),
            Constant::None => out.push(5),
            Constant::Function(f) => {
                out.push(6);
                put(f, out, depth + 1)?;
            }
            _ => return None,
        }
    }
    Some(())
}

fn get(input: &mut Reader<'_>, depth: usize) -> Option<Chunk> {
    if depth > 32 {
        return None;
    }
    let mut chunk = Chunk::new();
    let c = &mut *chunk;
    c.name = Wire::read(input)?;
    c.params = Wire::read(input)?;
    c.local_names = Wire::read(input)?;
    c.local_count = c.local_names.len();
    c.local_binding_kinds = Wire::read(input)?;
    c.upvalues = Wire::read(input)?;
    c.capture_sources = Wire::read(input)?;
    c.lexical_self = Wire::read(input)?;
    c.instructions = Wire::read(input)?;
    for _ in 0..input.count()? {
        let pc = usize::read(input)?;
        if pc >= c.instructions.len()
            || c.source_map.insert(pc, (Wire::read(input)?, Wire::read(input)?)).is_some()
        {
            return None;
        }
    }
    for _ in 0..input.count()? {
        c.constants.push(match input.tag()? {
            0 => Constant::Int(i64::from_le_bytes(input.take(8)?.try_into().ok()?)),
            1 => Constant::Float(f64::from_le_bytes(input.take(8)?.try_into().ok()?)),
            2 => Constant::String(Wire::read(input)?),
            3 => Constant::Bool(false),
            4 => Constant::Bool(true),
            5 => Constant::None,
            6 => Constant::Function(Box::new(get(input, depth + 1)?)),
            _ => return None,
        });
    }
    Some(chunk)
}

pub(in crate::runtime_cli) fn encode(chunk: &Chunk) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    put(chunk, &mut out, 0)?;
    (out.len() <= MAX_BYTES).then_some(out)
}

pub(in crate::runtime_cli) fn decode(bytes: &[u8]) -> Option<Chunk> {
    if bytes.len() > MAX_BYTES {
        return None;
    }
    let mut input = Reader { rest: bytes, budget: MAX_ITEMS };
    let c = get(&mut input, 0)?;
    if !input.rest.is_empty() || !super::verify::valid(&c, None) {
        return None;
    }
    Some(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_is_deterministic_and_rejects_malformed_input() {
        let mut c = Chunk::new();
        c.instructions = vec![Op::LoadConst(0), Op::Return];
        c.constants.push(Constant::Int(-3));
        c.source_map.insert(1, (2, 8));
        c.source_map.insert(0, (2, 1));
        let bytes = encode(&c).unwrap();
        assert_eq!(decode(&bytes).unwrap(), c);
        assert_eq!(encode(&decode(&bytes).unwrap()).unwrap(), bytes);
        for cut in 0..bytes.len() {
            assert!(decode(&bytes[..cut]).is_none());
        }
        let mut trailing = bytes;
        trailing.push(0);
        assert!(decode(&trailing).is_none());
        for ops in [
            vec![Op::LoadConst(1), Op::Return],
            vec![Op::MakeClosure(0), Op::Return],
            vec![Op::Pop, Op::ReturnNone],
            vec![Op::Jump(2), Op::ReturnNone],
            vec![Op::LoadLocal(0), Op::Return],
            vec![Op::LoadCapture(0), Op::Return],
            vec![Op::LoadConst(0), Op::JumpIfTrue(3), Op::Pop, Op::ReturnNone],
            vec![Op::PopScope, Op::ReturnNone],
        ] {
            c.instructions = ops;
            assert!(decode(&encode(&c).unwrap()).is_none());
        }
        c.instructions = vec![Op::Yield, Op::ReturnNone];
        assert!(encode(&c).is_none());
    }
}
