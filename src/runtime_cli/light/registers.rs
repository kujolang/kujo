//! Lower a bounded, effect-free function to checked integer registers on first use.
//! The source chunk is already verified. Joins must agree on operand identities,
//! scalar locals must be initialized on every incoming path, and one private
//! vector may be built or consumed. Unsupported shapes use the ordinary stack.
use super::{Batch, Chunk, Constant, Item, Kind, OpCode};
use crate::bytecode::MutationBinding;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Value {
    Int(u8),
    Bool(u8),
    Bytes,
    Vector,
    Len,
    Push,
    Builder,
    Discard,
}
impl Value {
    fn int(self) -> Option<u8> {
        if let Self::Int(r) = self {
            Some(r)
        } else {
            None
        }
    }
    fn condition(self) -> Option<u8> {
        match self {
            Self::Int(r) | Self::Bool(r) => Some(r),
            _ => None,
        }
    }
}

#[derive(Clone, Copy)]
struct State {
    stack: [Value; 16],
    depth: usize,
    initialized: u32,
    vector: Option<usize>,
}
impl State {
    fn pop(&mut self) -> Option<Value> {
        self.depth = self.depth.checked_sub(1)?;
        Some(self.stack[self.depth])
    }
    fn push(&mut self, v: Value) -> Option<()> {
        *self.stack.get_mut(self.depth)? = v;
        self.depth += 1;
        Some(())
    }
    fn local(&self, i: usize, bytes: bool) -> Option<Value> {
        if i == 0 && bytes {
            Some(Value::Bytes)
        } else if self.vector == Some(i) {
            Some(Value::Vector)
        } else if self.initialized & (1 << i) != 0 {
            Some(Value::Int(i as u8))
        } else {
            None
        }
    }
    fn temp(&self) -> u8 {
        32 + self.depth as u8
    }
}

#[derive(Clone, Copy)]
enum Code {
    Skip,
    Const(u8, i64),
    Copy(u8, u8),
    Byte(u8, u8),
    Size(u8),
    Read(u8, u8),
    Write(u8, u8),
    Append(u8),
    Build(u8),
    Clear,
    Add(u8, u8, u8),
    Sub(u8, u8, u8),
    Mul(u8, u8, u8),
    Div(u8, u8, u8),
    Mod(u8, u8, u8),
    Neg(u8, u8),
    Eq(u8, u8, u8),
    Ne(u8, u8, u8),
    Lt(u8, u8, u8),
    Le(u8, u8, u8),
    And(u8, u8, u8),
    Or(u8, u8, u8),
    Branch(u8, bool, usize, usize),
    Return(u8),
    Finish,
}
#[derive(Clone, Copy)]
struct Step {
    code: Code,
    next: usize,
    fuel: usize,
}

pub(super) struct Plan {
    constants: [i64; 16],
    steps: Vec<Step>,
    builder: Option<Box<Plan>>,
    start: usize,
    entry_cost: usize,
}

