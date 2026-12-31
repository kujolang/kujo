// File: src/compiler.rs
//
// Bytecode compiler for the Kujo programming language.
// Compiles AST nodes into bytecode instructions for the VM.

use crate::ast::{ArrayElement, DictElement, Expr, Pattern, Stmt};
use crate::bytecode::{BytecodeBindingKind, BytecodeChunk, CaptureSource, Constant, OpCode};
use crate::optimizer::Optimizer;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
mod script_slots;

/// Only the compiler owns this append-only view. Public bytecode mutation
/// and optimizer rewrites cannot stale the index or retain it at runtime.
#[derive(Default)]
struct LiteralIndex {
    indexed: usize,
    numbers: HashMap<(bool, u64), usize>,
    strings: HashMap<String, usize>,
}

impl LiteralIndex {
    fn number(c: &Constant) -> Option<(bool, u64)> {
        match c {
            Constant::Int(n) => Some((false, *n as u64)),
            Constant::Float(f) => Some((true, f.to_bits())),
            _ => None,
        }
    }

    fn insert(&mut self, pool: &mut Vec<Constant>, literal: Constant) -> usize {
        // Other instructions can append constants between literal loads.
        // Always preserve the first matching index, including signed zero.
        for (index, c) in pool.iter().enumerate().skip(self.indexed) {
            if let Some(key) = Self::number(c) {
                self.numbers.entry(key).or_insert(index);
            } else if let Constant::String(s) = c {
                self.strings.entry(s.clone()).or_insert(index);
            }
        }
        self.indexed = pool.len();
        let existing = if let Constant::String(s) = &literal {
            self.strings.get(s)
        } else {
            self.numbers.get(&Self::number(&literal).expect("numeric literal"))
        };
        if let Some(index) = existing {
            return *index;
        }
        pool.push(literal);
        self.indexed
    }
}

/// Compiler state for generating bytecode from AST
#[allow(dead_code)] // Compiler not yet integrated into execution path
pub struct Compiler {
    /// Current bytecode chunk being compiled
    chunk: BytecodeChunk,
    literals: Option<Box<LiteralIndex>>,

    /// Stack of loop start positions for break/continue
    loop_starts: Vec<usize>,

    /// Stack of loop end jump indices to patch for break statements
    loop_ends: Vec<Vec<usize>>,
    loop_continues: Vec<Vec<usize>>,
    loop_runtime_depths: Vec<usize>,
    loop_try_depths: Vec<usize>,
    active_try_depth: usize,
    runtime_scope_depth: usize,

    /// Current scope depth (0 = global)
    scope_depth: usize,

    /// Local variables in current scope
    locals: Vec<Local>,

    /// Next available local slot index
    next_local_slot: usize,

    /// Names of captured variables for this compiler
    upvalue_names: HashSet<String>,
    /// Visible bindings from the definition site. Resolved lazily so unused
    /// outer values are not retained by a closure.
    outer_bindings: HashMap<String, LexicalCapture>,
    capture_sources: Vec<LexicalCapture>,
    runtime_bindings: HashSet<String>,
    runtime_binding_scopes: Vec<HashSet<String>>,
    imports_all: bool,
    import_scopes: Vec<bool>,
    outer_import_depth: Option<usize>,
    environment_bindings: HashMap<String, BytecodeBindingKind>,
    environment_binding_scopes: Vec<HashMap<String, BytecodeBindingKind>>,

    /// Stack of local counts for nested lexical scopes.
    scope_markers: Vec<usize>,

    /// Parent compiler (for nested functions/closures)
    parent: Option<Box<Compiler>>,

    /// Tracks whether the chunk uses logical short-circuit lowering patterns that
    /// current optimizer passes are not yet stack-shape aware for.
    has_logical_short_circuit: bool,

    /// Tracks whether the chunk uses exception-flow lowering patterns that current
    /// optimizer passes are not yet control-flow/stack-shape aware for.
    has_exception_flow: bool,

    /// Tracks whether the chunk uses method-call lowering patterns that current
    /// optimizer passes are not yet stack-shape aware for.
    has_method_call_flow: bool,

    /// Whether this compiler instance can use local slots (function/method/lambda bodies).
    /// The root script compiler keeps declarations in the runtime environment instead.
    uses_local_slots: bool,
}

#[derive(Debug, Clone)]
enum LexicalCapture {
    Local(usize),
    Parent(String),
    Named(String),
    Environment(String, BytecodeBindingKind),
}

#[derive(Debug, Clone)]
#[allow(dead_code)] // Helper struct for incomplete feature
struct Local {
    name: String,
    depth: usize,
    slot: usize,
    binding_kind: BytecodeBindingKind,
    // Optimization hint only: never a runtime type restriction.
    numeric_initializer: bool,
}

#[allow(dead_code)] // Compiler not yet integrated into execution path
impl Compiler {
    fn is_hoistable_top_level_function(stmt: &Stmt) -> bool {
        match stmt {
            Stmt::FuncDef { .. } => true,
            Stmt::Export { stmt } => matches!(stmt.as_ref(), Stmt::FuncDef { .. }),
            _ => false,
        }
    }

    pub fn new() -> Self {
        Self {
            chunk: BytecodeChunk::new(),
            literals: None,
            loop_starts: Vec::new(),
            loop_ends: Vec::new(),
            loop_continues: Vec::new(),
            loop_runtime_depths: Vec::new(),
            loop_try_depths: Vec::new(),
            active_try_depth: 0,
            runtime_scope_depth: 0,
            scope_depth: 0,
            locals: Vec::new(),
            next_local_slot: 0,
            upvalue_names: HashSet::new(),
            outer_bindings: HashMap::new(),
            capture_sources: Vec::new(),
            runtime_bindings: HashSet::new(),
            runtime_binding_scopes: Vec::new(),
            imports_all: false,
            import_scopes: Vec::new(),
            outer_import_depth: None,
            environment_bindings: HashMap::new(),
            environment_binding_scopes: Vec::new(),
            scope_markers: Vec::new(),
            parent: None,
            has_logical_short_circuit: false,
            has_exception_flow: false,
            has_method_call_flow: false,
            uses_local_slots: false,
        }
    }

    /// Compile a list of statements into bytecode
    pub fn compile(&mut self, statements: &[Stmt]) -> Result<BytecodeChunk, String> {
        self.compile_with_optimization(statements, true)
    }

    /// Compile with optional optimization
    pub fn compile_with_optimization(
        &mut self,
        statements: &[Stmt],
        optimize: bool,
    ) -> Result<BytecodeChunk, String> {
        self.emit_program(statements)?;
        self.finish_program(self.chunk.clone(), optimize)
    }

    /// The CLI discards its compiler after one script. Transfer its buffers
    /// rather than copying all instructions and constants before optimization.
    pub(crate) fn compile_script(mut self, statements: &[Stmt]) -> Result<BytecodeChunk, String> {
        self.emit_program(statements)?;
        let chunk = std::mem::replace(&mut self.chunk, BytecodeChunk::new());
        self.finish_program(chunk, true)
    }

    fn emit_program(&mut self, statements: &[Stmt]) -> Result<(), String> {
        // Hoist top-level function declarations so calls can appear earlier in the file.
        for stmt in statements {
            if Self::is_hoistable_top_level_function(stmt) {
                self.compile_stmt(stmt)?;
            }
        }

        for stmt in statements {
            if Self::is_hoistable_top_level_function(stmt) {
                continue;
            }
            self.compile_stmt(stmt)?;
        }

        // Ensure we return None at the end if no explicit return
        self.chunk.emit(OpCode::ReturnNone);

        // Record local slot count
        self.chunk.local_count = self.next_local_slot;

        Ok(())
    }

    fn finish_program(
        &self,
        mut chunk: BytecodeChunk,
        optimize: bool,
    ) -> Result<BytecodeChunk, String> {
        let has_match_case_flow = chunk.instructions.iter().any(|instr| {
            matches!(instr, OpCode::MatchCasePattern(_) | OpCode::BeginCase | OpCode::EndCase)
        });

        if optimize
            && !has_match_case_flow
            && !self.has_logical_short_circuit
            && !self.has_exception_flow
            && !self.has_method_call_flow
        {
            let mut optimizer = Optimizer::new();
            optimizer.optimize(&mut chunk);

            // Keep interactive debug statistics out of captured diagnostics.
            if cfg!(debug_assertions)
                && (optimizer.stats.constants_folded > 0
                    || optimizer.stats.dead_instructions_removed > 0
                    || optimizer.stats.peephole_optimizations > 0)
                && std::io::IsTerminal::is_terminal(&std::io::stderr())
            {
                eprintln!("Compiler optimization: {} constants folded, {} dead instructions removed, {} peephole optimizations",
                    optimizer.stats.constants_folded,
                    optimizer.stats.dead_instructions_removed,
                    optimizer.stats.peephole_optimizations);
            }
        }

        Ok(chunk)
    }

    fn add_local(&mut self, name: &str, depth: usize, binding_kind: BytecodeBindingKind) -> usize {
        let slot = self.next_local_slot;
        self.next_local_slot += 1;
        self.locals.push(Local {
            name: name.to_string(),
            depth,
            slot,
            binding_kind,
            numeric_initializer: false,
        });

        if slot == self.chunk.local_names.len() {
            self.chunk.local_names.push(name.to_string());
        } else if slot < self.chunk.local_names.len() {
            self.chunk.local_names[slot] = name.to_string();
        }

        if slot == self.chunk.local_binding_kinds.len() {
            self.chunk.local_binding_kinds.push(binding_kind);
        } else if slot < self.chunk.local_binding_kinds.len() {
            self.chunk.local_binding_kinds[slot] = binding_kind;
        }

        slot
    }

    fn resolve_local_slot(&self, name: &str) -> Option<usize> {
        if !self.uses_local_slots {
            return None;
        }

        self.locals
            .iter()
            .rev()
            .find(|local| local.name == name && local.depth <= self.scope_depth)
            .map(|local| local.slot)
    }

    fn has_local_in_current_scope(&self, name: &str) -> bool {
        self.locals.iter().rev().any(|local| local.depth == self.scope_depth && local.name == name)
    }

    fn is_inside_loop(&self) -> bool {
        !self.loop_starts.is_empty()
    }

    fn declare_local(
        &mut self,
        name: &str,
        binding_kind: BytecodeBindingKind,
    ) -> Result<usize, String> {
        if self.has_local_in_current_scope(name) {
            return Err(format!("Duplicate declaration in the same scope: {}", name));
        }

        Ok(self.add_local(name, self.scope_depth, binding_kind))
    }

    fn enter_scope(&mut self) {
        self.import_scopes.push(self.imports_all);
        self.scope_markers.push(self.locals.len());
        self.runtime_binding_scopes.push(self.runtime_bindings.clone());
        self.environment_binding_scopes.push(self.environment_bindings.clone());
        self.scope_depth += 1;
    }

    fn exit_scope(&mut self) {
        if let Some(imports_all) = self.import_scopes.pop() {
            self.imports_all = imports_all;
        }
        if let Some(bindings) = self.environment_binding_scopes.pop() {
            self.environment_bindings = bindings;
        }
        if let Some(names) = self.runtime_binding_scopes.pop() {
            self.runtime_bindings = names;
        }
        if let Some(marker) = self.scope_markers.pop() {
            self.locals.truncate(marker);
        }
        self.scope_depth = self.scope_depth.saturating_sub(1);
    }

    fn push_runtime_scope(&mut self) {
        self.chunk.emit(OpCode::PushScope);
        self.runtime_scope_depth += 1;
    }

    fn pop_runtime_scope(&mut self) {
        self.chunk.emit(OpCode::PopScope);
        self.runtime_scope_depth -= 1;
    }

