#!/usr/bin/env bash
set -euo pipefail
d=${1:?local audit directory}
gzip -dc "$d/sweep.txt.gz" | jq -Rsr '
  def med: sort | length as $n | (.[($n/2|floor)] + .[(($n-1)/2|floor)])/2;
  def f: .*100|round/100;
  split("\n")[:-1]|map(split(" "))|
  if length!=18972 then error("incomplete sweep") else . end |
  group_by(.[0]|tonumber)[]|
  .[0][0] as $n | group_by(.[2]) | map(
    if length!=372 then error("incomplete group") else . end |
    group_by(.[1]) | map(
      if length!=31 or (map(.[3]|tonumber)|sort)!=[range(31)] then error("bad pass") else . end |
      map(select(.[3]!="0") | (.[5]|tonumber)/(.[6]|tonumber))|med
    )|med) |
  [$n,(.[1]|f),(.[0]|f),(.[1]/.[0]|f),(.[2]|f)]|"| "+join(" | ")+" |"'
