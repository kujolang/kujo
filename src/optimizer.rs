// File: src/optimizer.rs
//
// Bytecode optimization passes for the Kujo VM.
// Implements constant folding, dead code elimination, peephole optimizations,
// and other performance improvements.

use crate::bytecode::{BytecodeChunk, Constant, OpCode};
use crate::interpreter::Value;

/// Main optimizer for bytecode chunks
pub struct Optimizer {
    /// Statistics about optimizations performed
    pub stats: OptimizationStats,
}

/// Statistics tracking what optimizations were performed
#[derive(Debug, Default, Clone)]
pub struct OptimizationStats {
    pub constants_folded: usize,
    pub dead_instructions_removed: usize,
    pub peephole_optimizations: usize,
    pub total_instructions_before: usize,
    pub total_instructions_after: usize,
}

impl Optimizer {
    pub fn new() -> Self {
        Self { stats: OptimizationStats::default() }
    }

    // Every instruction-address operand in this bytecode format. Constant/local
    // indices and match-pattern payloads are deliberately not addresses.
    fn target(instruction: &mut OpCode) -> Option<&mut usize> {
        match instruction {
            OpCode::Jump(t)
            | OpCode::JumpIfFalse(t)
            | OpCode::JumpIfTrue(t)
            | OpCode::JumpBack(t)
            | OpCode::ForNext(t)
            | OpCode::TryAppendAssign(_, t)
            | OpCode::TryStringAppendAssign(_, t)
            | OpCode::GuardAppendPath(t)
            | OpCode::TryPopRebind(_, _, _, _, t)
            | OpCode::BeginTry(t) => Some(t),
            _ => None,
        }
    }

    fn entry_points(chunk: &BytecodeChunk) -> Vec<bool> {
        let mut entries = vec![false; chunk.instructions.len() + 1];
        for op in &chunk.instructions {
            if let OpCode::Jump(target)
            | OpCode::JumpIfFalse(target)
            | OpCode::JumpIfTrue(target)
            | OpCode::JumpBack(target)
            | OpCode::ForNext(target)
            | OpCode::TryAppendAssign(_, target)
            | OpCode::TryStringAppendAssign(_, target)
            | OpCode::GuardAppendPath(target)
            | OpCode::TryPopRebind(_, _, _, _, target)
            | OpCode::BeginTry(target) = op
            {
                if let Some(entry) = entries.get_mut(*target) {
                    *entry = true;
                }
            }
        }
        for handler in &chunk.exception_handlers {
            for target in [handler.try_start, handler.try_end, handler.catch_start] {
                if let Some(entry) = entries.get_mut(target) {
                    *entry = true;
                }
            }
        }
        entries
    }

    // map[i] is the output boundary corresponding to input boundary i. Include
    // the end sentinel so exclusive handler ranges and end targets relocate too.
    fn install_rewrite(chunk: &mut BytecodeChunk, mut instructions: Vec<OpCode>, map: &[usize]) {
        for op in &mut instructions {
            if let Some(target) = Self::target(op) {
                if let Some(new_target) = map.get(*target) {
                    *target = *new_target;
                }
            }
        }
        for handler in &mut chunk.exception_handlers {
            for target in [&mut handler.try_start, &mut handler.try_end, &mut handler.catch_start] {
                if let Some(new_target) = map.get(*target) {
                    *target = *new_target;
                }
            }
        }
        chunk.source_map = chunk
            .source_map
            .iter()
            .filter_map(|(&old, &location)| {
                // Only emitting boundaries own an output instruction. Removed
                // locations must not overwrite the next surviving instruction.
                if old < map.len() - 1 && map[old] < map[old + 1] {
                    Some((map[old], location))
                } else {
                    None
                }
            })
            .collect();
        chunk.instructions = instructions;
    }

    /// Run all passes and record statistics for this chunk and its functions.
    pub fn optimize(&mut self, chunk: &mut BytecodeChunk) {
        self.stats = OptimizationStats::default();
        self.optimize_chunk(chunk);
    }