    // Function-local slots already encode lexical identity. Adding environment
    // operations there would unnecessarily exclude otherwise JIT-safe loops.
    fn push_local_aware_runtime_scope(&mut self) {
        if !self.uses_local_slots {
            self.push_runtime_scope();
        }
    }

    fn pop_local_aware_runtime_scope(&mut self) {
        if !self.uses_local_slots {
            self.pop_runtime_scope();
        }
    }

    fn unwind_try_handlers(&mut self, target: usize) {
        // Emit cleanup for this exit only; lexical depth still describes the
        // surrounding code while compiling other branches.
        for _ in target..self.active_try_depth {
            self.chunk.emit(OpCode::EndTry);
        }
    }

    fn unwind_runtime_scopes(&mut self, target: usize) {
        for _ in target..self.runtime_scope_depth {
            self.chunk.emit(OpCode::PopScope);
        }
    }

    fn patch_loop_continues(&mut self) {
        let jumps = std::mem::take(self.loop_continues.last_mut().expect("active loop"));
        for jump in jumps {
            self.chunk.patch_jump(jump);
        }
    }

    fn child_bindings(&self) -> HashMap<String, LexicalCapture> {
        let mut visible = self
            .outer_bindings
            .keys()
            .chain(self.chunk.upvalues.iter())
            .map(|name| (name.clone(), LexicalCapture::Parent(name.clone())))
            .collect::<HashMap<_, _>>();
        for name in &self.runtime_bindings {
            visible.insert(name.clone(), LexicalCapture::Named(name.clone()));
        }
        for (name, kind) in &self.environment_bindings {
            visible.insert(name.clone(), LexicalCapture::Environment(name.clone(), *kind));
        }
        if self.uses_local_slots {
            for local in &self.locals {
                visible.insert(local.name.clone(), LexicalCapture::Local(local.slot));
            }
        }
        visible
    }

    fn resolve_capture(&mut self, name: &str) -> Option<usize> {
        if !self.uses_local_slots || self.runtime_bindings.contains(name) {
            return None;
        }
        if let Some(index) = self.chunk.upvalues.iter().position(|n| n == name) {
            return Some(index);
        }
        let source = self.outer_bindings.get(name).cloned().or_else(|| {
            // Import-all exports are known only at runtime. Resolve only names
            // actually used by descendants, retaining global fallback when the
            // defining frame did not import that name.
            self.outer_import_depth.map(|depth| {
                if depth == 0 {
                    LexicalCapture::Named(name.to_owned())
                } else {
                    LexicalCapture::Parent(name.to_owned())
                }
            })
        })?;
        let index = self.chunk.upvalues.len();
        self.chunk.upvalues.push(name.to_owned());
        self.upvalue_names.insert(name.to_owned());
        self.capture_sources.push(source);
        Some(index)
    }

    fn finish_child(&mut self, child: &mut Compiler) -> Result<(), String> {
        let mut sources = Vec::with_capacity(child.capture_sources.len());
        for source in &child.capture_sources {
            sources.push(match source {
                LexicalCapture::Local(slot) => CaptureSource::Local(*slot),
                LexicalCapture::Named(name) => CaptureSource::Named(name.clone()),
                LexicalCapture::Environment(name, kind) => {
                    CaptureSource::Environment(name.clone(), *kind)
                }
                LexicalCapture::Parent(name) => CaptureSource::Upvalue(
                    self.resolve_capture(name)
                        .ok_or_else(|| format!("Unresolved lexical capture: {}", name))?,
                ),
            });
        }
        child.chunk.capture_sources = Some(sources);
        Ok(())
    }

    fn is_upvalue(&self, name: &str) -> bool {
        self.upvalue_names.contains(name)
    }