impl Plan {
    pub(super) fn lower(batch: &Batch<'_>, c: &Chunk, bytes: bool, builder: bool) -> Option<Self> {
        use OpCode::*;
        use Value::*;
        let ops = &c.instructions;
        if c.params.len() != 1 || !c.upvalues.is_empty() || c.local_count > 32 || ops.len() > 512 {
            return None;
        }
        let mut steps = vec![Step { code: Code::Skip, next: 0, fuel: 1 }; ops.len()];
        let mut states: Vec<Option<State>> = vec![None; ops.len()];
        let mut pending =
            vec![(0, State { stack: [Discard; 16], depth: 0, initialized: 1, vector: None })];
        let mut constants = [0; 16];
        let mut child = None;
        let mut child_id = None;
        let native = |name: &str| !batch.globals.contains_key(name);
        while let Some((pc, mut s)) = pending.pop() {
            if let Some(old) = states[pc] {
                if old.depth != s.depth
                    || old.stack[..s.depth] != s.stack[..s.depth]
                    || old.vector != s.vector
                {
                    return None;
                }
                s.initialized &= old.initialized;
                if old.initialized == s.initialized {
                    continue;
                }
            }
            states[pc] = Some(s);
            let op = &ops[pc];
            let mut next = pc + 1;
            let mut code = Code::Skip;
            match *op {
                LoadLocal(i) => s.push(s.local(i, bytes)?)?,
                StoreLocal(i) | DefineLocal(i) => {
                    if s.depth != 1
                        || !matches!(ops.get(next), Some(Pop))
                        || (bytes && i == 0)
                        || (matches!(op, StoreLocal(_))
                            && c.local_binding_kinds[i] != Kind::Mutable)
                    {
                        return None;
                    }
                    match s.pop()? {
                        Int(r) if s.vector != Some(i) => {
                            code = Code::Copy(i as u8, r);
                            s.initialized |= 1 << i;
                        }
                        Vector if s.vector.is_none() => {
                            s.vector = Some(i);
                            s.initialized &= !(1 << i);
                        }
                        _ => return None,
                    }
                    s.push(Discard)?;
                }
                ReleaseDeadLocal(i) if s.vector != Some(i) && !(bytes && i == 0) => {
                    s.initialized &= !(1 << i)
                }
                LoadConst(k) => {
                    let t = s.temp();
                    match c.constants[k] {
                        Constant::Int(n) if k < constants.len() => {
                            constants[k] = n;
                            s.push(Int(48 + k as u8))?;
                        }
                        Constant::Int(n) => {
                            s.push(Int(t))?;
                            code = Code::Const(t, n)
                        }
                        Constant::Bool(v) => {
                            s.push(Bool(t))?;
                            code = Code::Const(t, v as i64)
                        }
                        _ => return None,
                    }
                }
                LoadGlobal(ref name) | LoadVar(ref name) => match name.as_str() {
                    "len" if native(name) => s.push(Len)?,
                    "push" if native(name) => s.push(Push)?,
                    _ if !builder => {
                        let (Item::Function(f), _) = batch.globals.get(name.as_str())? else {
                            return None;
                        };
                        if child_id.is_none() {
                            child = Some(Box::new(Self::lower(batch, f, false, true)?));
                            child_id = Some(f.code_identity());
                        }
                        if child_id != Some(f.code_identity()) {
                            return None;
                        }
                        s.push(Builder)?;
                    }
                    _ => return None,
                },
                Call(1) => {
                    let fun = s.pop()?;
                    let arg = s.pop()?;
                    let t = s.temp();
                    match (fun, arg) {
                        (Len, Bytes) => {
                            code = Code::Size(t);
                            s.push(Int(t))?
                        }
                        (Builder, Int(r)) if s.depth == 0 && s.vector.is_none() => {
                            code = Code::Build(r);
                            s.push(Vector)?
                        }
                        _ => return None,
                    }
                }
                MakeArray(0) if s.depth == 0 && s.vector.is_none() => {
                    code = Code::Clear;
                    s.push(Vector)?
                }
                TryAppendAssign(MutationBinding::Local(i), end)
                    if s.vector == Some(i) && c.local_binding_kinds[i] == Kind::Mutable =>
                {
                    if s.pop()? != Push {
                        return None;
                    }
                    code = Code::Append(s.pop()?.int()?);
                    if s.pop()? != Vector || s.depth != 0 {
                        return None;
                    }
                    next = end;
                }
                IndexGet | IndexGetInPlace(_) => {
                    let idx = s.pop()?.int()?;
                    let owner =
                        if let IndexGetInPlace(i) = *op { s.local(i, bytes)? } else { s.pop()? };
                    let t = s.temp();
                    code = match owner {
                        Bytes => Code::Byte(t, idx),
                        Vector => Code::Read(t, idx),
                        _ => return None,
                    };
                    s.push(Int(t))?;
                }
                IndexSetInPlace(i)
                    if s.vector == Some(i) && c.local_binding_kinds[i] == Kind::Mutable =>
                {
                    let idx = s.pop()?.int()?;
                    code = Code::Write(idx, s.pop()?.int()?);
                    s.push(Discard)?;
                }
                Negate => {
                    let a = s.pop()?.int()?;
                    let t = s.temp();
                    code = Code::Neg(t, a);
                    s.push(Int(t))?
                }
                And | Or => {
                    let b = s.pop()?.condition()?;
                    let a = s.pop()?.condition()?;
                    let t = s.temp();
                    code = if matches!(op, And) { Code::And(t, a, b) } else { Code::Or(t, a, b) };
                    s.push(Bool(t))?;
                }
                Add | Sub | Mul | Div | Mod | Equal | NotEqual | LessThan | LessEqual
                | GreaterThan | GreaterEqual => {
                    let b = s.pop()?.int()?;
                    let a = s.pop()?.int()?;
                    let t = s.temp();
                    code = match op {
                        Add => Code::Add(t, a, b),
                        Sub => Code::Sub(t, a, b),
                        Mul => Code::Mul(t, a, b),
                        Div => Code::Div(t, a, b),
                        Mod => Code::Mod(t, a, b),
                        Equal => Code::Eq(t, a, b),
                        NotEqual => Code::Ne(t, a, b),
                        LessThan => Code::Lt(t, a, b),
                        LessEqual => Code::Le(t, a, b),
                        GreaterThan => Code::Lt(t, b, a),
                        GreaterEqual => Code::Le(t, b, a),
                        _ => unreachable!(),
                    };
                    s.push(if matches!(op, Add | Sub | Mul | Div | Mod) {
                        Int(t)
                    } else {
                        Bool(t)
                    })?;
                }
                JumpIfTrue(target) | JumpIfFalse(target) => {
                    let r = s.stack[s.depth.checked_sub(1)?].condition()?;
                    code = Code::Branch(r, matches!(op, JumpIfTrue(_)), target, 0);
                    pending.push((target, s));
                }
                Jump(i) | JumpBack(i) => next = i,
                Pop => {
                    s.pop()?;
                }
                PushScope | PopScope => {}
                Return => {
                    steps[pc].code = match (builder, s.pop()?) {
                        (false, Int(r)) => Code::Return(r),
                        (true, Vector) => Code::Finish,
                        _ => return None,
                    };
                    continue;
                }
                _ => return None,
            }
            steps[pc] = Step { code, next, fuel: 1 };
            pending.push((next, s));
        }
        // Thread stack-only operations. Charge every skipped bytecode, including
        // jumps and scope markers, against the original speculative limit.
        let skip = |mut at: usize| -> Option<(usize, usize)> {
            let mut count = 0;
            while matches!(steps[at].code, Code::Skip) {
                at = steps[at].next;
                count += 1;
                if count > ops.len() {
                    return None;
                }
            }
            Some((at, count))
        };
        let (start, entry_cost) = skip(0)?;
        let mut linked = steps.clone();
        for step in &mut linked {
            if matches!(step.code, Code::Skip | Code::Return(_) | Code::Finish) {
                continue;
            }
            if let Code::Branch(r, when, target, _) = step.code {
                let (dest, n) = skip(target)?;
                step.code = Code::Branch(r, when, dest, 1 + n);
            }
            let (next, cost) = skip(step.next)?;
            step.next = next;
            step.fuel += cost;
        }
        // A single-use temporary followed by a local assignment can write
        // directly to its destination. Other edges still see the original copy.
        for pc in 0..linked.len() {
            let step = linked[pc];
            let dest = linked[step.next];
            if let Code::Copy(dst, src) = dest.code {
                let op = match step.code {
                    Code::Add(t, a, b) if t == src => Code::Add(dst, a, b),
                    Code::Sub(t, a, b) if t == src => Code::Sub(dst, a, b),
                    Code::Mod(t, a, b) if t == src => Code::Mod(dst, a, b),
                    Code::Div(t, a, b) if t == src => Code::Div(dst, a, b),
                    Code::Mul(t, a, b) if t == src => Code::Mul(dst, a, b),
                    _ => continue,
                };
                linked[pc] = Step { code: op, next: dest.next, fuel: step.fuel + dest.fuel };
            }
        }
        Some(Self { constants, steps: linked, builder: child, start, entry_cost })
    }
}