    fn optimize_chunk(&mut self, chunk: &mut BytecodeChunk) {
        self.stats.total_instructions_before += chunk.instructions.len();

        // Pass 1: Constant folding
        // Avoid building relocation tables and cloning every instruction when
        // no pattern can match. All passes still perform their own target checks.
        if chunk.instructions.windows(2).any(|pair| {
            matches!(
                pair,
                [OpCode::LoadConst(_), OpCode::LoadConst(_) | OpCode::Not | OpCode::Negate]
            )
        }) {
            self.constant_folding_pass(chunk);
        }

        // Pass 2: Dead code elimination
        self.dead_code_elimination_pass(chunk);

        // Pass 3: Peephole optimizations
        if chunk.instructions.windows(2).any(|pair| match pair {
            [OpCode::LoadConst(_), OpCode::Pop] => true,
            [OpCode::StoreVar(a), OpCode::LoadVar(b)] => a == b,
            [OpCode::Jump(target), _] => {
                matches!(chunk.instructions.get(*target), Some(OpCode::Jump(_)))
            }
            _ => false,
        }) {
            self.peephole_optimization_pass(chunk);
        }

        // Also optimize nested functions in constants
        // A mutable borrow alone detaches shared bytecode and rotates code identity.
        if chunk.constants.iter().any(|c| matches!(c, Constant::Function(_))) {
            for constant in &mut chunk.constants {
                if let Constant::Function(func_chunk) = constant {
                    self.optimize_chunk(func_chunk);
                }
            }
        }
        self.stats.total_instructions_after += chunk.instructions.len();
    }

    /// Pass 1: Constant Folding
    /// Evaluates constant expressions at compile time
    fn constant_folding_pass(&mut self, chunk: &mut BytecodeChunk) {
        let mut new_instructions = Vec::new();
        let mut i = 0;
        let entries = Self::entry_points(chunk);
        let mut map = vec![0; chunk.instructions.len() + 1];

        while i < chunk.instructions.len() {
            map[i] = new_instructions.len();
            // Look for pattern: LoadConst, LoadConst, BinaryOp
            if i + 2 < chunk.instructions.len() && !entries[i + 1] && !entries[i + 2] {
                if let (OpCode::LoadConst(idx1), OpCode::LoadConst(idx2), binary_op) =
                    (&chunk.instructions[i], &chunk.instructions[i + 1], &chunk.instructions[i + 2])
                {
                    // Try to fold constants
                    let folded =
                        chunk.constants.get(*idx1).zip(chunk.constants.get(*idx2)).and_then(
                            |(left, right)| self.try_fold_binary_op(left, right, binary_op),
                        );
                    if let Some(folded) = folded {
                        // Add the folded constant
                        let new_idx = chunk.add_constant(folded);
                        new_instructions.push(OpCode::LoadConst(new_idx));

                        self.stats.constants_folded += 1;
                        map[i + 1] = new_instructions.len();
                        map[i + 2] = new_instructions.len();
                        i += 3; // Skip the three instructions we just folded
                        continue;
                    }
                }
            }

            // Look for pattern: LoadConst, UnaryOp (like Negate, Not)
            if i + 1 < chunk.instructions.len() && !entries[i + 1] {
                if let (OpCode::LoadConst(idx), unary_op) =
                    (&chunk.instructions[i], &chunk.instructions[i + 1])
                {
                    let folded = chunk
                        .constants
                        .get(*idx)
                        .and_then(|operand| self.try_fold_unary_op(operand, unary_op));
                    if let Some(folded) = folded {
                        let new_idx = chunk.add_constant(folded);
                        new_instructions.push(OpCode::LoadConst(new_idx));

                        self.stats.constants_folded += 1;
                        map[i + 1] = new_instructions.len();
                        i += 2;
                        continue;
                    }
                }
            }

            // No folding possible, keep instruction as-is
            new_instructions.push(chunk.instructions[i].clone());
            i += 1;
        }

        map[chunk.instructions.len()] = new_instructions.len();
        Self::install_rewrite(chunk, new_instructions, &map);
    }