    /// Compile a single statement
    fn compile_stmt(&mut self, stmt: &Stmt) -> Result<(), String> {
        match stmt {
            Stmt::ExprStmt(expr) => {
                self.compile_expr(expr)?;
                self.chunk.emit(OpCode::Pop); // Discard expression result
                Ok(())
            }

            Stmt::Let { pattern, value, mutable, .. } => {
                // Compile the value
                self.compile_expr(value)?;

                // Bind the pattern
                let binding_kind = if *mutable {
                    BytecodeBindingKind::Mutable
                } else {
                    BytecodeBindingKind::LetImmutable
                };
                self.compile_pattern_binding(pattern, binding_kind)?;
                if matches!(value, Expr::Int(_) | Expr::Float(_)) {
                    if let Pattern::Identifier(name) = pattern {
                        if let Some(slot) = self.resolve_local_slot(name) {
                            if let Some(local) =
                                self.locals.iter_mut().find(|local| local.slot == slot)
                            {
                                local.numeric_initializer = true;
                            }
                        }
                    }
                }

                // Pop the value from stack - StoreVar peeks, doesn't pop
                // This keeps the stack clean between statements
                self.chunk.emit(OpCode::Pop);

                Ok(())
            }

            Stmt::Assign { target, value } => {
                if !matches!(target, Expr::Identifier(_)) {
                    if let Expr::Call { function, args } = value {
                        if args.len() == 2 && matches!(function.as_ref(), Expr::Identifier(_)) {
                            use crate::interpreter::assignment::{split_target, AccessExpr};
                            let (name, path) = split_target(target)?;
                            for arg in args {
                                self.compile_expr(arg)?;
                            }
                            self.compile_expr(function)?;
                            let guard = self.chunk.emit(OpCode::GuardAppendPath(0));
                            let mut shape = Vec::new();
                            for access in path {
                                match access {
                                    AccessExpr::Index(index) => {
                                        self.compile_expr(index)?;
                                        shape.push(None);
                                    }
                                    AccessExpr::Field(field) => shape.push(Some(field.to_owned())),
                                }
                            }
                            let binding = if let Some(slot) = self.resolve_local_slot(name) {
                                crate::bytecode::MutationBinding::Local(slot)
                            } else {
                                self.resolve_capture(name);
                                crate::bytecode::MutationBinding::Named(name.into())
                            };
                            self.chunk.emit(OpCode::AppendBindingPath(binding, shape));
                            self.chunk.emit(OpCode::Pop);
                            let done = self.chunk.emit(OpCode::Jump(0));
                            self.chunk.patch_jump(guard);
                            self.chunk.emit(OpCode::Call(2));
                            self.compile_assignment(target)?;
                            self.chunk.emit(OpCode::Pop);
                            self.chunk.patch_jump(done);
                            return Ok(());
                        }
                    }
                }

                if let (Expr::Identifier(target_name), Expr::Call { function, args }) =
                    (target, value)
                {
                    if matches!(function.as_ref(), Expr::Identifier(_))
                        && args.len() == 2
                        && matches!(&args[0], Expr::Identifier(name) if name == target_name)
                    {
                        // Preserve the VM's ordinary args-before-callable order.
                        for arg in args {
                            self.compile_expr(arg)?;
                        }
                        self.compile_expr(function)?;
                        let binding = if let Some(slot) = self.resolve_local_slot(target_name) {
                            crate::bytecode::MutationBinding::Local(slot)
                        } else {
                            self.resolve_capture(target_name);
                            crate::bytecode::MutationBinding::Named(target_name.clone())
                        };
                        let fast = self.chunk.emit(OpCode::TryAppendAssign(binding, 0));
                        if let Some(slot) = self.resolve_local_slot(target_name) {
                            self.chunk.emit(OpCode::ReleaseRebindLocal(slot, 2));
                        }
                        self.chunk.emit(OpCode::Call(2));
                        self.compile_assignment(target)?;
                        self.chunk.emit(OpCode::Pop);
                        self.chunk.patch_jump(fast);
                        return Ok(());
                    }
                }
                if let (Expr::Identifier(target_name), Expr::Call { function, args }) =
                    (target, value)
                {
                    if matches!(function.as_ref(), Expr::Identifier(_))
                        && matches!(args.first(), Some(Expr::Identifier(name)) if name == target_name)
                    {
                        if let Some(slot) = self.resolve_local_slot(target_name) {
                            for arg in args {
                                self.compile_expr(arg)?;
                            }
                            self.compile_expr(function)?;
                            self.chunk.emit(OpCode::ReleaseRebindLocal(slot, args.len()));
                            self.chunk.emit(OpCode::Call(args.len()));
                            self.compile_assignment(target)?;
                            self.chunk.emit(OpCode::Pop);
                            return Ok(());
                        }
                    }
                }
                if let (Expr::Identifier(target_name), Expr::BinaryOp { left, op, right }) =
                    (target, value)
                {
                    // Numeric accumulators should retain ordinary Add/Store lowering,
                    // which the numeric JIT supports. This merely skips a speculative
                    // string fast path: later string reassignments still use normal Add.
                    let numeric_initializer =
                        self.resolve_local_slot(target_name).is_some_and(|slot| {
                            self.locals
                                .iter()
                                .any(|local| local.slot == slot && local.numeric_initializer)
                        });
                    if op == "+"
                        && !numeric_initializer
                        && matches!(left.as_ref(), Expr::Identifier(name) if name == target_name)
                        && !matches!(
                            right.as_ref(),
                            Expr::String(_)
                                | Expr::Int(_)
                                | Expr::Float(_)
                                | Expr::Bool(_)
                                | Expr::None
                        )
                    {
                        self.compile_expr(left)?;
                        self.compile_expr(right)?;
                        let binding = if let Some(slot) = self.resolve_local_slot(target_name) {
                            crate::bytecode::MutationBinding::Local(slot)
                        } else {
                            self.resolve_capture(target_name);
                            crate::bytecode::MutationBinding::Named(target_name.clone())
                        };
                        let fast = self.chunk.emit(OpCode::TryStringAppendAssign(binding, 0));
                        self.chunk.emit(OpCode::Add);
                        self.compile_assignment(target)?;
                        self.chunk.emit(OpCode::Pop);
                        self.chunk.patch_jump(fast);
                        return Ok(());
                    }
                    if op == "+" {
                        if let (Expr::Identifier(left_name), Expr::String(_)) = (&**left, &**right)
                        {
                            if left_name == target_name {
                                if let Some(slot) = self.resolve_local_slot(target_name) {
                                    // Readonly bindings must use checked assignment;
                                    // in-place append opcodes do not perform that check.
                                    if self.chunk.local_binding_kinds.get(slot)
                                        != Some(&BytecodeBindingKind::Mutable)
                                    {
                                        self.compile_expr(value)?;
                                        self.compile_assignment(target)?;
                                        self.chunk.emit(OpCode::Pop);
                                        return Ok(());
                                    }
                                    // Use dedicated in-place constant string append opcode
                                    if let Expr::String(s) = &**right {
                                        if let Some(ch) = {
                                            let mut chars = s.chars();
                                            match (chars.next(), chars.next()) {
                                                (Some(c), None) => Some(c),
                                                _ => None,
                                            }
                                        } {
                                            self.chunk
                                                .emit(OpCode::AppendConstCharInPlace(slot, ch));
                                        } else {
                                            self.chunk.emit(OpCode::AppendConstStringInPlace(
                                                slot,
                                                Arc::from(s.clone()),
                                            ));
                                        }
                                        return Ok(());
                                    }

                                    self.compile_expr(right)?;
                                    self.chunk.emit(OpCode::AddInPlace(slot));
                                    self.chunk.emit(OpCode::Pop);
                                    return Ok(());
                                }
                            }
                        }
                    }
                }

                // Compile the value
                self.compile_expr(value)?;

                // Compile the assignment target
                self.compile_assignment(target)?;

                // Pop the value from stack - StoreVar peeks, doesn't pop
                // This keeps the stack clean between statements
                self.chunk.emit(OpCode::Pop);

                Ok(())
            }

            Stmt::If { condition, then_branch, else_branch } => {
                // Compile condition
                self.compile_expr(condition)?;

                // Jump to else block if condition is false
                let else_jump = self.chunk.emit(OpCode::JumpIfFalse(0));
                self.chunk.emit(OpCode::Pop); // Pop condition

                // Compile then block
                self.push_local_aware_runtime_scope();
                self.enter_scope();
                self.compile_sequence(then_branch)?;
                self.exit_scope();
                self.pop_local_aware_runtime_scope();

                // Jump over else block
                let end_jump = self.chunk.emit(OpCode::Jump(0));

                // Patch else jump
                self.chunk.patch_jump(else_jump);
                self.chunk.emit(OpCode::Pop); // Pop condition

                // Compile else block if present
                if let Some(else_stmts) = else_branch {
                    self.push_local_aware_runtime_scope();
                    self.enter_scope();
                    self.compile_sequence(else_stmts)?;
                    self.exit_scope();
                    self.pop_local_aware_runtime_scope();
                }

                // Patch end jump
                self.chunk.patch_jump(end_jump);

                Ok(())
            }

            Stmt::While { condition, body, .. } => {
                let mut fast_exit =
                    if let Some((target_slot, index_slot, limit_slot, append_char)) =
                        self.match_append_char_until_local_pattern(condition, body)
                    {
                        self.chunk.emit(OpCode::AppendConstCharUntilLocalInPlace(
                            target_slot,
                            index_slot,
                            limit_slot,
                            append_char,
                        ));
                        let exit = self.chunk.emit(OpCode::JumpIfTrue(0));
                        self.chunk.emit(OpCode::Pop);
                        Some(exit)
                    } else {
                        None
                    };

                if let Some((map_slot, index_slot, limit_slot)) =
                    self.match_fill_int_map_with_double_until_local_pattern(condition, body)
                {
                    self.chunk.emit(OpCode::FillIntMapWithDoubleUntilLocalInPlace(
                        map_slot, index_slot, limit_slot,
                    ));
                    return Ok(());
                }

                if let Some((map_slot, sum_slot, index_slot, limit_slot)) =
                    self.match_sum_int_map_until_local_pattern(condition, body)
                {
                    // The source can be an array or a dynamically supplied map.
                    // Keep a real loop for misses, handlers and non-integer values.
                    self.chunk
                        .emit(OpCode::TryIndexedSum(map_slot, sum_slot, index_slot, limit_slot));
                    fast_exit = Some(self.chunk.emit(OpCode::JumpIfTrue(0)));
                    self.chunk.emit(OpCode::Pop);
                }

                let loop_start = self.chunk.instructions.len();
                self.loop_starts.push(loop_start);
                self.loop_ends.push(Vec::new());
                self.loop_continues.push(Vec::new());
                self.loop_runtime_depths.push(self.runtime_scope_depth);
                self.loop_try_depths.push(self.active_try_depth);

                // Compile condition
                self.compile_expr(condition)?;

                // Jump to end if condition is false
                let end_jump = self.chunk.emit(OpCode::JumpIfFalse(0));
                self.chunk.emit(OpCode::Pop); // Pop condition

                // Compile body
                self.enter_scope();
                self.push_local_aware_runtime_scope();
                self.compile_sequence(body)?;
                self.exit_scope();
                self.pop_local_aware_runtime_scope();
                self.patch_loop_continues();

                // Jump back to condition
                self.chunk.emit(OpCode::JumpBack(loop_start));

                // Patch end jump
                self.chunk.patch_jump(end_jump);
                self.chunk.emit(OpCode::Pop); // Pop condition

                // Patch all break statements
                if let Some(breaks) = self.loop_ends.pop() {
                    for break_jump in breaks {
                        self.chunk.patch_jump(break_jump);
                    }
                }
                self.loop_starts.pop();
                self.loop_continues.pop();
                self.loop_runtime_depths.pop();
                self.loop_try_depths.pop();

                if let Some(fast_exit) = fast_exit {
                    let done = self.chunk.emit(OpCode::Jump(0));
                    self.chunk.patch_jump(fast_exit);
                    self.chunk.emit(OpCode::Pop);
                    self.chunk.patch_jump(done);
                }

                Ok(())
            }

            Stmt::For { var, iterable, body } => {
                // For now, compile as a while loop with an iterator
                // This is a simplified implementation
                self.enter_scope();
                self.push_local_aware_runtime_scope();

                let iter_var = format!("__iter_{}", self.scope_depth);
                let index_var = format!("__index_{}", self.scope_depth);
                let iter_slot = if self.uses_local_slots {
                    Some(self.declare_local(iter_var.as_str(), BytecodeBindingKind::Mutable)?)
                } else {
                    None
                };
                let index_slot = if self.uses_local_slots {
                    Some(self.declare_local(index_var.as_str(), BytecodeBindingKind::Mutable)?)
                } else {
                    None
                };

                // Evaluate the iterable
                self.compile_expr(iterable)?;
                // Normalize VM for-loop inputs so numeric/string/dict iterations align with
                // interpreter semantics without changing generic index operation rules.
                self.chunk.emit(OpCode::LoadGlobal("__vm_for_iterable".to_string()));
                self.chunk.emit(OpCode::Call(1));

                let loop_var_slot = if self.uses_local_slots {
                    Some(self.declare_local(var, BytecodeBindingKind::Mutable)?)
                } else {
                    None
                };

                if loop_var_slot.is_none() {
                    self.environment_bindings.insert(var.clone(), BytecodeBindingKind::Mutable);
                    let none = self.chunk.add_constant(Constant::None);
                    self.chunk.emit(OpCode::LoadConst(none));
                    self.chunk
                        .emit(OpCode::DefineGlobal(var.clone(), BytecodeBindingKind::Mutable));
                    self.chunk.emit(OpCode::Pop);
                }

                // Store in a temporary variable for iteration
                if let Some(slot) = iter_slot {
                    self.chunk.emit(OpCode::StoreLocal(slot));
                } else {
                    self.chunk.emit(OpCode::StoreVar(iter_var.clone()));
                }

                self.chunk.emit(OpCode::Pop);

                // Create index variable
                let zero_index = self.chunk.add_constant(Constant::Int(0));
                self.chunk.emit(OpCode::LoadConst(zero_index));
                if let Some(slot) = index_slot {
                    self.chunk.emit(OpCode::StoreLocal(slot));
                } else {
                    self.chunk.emit(OpCode::StoreVar(index_var.clone()));
                }

                self.chunk.emit(OpCode::Pop);

                let loop_start = self.chunk.instructions.len();
                self.loop_starts.push(loop_start);
                self.loop_ends.push(Vec::new());
                self.loop_continues.push(Vec::new());
                self.loop_runtime_depths.push(self.runtime_scope_depth);
                self.loop_try_depths.push(self.active_try_depth);

                // Load iterator and index
                if let Some(slot) = iter_slot {
                    self.chunk.emit(OpCode::LoadLocal(slot));
                } else {
                    self.chunk.emit(OpCode::LoadVar(iter_var.clone()));
                }
                if let Some(slot) = index_slot {
                    self.chunk.emit(OpCode::LoadLocal(slot));
                } else {
                    self.chunk.emit(OpCode::LoadVar(index_var.clone()));
                }

                // A single step preserves generator laziness and ordinary array indexing.
                let end_jump = self.chunk.emit(OpCode::ForNext(0));

                // Store in loop variable
                if let Some(slot) = loop_var_slot {
                    self.chunk.emit(OpCode::StoreLocal(slot));
                } else {
                    self.chunk.emit(OpCode::StoreVar(var.clone()));
                }

                self.chunk.emit(OpCode::Pop);

                // Compile body
                self.push_local_aware_runtime_scope();
                self.compile_sequence(body)?;

                self.pop_local_aware_runtime_scope();
                self.patch_loop_continues();

                // Increment index
                if let Some(slot) = index_slot {
                    self.chunk.emit(OpCode::LoadLocal(slot));
                } else {
                    self.chunk.emit(OpCode::LoadVar(index_var.clone()));
                }
                let one_index = self.chunk.add_constant(Constant::Int(1));
                self.chunk.emit(OpCode::LoadConst(one_index));
                self.chunk.emit(OpCode::Add);
                if let Some(slot) = index_slot {
                    self.chunk.emit(OpCode::StoreLocal(slot));
                } else {
                    self.chunk.emit(OpCode::StoreVar(index_var.clone()));
                }

                self.chunk.emit(OpCode::Pop);

                // Jump back to start
                self.chunk.emit(OpCode::JumpBack(loop_start));

                // Patch end jump
                self.chunk.patch_jump(end_jump);

                // Patch all break statements
                if let Some(breaks) = self.loop_ends.pop() {
                    for break_jump in breaks {
                        self.chunk.patch_jump(break_jump);
                    }
                }
                self.loop_starts.pop();
                self.loop_continues.pop();
                self.loop_runtime_depths.pop();
                self.loop_try_depths.pop();
                self.exit_scope();
                self.pop_local_aware_runtime_scope();

                Ok(())
            }

            Stmt::Return(value) => {
                if let Some(expr) = value {
                    self.compile_expr(expr)?;
                    self.unwind_try_handlers(0);
                    self.unwind_runtime_scopes(0);
                    self.chunk.emit(OpCode::Return);
                } else {
                    self.unwind_try_handlers(0);
                    self.unwind_runtime_scopes(0);
                    self.chunk.emit(OpCode::ReturnNone);
                }
                Ok(())
            }

            Stmt::Break => {
                if !self.is_inside_loop() {
                    return Err("break can only be used inside a loop".to_string());
                }

                self.unwind_try_handlers(*self.loop_try_depths.last().expect("active loop"));
                self.unwind_runtime_scopes(*self.loop_runtime_depths.last().expect("active loop"));
                // Add a jump that will be patched later
                let jump_index = self.chunk.emit(OpCode::Jump(0));
                if let Some(breaks) = self.loop_ends.last_mut() {
                    breaks.push(jump_index);
                }
                Ok(())
            }

            Stmt::Continue => {
                if !self.is_inside_loop() {
                    return Err("continue can only be used inside a loop".to_string());
                }

                self.unwind_try_handlers(*self.loop_try_depths.last().expect("active loop"));
                self.unwind_runtime_scopes(*self.loop_runtime_depths.last().expect("active loop"));
                let jump = self.chunk.emit(OpCode::Jump(0));
                self.loop_continues.last_mut().expect("active loop").push(jump);
                Ok(())
            }

            Stmt::FuncDef { name, params, body, is_async, is_generator, .. } => {
                if *is_async && *is_generator {
                    return Err("Async generators are not supported".to_owned());
                }
                // Create a new compiler for the function body
                let mut func_compiler = Compiler::new();
                func_compiler.chunk.name = Some(name.clone());
                func_compiler.chunk.params = params.clone();
                func_compiler.chunk.is_async = *is_async;
                func_compiler.chunk.is_generator = *is_generator;
                func_compiler.scope_depth = 1; // Functions create a new scope (not global)
                func_compiler.uses_local_slots = true;

                // Add parameters as locals
                for param in params {
                    if func_compiler.has_local_in_current_scope(param) {
                        return Err(format!("Duplicate declaration in the same scope: {}", param));
                    }
                    func_compiler.add_local(param, 1, BytecodeBindingKind::Mutable);
                }
                func_compiler.outer_bindings = self.child_bindings();
                func_compiler.outer_import_depth = if self.imports_all {
                    Some(0)
                } else {
                    self.outer_import_depth.map(|depth| depth + 1)
                };
                // Only a nested named function needs lexical self detection.
                // Avoid a whole-tree identifier scan at script startup.
                if self.scope_depth > 0 && Self::collect_used_variables(body).contains(name) {
                    func_compiler.chunk.lexical_self = Some(name.clone());
                    func_compiler.outer_bindings.remove(name);
                    func_compiler.runtime_bindings.insert(name.clone());
                }

                // Compile function body
                func_compiler.compile_sequence(body)?;

                // Ensure function returns None if no explicit return
                func_compiler.chunk.emit(OpCode::ReturnNone);

                // Record local slot count
                func_compiler.chunk.local_count = func_compiler.next_local_slot;
                self.finish_child(&mut func_compiler)?;

                // Add function as constant
                let func_index =
                    self.chunk.add_constant(Constant::Function(Box::new(func_compiler.chunk)));

                // Create closure and store in variable
                self.chunk.emit(OpCode::MakeClosure(func_index));
                if self.uses_local_slots {
                    // Function definitions historically replace same-scope names.
                    // Use a fresh lexical slot so prior snapshots keep their
                    // original value and binding kind.
                    let slot = self.add_local(name, self.scope_depth, BytecodeBindingKind::Mutable);
                    self.chunk.emit(OpCode::DefineLocal(slot));
                } else {
                    self.chunk.emit(OpCode::StoreGlobal(name.clone()));
                }
                self.chunk.emit(OpCode::Pop);

                Ok(())
            }

            Stmt::StructDef { name, fields, methods } => {
                // Compile struct methods into global bytecode functions
                for method_stmt in methods {
                    if let Stmt::FuncDef {
                        name: method_name,
                        params,
                        body,
                        is_async,
                        is_generator,
                        ..
                    } = method_stmt
                    {
                        if *is_async && *is_generator {
                            return Err("Async generators are not supported".to_owned());
                        }

                        let mut func_compiler = Compiler::new();
                        func_compiler.chunk.name = Some(format!("{}.{}", name, method_name));
                        func_compiler.chunk.params = params.clone();
                        func_compiler.chunk.is_async = *is_async;
                        func_compiler.chunk.is_generator = *is_generator;
                        func_compiler.scope_depth = 1;
                        func_compiler.uses_local_slots = true;

                        for param in params {
                            if func_compiler.has_local_in_current_scope(param) {
                                return Err(format!(
                                    "Duplicate declaration in the same scope: {}",
                                    param
                                ));
                            }
                            func_compiler.add_local(param, 1, BytecodeBindingKind::Mutable);
                        }
                        func_compiler.outer_bindings = self.child_bindings();
                        func_compiler.outer_import_depth = if self.imports_all {
                            Some(0)
                        } else {
                            self.outer_import_depth.map(|depth| depth + 1)
                        };
                        if params.first().map(String::as_str) != Some("self") {
                            func_compiler
                                .runtime_bindings
                                .extend(fields.iter().map(|(name, _)| name.clone()));
                        }

                        func_compiler.compile_sequence(body)?;

                        func_compiler.chunk.emit(OpCode::ReturnNone);

                        func_compiler.chunk.local_count = func_compiler.next_local_slot;
                        self.finish_child(&mut func_compiler)?;
                        let func_index = self
                            .chunk
                            .add_constant(Constant::Function(Box::new(func_compiler.chunk)));

                        let global_name = format!("{}.{}", name, method_name);
                        self.chunk.emit(OpCode::MakeClosure(func_index));
                        self.chunk.emit(OpCode::StoreGlobal(global_name));
                    }
                }

                Ok(())
            }

            Stmt::Match { value, cases, default } => {
                // Compile the value to match
                self.compile_expr(value)?;

                let mut case_jumps = Vec::new();
                let mut end_jumps = Vec::new();

                for (pattern_name, body) in cases {
                    let previous_runtime_bindings = self.runtime_bindings.clone();
                    if let Some((_, binding)) = pattern_name.split_once('(') {
                        if let Some(binding) = binding.strip_suffix(')') {
                            if !binding.trim().is_empty() {
                                self.runtime_bindings.insert(binding.trim().to_owned());
                            }
                        }
                    }
                    self.chunk.emit(OpCode::BeginCase);

                    // Duplicate the value for matching
                    self.chunk.emit(OpCode::Dup);

                    // Match with case-pattern aware semantics (including tag-style bindings).
                    self.chunk.emit(OpCode::MatchCasePattern(pattern_name.clone()));

                    // If match fails, jump to next case
                    let next_case_jump = self.chunk.emit(OpCode::JumpIfFalse(0));
                    self.chunk.emit(OpCode::Pop); // Pop match result

                    case_jumps.push(next_case_jump);

                    // Pop the original value since we matched
                    self.chunk.emit(OpCode::Pop);

                    // Compile case body
                    self.compile_sequence(body)?;

                    // Jump to end of match
                    let end_jump = self.chunk.emit(OpCode::Jump(0));
                    end_jumps.push(end_jump);

                    // Patch the jump to next case
                    self.chunk.patch_jump(next_case_jump);
                    self.chunk.emit(OpCode::Pop); // Pop match result

                    self.chunk.emit(OpCode::EndCase);
                    self.runtime_bindings = previous_runtime_bindings;
                }

                // Compile default case if present
                if let Some(default_body) = default {
                    self.chunk.emit(OpCode::Pop); // Pop the value
                    self.compile_sequence(default_body)?;
                } else {
                    // Pop the original value if no case matched
                    self.chunk.emit(OpCode::Pop);
                }

                // Patch all end jumps
                for end_jump in end_jumps {
                    self.chunk.patch_jump(end_jump);
                }

                Ok(())
            }

            Stmt::Loop { condition, body } => {
                let loop_start = self.chunk.instructions.len();
                self.loop_starts.push(loop_start);
                self.loop_ends.push(Vec::new());
                self.loop_continues.push(Vec::new());
                self.loop_runtime_depths.push(self.runtime_scope_depth);
                self.loop_try_depths.push(self.active_try_depth);

                // If there's a condition, check it
                if let Some(cond_expr) = condition {
                    self.compile_expr(cond_expr)?;

                    // Jump to end if condition is false
                    let end_jump = self.chunk.emit(OpCode::JumpIfFalse(0));
                    self.chunk.emit(OpCode::Pop); // Pop condition

                    // Compile body
                    self.enter_scope();
                    self.push_local_aware_runtime_scope();
                    self.compile_sequence(body)?;
                    self.exit_scope();
                    self.pop_local_aware_runtime_scope();
                    self.patch_loop_continues();

                    // Jump back to start
                    self.chunk.emit(OpCode::JumpBack(loop_start));

                    // Patch end jump
                    self.chunk.patch_jump(end_jump);
                    self.chunk.emit(OpCode::Pop); // Pop condition
                } else {
                    // Unconditional loop
                    self.enter_scope();
                    self.push_local_aware_runtime_scope();
                    self.compile_sequence(body)?;
                    self.exit_scope();
                    self.pop_local_aware_runtime_scope();
                    self.patch_loop_continues();

                    // Jump back to start
                    self.chunk.emit(OpCode::JumpBack(loop_start));
                }

                // Patch all break statements
                if let Some(breaks) = self.loop_ends.pop() {
                    for break_jump in breaks {
                        self.chunk.patch_jump(break_jump);
                    }
                }
                self.loop_starts.pop();
                self.loop_continues.pop();
                self.loop_runtime_depths.pop();
                self.loop_try_depths.pop();

                Ok(())
            }

            Stmt::TryExcept { try_block, except_var, except_block } => {
                self.has_exception_flow = true;
                // Set up exception handler
                let try_start = self.chunk.instructions.len();

                // Emit BeginTry with placeholder catch address
                let begin_try_index = self.chunk.emit(OpCode::BeginTry(0));

                // Only the try body owns this handler; entering catch pops it.
                self.active_try_depth += 1;
                self.compile_sequence(try_block)?;
                self.active_try_depth -= 1;

                // End try block
                self.chunk.emit(OpCode::EndTry);

                // Jump over catch block if no exception
                let end_jump = self.chunk.emit(OpCode::Jump(0));

                // Catch block starts here
                let catch_start = self.chunk.instructions.len();

                // Patch BeginTry with actual catch address
                self.chunk.set_jump_target(begin_try_index, catch_start);

                // Begin catch and bind exception to variable
                self.chunk.emit(OpCode::BeginCatch(except_var.clone()));
                let previous_runtime_bindings = self.runtime_bindings.clone();
                self.runtime_bindings.insert(except_var.clone());

                // Compile catch block
                self.compile_sequence(except_block)?;

                // End catch block
                self.chunk.emit(OpCode::EndCatch);
                self.runtime_bindings = previous_runtime_bindings;

                // Patch the jump over catch block
                self.chunk.patch_jump(end_jump);

                // Record exception handler in metadata
                let try_end = catch_start - 1;
                self.chunk.exception_handlers.push(crate::bytecode::ExceptionHandler {
                    try_start,
                    try_end,
                    catch_start,
                    exception_var: except_var.clone(),
                });

                Ok(())
            }

            Stmt::Block(statements) => {
                // Function-local slots already preserve lexical identity, so
                // only environment-backed code needs a runtime scope here.
                self.push_local_aware_runtime_scope();
                self.enter_scope();

                // Compile block statements
                self.compile_sequence(statements)?;

                // Exit scope
                self.exit_scope();
                self.pop_local_aware_runtime_scope();

                Ok(())
            }

            Stmt::Const { name, value, .. } => {
                self.compile_expr(value)?;
                if !self.uses_local_slots || self.scope_depth == 0 {
                    if self.scope_depth > 0 {
                        self.environment_bindings.insert(name.clone(), BytecodeBindingKind::Const);
                    }
                    self.chunk.emit(OpCode::DefineGlobal(name.clone(), BytecodeBindingKind::Const));
                } else {
                    let slot = self.declare_local(name, BytecodeBindingKind::Const)?;
                    self.chunk.emit(OpCode::DefineLocal(slot));
                }

                Ok(())
            }

            Stmt::EnumDef { name: _, variants: _ } => {
                // Enum definitions are handled at runtime for now
                // They don't generate bytecode, just metadata
                Ok(())
            }

            Stmt::Export { stmt } => {
                // Export is just a marker - compile the inner statement
                self.compile_stmt(stmt)?;
                Ok(())
            }

            Stmt::Spawn { body } => {
                self.compile_expr(&Expr::Function {
                    params: Vec::new(),
                    param_types: Vec::new(),
                    return_type: None,
                    body: body.clone(),
                    is_generator: false,
                    is_async: false,
                })?;
                self.chunk.emit(OpCode::SpawnDetached);
                Ok(())
            }

            Stmt::Import { module, symbols } => {
                let import_module_const = self.chunk.add_constant(Constant::String(module.clone()));

                match symbols {
                    Some(symbol_list) => {
                        if self.scope_depth > 0 {
                            self.runtime_bindings.extend(symbol_list.iter().cloned());
                        }
                        if let [symbol_name] = symbol_list.as_slice() {
                            let symbol =
                                self.chunk.add_constant(Constant::String(symbol_name.clone()));
                            self.chunk.emit(OpCode::LoadConst(import_module_const));
                            self.chunk.emit(OpCode::LoadConst(symbol));
                            self.chunk
                                .emit(OpCode::CallNative("__vm_import_symbol".to_string(), 2));
                            self.chunk.emit(OpCode::Pop);
                        } else if !symbol_list.is_empty() {
                            self.chunk.emit(OpCode::LoadConst(import_module_const));
                            for symbol_name in symbol_list {
                                let symbol =
                                    self.chunk.add_constant(Constant::String(symbol_name.clone()));
                                self.chunk.emit(OpCode::LoadConst(symbol));
                            }
                            self.chunk.emit(OpCode::MakeArray(symbol_list.len()));
                            self.chunk
                                .emit(OpCode::CallNative("__vm_import_symbols".to_string(), 2));
                            self.chunk.emit(OpCode::Pop);
                        }
                    }
                    None => {
                        self.imports_all |= self.scope_depth > 0;
                        self.chunk.emit(OpCode::LoadConst(import_module_const));
                        self.chunk.emit(OpCode::CallNative("__vm_import_all".to_string(), 1));
                        self.chunk.emit(OpCode::Pop);
                    }
                }

                Ok(())
            }

            Stmt::Test { .. }
            | Stmt::TestSetup { .. }
            | Stmt::TestTeardown { .. }
            | Stmt::TestGroup { .. } => {
                // These are handled at parse/runtime for now
                // Test statements are executed by test runner
                Ok(())
            }
        }
    }

