// Benchmark runner - orchestrates benchmark execution

use crate::benchmarks::{BenchmarkResult, ExecutionMode, Timer};
use crate::interpreter::{Environment, Interpreter, Value};
use crate::lexer;
use crate::parser::Parser;
use crate::vm::VM;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub struct BenchmarkRunner {
    iterations: usize,
    warmup_runs: usize,
}

impl BenchmarkRunner {
    pub fn new() -> Self {
        Self { iterations: 10, warmup_runs: 2 }
    }

    pub fn with_iterations(mut self, iterations: usize) -> Self {
        self.iterations = iterations;
        self
    }

    pub fn with_warmup(mut self, warmup_runs: usize) -> Self {
        self.warmup_runs = warmup_runs;
        self
    }

    /// Run a benchmark with the given code in all execution modes
    pub fn run_benchmark(&self, name: &str, code: &str) -> Vec<BenchmarkResult> {
        vec![self.run_interpreter(name, code), self.run_vm(name, code), self.run_jit(name, code)]
    }

    /// Run benchmark in interpreter mode
    pub fn run_interpreter(&self, name: &str, code: &str) -> BenchmarkResult {
        let mut result = BenchmarkResult::new(name.to_string(), ExecutionMode::Interpreter);

        // Warmup
        for _ in 0..self.warmup_runs {
            if let Err(e) = self.execute_interpreter(code) {
                result.set_error(format!("Warmup failed: {}", e));
                return result;
            }
        }

        // Benchmark
        for _ in 0..self.iterations {
            let timer = Timer::start();
            match self.execute_interpreter(code) {
                Ok(_) => {
                    result.add_sample(timer.elapsed());
                }
                Err(e) => {
                    result.set_error(format!("Execution failed: {}", e));
                    break;
                }
            }
        }

        result
    }

    /// Run benchmark in VM mode
    pub fn run_vm(&self, name: &str, code: &str) -> BenchmarkResult {
        let mut result = BenchmarkResult::new(name.to_string(), ExecutionMode::VM);

        // Warmup
        for _ in 0..self.warmup_runs {
            if let Err(e) = self.execute_vm(code) {
                result.set_error(format!("Warmup failed: {}", e));
                return result;
            }
        }

        // Benchmark
        for _ in 0..self.iterations {
            let timer = Timer::start();
            match self.execute_vm(code) {
                Ok(_) => {
                    result.add_sample(timer.elapsed());
                }
                Err(e) => {
                    result.set_error(format!("Execution failed: {}", e));
                    break;
                }
            }
        }

        result
    }

    /// Run benchmark in JIT mode
    pub fn run_jit(&self, name: &str, code: &str) -> BenchmarkResult {
        let mut result = BenchmarkResult::new(name.to_string(), ExecutionMode::JIT);
        if !cfg!(feature = "runtime-jit") {
            result.set_error("JIT is disabled in this build (enable runtime-jit)".to_string());
            return result;
        }

        // Warmup
        for _ in 0..self.warmup_runs {
            if let Err(e) = self.execute_jit(code) {
                result.set_error(format!("Warmup failed: {}", e));
                return result;
            }
        }

        // Benchmark
        for _ in 0..self.iterations {
            let timer = Timer::start();
            match self.execute_jit(code) {
                Ok(_) => {
                    result.add_sample(timer.elapsed());
                }
                Err(e) => {
                    result.set_error(format!("Execution failed: {}", e));
                    break;
                }
            }
        }

        result
    }

    /// Execute code in interpreter mode
    fn execute_interpreter(&self, code: &str) -> Result<(), String> {
        let ast = parse_benchmark_source(code)?;

        let mut interpreter = Interpreter::new();
        interpreter.eval_stmts(&ast);
        if let Some(Value::Error(message)) = interpreter.return_value {
            return Err(format!("Interpreter error: {message}"));
        }
        Ok(())
    }

    /// Execute code in VM mode
    fn execute_vm(&self, code: &str) -> Result<(), String> {
        let ast = parse_benchmark_source(code)?;

        // Compile AST to bytecode
        use crate::compiler::Compiler;
        let mut compiler = Compiler::new();
        let chunk = compiler.compile(&ast).map_err(|e| format!("Compilation error: {}", e))?;

        // Execute bytecode
        let mut vm = VM::new();
        self.configure_vm_globals(&mut vm);
        vm.set_jit_enabled(false);

        vm.execute(chunk).map_err(|e| format!("VM error: {:?}", e))?;

        Ok(())
    }

    /// Execute code in JIT mode
    fn execute_jit(&self, code: &str) -> Result<(), String> {
        let ast = parse_benchmark_source(code)?;

        // Compile AST to bytecode
        use crate::compiler::Compiler;
        let mut compiler = Compiler::new();
        let chunk = compiler.compile(&ast).map_err(|e| format!("Compilation error: {}", e))?;

        // Execute bytecode with JIT enabled
        let mut vm = VM::new();
        self.configure_vm_globals(&mut vm);
        vm.set_jit_enabled(true);
        vm.validate_jit_supported_surfaces(&chunk)
            .map_err(|reason| format!("JIT unsupported: {reason}"))?;

        vm.execute(chunk).map_err(|e| format!("JIT error: {:?}", e))?;

        Ok(())
    }

