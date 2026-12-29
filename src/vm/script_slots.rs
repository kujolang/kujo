//! Transient storage for closed CLI loops. No user function, stack trace
//! entry, recursion budget or serialized bytecode format change is involved.
use super::{
    measurement, runtime_limits, BytecodeChunk, CallFrame, Constant, DispatchEntry, Metric, OpCode,
    Value, VM,
};

#[cfg(test)]
thread_local! {
    static STREAMED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

impl VM {
    pub(super) fn execute_script_slots(&mut self, chunk: BytecodeChunk) -> Result<Value, String> {
        let storage = self.take_frame_slots(&chunk);
        self.call_frames.push(CallFrame {
            packed: Default::default(),
            return_ip: 0,
            stack_offset: 0,
            locals: Default::default(),
            locals_binding_kinds: Default::default(),
            local_slots: storage.values,
            local_slot_binding_kinds: storage.kinds,
            local_slot_initialized: storage.initialized,
            captured: Default::default(),
            captured_binding_kinds: Default::default(),
            captured_slots: Vec::new(),
            prev_chunk: None,
        });
        let result = self.execute_dispatch(chunk, DispatchEntry::DetachedSlots);
        self.pop_call_frame();
        result
    }

    // Only consume an immediately iterated, private unit-step integer range.
    // Keep range() itself an array; shadowing, floats, steps and invalid sizes
    // retain normal dispatch and the builtin's original errors.
    pub(super) fn try_script_range(&mut self) -> bool {
        use OpCode::*;
        let [LoadVar(f), Call(argc), LoadGlobal(normalize), Call(1), StoreLocal(iter), Pop, LoadConst(zero), StoreLocal(pos), Pop, LoadLocal(a), LoadLocal(i), ForNext(_), ..] =
            &self.chunk.instructions[self.ip..]
        else {
            return false;
        };
        if f != "range"
            || normalize != "__vm_for_iterable"
            || iter != a
            || pos != i
            || iter == pos
            || !matches!(self.chunk.constants.get(*zero), Some(Constant::Int(0)))
        {
            return false;
        }
        let (start, stop) = match (*argc, self.stack.as_slice()) {
            (1, [Value::Int(stop)]) => (0, *stop),
            (2, [Value::Int(start), Value::Int(stop)]) => (*start, *stop),
            (3, [Value::Int(start), Value::Int(stop), Value::Int(1)]) => (*start, *stop),
            _ => return false,
        };
        if i128::from(stop) - i128::from(start)
            > runtime_limits::MAX_GENERATED_SEQUENCE_ITEMS as i128
        {
            return false;
        }
        let Some(frame) = self.call_frames.last_mut() else { return false };
        if *iter >= frame.local_slots.len() || *pos >= frame.local_slots.len() {
            return false;
        }
        {
            let globals = self.globals.lock().unwrap();
            if globals.contains_binding(f) || globals.contains_binding(normalize) {
                return false;
            }
        }
        self.interpreter.env.flush_indexed_publication();
        measurement::add(Metric::Calls, 2);
        self.stack.clear();
        frame.local_slots[*iter] = Value::Int(stop);
        frame.local_slots[*pos] = Value::Int(start);
        frame.local_slot_initialized[*iter] = true;
        frame.local_slot_initialized[*pos] = true;
        #[cfg(test)]
        STREAMED.set(true);
        self.ip += 9;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{compiler::Compiler, lexer, parser::Parser};

    fn compile(src: &str) -> BytecodeChunk {
        let ast = Parser::new(lexer::tokenize(src).unwrap()).parse();
        let mut compiler = Compiler::new();
        compiler.promote_script_slots(&ast);
        compiler.compile_script(&ast).unwrap()
    }

    #[test]
    fn only_closed_scripts_use_root_slots() {
        for src in [
            "mut n := 0\nfor i in range(3) { n += i }",
            "let data := [1, 2]\nmut total := 0\nfor i in range(len(data)) { total += data[i] }",
            "mut result := 0\nfor i in range(2, 20) { mut d := 2\nwhile d*d <= i && i%d != 0 { d += 1 }\nif d*d > i { result += 1 } }",
        ] {
            let chunk = compile(src);
            assert!(chunk.local_count > 0, "{src}");
            let mut vm = VM::new_for_script();
            vm.disposable_cli = true;
            STREAMED.set(false);
            vm.execute_until_suspend(chunk).unwrap();
            assert!(STREAMED.get(), "{src}");
            assert!(vm.call_frames.is_empty());
            assert!(vm.get_call_stack().is_empty());
        }
        for src in [
            "let x := 0\nfor i in range(3) { x = i }",
            "for i in range(3) { print(__index_1) }",
            "mut x := 1\nfor i in range(3) { let x := i }",
            "let range := 2\nfor i in range(3) { print(i) }",
            "mut x := 1\nfunc read() { return x }\nfor i in range(3) { x += i }",
        ] {
            assert_eq!(compile(src).local_count, 0, "{src}");
        }
    }
}
