# jq -s -f scripts/blood_release.jq RESULTS/*.json
def require($test; $message): if $test then . else error($message) end;
def median($n):
    sort | require(length == $n and all(.[]; type == "number" and . > 0); "invalid timing samples")
    | .[($n / 2 | floor)];
def score($blood; $upstream; $candidate):
    {command: $candidate, wins: (map(select(.[$candidate] < .[$blood])) | length),
     comparisons: length, upstream_wins: (map(select(.[$candidate] < .[$upstream])) | length),
     ratio: (map((.[$blood] / .[$candidate]) | log) | add / length | exp)};
def searches:
    map(select(.scenarios)) | sort_by(.order_seed)
    | require(map(.order_seed) == [20261211,20261212,20261213]; "missing search pass")
    | require((map(.scenarios | map(.name) | unique) | unique | map(length)) == [26]; "search cases changed")
    | [.[] | require(.warmups == 2 and .repetitions == 11 and .launch_order == "rotating"; "search protocol")
       | .scenarios[] | require((.skipped | not) and all(.deviations[]; length == 0); .name)
       | . as $case
       | {name} + (["kujo_rg","kujo_grep","upstream","bgrep"] | map(. as $tool
          | ($case.samples[$tool] | map(.wall_ns) | median(11))
          | require(. == $case.summary[$tool].median_wall_ns; $case.name) | {($tool): .}) | add)];
def discovery:
    [.[] | select(.reports) | require(.complete; "partial Find report")
     | (.cache | startswith("cold")) as $cold
     | .reports[] | require(.failures == {}; "Find verification failed")
     | . as $case
     | (if .corpus == "generated-wide-16384" and ($cold | not) then 11
        elif (.corpus | test("^(linux|kubernetes|generated-wide)")) then 5 else 3 end) as $n
     | {corpus,threads,workload,cold:$cold} + (["kujo","kujo_fd","fd","bfd"] | map(. as $tool
         | $case.results[$tool] | require(.output == $case.results.fd.output; "Find output mismatch")
         | (.samples | map(.wall_s) | median($n))
         | require(. == $case.results[$tool].median.wall_s; "Find median") | {($tool): .}) | add)]
    | require((unique_by(.corpus,.threads,.workload,.cold) | length) == 168 and length == 168; "Find matrix");
searches as $s | discovery as $f |
{search: ($s | [score("bgrep";"upstream";"kujo_grep"), score("bgrep";"upstream";"kujo_rg")]),
 find: ($f | [score("bfd";"fd";"kujo"), score("bfd";"fd";"kujo_fd")]),
 by_cache: ($f | group_by(.cold) | map({cold: .[0].cold, results: [score("bfd";"fd";"kujo"),score("bfd";"fd";"kujo_fd")]}))}