    fn configure_vm_globals(&self, vm: &mut VM) {
        // Register built-ins so VM benchmarks have parity with interpreter mode.
        let env = Arc::new(Mutex::new(Environment::new()));
        let builtins = Interpreter::get_builtin_names();
        for builtin_name in builtins {
            env.lock()
                .unwrap()
                .set(builtin_name.to_string(), Value::NativeFunction(builtin_name.to_string()));
        }
        vm.set_globals(env);
    }

    /// Load and run a benchmark from a file
    pub fn run_file(&self, path: PathBuf) -> Vec<BenchmarkResult> {
        let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or("unknown").to_string();

        let limit = crate::runtime_limits::DEFAULT_MAX_SOURCE_BYTES;
        let source = crate::runtime_limits::read_regular_file_bounded(&path, limit)
            .and_then(|bytes| {
                bytes.ok_or_else(|| {
                    std::io::Error::other(format!("benchmark source exceeds {limit} bytes"))
                })
            })
            .and_then(|bytes| {
                String::from_utf8(bytes)
                    .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))
            });
        match source {
            Ok(code) => self.run_benchmark(&name, &code),
            Err(error) => {
                let mut result = BenchmarkResult::new(name, ExecutionMode::Interpreter);
                result.set_error(format!("Failed to read file: {error}"));
                vec![result]
            }
        }
    }

    /// Run all benchmarks in a directory
    pub fn run_directory(&self, dir: PathBuf) -> Vec<(String, Vec<BenchmarkResult>)> {
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(error) => {
                let name = dir.display().to_string();
                let mut result = BenchmarkResult::new(name.clone(), ExecutionMode::Interpreter);
                result.set_error(format!("Failed to read benchmark directory: {error}"));
                return vec![(name, vec![result])];
            }
        };
        let mut paths = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| {
                path.extension().and_then(|s| s.to_str()) == Some("kujo") && !path.is_dir()
            })
            .collect::<Vec<_>>();
        paths.sort();
        paths
            .into_iter()
            .map(|path| {
                let name =
                    path.file_stem().and_then(|s| s.to_str()).unwrap_or("unknown").to_string();
                (name, self.run_file(path))
            })
            .collect()
    }
}

fn parse_benchmark_source(code: &str) -> Result<Vec<crate::ast::Stmt>, String> {
    let tokens = lexer::tokenize(code).map_err(|diagnostics| {
        format!(
            "Lexing error: {}",
            diagnostics.first().map(|d| d.message.as_str()).unwrap_or("unknown error")
        )
    })?;
    let output = Parser::new(tokens).parse_with_diagnostics();
    if let Some(first) = output.diagnostics.first() {
        return Err(format!("Parse error: {}", first.message));
    }
    Ok(output.stmts)
}

impl Default for BenchmarkRunner {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_benchmark() {
        let runner = BenchmarkRunner::new().with_iterations(3);
        let code = r#"
            let x := 5
            let y := 10
            let z := x + y
        "#;

        let result = runner.run_interpreter("simple", code);
        assert!(result.success);
        assert_eq!(result.samples.len(), 3);
    }

    #[test]
    fn invalid_benchmarks_report_errors_instead_of_successful_samples() {
        let runner = BenchmarkRunner::new().with_iterations(2).with_warmup(0);
        for result in runner.run_benchmark("parse-error", "let x :=") {
            let error = result.error.as_deref().expect("invalid mode result needs an error");
            let expected =
                if matches!(result.mode, ExecutionMode::JIT) && !cfg!(feature = "runtime-jit") {
                    "JIT is disabled"
                } else {
                    "Parse error"
                };
            assert!(error.contains(expected), "{error}");
            assert!(!result.success);
            assert!(result.samples.is_empty());
        }
        let result = runner.run_interpreter("runtime-error", "print(missing_name)");
        assert!(!result.success);
        assert!(result.samples.is_empty());
        assert!(result.error.unwrap().contains("Undefined variable: missing_name"));
    }

    #[test]
    fn benchmark_directory_orders_results_and_reports_source_read_errors() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("z.kujo"), [0xff]).unwrap();
        std::fs::write(dir.path().join("a.kujo"), "let x := 5").unwrap();
        let runner = BenchmarkRunner::new().with_iterations(1).with_warmup(0);
        let outcomes = runner.run_directory(dir.path().to_path_buf());
        assert_eq!(outcomes.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(), ["a", "z"]);
        assert!(outcomes[0].1[0].success);
        assert!(outcomes[1].1[0].error.as_deref().unwrap().contains("Failed to read file"));
        assert!(!runner.run_directory(dir.path().join("missing"))[0].1[0].success);
    }

    #[cfg(feature = "runtime-jit")]
    #[test]
    fn jit_benchmark_preflights_unsupported_bytecode_without_panicking() {
        let runner = BenchmarkRunner::new().with_iterations(1).with_warmup(0);
        let result = runner.run_jit(
            "sorting_algorithms",
            include_str!("../../examples/benchmarks/sorting_algorithms.kujo"),
        );

        assert!(!result.success);
        assert!(result.error.as_deref().is_some_and(|error| {
            error.contains("JIT unsupported") && error.contains("MakeClosure")
        }));
    }
}