    fn literal(&mut self, constant: Constant) -> usize {
        if self.chunk.constants.len() < 64 {
            return self.chunk.add_constant(constant);
        }
        self.literals.get_or_insert_with(Box::default).insert(&mut self.chunk.constants, constant)
    }

    /// Compile an expression
    fn compile_expr(&mut self, expr: &Expr) -> Result<(), String> {
        match expr {
            Expr::Int(n) => {
                let index = self.literal(Constant::Int(*n));
                self.chunk.emit(OpCode::LoadConst(index));
                Ok(())
            }

            Expr::Float(f) => {
                let index = self.literal(Constant::Float(*f));
                self.chunk.emit(OpCode::LoadConst(index));
                Ok(())
            }

            Expr::String(s) => {
                let index = self.literal(Constant::String(s.clone()));
                self.chunk.emit(OpCode::LoadConst(index));
                Ok(())
            }

            Expr::Bool(b) => {
                let index = self.chunk.add_constant(Constant::Bool(*b));
                self.chunk.emit(OpCode::LoadConst(index));
                Ok(())
            }

            Expr::Identifier(name) => {
                if let Some(slot) = self.resolve_local_slot(name) {
                    self.chunk.emit(OpCode::LoadLocal(slot));
                } else if let Some(index) = self.resolve_capture(name) {
                    self.chunk.emit(OpCode::LoadCapture(index));
                } else if self.scope_depth == 0 {
                    self.chunk.emit(OpCode::LoadGlobal(name.clone()));
                } else {
                    self.chunk.emit(OpCode::LoadVar(name.clone()));
                }
                Ok(())
            }

            Expr::BinaryOp { left, op, right } => {
                if op == "&&" {
                    self.has_logical_short_circuit = true;
                    self.compile_expr(left)?;
                    let false_branch_jump = self.chunk.emit(OpCode::JumpIfFalse(0));
                    self.chunk.emit(OpCode::Pop);
                    let true_index = self.chunk.add_constant(Constant::Bool(true));
                    self.chunk.emit(OpCode::LoadConst(true_index));
                    self.compile_expr(right)?;
                    self.chunk.emit(OpCode::And);
                    let end_jump = self.chunk.emit(OpCode::Jump(0));

                    self.chunk.patch_jump(false_branch_jump);
                    self.chunk.emit(OpCode::Pop);
                    let false_index = self.chunk.add_constant(Constant::Bool(false));
                    self.chunk.emit(OpCode::LoadConst(false_index));
                    self.chunk.patch_jump(end_jump);
                    return Ok(());
                }

                if op == "||" {
                    self.has_logical_short_circuit = true;
                    self.compile_expr(left)?;
                    let true_branch_jump = self.chunk.emit(OpCode::JumpIfTrue(0));
                    self.chunk.emit(OpCode::Pop);
                    let false_index = self.chunk.add_constant(Constant::Bool(false));
                    self.chunk.emit(OpCode::LoadConst(false_index));
                    self.compile_expr(right)?;
                    self.chunk.emit(OpCode::Or);
                    let end_jump = self.chunk.emit(OpCode::Jump(0));

                    self.chunk.patch_jump(true_branch_jump);
                    self.chunk.emit(OpCode::Pop);
                    let true_index = self.chunk.add_constant(Constant::Bool(true));
                    self.chunk.emit(OpCode::LoadConst(true_index));
                    self.chunk.patch_jump(end_jump);
                    return Ok(());
                }

                if op == "??" {
                    self.compile_expr(left)?;
                    self.chunk.emit(OpCode::Dup);
                    let none_index = self.chunk.add_constant(Constant::None);
                    self.chunk.emit(OpCode::LoadConst(none_index));
                    self.chunk.emit(OpCode::Equal);

                    // If left is NOT null, keep it and skip RHS evaluation.
                    let left_non_null_jump = self.chunk.emit(OpCode::JumpIfFalse(0));

                    // left is null: drop condition + left and evaluate RHS.
                    self.chunk.emit(OpCode::Pop);
                    self.chunk.emit(OpCode::Pop);
                    self.compile_expr(right)?;
                    let end_jump = self.chunk.emit(OpCode::Jump(0));

                    // left is non-null: drop condition and keep left.
                    self.chunk.patch_jump(left_non_null_jump);
                    self.chunk.emit(OpCode::Pop);
                    self.chunk.patch_jump(end_jump);
                    return Ok(());
                }

                if op == "?." {
                    self.compile_expr(left)?;
                    self.chunk.emit(OpCode::Dup);
                    let none_index = self.chunk.add_constant(Constant::None);
                    self.chunk.emit(OpCode::LoadConst(none_index));
                    self.chunk.emit(OpCode::Equal);

                    // If left is NOT null, evaluate field access.
                    let left_non_null_jump = self.chunk.emit(OpCode::JumpIfFalse(0));

                    // left is null: drop condition + left, return null.
                    self.chunk.emit(OpCode::Pop);
                    self.chunk.emit(OpCode::Pop);
                    self.chunk.emit(OpCode::LoadConst(none_index));
                    let end_jump = self.chunk.emit(OpCode::Jump(0));

                    self.chunk.patch_jump(left_non_null_jump);
                    self.chunk.emit(OpCode::Pop);
                    match right.as_ref() {
                        Expr::String(field_name) => {
                            self.chunk.emit(OpCode::FieldGet(field_name.clone()))
                        }
                        _ => return Err(
                            "Optional chaining requires a field-name string on the right-hand side"
                                .to_string(),
                        ),
                    };
                    self.chunk.patch_jump(end_jump);
                    return Ok(());
                }

                if op == "|>" {
                    match right.as_ref() {
                        Expr::Call { function, args } => {
                            self.compile_expr(left)?;
                            for arg in args {
                                self.compile_expr(arg)?;
                            }
                            self.compile_expr(function)?;
                            self.chunk.emit(OpCode::Call(args.len() + 1));
                        }
                        _ => {
                            self.compile_expr(left)?;
                            self.compile_expr(right)?;
                            self.chunk.emit(OpCode::Call(1));
                        }
                    }
                    return Ok(());
                }

                // Compile operands
                self.compile_expr(left)?;
                self.compile_expr(right)?;

                // Emit operation
                match op.as_str() {
                    "+" => self.chunk.emit(OpCode::Add),
                    "-" => self.chunk.emit(OpCode::Sub),
                    "*" => self.chunk.emit(OpCode::Mul),
                    "/" => self.chunk.emit(OpCode::Div),
                    "%" => self.chunk.emit(OpCode::Mod),
                    "==" => self.chunk.emit(OpCode::Equal),
                    "!=" => self.chunk.emit(OpCode::NotEqual),
                    "<" => self.chunk.emit(OpCode::LessThan),
                    ">" => self.chunk.emit(OpCode::GreaterThan),
                    "<=" => self.chunk.emit(OpCode::LessEqual),
                    ">=" => self.chunk.emit(OpCode::GreaterEqual),
                    "&&" => self.chunk.emit(OpCode::And),
                    "||" => self.chunk.emit(OpCode::Or),
                    _ => return Err(format!("Unknown binary operator: {}", op)),
                };

                Ok(())
            }

            Expr::UnaryOp { op, operand } => {
                self.compile_expr(operand)?;

                match op.as_str() {
                    "-" => self.chunk.emit(OpCode::Negate),
                    "!" => self.chunk.emit(OpCode::Not),
                    _ => return Err(format!("Unknown unary operator: {}", op)),
                };

                Ok(())
            }

            Expr::Call { function, args } => {
                // Method-call sugar: obj.method(a, b) should lower to a receiver-aware
                // call path rather than a plain function call of FieldGet.
                if let Expr::FieldAccess { object, field } = function.as_ref() {
                    self.has_method_call_flow = true;
                    // Receiver becomes first argument.
                    self.compile_expr(object)?;
                    for arg in args {
                        self.compile_expr(arg)?;
                    }

                    // Re-load receiver for FieldGet so method lookup can resolve the member.
                    self.compile_expr(object)?;
                    self.chunk.emit(OpCode::FieldGet(field.clone()));

                    // +1 accounts for receiver argument.
                    self.chunk.emit(OpCode::Call(args.len() + 1));
                    return Ok(());
                }

                // Compile arguments (bottom to top on stack)
                for arg in args {
                    self.compile_expr(arg)?;
                }

                // Compile function expression
                self.compile_expr(function)?;

                // Emit call with argument count
                self.chunk.emit(OpCode::Call(args.len()));

                Ok(())
            }

            Expr::ArrayLiteral(elements) => {
                // Check if we have any spread operations
                let has_spread = elements.iter().any(|e| matches!(e, ArrayElement::Spread(_)));

                if has_spread {
                    // With spreads, push a marker first, then all elements
                    self.chunk.emit(OpCode::PushArrayMarker);
                }

                // Compile all elements and spreads
                for element in elements {
                    match element {
                        ArrayElement::Single(expr) => {
                            self.compile_expr(expr)?;
                        }
                        ArrayElement::Spread(expr) => {
                            self.compile_expr(expr)?;
                            self.chunk.emit(OpCode::SpreadArray);
                        }
                    }
                }

                // MakeArray will collect everything
                // If there was a marker, it collects until marker
                // Otherwise, it collects exactly 'count' elements
                if has_spread {
                    self.chunk.emit(OpCode::MakeArrayFromMarker);
                } else {
                    self.chunk.emit(OpCode::MakeArray(elements.len()));
                }

                Ok(())
            }

            Expr::DictLiteral(elements) => {
                let mut pair_count = 0;
                let mut const_keys = Vec::new();
                let mut seen_keys = HashSet::new();
                let mut all_string_keys = true;
                let mut has_spread = false;

                for element in elements {
                    match element {
                        DictElement::Pair(key, _value) => {
                            if let Expr::String(s) = key {
                                const_keys.push(Arc::from(s.clone()));
                                // FixedDict assumes unique keys. Keep duplicate literals on
                                // the ordered map path so every value is evaluated and
                                // the last occurrence wins.
                                if !seen_keys.insert(s.as_str()) {
                                    all_string_keys = false;
                                }
                            } else {
                                all_string_keys = false;
                            }
                            pair_count += 1;
                        }
                        DictElement::Spread(_) => {
                            has_spread = true;
                        }
                    }
                }

                if all_string_keys && !has_spread {
                    if const_keys.is_empty() {
                        self.chunk.emit(OpCode::MakeDict(0));
                        return Ok(());
                    }
                    for element in elements {
                        if let DictElement::Pair(_, value) = element {
                            self.compile_expr(value)?;
                        }
                    }
                    self.chunk.emit(OpCode::MakeDictWithKeys(Arc::new(const_keys)));
                    return Ok(());
                }

                if has_spread {
                    // Marker sentinel pair for MakeDictFromMarker
                    self.chunk.emit(OpCode::PushArrayMarker);
                    self.chunk.emit(OpCode::PushArrayMarker);
                }

                for element in elements {
                    match element {
                        DictElement::Pair(key, value) => {
                            self.compile_expr(key)?;
                            self.compile_expr(value)?;
                        }
                        DictElement::Spread(expr) => {
                            self.compile_expr(expr)?;
                            self.chunk.emit(OpCode::SpreadDict);
                        }
                    }
                }

                if has_spread {
                    self.chunk.emit(OpCode::MakeDictFromMarker);
                } else {
                    self.chunk.emit(OpCode::MakeDict(pair_count));
                }

                Ok(())
            }

            Expr::IndexAccess { object, index } => {
                // Optimization: if object is a local variable identifier, use IndexGetInPlace
                if let Expr::Identifier(name) = &**object {
                    if let Some(slot) = self.resolve_local_slot(name) {
                        // Compile index and emit optimized opcode
                        self.compile_expr(index)?;
                        self.chunk.emit(OpCode::IndexGetInPlace(slot));
                        return Ok(());
                    }
                }

                // Default path: load object, then index
                self.compile_expr(object)?;
                self.compile_expr(index)?;
                self.chunk.emit(OpCode::IndexGet);
                Ok(())
            }

            Expr::FieldAccess { object, field } => {
                if let Expr::Identifier(name) = &**object {
                    if let Some(slot) = self.resolve_local_slot(name) {
                        self.chunk.emit(OpCode::FieldGetLocal(slot, field.clone()));
                        return Ok(());
                    }
                }
                self.compile_expr(object)?;
                self.chunk.emit(OpCode::FieldGet(field.clone()));
                Ok(())
            }

            Expr::Function { params, body, is_generator, is_async, .. } => {
                if *is_async && *is_generator {
                    return Err("Async generators are not supported".to_owned());
                }
                // Create anonymous function
                let mut func_compiler = Compiler::new();
                func_compiler.chunk.name = Some("<lambda>".to_string());
                func_compiler.chunk.is_async = *is_async;
                func_compiler.chunk.is_generator = *is_generator;
                func_compiler.chunk.params = params.clone();
                func_compiler.scope_depth = 1; // Functions create a new scope (not global)
                func_compiler.uses_local_slots = true;

                // Add parameters as locals
                for param in params {
                    if func_compiler.has_local_in_current_scope(param) {
                        return Err(format!("Duplicate declaration in the same scope: {}", param));
                    }
                    func_compiler.add_local(param, 1, BytecodeBindingKind::Mutable);
                }
                func_compiler.outer_bindings = self.child_bindings();
                func_compiler.outer_import_depth = if self.imports_all {
                    Some(0)
                } else {
                    self.outer_import_depth.map(|depth| depth + 1)
                };

                // Compile function body
                func_compiler.compile_sequence(body)?;

                func_compiler.chunk.emit(OpCode::ReturnNone);

                func_compiler.chunk.local_count = func_compiler.next_local_slot;
                self.finish_child(&mut func_compiler)?;
                let func_index =
                    self.chunk.add_constant(Constant::Function(Box::new(func_compiler.chunk)));
                self.chunk.emit(OpCode::MakeClosure(func_index));

                Ok(())
            }

            Expr::Ok(value) => {
                self.compile_expr(value)?;
                self.chunk.emit(OpCode::MakeOk);
                Ok(())
            }

            Expr::Err(value) => {
                self.compile_expr(value)?;
                self.chunk.emit(OpCode::MakeErr);
                Ok(())
            }

            Expr::Some(value) => {
                self.compile_expr(value)?;
                self.chunk.emit(OpCode::MakeSome);
                Ok(())
            }

            Expr::None => {
                self.chunk.emit(OpCode::MakeNone);
                Ok(())
            }

            Expr::Try(expr) => {
                self.has_exception_flow = true;
                self.compile_expr(expr)?;
                self.chunk.emit(OpCode::TryUnwrap);
                Ok(())
            }

            Expr::StructInstance { name, fields } => {
                // Compile field values
                let mut field_names = Vec::new();
                for (field_name, field_value) in fields {
                    field_names.push(field_name.clone());
                    self.compile_expr(field_value)?;
                }

                self.chunk.emit(OpCode::MakeStruct(name.clone(), field_names));
                Ok(())
            }

            Expr::Tag(tag, values) => {
                // Special handling for throw - it's a control flow primitive
                if tag == "throw" {
                    self.has_exception_flow = true;
                    // Compile error value
                    if values.len() != 1 {
                        return Err("throw() requires exactly one argument".to_string());
                    }
                    self.compile_expr(&values[0])?;

                    // Emit throw instruction
                    self.chunk.emit(OpCode::Throw);

                    return Ok(());
                }

                // Canonical Result/Option tag constructors should map to dedicated
                // runtime value opcodes so VM match semantics can inspect structured values.
                if tag == "Result::Ok" {
                    if values.len() != 1 {
                        return Err("Result::Ok(...) requires exactly one argument".to_string());
                    }
                    self.compile_expr(&values[0])?;
                    self.chunk.emit(OpCode::MakeOk);
                    return Ok(());
                }

                if tag == "Result::Err" {
                    if values.len() != 1 {
                        return Err("Result::Err(...) requires exactly one argument".to_string());
                    }
                    self.compile_expr(&values[0])?;
                    self.chunk.emit(OpCode::MakeErr);
                    return Ok(());
                }

                if tag == "Option::Some" {
                    if values.len() != 1 {
                        return Err("Option::Some(...) requires exactly one argument".to_string());
                    }
                    self.compile_expr(&values[0])?;
                    self.chunk.emit(OpCode::MakeSome);
                    return Ok(());
                }

                if tag == "Option::None" {
                    if !values.is_empty() {
                        return Err("Option::None takes no arguments".to_string());
                    }
                    self.chunk.emit(OpCode::MakeNone);
                    return Ok(());
                }

                // Compile tag values for other tags
                for value in values {
                    self.compile_expr(value)?;
                }

                // For now, treat as array with tag name
                // Deferred post-v1 optimization backlog: specialized enum value layout/handling.
                let tag_index = self.chunk.add_constant(Constant::String(tag.clone()));
                self.chunk.emit(OpCode::LoadConst(tag_index));
                self.chunk.emit(OpCode::MakeArray(values.len() + 1));

                Ok(())
            }

            Expr::InterpolatedString(parts) => {
                // Compile each part and concatenate
                for part in parts {
                    match part {
                        crate::ast::InterpolatedStringPart::Text(s) => {
                            let index = self.chunk.add_constant(Constant::String(s.clone()));
                            self.chunk.emit(OpCode::LoadConst(index));
                        }
                        crate::ast::InterpolatedStringPart::Expr(e) => {
                            self.compile_expr(e)?;
                            // Convert to string using to_string builtin
                            self.chunk.emit(OpCode::LoadGlobal("to_string".to_string()));
                            self.chunk.emit(OpCode::Call(1));
                        }
                    }
                }

                // Concatenate all parts
                // Deferred post-v1 optimization backlog: dedicated string-builder opcode path.
                for _ in 1..parts.len() {
                    self.chunk.emit(OpCode::Add); // String concatenation
                }

                Ok(())
            }

            Expr::Yield(value_expr) => {
                // Compile the value to yield (or None if no value)
                if let Some(expr) = value_expr {
                    self.compile_expr(expr)?;
                } else {
                    let none_index = self.chunk.add_constant(Constant::None);
                    self.chunk.emit(OpCode::LoadConst(none_index));
                }

                // Emit yield instruction
                // This saves the current state and returns to caller
                self.chunk.emit(OpCode::Yield);

                // Mark the chunk as a generator
                self.chunk.is_generator = true;

                Ok(())
            }

            Expr::Await(promise_expr) => {
                // Compile the promise expression
                self.compile_expr(promise_expr)?;

                // Emit await instruction
                // This suspends execution until the promise resolves
                self.chunk.emit(OpCode::Await);

                // Await does not change the callable's declared kind. Ordinary
                // functions and synchronous generators may await a promise.

                Ok(())
            }

            Expr::MethodCall { object, method, args } => {
                self.has_method_call_flow = true;
                // Method calls are sugar for calling a method on an object
                // Translate: obj.method(a, b) -> method(obj, a, b)

                // Compile the object (becomes first argument)
                self.compile_expr(object)?;

                // Compile other arguments
                for arg in args {
                    self.compile_expr(arg)?;
                }

                // Load the method (it's either a field or a built-in method)
                // For built-in iterator methods (map, filter, etc.), use native calls
                match method.as_str() {
                    "map" | "filter" | "reduce" | "collect" | "take" | "skip" | "zip"
                    | "enumerate" | "flatten" | "chunk" => {
                        // These are native iterator functions
                        self.chunk.emit(OpCode::CallNative(method.clone(), args.len() + 1));
                    }
                    _ => {
                        // General method call: load field then call
                        self.compile_expr(object)?;
                        self.chunk.emit(OpCode::FieldGet(method.clone()));

                        // Move function to top of stack (after arguments)
                        // Stack: [obj, arg1, arg2, ..., method]
                        // Need: [obj, arg1, arg2, ..., method] for Call

                        self.chunk.emit(OpCode::Call(args.len() + 1)); // +1 for object as first arg
                    }
                }

                Ok(())
            }

            Expr::Spread(_) => {
                Err("Spread operator cannot be compiled as standalone expression".to_string())
            }
        }
    }

