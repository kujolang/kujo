#!/usr/bin/env bash
# Consume digest-verified lifetime artifacts and authenticated job metadata.
set -euo pipefail
dir=${1:?job directory}
run=50667380684
old=docs/audits/native-runtime-phase-8-11/rollout.json
rev=a7d2dcaaa803bbf1cb369cd164e44759eb677873
formatted=9a555461a2fd884423c7f6f2cc7a17aa0ca3c70a
case "${2:-phase12}" in
  phase12) ;;
  phase18)
    run=50859875667
    rev=96e5afd9f81b15fdc8e60f35195d4ece9a2b93de
    formatted=$rev;;
  phase16)
    run=50710782085
    rev=274dfea631937a316de27a9f10a7959b78a70c39
    formatted=$rev;;
  *) exit 2;;
esac
for pair in linux-x86_64:ubuntu-22.04 linux-aarch64:ubuntu-24.04-arm macos-x86_64:macos-15-intel macos-aarch64:macos-15 windows-x86_64:windows-latest; do
  host=${pair%:*}
  runner=${pair#*:}
  d="$dir/artifacts/$run/vm-code-lifetime-$runner"
  job=$(jq -er --arg name "lifetime ($runner)" --arg hash "$formatted" --argjson run "$run" '
    [.jobs[]|select(.run_id==$run and .name==$name and .head_sha==$hash and .conclusion=="success")]|
    if length==1 then .[0].id else empty end' "$dir/$run.jobs")
  test "$(head -1 "$d/lifetime-source.txt"|tr -d '\r')" = "$formatted"
  for check in disabling_jit_does_not_destroy_cached_code returned_values_functions_and_snapshots_survive_original_vm vm_drop_revokes_its_executable_entry; do
    grep -Fq "test vm::code_owner_lifetime_tests::$check ... ok" "$d/lifetime-library.log"
  done
  awk '/test result:/{if ($3!="ok." || $6!=0) exit 1; n+=$4} END{if(n!=60)exit 1}' "$d/lifetime-integration.log"
  jq -c --arg source_rev "$formatted" --arg host "$host" --arg rev "$rev" --arg source "https://github.com/kujolang/kujo/actions/runs/$run/job/$job" '
    .platforms[$host][]|select(.id==31 or .id==32)|{id,platform,test,revision:$rev,source:$source,status:"PASS",
    observed:("VM drop revocation, retained values and disabled JIT passed alongside 60 integration tests at "+$source_rev[0:8]),
    threshold,risk:"Scoped to tested code owners and platform APIs",remediation:""}' "$old"
done