    /// Try to fold a binary operation on two constants
    fn try_fold_binary_op(
        &self,
        left: &Constant,
        right: &Constant,
        op: &OpCode,
    ) -> Option<Constant> {
        match (left, right, op) {
            // Integer arithmetic
            (Constant::Int(a), Constant::Int(b), OpCode::Add) => {
                a.checked_add(*b).map(Constant::Int)
            }
            (Constant::Int(a), Constant::Int(b), OpCode::Sub) => {
                a.checked_sub(*b).map(Constant::Int)
            }
            (Constant::Int(a), Constant::Int(b), OpCode::Mul) => {
                a.checked_mul(*b).map(Constant::Int)
            }
            (Constant::Int(a), Constant::Int(b), OpCode::Div) if *b != 0 => {
                a.checked_div(*b).map(Constant::Int)
            }
            (Constant::Int(a), Constant::Int(b), OpCode::Mod) if *b != 0 => {
                a.checked_rem(*b).map(Constant::Int)
            }

            // Float arithmetic
            (Constant::Float(a), Constant::Float(b), OpCode::Add) => Some(Constant::Float(a + b)),
            (Constant::Float(a), Constant::Float(b), OpCode::Sub) => Some(Constant::Float(a - b)),
            (Constant::Float(a), Constant::Float(b), OpCode::Mul) => Some(Constant::Float(a * b)),
            (Constant::Float(a), Constant::Float(b), OpCode::Div) if *b != 0.0 => {
                Some(Constant::Float(a / b))
            }
            (Constant::Float(a), Constant::Float(b), OpCode::Mod) if *b != 0.0 => {
                Some(Constant::Float(a % b))
            }

            // Mixed int/float arithmetic (promote to float)
            (Constant::Int(a), Constant::Float(b), OpCode::Add) => {
                Some(Constant::Float(*a as f64 + b))
            }
            (Constant::Float(a), Constant::Int(b), OpCode::Add) => {
                Some(Constant::Float(a + *b as f64))
            }
            (Constant::Int(a), Constant::Float(b), OpCode::Sub) => {
                Some(Constant::Float(*a as f64 - b))
            }
            (Constant::Float(a), Constant::Int(b), OpCode::Sub) => {
                Some(Constant::Float(a - *b as f64))
            }
            (Constant::Int(a), Constant::Float(b), OpCode::Mul) => {
                Some(Constant::Float(*a as f64 * b))
            }
            (Constant::Float(a), Constant::Int(b), OpCode::Mul) => {
                Some(Constant::Float(a * *b as f64))
            }
            (Constant::Int(a), Constant::Float(b), OpCode::Div) if *b != 0.0 => {
                Some(Constant::Float(*a as f64 / b))
            }
            (Constant::Float(a), Constant::Int(b), OpCode::Div) if *b != 0 => {
                Some(Constant::Float(a / *b as f64))
            }

            // String concatenation
            (Constant::String(a), Constant::String(b), OpCode::Add) => {
                Some(Constant::String(format!("{}{}", a, b)))
            }

            // Boolean operations
            (Constant::Bool(a), Constant::Bool(b), OpCode::And) => Some(Constant::Bool(*a && *b)),
            (Constant::Bool(a), Constant::Bool(b), OpCode::Or) => Some(Constant::Bool(*a || *b)),

            // Comparison operations on integers
            (Constant::Int(a), Constant::Int(b), OpCode::Equal) => Some(Constant::Bool(a == b)),
            (Constant::Int(a), Constant::Int(b), OpCode::NotEqual) => Some(Constant::Bool(a != b)),
            (Constant::Int(a), Constant::Int(b), OpCode::LessThan) => Some(Constant::Bool(a < b)),
            (Constant::Int(a), Constant::Int(b), OpCode::GreaterThan) => {
                Some(Constant::Bool(a > b))
            }
            (Constant::Int(a), Constant::Int(b), OpCode::LessEqual) => Some(Constant::Bool(a <= b)),
            (Constant::Int(a), Constant::Int(b), OpCode::GreaterEqual) => {
                Some(Constant::Bool(a >= b))
            }

            // Comparison operations on floats
            (Constant::Float(a), Constant::Float(b), OpCode::Equal) => {
                Some(Constant::Bool(Value::float_equals(*a, *b)))
            }
            (Constant::Float(a), Constant::Float(b), OpCode::NotEqual) => {
                Some(Constant::Bool(!Value::float_equals(*a, *b)))
            }
            (Constant::Float(a), Constant::Float(b), OpCode::LessThan) => {
                Some(Constant::Bool(a < b))
            }
            (Constant::Float(a), Constant::Float(b), OpCode::GreaterThan) => {
                Some(Constant::Bool(a > b))
            }
            (Constant::Float(a), Constant::Float(b), OpCode::LessEqual) => {
                Some(Constant::Bool(a <= b))
            }
            (Constant::Float(a), Constant::Float(b), OpCode::GreaterEqual) => {
                Some(Constant::Bool(a >= b))
            }

            // Comparison operations on booleans
            (Constant::Bool(a), Constant::Bool(b), OpCode::Equal) => Some(Constant::Bool(a == b)),
            (Constant::Bool(a), Constant::Bool(b), OpCode::NotEqual) => {
                Some(Constant::Bool(a != b))
            }

            // Comparison operations on strings
            (Constant::String(a), Constant::String(b), OpCode::Equal) => {
                Some(Constant::Bool(a == b))
            }
            (Constant::String(a), Constant::String(b), OpCode::NotEqual) => {
                Some(Constant::Bool(a != b))
            }

            _ => None,
        }
    }