    fn register_runtime_pattern(&mut self, pattern: &Pattern, kind: BytecodeBindingKind) {
        match pattern {
            Pattern::Identifier(name) => {
                self.runtime_bindings.insert(name.clone());
                if !self.uses_local_slots && self.scope_depth > 0 {
                    self.environment_bindings.insert(name.clone(), kind);
                }
            }
            Pattern::Array { elements, rest } => {
                for element in elements {
                    self.register_runtime_pattern(element, kind);
                }
                if let Some(name) = rest {
                    self.runtime_bindings.insert(name.clone());
                    if !self.uses_local_slots && self.scope_depth > 0 {
                        self.environment_bindings.insert(name.clone(), kind);
                    }
                }
            }
            Pattern::Dict { keys, rest } => {
                self.runtime_bindings.extend(keys.iter().cloned());
                if !self.uses_local_slots && self.scope_depth > 0 {
                    self.environment_bindings.extend(keys.iter().map(|name| (name.clone(), kind)));
                }
                if let Some(name) = rest {
                    self.runtime_bindings.insert(name.clone());
                    if !self.uses_local_slots && self.scope_depth > 0 {
                        self.environment_bindings.insert(name.clone(), kind);
                    }
                }
            }
            Pattern::Ignore => {}
        }
    }

