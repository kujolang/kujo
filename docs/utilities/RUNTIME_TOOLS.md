# Runtime utility compatibility

Baseline 08e991b2. The Linux x86-64 experiments in
[compat](../../benchmarks/tiny-builds/compat/), [batch 2](../../benchmarks/tiny-builds/batch2/)
and [batch 3](../../benchmarks/tiny-builds/batch3/) use a separate compiler.
Their measurements do not describe the installed CLI. See the
[compatibility audit](../audits/tiny-builds-hardening.md) for historical limits.

## Migration inventory

The following is the source-side test plan. Flags describe the reference
workloads. The runtime section below records actual coverage and exceptions.
F means file operands or standard input. A means arguments. S means stdin.
Success is 0. Ordinary data errors are 1 unless listed. The program name in
each row identifies the corresponding fixture in the reference harness.

| Tool | Input and reference options | Output and notable boundaries | Reference harness |
|---|---|---|---|
| cat | F -AbeEnstTuv | bytes, numbering and visible controls across files | compat |
| wc | F -clmwL | selected counts and total, locale-sensitive width | compat |
| grep | F -EFGPivnwcxbHhlLaoqszr | selected text, 1 no match, 2 error, runtime uses ripgrep syntax | compat |
| echo | A -neE | spaces, escapes, optional LF | batch2/verify.py |
| yes | A | repeated LF records until broken pipe | batch2/verify.py |
| head | F -qvz -n -c | signed counts and multiple headers | batch2/verify.py |
| uniq | F -cdiuDz -f -s -w | adjacent groups and counts | batch2/verify.py |
| base64 | F -di -w | wrapped text or raw bytes, strict padding | batch2/verify.py |
| hexdump | F -Cv -n -s | offsets, words or canonical bytes | batch2/verify.py |
| sort | F -bcCdfghimMnrRsuVz -S -T -k -t -o | sorted records, 1 disorder, 2 trouble | batch2/verify.py |
| cut | F -bcf -d -sz --complement | byte ranges or fields, single-byte delimiter | batch3/tests |
| tr | S -cdst | byte sets, ranges and ASCII classes | batch3/tests |
| tail | F -qvz -n -c -f -F --pid | signed counts, polling and headers | batch3/tests |
| diff | two files -aqsi -u -c -D | differences 1, trouble 2, no recursive directories | batch3/tests |
| find | roots, type/name/depth predicates | paths and NUL output, runtime uses fd syntax | batch3/tests |
| du | roots -abcklms0 -d --inodes | sizes and totals, platform-specific metadata | batch3/tests |
| xargs | S -0rt -n -P -I -d | argv batches, child failures 123–127 | batch3/tests |
