#!/usr/bin/env bash
# Inputs are trusted GitHub job metadata and raw per-job logs. Keep only
# named test observations, never paths or unrelated log output.
set -euo pipefail
dir=${1:?job directory}
rev=${2:?revision}
parity=${3:?parity run}
contracts=${4:?contract run}
old=docs/audits/native-runtime-phase-8-11/rollout.json
for pair in linux-x86_64:ubuntu-latest linux-aarch64:ubuntu-24.04-arm macos-x86_64:macos-15-intel macos-aarch64:macos-15 windows-x86_64:windows-latest; do
  host=${pair%:*}
  runner=${pair#*:}
  while read -r id kind pattern; do
    if [[ $id == 36 && $host != windows-x86_64 ]]; then continue; fi
    run=$parity
    if [[ $kind == contracts ]]; then run=$contracts; fi
    meta="$dir/$run.jobs"
    job=$(jq -er --arg rev "$rev" --arg name "$kind ($runner)" --arg run "$run" '
      [.jobs[]|select(.name==$name and .head_sha==$rev and (.run_id|tostring)==$run)]|
      if length==1 and .[0].conclusion=="success" then .[0].id else empty end' "$meta") || continue
    log="$dir/$job.log"
    [[ -s "$log" ]] || continue
    if [[ $pattern == step:* ]]; then
      jq -e --arg name "${pattern#step:}" --argjson job "$job" '
        [.jobs[]|select(.id==$job)|.steps[]|select(.name==$name and .conclusion=="success")]|length==1' "$meta" >/dev/null
    else
      grep -Fq "test $pattern ... ok" "$log" || { echo "No $pattern for $host" >&2; continue; }
    fi
    jq -c --arg host "$host" --arg rev "$rev" --argjson id "$id" --arg observed "$pattern" \
      --arg source "https://github.com/kujolang/kujo/actions/runs/$run/job/$job" '
      .platforms[$host][$id-1]|{id,platform,test,revision:$rev,source:$source,status:"PASS",
        observed:$observed,threshold:"Named check and containing job pass",risk:"Selected contract only",remediation:""}' "$old"
  done <<'CHECKS'
1 parity vm_module_owner_remains_readable_during_callback
2 contracts vm_and_interpreter_allow_inner_scope_shadowing_without_leaking
3 parity tiering_skips_cold_code_and_promotes_hot_regions
4 parity jit_module_owner_remains_readable_during_callback
5 contracts step:Extract an unsigned trial archive and exercise rollback
6 contracts step:Library without runtime JIT
7 contracts step:Minimal library
8 parity vm::tests::cold_auto_skips_initialization_and_a_failed_hot_entry_stays_on_vm
9 parity arithmetic_decline_keeps_named_inputs_and_generic_jit_diagnostics
10 parity inline_integer_calls_keep_rebinding_nested_evaluation_and_error_edges
11 parity seeded_integer_expressions_agree_across_tiers_and_repeated_calls
12 parity recursive_integer_worker_preserves_types_depth_and_errors
13 parity native_recursion_obeys_the_reference_depth_limit
14 parity native_task_cancellation_crosses_callback_bridges_and_recovers_admission
15 parity compiled_callback_errors_stop_execution_and_reach_handlers
16 parity copied_parameter_native_calls_preserve_caller_slots_and_snapshots
17 parity repeated_split_columns_follow_aliases_and_checked_arithmetic
18 contracts vm_and_interpreter_closure_captures_nearest_lexical_binding
19 parity vm_module_owner_remains_readable_during_callback
20 contracts native_capability_vm_and_interpreter_both_enforce_denial
21 contracts strict_ai_replay_miss_is_hermetic_and_does_not_fall_through_to_socket
22 parity async_captures_preserve_mutation_across_completed_calls
23 contracts cli_json_negative_paths_have_stable_failure_signals
35 parity seeded_integer_expressions_agree_across_tiers_and_repeated_calls
36 parity interpreter::native_functions::confined_write_windows::concurrent_snapshots_retain_private_acl_after_every_round
39 contracts auto_jit_conflicts_with_explicit_runtime_and_preserves_restrictions
40 contracts step:Extract an unsigned trial archive and exercise rollback
CHECKS
done