impl Plan {
    fn execute(
        &self,
        arg: i64,
        bytes: &[u8],
        scratch: &mut Vec<i64>,
        fuel: &mut usize,
        budget: &mut usize,
    ) -> Option<i64> {
        use Code::*;
        let mut r = [0i64; 64];
        r[48..].copy_from_slice(&self.constants);
        r[0] = arg;
        let mut pc = self.start;
        *fuel = fuel.checked_sub(self.entry_cost)?;
        loop {
            let step = &self.steps[pc];
            pc = step.next;
            if let Code::Branch(a, when, target, cost) = step.code {
                if (r[a as usize] != 0) == when {
                    *fuel = fuel.checked_sub(cost)?;
                    pc = target;
                    continue;
                }
            }
            *fuel = fuel.checked_sub(step.fuel)?;
            macro_rules! reg {
                ($i:expr) => {
                    r[$i as usize]
                };
            }
            match step.code {
                Skip => return None,
                Const(t, n) => reg!(t) = n,
                Copy(t, a) => reg!(t) = reg!(a),
                Size(t) => reg!(t) = bytes.len() as i64,
                Byte(t, i) => reg!(t) = *bytes.get(usize::try_from(reg!(i)).ok()?)? as i64,
                Read(t, i) => reg!(t) = *scratch.get(usize::try_from(reg!(i)).ok()?)?,
                Write(i, v) => *scratch.get_mut(usize::try_from(reg!(i)).ok()?)? = reg!(v),
                Clear => scratch.clear(),
                Build(a) => {
                    self.builder.as_ref()?.execute(reg!(a), &[], scratch, fuel, budget)?;
                }
                Append(a) => {
                    if scratch.len() >= 65536 {
                        return None;
                    }
                    *budget = budget.checked_sub(1)?;
                    scratch.push(reg!(a));
                }
                Add(t, a, b) => reg!(t) = reg!(a).checked_add(reg!(b))?,
                Sub(t, a, b) => reg!(t) = reg!(a).checked_sub(reg!(b))?,
                Mul(t, a, b) => reg!(t) = reg!(a).checked_mul(reg!(b))?,
                Div(t, a, b) => reg!(t) = reg!(a).checked_div(reg!(b))?,
                Mod(t, a, b) => reg!(t) = reg!(a).checked_rem(reg!(b))?,
                Neg(t, a) => reg!(t) = reg!(a).checked_neg()?,
                Eq(t, a, b) => reg!(t) = (reg!(a) == reg!(b)) as i64,
                Ne(t, a, b) => reg!(t) = (reg!(a) != reg!(b)) as i64,
                Lt(t, a, b) => reg!(t) = (reg!(a) < reg!(b)) as i64,
                Le(t, a, b) => reg!(t) = (reg!(a) <= reg!(b)) as i64,
                And(t, a, b) => reg!(t) = (reg!(a) != 0 && reg!(b) != 0) as i64,
                Or(t, a, b) => reg!(t) = (reg!(a) != 0 || reg!(b) != 0) as i64,
                Branch(..) => {}
                Return(a) => return Some(reg!(a)),
                Finish => return Some(0),
            }
        }
    }
}

