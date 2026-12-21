#!/usr/bin/env bash
set -euo pipefail

mode="${KUJO_RELEASE_GATE_MODE:-full}"

usage() {
  cat <<'EOF'
Usage: bash scripts/release_gate.sh [--full|--minimal]

Modes:
  --full     Run the complete release gate (default).
  --minimal  Run a fast smoke gate suitable for quick CI/local validation.

Environment:
  KUJO_ENABLE_SOCKET_TESTS=1        Include socket-bound serve integration tests.
  KUJO_RELEASE_GATE_RUN_BENCH=1     Run benchmark smoke command in full mode.
  KUJO_RELEASE_GATE_MODE=full|minimal
  KUJO_RELEASE_GATE_LOG_DIR=path   Preserve full command logs; print concise receipts
EOF
}

if [[ "$#" -gt 1 ]]; then
  usage
  exit 2
fi

if [[ "$#" -eq 1 ]]; then
  case "$1" in
    --full)
      mode="full"
      ;;
    --minimal)
      mode="minimal"
      ;;
    --help|-h)
      usage
      exit 0
      ;;
    *)
      echo "Unknown argument: $1" >&2
      usage
      exit 2
      ;;
  esac
fi

source "$(dirname "${BASH_SOURCE[0]}")/release_gate_output.sh"

run_optional_cmd() {
  local tool="$1"
  shift

  if command -v "${tool}" >/dev/null 2>&1; then
    run_cmd "$@"
  else
    echo ""
    echo "- Skipping optional command: $* (missing ${tool})"
  fi
}

echo "Release gate mode: ${mode}"

if [[ "${mode}" == "full" ]]; then
  run_cmd bash scripts/repo_hygiene_audit.sh
  run_cmd cargo fmt --check
  run_cmd cargo clippy --all-targets --all-features -- -D warnings
  # Collect every failing test target in one run; Cargo still fails the gate.
  run_cmd cargo test --no-fail-fast
  run_cmd cargo test --test native_api_security_boundaries
  run_cmd cargo test --test package_module_workflow_integration
  run_cmd cargo test --test vm_interpreter_parity_surfaces

  if [[ "${KUJO_ENABLE_SOCKET_TESTS:-0}" == "1" ]]; then
    run_cmd cargo test --test serve_command_integration
  else
    echo ""
    echo "- Skipping socket-bound serve integration tests (set KUJO_ENABLE_SOCKET_TESTS=1 to enable)"
  fi

  run_cmd cargo run -- test
  run_cmd cargo run -- test --runtime interpreter

  if [[ "${KUJO_RELEASE_GATE_RUN_BENCH:-0}" == "1" ]]; then
    # Keep legacy diagnostics and benchmark drivers out of the smoke inputs.
    run_cmd cargo run -- bench tests/fixtures/release_bench
    for workload in fib_recursive fibonacci sorting_algorithms string_processing; do
      run_cmd cargo run -- bench "examples/benchmarks/${workload}.kujo" --iterations 1 --warmup 0
    done
  else
    echo ""
    echo "- Skipping benchmark smoke (set KUJO_RELEASE_GATE_RUN_BENCH=1 to enable)"
  fi

  run_optional_cmd cargo-audit cargo audit --deny warnings
  run_optional_cmd cargo-deny cargo deny check
else
  run_cmd bash scripts/repo_hygiene_audit.sh
  run_cmd cargo test --lib -- --test-threads=1
  run_cmd cargo test --test vm_interpreter_parity_surfaces
  run_cmd cargo run -- test --help
fi
