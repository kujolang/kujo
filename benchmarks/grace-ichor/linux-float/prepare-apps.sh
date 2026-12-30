#!/usr/bin/env bash
# Run here. Copy only the modules used for offline scoring.
set -euo pipefail
out=${1:?scratch directory}
rag=${2:?RAG checkout}
spectre=${3:?Spectre checkout}
mkdir -p "$out"/{rag,spectre}
git -C "$rag" archive befd4cba7dc3071840a5324b3a6a950583d6f34c src/common.kujo | tar xf - -C "$out/rag"
git -C "$spectre" archive a8d06ff08e154fec295e7f5a8736316901251d46 src/worker.kujo | tar xf - -C "$out/spectre"
cp rag.kujo "$out/rag/driver.kujo"
cp spectre.kujo "$out/spectre/driver.kujo"
