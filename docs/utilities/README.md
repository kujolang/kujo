# Experimental utilities

## Qualification matrix

Primary references on Intel macOS are GNU du 9.4, One True Awk 20200816
and Apple jq 1.7.1 under LC_ALL=C. BSD du is a secondary comparison.
Blood, mawk and gawk are unverified on this host. Baseline installed Kujo
1.11.0 ran find and grep successfully before changes.

| Surface | Required cases | Initial status |
|---|---|---|
| du | postorder, units, links, depth, sparse allocation, exclusions, multiple roots, partial errors, raw names | unverified |
| awk | patterns, actions, fields, arithmetic, arrays, BEGIN/END, functions, flow, multiple operands | unverified |
| jq | streams, selection, construction, iteration, updates, reduction, diagnostics, status | unverified |
| all | subcommand, launcher, import, restricted mode, machine output, cancellation | unverified |

## Frozen performance protocol

Compare release binaries, subcommands and standalone separately. Alternate
reference-first and candidate-first over 20 warm pairs per case after byte
and status comparison. Time process launch through exit with stdout to
/dev/null. Repeat with a regular output file. Record wall time, peak RSS,
host, versions, flags and raw samples. Report cold cache only on controlled
hosts. Use 1, 1000 and 100000 entries or records for each of these workloads.

- du -sk on a tree with one directory per 100 files, one hard link per
  directory and 16-byte files. Also measure -ak full output.
- awk over key,value lines with distinct numeric keys and value 2.
  Filter even keys and separately accumulate by key and print the last sum.
- jq over JSONL objects with id and nested payload.value equal to the index.
  Extract .id with -c and separately construct {id,v:.payload.value}.

Require at least 1.2x geometric mean per tool, lower paired 95% confidence
bound above 1 and no required median slower by more than 10%. Include startup,
failures and empty input separately. Report any incomplete matrix as unqualified.
