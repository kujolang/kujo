//! Typed batch operations. No source expression can create a raw pointer.
//! Vectors have one owner. A function can transfer a fresh vector on return,
//! but binding an alias or passing one into another function is unsupported.
use super::*;
use crate::ast::ArrayElement;

const VECTOR_CAPACITY: usize = 1024;
const TABLE_CAPACITY: usize = 256;

impl Backend<'_> {
    fn require(&mut self, c: Cond, left: Arg, right: Arg) {
        let ok = self.ir.label();
        self.ir.effect(Op::Branch(c, ok), &[left, right]);
        self.ir.effect(Op::Exit, &[Imm(4)]);
        self.ir.effect(Op::Label(ok), &[]);
    }

    fn bounds(&mut self, index: Arg, len: Arg) {
        self.require(Cond::Ge, index, Imm(0));
        self.require(Cond::Lt, index, len);
    }

    fn element(&mut self, base: Arg, index: Arg) -> Arg {
        let off = self.ir.emit(Op::Binary(Bin::Shl), &[index, Imm(3)]);
        self.ir.emit(Op::Binary(Bin::WrapAdd), &[base, off])
    }

    pub(super) fn array(&mut self, f: &Frame, items: &[ArrayElement]) -> R<Value> {
        if items.is_empty() {
            let bytes = VECTOR_CAPACITY * 8;
            limits::check(self.ir.stack + bytes, limits::BUFFERS, "stack buffer")?;
            return Ok(Value(Vector, vec![self.ir.buffer(bytes), Imm(0)]));
        }
        limits::check(items.len(), TABLE_CAPACITY, "literal table")?;
        let mut names = Vec::new();
        let mut numbers = Vec::new();
        for item in items {
            match item {
                ArrayElement::Single(Expr::Identifier(n))
                    if f.find(n).is_none() && self.user.contains_key(n.as_str()) =>
                {
                    names.push(n.clone())
                }
                ArrayElement::Single(Expr::Int(n)) => numbers.push(*n),
                _ => return Err("expected literal integers or named native functions".into()),
            }
        }
        let kind = if names.is_empty() {
            Integers(numbers)
        } else if numbers.is_empty() {
            Functions(names)
        } else {
            return Err("mixed native table".into());
        };
        Ok(Value(kind, vec![Imm(items.len() as i64)]))
    }

    pub(super) fn contains(&mut self, elements: &[i64], needle: Arg) -> Value {
        let result = self.ir.reg();
        let done = self.ir.label();
        self.ir.copy(result, Imm(1));
        for n in elements {
            self.ir.effect(Op::Branch(Cond::Eq, done), &[needle, Imm(*n)]);
        }
        self.ir.copy(result, Imm(0));
        self.ir.effect(Op::Label(done), &[]);
        Value(Bool, vec![result])
    }

    pub(super) fn index(&mut self, f: &mut Frame, object: &Expr, index: &Expr) -> R<Value> {
        let owner = match object {
            Expr::Identifier(n) if f.find(n).is_some() => f.locals[f.find(n).unwrap()].1.clone(),
            _ => self.value(f, object)?,
        };
        let i = self.value(f, index)?;
        if i.0 != Int {
            return Err("expected integer index".into());
        }
        let idx = i.word();
        match owner.0 {
            Arguments => {
                let p = self.ir.emit(Op::Argument, &[idx]);
                self.call(true, "argument_text", vec![Value::int(p)])
            }
            Functions(names) => {
                self.bounds(idx, Imm(names.len() as i64));
                Ok(Value(Selected(names), vec![idx]))
            }
            Bytes | Vector => {
                self.bounds(idx, owner.1[1]);
                let (addr, width) = if owner.0 == Bytes {
                    (self.ir.emit(Op::Binary(Bin::WrapAdd), &[owner.word(), idx]), 1)
                } else {
                    (self.element(owner.word(), idx), 8)
                };
                Ok(Value::int(self.ir.emit(Op::Load(width), &[addr])))
            }
            _ => Err("unsupported native index".into()),
        }
    }

    pub(super) fn store(
        &mut self,
        f: &mut Frame,
        object: &Expr,
        index: &Expr,
        rhs: &Expr,
    ) -> R<()> {
        let Expr::Identifier(n) = object else { return Err("expected vector binding".into()) };
        let (_, array, true) = &f.locals[f.find(n).ok_or("unknown native vector")?] else {
            return Err("immutable vector".into());
        };
        if array.0 != Vector {
            return Err("expected private vector".into());
        }
        let (base, len) = (array.word(), array.1[1]);
        let value = self.value(f, rhs)?;
        let i = self.value(f, index)?;
        if value.0 != Int || i.0 != Int {
            return Err("expected integer value and index".into());
        }
        self.bounds(i.word(), len);
        let p = self.element(base, i.word());
        self.ir.effect(Op::Store(8), &[p, value.word()]);
        Ok(())
    }

    pub(super) fn append(&mut self, f: &mut Frame, i: usize, rhs: &Expr) -> R<()> {
        let (name, v, mutable) = &f.locals[i];
        let valid = |fun: &str, n: &str| {
            *mutable
                && name == n
                && fun == "push"
                && f.find(fun).is_none()
                && !self.user.contains_key(fun)
        };
        if let Expr::Call { function, args } = rhs {
            if let (Expr::Identifier(fun), [Expr::Identifier(n), item]) =
                (function.as_ref(), args.as_slice())
            {
                if valid(fun, n) {
                    let (base, len) = (v.word(), v.1[1]);
                    let x = self.value(f, item)?;
                    if x.0 != Int {
                        return Err("expected integer push".into());
                    }
                    self.require(Cond::Lt, len, Imm(VECTOR_CAPACITY as i64));
                    let p = self.element(base, len);
                    self.ir.effect(Op::Store(8), &[p, x.word()]);
                    let next = self.ir.emit(Op::Binary(Bin::Add), &[len, Imm(1)]);
                    self.ir.copy(len, next);
                    return Ok(());
                }
            }
        }
        Err("expected mutable vector reassigned from push on itself".into())
    }

    // A heterogeneous function table can be called at several typed sites.
    // Probe each signature in an isolated IR arena. Only compatible branches
    // are emitted. Every definition must still pass lowering at a real site.
    pub(super) fn dispatch(&mut self, names: &[String], key: Arg, args: Vec<Value>) -> R<Value> {
        if !self.active.is_empty() || !matches!(args.as_slice(), [Value(Int | Bytes, _)]) {
            return Err("native table calls require one integer or byte argument at entry".into());
        }
        let result = self.ir.reg();
        let done = self.ir.label();
        let mut count = 0;
        for (i, n) in names.iter().enumerate() {
            let mut probe = Backend {
                batch: true,
                user: self.user.clone(),
                lib: self.lib.clone(),
                ir: Program::default(),
                active: vec![],
                budget: self.budget,
                position: self.position,
                called: Default::default(),
            };
            let compatible = probe.call(false, n, args.clone());
            self.budget = probe.budget;
            if !matches!(compatible, Ok(Value(Int, _))) {
                continue;
            }
            let next = self.ir.label();
            self.ir.effect(Op::Branch(Cond::Ne, next), &[key, Imm(i as i64)]);
            let v = self.call(false, n, args.clone())?;
            self.ir.copy(result, v.word());
            self.ir.effect(Op::Jump(done), &[]);
            self.ir.effect(Op::Label(next), &[]);
            count += 1;
        }
        if count == 0 {
            return Err("no compatible native function in table".into());
        }
        self.ir.effect(Op::Exit, &[Imm(4)]);
        self.ir.effect(Op::Label(done), &[]);
        Ok(Value::int(result))
    }
}