    /// Compile pattern binding (for let statements)
    fn compile_pattern_binding(
        &mut self,
        pattern: &Pattern,
        binding_kind: BytecodeBindingKind,
    ) -> Result<(), String> {
        match pattern {
            Pattern::Identifier(name) => {
                if !self.uses_local_slots || self.scope_depth == 0 {
                    if self.scope_depth > 0 {
                        self.environment_bindings.insert(name.clone(), binding_kind);
                    }
                    self.chunk.emit(OpCode::DefineGlobal(name.clone(), binding_kind));
                } else {
                    let slot = self.declare_local(name, binding_kind)?;
                    self.chunk.emit(OpCode::DefineLocal(slot));
                }
                Ok(())
            }

            // Statement lowering drops the initializer once for every binding.
            // An ignored binding consumes no additional operands.
            Pattern::Ignore => Ok(()),

            Pattern::Array { elements: _, rest: _ } => {
                self.register_runtime_pattern(pattern, binding_kind);
                // Use MatchPattern for complex binding
                let pattern_index = self.chunk.add_constant(Constant::Pattern(pattern.clone()));
                self.chunk.emit(OpCode::MatchPattern(pattern_index, binding_kind));
                self.chunk.emit(OpCode::Pop); // Pop the success bool
                Ok(())
            }

            Pattern::Dict { keys: _, rest: _ } => {
                self.register_runtime_pattern(pattern, binding_kind);
                // Use MatchPattern for complex binding
                let pattern_index = self.chunk.add_constant(Constant::Pattern(pattern.clone()));
                self.chunk.emit(OpCode::MatchPattern(pattern_index, binding_kind));
                self.chunk.emit(OpCode::Pop); // Pop the success bool
                Ok(())
            }
        }
    }