    /// Try to fold a unary operation on a constant
    fn try_fold_unary_op(&self, operand: &Constant, op: &OpCode) -> Option<Constant> {
        match (operand, op) {
            (Constant::Int(n), OpCode::Negate) => n.checked_neg().map(Constant::Int),
            (Constant::Float(f), OpCode::Negate) => Some(Constant::Float(-f)),
            (Constant::Bool(b), OpCode::Not) => Some(Constant::Bool(!b)),
            _ => None,
        }
    }

    /// Pass 2: Dead Code Elimination
    /// Removes unreachable instructions
    fn dead_code_elimination_pass(&mut self, chunk: &mut BytecodeChunk) {
        let mut reachable = vec![false; chunk.instructions.len()];

        Self::mark_reachable(chunk, &mut reachable);
        if reachable.iter().all(|seen| *seen) {
            return;
        }

        let mut map = vec![0; chunk.instructions.len() + 1];
        let mut instructions = Vec::new();
        for (i, instruction) in chunk.instructions.iter().enumerate() {
            map[i] = instructions.len();
            if reachable[i] {
                instructions.push(instruction.clone());
            } else {
                self.stats.dead_instructions_removed += 1;
            }
        }
        map[chunk.instructions.len()] = instructions.len();
        Self::install_rewrite(chunk, instructions, &map);
    }

    /// Walk the entry and catch paths without using the host call stack for branches.
    fn mark_reachable(chunk: &BytecodeChunk, reachable: &mut [bool]) {
        let mut pending = vec![0];
        pending.extend(chunk.exception_handlers.iter().map(|handler| handler.catch_start));
        while let Some(mut i) = pending.pop() {
            while let Some(visited) = reachable.get_mut(i) {
                if *visited {
                    break;
                }
                *visited = true;

                match &chunk.instructions[i] {
                    OpCode::Jump(target) | OpCode::JumpBack(target) => {
                        i = *target;
                        continue;
                    }
                    OpCode::JumpIfFalse(target)
                    | OpCode::JumpIfTrue(target)
                    | OpCode::TryAppendAssign(_, target)
                    | OpCode::TryStringAppendAssign(_, target)
                    | OpCode::GuardAppendPath(target)
                    | OpCode::TryPopRebind(_, _, _, _, target)
                    | OpCode::ForNext(target)
                    | OpCode::BeginTry(target) => pending.push(*target),
                    OpCode::Return | OpCode::ReturnNone | OpCode::Throw => break,
                    _ => {}
                }
                i += 1;
            }
        }
    }

