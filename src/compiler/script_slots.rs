//! A standalone script can use the same lexical slots as a function when
//! nothing can observe its bindings. Fail closed for every new AST variant.
use super::{ArrayElement, Compiler, Expr, Pattern, Stmt};
use crate::interpreter::Interpreter;

impl Compiler {
    pub(crate) fn promote_script_slots(&mut self, statements: &[Stmt]) {
        // Leave named iterable reductions to the existing global plans.
        if statements.iter().any(|s| matches!(s, Stmt::For { iterable: Expr::Call { .. }, .. }))
            && Scope::default().block(statements)
        {
            self.uses_local_slots = true;
            self.scope_depth = 1;
        }
    }
}

#[derive(Default)]
struct Scope<'a> {
    names: Vec<(&'a str, bool)>,
}

impl<'a> Scope<'a> {
    fn bind(&mut self, name: &'a str, mutable: bool) -> bool {
        // Do not change shadowing, duplicate declaration or hidden iterator
        // semantics. Bound the proof cost even for generated scripts.
        if self.names.len() >= 64
            || name.starts_with("__")
            || matches!(name, "PI" | "E" | "null")
            || Interpreter::is_builtin_name(name)
            || self.names.iter().any(|(n, _)| *n == name)
        {
            return false;
        }
        self.names.push((name, mutable));
        true
    }

    fn expr(&self, e: &Expr) -> bool {
        match e {
            Expr::Int(_) | Expr::Float(_) | Expr::String(_) | Expr::Bool(_) | Expr::None => true,
            Expr::Identifier(name) => self.names.iter().any(|(n, _)| *n == name),
            Expr::ArrayLiteral(items) => {
                items.iter().all(|item| matches!(item, ArrayElement::Single(e) if self.expr(e)))
            }
            Expr::UnaryOp { operand, .. } => self.expr(operand),
            Expr::BinaryOp { left, right, .. } => self.expr(left) && self.expr(right),
            Expr::IndexAccess { object, index } => self.expr(object) && self.expr(index),
            // Only non-reentrant natives with no binding introspection.
            Expr::Call { function, args } => {
                matches!(function.as_ref(), Expr::Identifier(name) if matches!(name.as_str(),
                    "range" | "len" | "push" | "print" | "to_json" | "parse_json" |
                    "parse_csv_rows" | "to_int" | "to_float" | "read_file" | "min" | "max"))
                    && args.iter().all(|e| self.expr(e))
            }
            _ => false,
        }
    }

    fn block(&mut self, statements: &'a [Stmt]) -> bool {
        let outer = self.names.len();
        let accepted = statements.iter().all(|s| match s {
            Stmt::Let { pattern: Pattern::Identifier(name), mutable, value, .. } => {
                self.expr(value) && self.bind(name, *mutable)
            }
            Stmt::Assign { target: Expr::Identifier(name), value } => {
                self.names.iter().any(|(n, m)| *n == name && *m) && self.expr(value)
            }
            Stmt::ExprStmt(e) => self.expr(e),
            Stmt::If { condition, then_branch, else_branch } => {
                self.expr(condition)
                    && self.block(then_branch)
                    && else_branch.as_ref().is_none_or(|body| self.block(body))
            }
            Stmt::While { condition, body } => self.expr(condition) && self.block(body),
            Stmt::For { var, iterable, body } => {
                let before_loop = self.names.len();
                let ok = self.expr(iterable) && self.bind(var, true) && self.block(body);
                self.names.truncate(before_loop);
                ok
            }
            Stmt::Break | Stmt::Continue => true,
            _ => false,
        });
        self.names.truncate(outer);
        accepted
    }
}