    /// Compile assignment target
    fn compile_sequence(&mut self, statements: &[Stmt]) -> Result<(), String> {
        let mut skip_next = false;
        for (i, stmt) in statements.iter().enumerate() {
            if skip_next {
                skip_next = false;
                continue;
            }
            if i == 0
                && self.uses_local_slots
                && self.scope_depth == 1
                && self.chunk.instructions.is_empty()
            {
                if let Some(source) =
                    crate::interpreter::assignment::initial_parameter_alias(statements)
                {
                    if self.chunk.params.iter().any(|p| p == source) {
                        if let (Some(slot), Stmt::Let { pattern, mutable, .. }) =
                            (self.resolve_local_slot(source), stmt)
                        {
                            self.chunk.emit(OpCode::LoadLocal(slot));
                            self.chunk.emit(OpCode::ReleaseDeadLocal(slot));
                            self.compile_pattern_binding(
                                pattern,
                                if *mutable {
                                    BytecodeBindingKind::Mutable
                                } else {
                                    BytecodeBindingKind::LetImmutable
                                },
                            )?;
                            self.chunk.emit(OpCode::Pop);
                            continue;
                        }
                    }
                }
            }
            if self.uses_local_slots && self.scope_depth > 0 {
                if let Some((root, pair, function, args, mutable)) =
                    crate::interpreter::assignment::pop_rebind_pair(stmt, statements.get(i + 1))
                {
                    for arg in args {
                        self.compile_expr(arg)?;
                    }
                    self.compile_expr(function)?;
                    let (_, path) = crate::interpreter::assignment::split_target(&args[0])?;
                    let mut shape = Vec::new();
                    for access in path {
                        match access {
                            crate::interpreter::assignment::AccessExpr::Field(field) => {
                                shape.push(Some(field.to_string()))
                            }
                            crate::interpreter::assignment::AccessExpr::Index(index) => {
                                self.compile_expr(index)?;
                                shape.push(None);
                            }
                        }
                    }
                    let binding = if let Some(slot) = self.resolve_local_slot(root) {
                        crate::bytecode::MutationBinding::Local(slot)
                    } else {
                        self.resolve_capture(root);
                        crate::bytecode::MutationBinding::Named(root.into())
                    };
                    let kind = if mutable {
                        BytecodeBindingKind::Mutable
                    } else {
                        BytecodeBindingKind::LetImmutable
                    };
                    let pair_slot = self.declare_local(pair, kind)?;
                    let fast = self.chunk.emit(OpCode::TryPopRebind(
                        binding,
                        pair_slot,
                        args.len(),
                        shape,
                        0,
                    ));
                    self.chunk.emit(OpCode::Call(args.len()));
                    self.chunk.emit(OpCode::DefineLocal(pair_slot));
                    self.chunk.emit(OpCode::Pop);
                    self.compile_stmt(&statements[i + 1])?;
                    let end = self.chunk.emit(OpCode::Jump(0));
                    self.chunk.patch_jump(fast);
                    self.chunk.emit(OpCode::DefineLocal(pair_slot));
                    self.chunk.emit(OpCode::Pop);
                    self.chunk.patch_jump(end);
                    skip_next = true;
                    continue;
                }
            }
            self.compile_stmt(stmt)?;
        }
        Ok(())
    }

    fn compile_assignment(&mut self, target: &Expr) -> Result<(), String> {
        if matches!(target,
            Expr::IndexAccess { object, .. } | Expr::FieldAccess { object, .. }
                if !matches!(&**object, Expr::Identifier(_)))
        {
            use crate::interpreter::assignment::{split_target, AccessExpr};
            let (name, path) = split_target(target)?;
            let mut shape = Vec::with_capacity(path.len());
            for access in path {
                match access {
                    AccessExpr::Index(index) => {
                        self.compile_expr(index)?;
                        shape.push(None);
                    }
                    AccessExpr::Field(field) => shape.push(Some(field.to_string())),
                }
            }
            let binding = if let Some(slot) = self.resolve_local_slot(name) {
                crate::bytecode::MutationBinding::Local(slot)
            } else {
                self.resolve_capture(name);
                crate::bytecode::MutationBinding::Named(name.into())
            };
            self.chunk.emit(OpCode::UpdateBindingPath(binding, shape));
            return Ok(());
        }
        match target {
            Expr::Identifier(name) => {
                if let Some(slot) = self.resolve_local_slot(name) {
                    self.chunk.emit(OpCode::StoreLocal(slot));
                } else if let Some(index) = self.resolve_capture(name) {
                    self.chunk.emit(OpCode::StoreCapture(index));
                } else if self.uses_local_slots && self.scope_depth > 0 {
                    self.runtime_bindings.insert(name.clone());
                    // Mirror interpreter semantics for `:=` assignment:
                    // assign into an existing outer binding when present;
                    // otherwise define in the current runtime scope.
                    self.chunk.emit(OpCode::StoreVar(name.clone()));
                } else if self.scope_depth == 0 {
                    self.chunk.emit(OpCode::StoreGlobal(name.clone()));
                } else {
                    self.runtime_bindings.insert(name.clone());
                    self.chunk.emit(OpCode::StoreVar(name.clone()));
                }
                Ok(())
            }

            Expr::IndexAccess { object, index } => {
                // Optimization: if object is a local variable identifier, use IndexSetInPlace
                if let Expr::Identifier(name) = &**object {
                    if let Some(slot) = self.resolve_local_slot(name) {
                        // Value is already on stack from assignment
                        // Compile index and emit optimized opcode
                        self.compile_expr(index)?;
                        self.chunk.emit(OpCode::IndexSetInPlace(slot));
                        return Ok(());
                    } else if self.scope_depth == 0 && !self.is_upvalue(name) {
                        // Evaluate the index before checking/loading its replacement root.
                        self.compile_expr(index)?;
                        self.chunk.emit(OpCode::EnsureMutableGlobalForMutation(name.clone()));
                        self.compile_expr(object)?;
                        self.chunk.emit(OpCode::Swap);
                        self.chunk.emit(OpCode::IndexSet);
                        self.chunk.emit(OpCode::StoreGlobal(name.clone()));
                        return Ok(());
                    }
                }

                // Read the root after the index, then restore IndexSet's operand order.
                // Swap moves values without retaining another collection snapshot.
                self.compile_expr(index)?;
                self.compile_expr(object)?;
                self.chunk.emit(OpCode::Swap);
                self.chunk.emit(OpCode::IndexSet);

                // Nested targets were handled above; this is a binding root.
                self.compile_assignment(object)?;
                Ok(())
            }

            Expr::FieldAccess { object, field } => {
                // Value is already on stack
                if let Expr::Identifier(name) = &**object {
                    if self.scope_depth == 0 && !self.is_upvalue(name) {
                        self.chunk.emit(OpCode::EnsureMutableGlobalForMutation(name.clone()));
                    }
                }
                self.compile_expr(object)?;
                self.chunk.emit(OpCode::FieldSet(field.clone()));
                // FieldSet produces a new value; publish it to the owning binding.
                if matches!(&**object, Expr::Identifier(_)) {
                    self.compile_assignment(object)?;
                }
                Ok(())
            }

            _ => Err("Invalid assignment target".to_string()),
        }
    }

    /// Check if a variable is a local
    fn is_local(&self, name: &str) -> bool {
        self.resolve_local_slot(name).is_some()
    }

    /// Check if an expression is pure (no side effects) and safe to elide
    fn expr_is_pure(&self, expr: &Expr) -> bool {
        match expr {
            Expr::Int(_) | Expr::Float(_) | Expr::String(_) | Expr::Bool(_) | Expr::None => true,
            Expr::Identifier(name) => {
                self.resolve_local_slot(name).is_some() || self.is_upvalue(name)
            }
            Expr::UnaryOp { operand, .. } => self.expr_is_pure(operand),
            Expr::BinaryOp { left, right, .. } => {
                self.expr_is_pure(left) && self.expr_is_pure(right)
            }
            Expr::ArrayLiteral(elements) => elements.iter().all(|elem| match elem {
                ArrayElement::Single(expr) | ArrayElement::Spread(expr) => self.expr_is_pure(expr),
            }),
            Expr::DictLiteral(entries) => entries.iter().all(|entry| match entry {
                DictElement::Pair(key, value) => self.expr_is_pure(key) && self.expr_is_pure(value),
                DictElement::Spread(expr) => self.expr_is_pure(expr),
            }),
            Expr::StructInstance { fields, .. } => {
                fields.iter().all(|(_, expr)| self.expr_is_pure(expr))
            }
            Expr::InterpolatedString(parts) => parts.iter().all(|part| match part {
                crate::ast::InterpolatedStringPart::Text(_) => true,
                crate::ast::InterpolatedStringPart::Expr(expr) => self.expr_is_pure(expr),
            }),
            Expr::Ok(expr) | Expr::Err(expr) | Expr::Some(expr) | Expr::Try(expr) => {
                self.expr_is_pure(expr)
            }
            Expr::Tag(_, values) => values.iter().all(|expr| self.expr_is_pure(expr)),
            _ => false,
        }
    }

    fn match_append_char_until_local_pattern(
        &self,
        condition: &Expr,
        body: &[Stmt],
    ) -> Option<(usize, usize, usize, char)> {
        if body.len() != 2 {
            return None;
        }

        let (index_name, limit_name) = match condition {
            Expr::BinaryOp { left, op, right } if op == "<" => match (&**left, &**right) {
                (Expr::Identifier(index_name), Expr::Identifier(limit_name)) => {
                    (index_name.as_str(), limit_name.as_str())
                }
                _ => return None,
            },
            _ => return None,
        };

        let (target_name, append_char) = match &body[0] {
            Stmt::Assign {
                target: Expr::Identifier(target_name),
                value: Expr::BinaryOp { left, op, right },
            } if op == "+" => match (&**left, &**right) {
                (Expr::Identifier(left_name), Expr::String(append_str))
                    if left_name == target_name =>
                {
                    let mut chars = append_str.chars();
                    match (chars.next(), chars.next()) {
                        (Some(ch), None) => (target_name.as_str(), ch),
                        _ => return None,
                    }
                }
                _ => return None,
            },
            _ => return None,
        };

        match &body[1] {
            Stmt::Assign {
                target: Expr::Identifier(target_name),
                value: Expr::BinaryOp { left, op, right },
            } if op == "+" && target_name == index_name => match (&**left, &**right) {
                (Expr::Identifier(left_name), Expr::Int(1)) if left_name == index_name => {}
                _ => return None,
            },
            _ => return None,
        }

        let target_slot = self.resolve_local_slot(target_name)?;
        let index_slot = self.resolve_local_slot(index_name)?;
        let limit_slot = self.resolve_local_slot(limit_name)?;

        Some((target_slot, index_slot, limit_slot, append_char))
    }