#[derive(Default)]
pub(super) struct Cache {
    key: Option<(u64, bool)>,
    plan: Option<Plan>,
    scratch: Vec<i64>,
}

impl Batch<'_> {
    pub(super) fn register_call(&mut self, c: &Chunk, arg: &Item<'_>) -> Option<Option<i64>> {
        let (number, bytes, is_bytes) = match arg {
            Item::Int(n) => (*n, &[][..], false),
            Item::Bytes(b) => (0, *b, true),
            _ => return Some(None),
        };
        let key = Some((c.code_identity(), is_bytes));
        if self.cache.key != key {
            self.cache.plan = Plan::lower(self, c, is_bytes, false);
            self.cache.key = key;
        }
        let Some(plan) = &self.cache.plan else { return Some(None) };
        Some(Some(plan.execute(
            number,
            bytes,
            &mut self.cache.scratch,
            &mut self.fuel,
            &mut self.array_budget,
        )?))
    }
    pub(super) fn invalidate(&mut self) {
        self.cache.key = None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{compiler::Compiler, runtime_cli::parse_source};

    fn function(source: &str) -> Chunk {
        let c = Compiler::new().compile(&parse_source(source, "probe.kujo")).unwrap();
        c.constants
            .iter()
            .find_map(|v| match v {
                Constant::Function(f) => Some((**f).clone()),
                _ => None,
            })
            .unwrap()
    }

    fn batch<'a>() -> Batch<'a> {
        Batch {
            args: Item::Empty,
            globals: Default::default(),
            output: String::new(),
            fuel: 100000,
            array_budget: 1000,
            cache: Cache::default(),
        }
    }

    #[test]
    fn register_dispatch_charges_original_instructions() {
        let f = function(
            "func sum(n) { mut v := 0\nmut i := 1\nwhile i <= n { v += i\ni += 1 }\nreturn v }",
        );
        for n in [-1, 0, 1, 11, 100] {
            let mut plain = batch();
            let mut fast = batch();
            let expected = plain.run(&f, vec![Item::Int(n)], 1).unwrap().int();
            assert_eq!(fast.register_call(&f, &Item::Int(n)), Some(expected));
            assert_eq!(fast.fuel, plain.fuel);
            fast.fuel = 99999 - plain.fuel;
            assert_eq!(fast.register_call(&f, &Item::Int(n)), None);
        }
    }

    #[test]
    fn private_storage_resets_and_rebinding_invalidates_lookup() {
        let make = function("func make(n) { mut a := []\nmut i := 0\nwhile i < n { a = push(a,i)\ni += 1 }\nreturn a }");
        let read = function("func read(n) { mut a := make(n)\nlet first := a[0]\na[0] = 91\nreturn first + a[n-1] }");
        let mut b = batch();
        b.globals.insert("make", (Item::Function(&make), Kind::Mutable));
        assert_eq!(b.register_call(&read, &Item::Int(8)), Some(Some(7)));
        let capacity = b.cache.scratch.capacity();
        assert_eq!(b.register_call(&read, &Item::Int(3)), Some(Some(2)));
        assert_eq!(b.cache.scratch.capacity(), capacity);
        assert_eq!(b.array_budget, 989);
        let rebind = Compiler::new().compile(&parse_source("make = 3", "probe.kujo")).unwrap();
        b.run(&rebind, vec![], 0).unwrap();
        assert_eq!(b.register_call(&read, &Item::Int(3)), Some(None));
    }
}
