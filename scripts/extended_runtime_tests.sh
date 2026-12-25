#!/usr/bin/env bash
# Run resource-intensive tests with their real dependencies. Rust's test
# harness exits successfully on an unmatched filter, so check each receipt.
set -euo pipefail
export TMPDIR="$(mktemp -d "${RUNNER_TEMP:?}/kujo-extended.XXXXXXXX")"
export KUJO_BIN="$PWD/target/release/kujo"
export KUJO_FAILURE_GATE_DISPATCH_ROOT="$PWD/.extended/dispatch"
export FAILURE_GATE_WORKCELL="$PWD/.extended/workcell"
export FAILURE_GATE_EVAL="$PWD/.extended/eval"
export FAILURE_GATE_RUNLEDGER="$PWD/.extended/runledger"
export FAILURE_GATE_CASEFILE="$PWD/.extended/casefile"
export PATH="$FAILURE_GATE_WORKCELL/tests/fixtures/backend-protocol:$PATH"
command -v gif2webp
cargo build --locked --release --bin kujo
(
    cd "$KUJO_FAILURE_GATE_DISPATCH_ROOT"
    mkdir -p tests/tmp
    "$KUJO_BIN" run tests/reexecution_lifecycle_fixture.kujo
    "$KUJO_BIN" run examples/failure-gate/run.kujo
)
handoffs=("$TMPDIR"/failure-golden-*/handoff.json)
[[ ${#handoffs[@]} == 1 && -s ${handoffs[0]} ]]
export KUJO_FAILURE_GATE_HANDOFF="${handoffs[0]}"

suite=(cargo test --locked --release)
# Each parent launches noisy_child twice in a subprocess and checks both
# pipes. Running the child alone would only dump bytes into the CI log.
# The CLI links the library once. Both unit tests live in the library.
"${suite[@]}" --lib -- --include-ignored --test-threads=1 \
    drains_both_pipes_while_retaining_only_bounded_previews request_hash_payload_measurement |
    tee "$TMPDIR/unit.log"
grep -q '::drains_both_pipes_while_retaining_only_bounded_previews ... ok$' "$TMPDIR/unit.log"
grep -q '::request_hash_payload_measurement ... ok$' "$TMPDIR/unit.log"
"${suite[@]}" --doc -- interpreter::environment::Environment | tee "$TMPDIR/doc.log"
grep -q 'Environment .* ok$' "$TMPDIR/doc.log"
"${suite[@]}" --test byte_concat_contracts --test bytecode_call_profile \
    --test collection_profile --test gif_conversion_contracts --test json_serialization_profile \
    --test workflow_control_contracts --test struct_storage_contracts \
    -- --ignored --test-threads=1 | tee "$TMPDIR/extended.log"
for test in profile_byte_growth profile_bytecode_call_allocations profile_fixed_dictionary_writes \
    profile_collections profile_json_serialization_allocations \
    real_gif_converter_preserves_pixels_in_both_runtimes actual_cross_component_failure_evidence_conforms \
    actual_workspace_reexecution_artifacts_match_shared_schemas full_depth_struct_tree_resource_probe; do
    grep -Fqx "test $test ... ok" "$TMPDIR/extended.log"
done
"${suite[@]}" --test langarena_port_contracts -- --ignored --exact \
    all_fifty_upstream_checksums_in_both_runtimes --nocapture | tee "$TMPDIR/checksums.log"
grep -q 'test result: ok. 1 passed' "$TMPDIR/checksums.log"