    fn match_sum_int_map_until_local_pattern(
        &self,
        condition: &Expr,
        body: &[Stmt],
    ) -> Option<(usize, usize, usize, usize)> {
        if body.len() != 2 {
            return None;
        }

        let (index_name, limit_name) = match condition {
            Expr::BinaryOp { left, op, right } if op == "<" => match (&**left, &**right) {
                (Expr::Identifier(index_name), Expr::Identifier(limit_name)) => {
                    (index_name.as_str(), limit_name.as_str())
                }
                _ => return None,
            },
            _ => return None,
        };

        let (sum_name, map_name) = match &body[0] {
            Stmt::Assign {
                target: Expr::Identifier(sum_name),
                value: Expr::BinaryOp { left, op, right },
            } if op == "+" => match (&**left, &**right) {
                (Expr::Identifier(left_sum_name), Expr::IndexAccess { object, index })
                    if left_sum_name == sum_name =>
                {
                    match (&**object, &**index) {
                        (Expr::Identifier(map_name), Expr::Identifier(index_var))
                            if index_var == index_name =>
                        {
                            (sum_name.as_str(), map_name.as_str())
                        }
                        _ => return None,
                    }
                }
                _ => return None,
            },
            _ => return None,
        };

        match &body[1] {
            Stmt::Assign {
                target: Expr::Identifier(target_name),
                value: Expr::BinaryOp { left, op, right },
            } if op == "+" && target_name == index_name => match (&**left, &**right) {
                (Expr::Identifier(left_name), Expr::Int(1)) if left_name == index_name => {}
                _ => return None,
            },
            _ => return None,
        }

        let map_slot = self.resolve_local_slot(map_name)?;
        let sum_slot = self.resolve_local_slot(sum_name)?;
        let index_slot = self.resolve_local_slot(index_name)?;
        let limit_slot = self.resolve_local_slot(limit_name)?;

        Some((map_slot, sum_slot, index_slot, limit_slot))
    }

    fn match_fill_int_map_with_double_until_local_pattern(
        &self,
        condition: &Expr,
        body: &[Stmt],
    ) -> Option<(usize, usize, usize)> {
        if body.len() != 2 {
            return None;
        }

        let (index_name, limit_name) = match condition {
            Expr::BinaryOp { left, op, right } if op == "<" => match (&**left, &**right) {
                (Expr::Identifier(index_name), Expr::Identifier(limit_name)) => {
                    (index_name.as_str(), limit_name.as_str())
                }
                _ => return None,
            },
            _ => return None,
        };

        let map_name = match &body[0] {
            Stmt::Assign {
                target: Expr::IndexAccess { object, index },
                value: Expr::BinaryOp { left, op, right },
            } if op == "*" => match (&**object, &**index, &**left, &**right) {
                (
                    Expr::Identifier(map_name),
                    Expr::Identifier(index_var),
                    Expr::Identifier(left_name),
                    Expr::Int(2),
                ) if index_var == index_name && left_name == index_name => map_name.as_str(),
                (
                    Expr::Identifier(map_name),
                    Expr::Identifier(index_var),
                    Expr::Int(2),
                    Expr::Identifier(right_name),
                ) if index_var == index_name && right_name == index_name => map_name.as_str(),
                _ => return None,
            },
            _ => return None,
        };

        match &body[1] {
            Stmt::Assign {
                target: Expr::Identifier(target_name),
                value: Expr::BinaryOp { left, op, right },
            } if op == "+" && target_name == index_name => match (&**left, &**right) {
                (Expr::Identifier(left_name), Expr::Int(1)) if left_name == index_name => {}
                _ => return None,
            },
            _ => return None,
        }

        let map_slot = self.resolve_local_slot(map_name)?;
        let index_slot = self.resolve_local_slot(index_name)?;
        let limit_slot = self.resolve_local_slot(limit_name)?;

        Some((map_slot, index_slot, limit_slot))
    }

    /// Resolve only external names used by a detached AST body. Local shadowing
    /// and nested functions use the same lexical resolver as ordinary closures.
    pub(crate) fn spawn_free_bindings(
        body: &[Stmt],
        names: impl Iterator<Item = String>,
    ) -> Result<Vec<String>, String> {
        let mut compiler = Compiler::new();
        compiler.scope_depth = 1;
        compiler.uses_local_slots = true;
        compiler.outer_bindings = names
            .map(|name| {
                (name.clone(), LexicalCapture::Environment(name, BytecodeBindingKind::Mutable))
            })
            .collect();
        for statement in body {
            compiler.compile_stmt(statement)?;
        }
        Ok(std::mem::take(&mut compiler.chunk.upvalues))
    }

    /// Collect variables that are read within the statement list
    fn collect_used_variables(body: &[Stmt]) -> HashSet<String> {
        let mut used_vars = HashSet::new();

        fn collect_expr_vars(expr: &Expr, used: &mut HashSet<String>) {
            match expr {
                Expr::Identifier(name) => {
                    used.insert(name.clone());
                }
                Expr::BinaryOp { left, right, .. } => {
                    collect_expr_vars(left, used);
                    collect_expr_vars(right, used);
                }
                Expr::UnaryOp { operand, .. } => {
                    collect_expr_vars(operand, used);
                }
                Expr::Call { function, args } => {
                    collect_expr_vars(function, used);
                    for arg in args {
                        collect_expr_vars(arg, used);
                    }
                }
                Expr::MethodCall { object, args, .. } => {
                    collect_expr_vars(object, used);
                    for arg in args {
                        collect_expr_vars(arg, used);
                    }
                }
                Expr::ArrayLiteral(elements) => {
                    for elem in elements {
                        match elem {
                            ArrayElement::Single(expr) | ArrayElement::Spread(expr) => {
                                collect_expr_vars(expr, used);
                            }
                        }
                    }
                }
                Expr::DictLiteral(entries) => {
                    for entry in entries {
                        match entry {
                            DictElement::Pair(key, value) => {
                                collect_expr_vars(key, used);
                                collect_expr_vars(value, used);
                            }
                            DictElement::Spread(expr) => {
                                collect_expr_vars(expr, used);
                            }
                        }
                    }
                }
                Expr::IndexAccess { object, index } => {
                    collect_expr_vars(object, used);
                    collect_expr_vars(index, used);
                }
                Expr::FieldAccess { object, .. } => {
                    collect_expr_vars(object, used);
                }
                Expr::Function { body, .. } => {
                    for stmt in body {
                        collect_stmt_vars(stmt, used);
                    }
                }
                Expr::Ok(expr) | Expr::Err(expr) | Expr::Some(expr) | Expr::Await(expr) => {
                    collect_expr_vars(expr, used);
                }
                Expr::Yield(Some(expr)) => {
                    collect_expr_vars(expr, used);
                }
                Expr::Try(expr) => {
                    collect_expr_vars(expr, used);
                }
                Expr::StructInstance { fields, .. } => {
                    for (_, expr) in fields {
                        collect_expr_vars(expr, used);
                    }
                }
                Expr::InterpolatedString(parts) => {
                    for part in parts {
                        if let crate::ast::InterpolatedStringPart::Expr(expr) = part {
                            collect_expr_vars(expr, used);
                        }
                    }
                }
                _ => {}
            }
        }

        fn collect_stmt_vars(stmt: &Stmt, used: &mut HashSet<String>) {
            match stmt {
                Stmt::Let { value, .. } => {
                    collect_expr_vars(value, used);
                }
                Stmt::Assign { target, value } => {
                    collect_expr_vars(value, used);
                    match target {
                        Expr::IndexAccess { object, index } => {
                            collect_expr_vars(object, used);
                            collect_expr_vars(index, used);
                        }
                        Expr::FieldAccess { object, .. } => {
                            collect_expr_vars(object, used);
                        }
                        _ => {}
                    }
                }
                Stmt::ExprStmt(expr) => {
                    collect_expr_vars(expr, used);
                }
                Stmt::If { condition, then_branch, else_branch } => {
                    collect_expr_vars(condition, used);
                    for stmt in then_branch {
                        collect_stmt_vars(stmt, used);
                    }
                    if let Some(else_stmts) = else_branch {
                        for stmt in else_stmts {
                            collect_stmt_vars(stmt, used);
                        }
                    }
                }
                Stmt::While { condition, body } => {
                    collect_expr_vars(condition, used);
                    for stmt in body {
                        collect_stmt_vars(stmt, used);
                    }
                }
                Stmt::For { iterable, body, .. } => {
                    collect_expr_vars(iterable, used);
                    for stmt in body {
                        collect_stmt_vars(stmt, used);
                    }
                }
                Stmt::Return(expr) => {
                    if let Some(expr) = expr {
                        collect_expr_vars(expr, used);
                    }
                }
                Stmt::Break | Stmt::Continue => {}
                Stmt::Match { value, cases, default } => {
                    collect_expr_vars(value, used);
                    for (_pattern, stmts) in cases {
                        for stmt in stmts {
                            collect_stmt_vars(stmt, used);
                        }
                    }
                    if let Some(default_stmts) = default {
                        for stmt in default_stmts {
                            collect_stmt_vars(stmt, used);
                        }
                    }
                }
                Stmt::FuncDef { body, .. } => {
                    for stmt in body {
                        collect_stmt_vars(stmt, used);
                    }
                }
                Stmt::TryExcept { try_block, except_block, .. } => {
                    for stmt in try_block {
                        collect_stmt_vars(stmt, used);
                    }
                    for stmt in except_block {
                        collect_stmt_vars(stmt, used);
                    }
                }
                Stmt::Block(stmts) => {
                    for stmt in stmts {
                        collect_stmt_vars(stmt, used);
                    }
                }
                Stmt::Const { value, .. } => {
                    collect_expr_vars(value, used);
                }
                Stmt::Export { stmt } => {
                    collect_stmt_vars(stmt, used);
                }
                Stmt::Spawn { body } => {
                    for stmt in body {
                        collect_stmt_vars(stmt, used);
                    }
                }
                Stmt::Loop { condition, body } => {
                    if let Some(cond) = condition {
                        collect_expr_vars(cond, used);
                    }
                    for stmt in body {
                        collect_stmt_vars(stmt, used);
                    }
                }
                Stmt::Test { body, .. }
                | Stmt::TestSetup { body }
                | Stmt::TestTeardown { body } => {
                    for stmt in body {
                        collect_stmt_vars(stmt, used);
                    }
                }
                Stmt::TestGroup { tests, .. } => {
                    for stmt in tests {
                        collect_stmt_vars(stmt, used);
                    }
                }
                Stmt::StructDef { .. } | Stmt::EnumDef { .. } | Stmt::Import { .. } => {}
            }
        }

        for stmt in body {
            collect_stmt_vars(stmt, &mut used_vars);
        }

        used_vars
    }
}

#[cfg(test)]
mod literal_pool_tests {
    use super::*;

    #[test]
    fn large_pool_preserves_indices_and_numeric_bit_patterns() {
        let mut c = Compiler::new();
        let mut reference = BytecodeChunk::new();
        for i in 0..180 {
            for value in [
                Constant::Int(i),
                Constant::Float(i as f64),
                Constant::String(format!("s{}", i % 83)),
                Constant::Int(i % 2),
            ] {
                assert_eq!(c.literal(value.clone()), reference.add_constant(value));
            }
            // Constants originating from control-flow lowering bypass the index.
            if i % 17 == 0 {
                c.chunk.add_constant(Constant::String(format!("s{}", i + 1)));
                reference.add_constant(Constant::String(format!("s{}", i + 1)));
            }
        }
        for value in [0.0, -0.0, f64::NAN, f64::from_bits(f64::NAN.to_bits() + 1), f64::NAN] {
            assert_eq!(
                c.literal(Constant::Float(value)),
                reference.add_constant(Constant::Float(value))
            );
        }
        assert_eq!(c.chunk.constants.len(), reference.constants.len());
    }
}
