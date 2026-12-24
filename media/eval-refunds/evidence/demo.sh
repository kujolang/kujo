set -eu
kujo run refund.kujo
for k in original regression restored; do
  f=approved
  if [ "$k" = regression ]; then f=candidate; fi
  cp "$f.json" examples/fixtures/refunds.json
  if kujo run main.kujo run refund-suite.json --output-dir "$k" --json >"$k.out"; then
    echo "$k: release step ran"
    test "$k" != regression
  else
    code=$?
    echo "$k: blocked ($code)"
    test "$code" = 1 && test "$k" = regression || exit 1
  fi
  grep -E 'Passed |Failed |order_49' "$k"/eval-report.md|head -4
done