    /// Pass 3: Peephole Optimizations
    /// Optimizes small sequences of instructions
    fn peephole_optimization_pass(&mut self, chunk: &mut BytecodeChunk) {
        let mut new_instructions = Vec::new();
        let mut i = 0;
        let entries = Self::entry_points(chunk);
        let mut map = vec![0; chunk.instructions.len() + 1];

        while i < chunk.instructions.len() {
            map[i] = new_instructions.len();
            let mut optimized = false;

            // Only discard loads that cannot fail during constant conversion.
            if i + 1 < chunk.instructions.len() && !entries[i + 1] {
                if let (OpCode::LoadConst(index), OpCode::Pop) =
                    (&chunk.instructions[i], &chunk.instructions[i + 1])
                {
                    if matches!(
                        chunk.constants.get(*index),
                        Some(
                            Constant::Int(_)
                                | Constant::Float(_)
                                | Constant::String(_)
                                | Constant::Bytes(_)
                                | Constant::Bool(_)
                                | Constant::None
                        )
                    ) {
                        // Skip both instructions
                        self.stats.peephole_optimizations += 1;
                        map[i + 1] = new_instructions.len();
                        i += 2;
                        optimized = true;
                    }
                }
            }

            // Pattern 2: StoreVar followed by LoadVar of same variable
            if !optimized && i + 1 < chunk.instructions.len() && !entries[i + 1] {
                if let (OpCode::StoreVar(var1), OpCode::LoadVar(var2)) =
                    (&chunk.instructions[i], &chunk.instructions[i + 1])
                {
                    if var1 == var2 {
                        // Replace with: StoreVar, Dup (to leave value on stack)
                        // Actually, StoreVar consumes the value, so we need: Dup, StoreVar
                        // But the original pattern already stored it, so just add a Load back
                        // Keep both for now - this is a minor optimization
                        // Better approach: Dup before StoreVar
                        new_instructions.push(OpCode::Dup);
                        new_instructions.push(chunk.instructions[i].clone());
                        self.stats.peephole_optimizations += 1;
                        map[i + 1] = new_instructions.len() - 1;
                        i += 2;
                        optimized = true;
                    }
                }
            }

            // Pattern 3: Pop followed by Pop -> could combine but not worth complexity
            // Pattern 4: Double Jump optimization
            if !optimized && i + 1 < chunk.instructions.len() {
                if let (OpCode::Jump(target1), _) =
                    (&chunk.instructions[i], &chunk.instructions[i + 1])
                {
                    // Check if target is also a jump
                    if *target1 < chunk.instructions.len() {
                        if let OpCode::Jump(target2) = chunk.instructions[*target1] {
                            // Replace with direct jump to final target
                            new_instructions.push(OpCode::Jump(target2));
                            self.stats.peephole_optimizations += 1;
                            i += 1;
                            optimized = true;
                        }
                    }
                }
            }

            // Pattern 5: LoadVar immediately after StoreVar (value still on stack conceptually)
            // This is actually handled by pattern 2 above

            if !optimized {
                new_instructions.push(chunk.instructions[i].clone());
                i += 1;
            }
        }

        map[chunk.instructions.len()] = new_instructions.len();
        Self::install_rewrite(chunk, new_instructions, &map);
    }

    /// Get a summary of optimization results
    /// Infrastructure for optimization reporting
    #[allow(dead_code)]
    pub fn summary(&self) -> String {
        let reduction = if self.stats.total_instructions_before > 0 {
            let diff = self.stats.total_instructions_before - self.stats.total_instructions_after;
            let percent = (diff as f64 / self.stats.total_instructions_before as f64) * 100.0;
            format!("{:.1}%", percent)
        } else {
            "0%".to_string()
        };

        format!(
            "Optimization Summary:\n\
             - Constants folded: {}\n\
             - Dead instructions removed: {}\n\
             - Peephole optimizations: {}\n\
             - Instructions: {} -> {} (reduced by {})",
            self.stats.constants_folded,
            self.stats.dead_instructions_removed,
            self.stats.peephole_optimizations,
            self.stats.total_instructions_before,
            self.stats.total_instructions_after,
            reduction
        )
    }
}

