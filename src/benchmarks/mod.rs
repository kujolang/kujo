// Benchmarking module for Kujo performance testing
//
// This module provides infrastructure for benchmarking Kujo execution modes:
// - Tree-walking interpreter
// - Bytecode VM
// - JIT-compiled native code
//
// Usage:
//   let bench = BenchmarkRunner::new();
//   bench.run_all();

pub mod cross_language;
pub mod profiler;
pub mod reporter;
pub mod runner;
pub mod ssg;
pub mod stats;
pub mod timer;

pub use cross_language::run_process_pool_comparison;
pub use profiler::{print_profile_report, ProfileConfig, Profiler};
pub use reporter::Reporter;
pub use runner::BenchmarkRunner;
pub use ssg::{aggregate_ssg_results, run_ssg_benchmark_series};
pub use stats::Statistics;
pub use timer::Timer;

/// Execution mode for benchmarking
#[derive(Debug, Clone)]
pub enum ExecutionMode {
    Interpreter,
    VM,
    /// JIT execution mode (reserved for future JIT-only benchmarks)
    #[allow(dead_code)]
    JIT,
}

impl ExecutionMode {
    pub fn name(&self) -> &str {
        match self {
            ExecutionMode::Interpreter => "Interpreter",
            ExecutionMode::VM => "VM",
            ExecutionMode::JIT => "JIT",
        }
    }
}

#[derive(Debug, Clone)]
pub struct BenchmarkResult {
    pub name: String,
    pub mode: ExecutionMode,
    pub samples: Vec<std::time::Duration>,
    pub success: bool,
    pub error: Option<String>,
}

impl BenchmarkResult {
    pub fn new(name: String, mode: ExecutionMode) -> Self {
        Self { name, mode, samples: Vec::new(), success: true, error: None }
    }

    pub fn add_sample(&mut self, duration: std::time::Duration) {
        self.samples.push(duration);
    }

    pub fn set_error(&mut self, error: String) {
        self.success = false;
        self.error = Some(error);
    }

    pub fn mean(&self) -> Option<std::time::Duration> {
        (!self.samples.is_empty()).then(|| stats::calculate_mean(&self.samples))
    }

    /// Calculate median duration (for detailed benchmark analysis)
    #[allow(dead_code)]
    pub fn median(&self) -> Option<std::time::Duration> {
        (!self.samples.is_empty()).then(|| stats::calculate_median(&self.samples))
    }

    /// Get minimum duration (for detailed benchmark analysis)
    #[allow(dead_code)]
    pub fn min(&self) -> Option<std::time::Duration> {
        self.samples.iter().min().copied()
    }

    /// Get maximum duration (for detailed benchmark analysis)
    #[allow(dead_code)]
    pub fn max(&self) -> Option<std::time::Duration> {
        self.samples.iter().max().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::{BenchmarkResult, ExecutionMode};
    use std::time::Duration;

    #[test]
    fn result_statistics_accept_full_range_durations() {
        let mut result = BenchmarkResult::new("duration boundaries".into(), ExecutionMode::VM);
        assert_eq!(result.mean(), None);
        assert_eq!(result.median(), None);
        result.add_sample(Duration::MAX);
        result.add_sample(Duration::MAX - Duration::from_nanos(1));
        let expected = Some(Duration::MAX - Duration::from_nanos(1));
        assert_eq!(result.mean(), expected);
        assert_eq!(result.median(), expected);
    }
}
