//! Imported functions run as ASTs. Fuse a local sum of indexed products
//! without creating a scope per element. Any unsupported input leaves both
//! locals untouched so normal evaluation can produce its original diagnostic.
use super::{Environment, Interpreter, Value};
use crate::ast::{Expr, Stmt};

fn addition(stmt: &Stmt) -> Option<(&str, &Expr)> {
    let Stmt::Assign { target: Expr::Identifier(name), value: Expr::BinaryOp { left, op, right } } =
        stmt
    else {
        return None;
    };
    if op != "+" || !matches!(&**left,Expr::Identifier(lhs) if lhs==name) {
        return None;
    }
    Some((name, right))
}

fn operand<'a>(env: &'a Environment, expr: &Expr, index: &str) -> Option<&'a [Value]> {
    let expr = if let Expr::Call { function, args } = expr {
        if index == "to_float"
            || !matches!(function.as_ref(),Expr::Identifier(n) if n=="to_float")
            || env.has_live_capture()
            || !matches!(env.get("to_float"),Some(Value::NativeFunction(n)) if n=="to_float")
        {
            return None;
        }
        let [arg] = args.as_slice() else {
            return None;
        };
        arg
    } else {
        expr
    };
    let Expr::IndexAccess { object, index: key } = expr else { return None };
    let Expr::Identifier(name) = object.as_ref() else { return None };
    if name == index || !matches!(key.as_ref(),Expr::Identifier(k) if k==index) {
        return None;
    }
    let Value::Array(values) = env.numeric_local(name)? else {
        return None;
    };
    Some(values)
}

impl Interpreter {
    pub(super) fn indexed_product_sum(
        &mut self,
        body: &[Stmt],
        iteration: Option<(&str, &[Value])>,
        condition: Option<&Expr>,
    ) -> Option<()> {
        if self.task_cancellation.is_some() || crate::benchmarks::profiler::runtime::is_enabled() {
            return None;
        }
        let (term, idx, range) = match (iteration, condition, body) {
            (Some((var, _)), None, [term]) => (term, var, None),
            (None, Some(Expr::BinaryOp { left, op, right }), [term, step]) if op == "<" => {
                let (name, Expr::Int(1)) = addition(step)? else { return None };
                if !matches!(&**left,Expr::Identifier(n) if n==name) {
                    return None;
                }
                let Value::Int(start) = self.env.numeric_local(name)? else { return None };
                let stop = match &**right {
                    Expr::Int(n) => *n,
                    Expr::Identifier(n) => match self.env.numeric_local(n)? {
                        Value::Int(v) => *v,
                        _ => return None,
                    },
                    _ => return None,
                };
                if start >= &stop || *start < 0 || stop - start > 262144 {
                    return None;
                }
                self.env.ensure_mutable_for_mutation(name).ok()?;
                (term, name, Some(*start..stop))
            }
            _ => return None,
        };
        let (acc, Expr::BinaryOp { left, op, right }) = addition(term)? else { return None };
        if op != "*" || acc == idx {
            return None;
        }
        let Value::Float(mut total) = *self.env.numeric_local(acc)? else { return None };
        self.env.ensure_mutable_for_mutation(acc).ok()?;
        let a = operand(&self.env, left, idx)?;
        let b = operand(&self.env, right, idx)?;
        let mut add = |index: i64| {
            let j = usize::try_from(index).ok()?;
            let (Value::Float(x), Value::Float(y)) = (a.get(j)?, b.get(j)?) else { return None };
            total += x * y;
            Some(())
        };
        if let Some((_, indices)) = iteration {
            if !(16..=262144).contains(&indices.len()) {
                return None;
            }
            for value in indices {
                let Value::Int(index) = value else {
                    return None;
                };
                add(*index)?;
            }
        } else {
            let indices = range?;
            let end = indices.end;
            for j in indices {
                add(j)?;
            }
            self.env.assign_checked(idx.to_owned(), Value::Int(end)).ok()?;
        }
        // Both targets are distinct mutable locals, checked before iteration.
        self.env.assign_checked(acc.to_owned(), Value::Float(total)).expect("checked local");
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_reductions_check_all_inputs_before_publication() {
        let mut runner = Interpreter::new();
        runner.env.push_scope();
        let values = Value::array((0..32).map(|n| Value::Float(n as f64)).collect());
        runner.env.define("xs".into(), values);
        runner.env.define("i".into(), Value::Int(1));
        runner.env.define("s".into(), Value::Float(2.0));
        let src = "while i < 32 { s += xs[i] * xs[i] i += 1 }";
        let ast = crate::parser::Parser::new(crate::lexer::tokenize(src).unwrap()).parse();
        let [Stmt::While { condition, body }] = ast.as_slice() else { panic!() };
        runner.indexed_product_sum(body, None, Some(condition)).unwrap();
        assert!(matches!(runner.env.get("s"), Some(Value::Float(10418.0))));
        assert!(matches!(runner.env.get("i"), Some(Value::Int(32))));
        let mut indices: Vec<_> = (0..32).map(Value::Int).collect();
        indices.push(Value::Int(99));
        assert!(runner.indexed_product_sum(&body[..1], Some(("i", &indices)), None).is_none());
        assert!(matches!(runner.env.get("s"), Some(Value::Float(10418.0))));
        indices.pop();
        runner.indexed_product_sum(&body[..1], Some(("i", &indices)), None).unwrap();
        assert!(matches!(runner.env.get("s"), Some(Value::Float(20834.0))));
    }
}