impl Default for Optimizer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_constant_folding_arithmetic() {
        let mut chunk = BytecodeChunk::new();

        // Create: 2 + 3 (should fold to 5)
        let idx1 = chunk.add_constant(Constant::Int(2));
        let idx2 = chunk.add_constant(Constant::Int(3));
        chunk.emit(OpCode::LoadConst(idx1));
        chunk.emit(OpCode::LoadConst(idx2));
        chunk.emit(OpCode::Add);

        let mut optimizer = Optimizer::new();
        optimizer.optimize(&mut chunk);

        // Should be optimized to single LoadConst(5)
        assert_eq!(chunk.instructions.len(), 1);
        assert!(matches!(chunk.instructions[0], OpCode::LoadConst(_)));
        assert_eq!(optimizer.stats.constants_folded, 1);
    }

    #[test]
    fn test_constant_folding_string_concat() {
        let mut chunk = BytecodeChunk::new();

        // Create: "hello" + " world"
        let idx1 = chunk.add_constant(Constant::String("hello".to_string()));
        let idx2 = chunk.add_constant(Constant::String(" world".to_string()));
        chunk.emit(OpCode::LoadConst(idx1));
        chunk.emit(OpCode::LoadConst(idx2));
        chunk.emit(OpCode::Add);

        let mut optimizer = Optimizer::new();
        optimizer.optimize(&mut chunk);

        assert_eq!(chunk.instructions.len(), 1);
        assert_eq!(optimizer.stats.constants_folded, 1);
    }

    #[test]
    fn test_constant_folding_boolean() {
        let mut chunk = BytecodeChunk::new();

        // Create: true && false (should fold to false)
        let idx1 = chunk.add_constant(Constant::Bool(true));
        let idx2 = chunk.add_constant(Constant::Bool(false));
        chunk.emit(OpCode::LoadConst(idx1));
        chunk.emit(OpCode::LoadConst(idx2));
        chunk.emit(OpCode::And);

        let mut optimizer = Optimizer::new();
        optimizer.optimize(&mut chunk);

        assert_eq!(chunk.instructions.len(), 1);
        assert_eq!(optimizer.stats.constants_folded, 1);
    }

    #[test]
    fn test_dead_code_elimination() {
        let mut chunk = BytecodeChunk::new();

        // Create code with unreachable instruction after return
        let idx = chunk.add_constant(Constant::Int(42));
        chunk.emit(OpCode::LoadConst(idx));
        chunk.emit(OpCode::Return);
        chunk.emit(OpCode::LoadConst(idx)); // Dead code
        chunk.emit(OpCode::Pop); // Dead code

        let mut optimizer = Optimizer::new();
        optimizer.optimize(&mut chunk);

        // Dead code after return should be removed
        assert!(optimizer.stats.dead_instructions_removed > 0);
    }

    #[test]
    fn test_peephole_load_pop() {
        let mut chunk = BytecodeChunk::new();

        // Create: LoadConst followed by Pop (useless)
        let idx = chunk.add_constant(Constant::Int(42));
        chunk.emit(OpCode::LoadConst(idx));
        chunk.emit(OpCode::Pop);

        let mut optimizer = Optimizer::new();
        optimizer.optimize(&mut chunk);

        // Both instructions should be removed
        assert_eq!(chunk.instructions.len(), 0);
        assert_eq!(optimizer.stats.peephole_optimizations, 1);
    }

    #[test]
    fn test_no_division_by_zero_folding() {
        let mut chunk = BytecodeChunk::new();

        // Create: 10 / 0 (should NOT fold - runtime error)
        let idx1 = chunk.add_constant(Constant::Int(10));
        let idx2 = chunk.add_constant(Constant::Int(0));
        chunk.emit(OpCode::LoadConst(idx1));
        chunk.emit(OpCode::LoadConst(idx2));
        chunk.emit(OpCode::Div);

        let mut optimizer = Optimizer::new();
        optimizer.optimize(&mut chunk);

        // Should NOT be optimized (div by zero)
        assert_eq!(chunk.instructions.len(), 3);
        assert_eq!(optimizer.stats.constants_folded, 0);
    }

    #[test]
    fn statistics_cover_nested_functions_and_reset_between_runs() {
        let mut nested = BytecodeChunk::new();
        nested.constants = vec![Constant::Int(2), Constant::Int(3)];
        nested.instructions =
            vec![OpCode::LoadConst(0), OpCode::LoadConst(1), OpCode::Add, OpCode::Return];
        let mut chunk = BytecodeChunk::new();
        chunk.constants = vec![Constant::Function(Box::new(nested))];
        chunk.instructions = vec![OpCode::LoadConst(0), OpCode::Return, OpCode::Nop];

        let mut optimizer = Optimizer::new();
        optimizer.optimize(&mut chunk);
        assert_eq!(optimizer.stats.total_instructions_before, 7);
        assert_eq!(optimizer.stats.total_instructions_after, 4);
        assert_eq!(optimizer.stats.constants_folded, 1);
        assert_eq!(optimizer.stats.dead_instructions_removed, 1);
        assert!(optimizer.summary().contains("Instructions: 7 -> 4"));

        optimizer.optimize(&mut chunk);
        assert_eq!(optimizer.stats.total_instructions_before, 4);
        assert_eq!(optimizer.stats.total_instructions_after, 4);
        assert_eq!(optimizer.stats.constants_folded, 0);
        assert_eq!(optimizer.stats.dead_instructions_removed, 0);
    }

    #[test]
    fn reachability_walks_long_branch_chains_on_a_small_stack() {
        std::thread::Builder::new()
            .stack_size(128 * 1024)
            .spawn(|| {
                let branches = 8_192;
                let mut chunk = BytecodeChunk::new();
                for index in 0..branches {
                    let next = (index + 1) * 2;
                    chunk.emit(OpCode::JumpIfFalse(next));
                    chunk.emit(OpCode::Jump(next));
                }
                chunk.emit(OpCode::ReturnNone);
                chunk.emit(OpCode::Nop);
                let mut optimizer = Optimizer::new();
                optimizer.optimize(&mut chunk);
                assert_eq!(chunk.instructions.len(), branches * 2 + 1);
                assert_eq!(optimizer.stats.dead_instructions_removed, 1);
                assert!(matches!(chunk.instructions.last(), Some(OpCode::ReturnNone)));
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn optimizer_leaves_unknown_constant_indices_for_validation() {
        let mut chunk = BytecodeChunk::new();
        chunk.instructions = vec![
            OpCode::LoadConst(0),
            OpCode::LoadConst(1),
            OpCode::Add,
            OpCode::LoadConst(2),
            OpCode::Negate,
            OpCode::LoadConst(3),
            OpCode::Pop,
        ];
        let original = chunk.instructions.clone();
        Optimizer::new().optimize(&mut chunk);
        assert_eq!(chunk.instructions, original);
    }
}

#[cfg(test)]
mod sharing_tests {
    use super::*;
    #[test]
    fn unchanged_straight_line_code_keeps_its_identity() {
        let mut chunk = BytecodeChunk::new();
        chunk.emit(OpCode::LoadVar("argument".into()));
        chunk.emit(OpCode::Return);
        let saved = chunk.clone();
        let mut optimizer = Optimizer::new();
        optimizer.optimize(&mut chunk);
        assert_eq!(saved.code_identity(), chunk.code_identity());
        assert_eq!(optimizer.stats.total_instructions_after, 2);
        chunk.emit(OpCode::Pop);
        optimizer.optimize(&mut chunk);
        assert_eq!(chunk.instructions, saved.instructions);
        assert_eq!(optimizer.stats.dead_instructions_removed, 1);
    }
}
