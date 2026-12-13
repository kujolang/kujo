#!/usr/bin/env bash
# Build only in a fresh experimental checkout. This modifies its manifest
# and main source and writes the results to the separate output directory.
set -euo pipefail
output=$(realpath -m "$1")
mkdir -p "$output"
if [[ -n $(git status --porcelain -- Cargo.toml src/main.rs src/bin) ]]; then
  echo 'Use a clean disposable checkout for the bundle experiment.' >&2
  exit 2
fi
common=(--locked --release --no-default-features)
cargo build "${common[@]}" --features runtime-network,find-fd --bin kujo --bin fd
cp target/release/kujo "$output/monolithic-kujo"
cp target/release/fd "$output/monolithic-fd"

cp benchmarks/native-find/bundled-linux/launcher.rs src/bin/kujo-bundle-experiment.rs
cargo build "${common[@]}" --bin kujo-bundle-experiment
cp target/release/kujo-bundle-experiment "$output/launcher"

python3 - <<'PYTHON'
from pathlib import Path

manifest = Path("Cargo.toml")
old = 'name = "kujo"\npath = "src/lib.rs"'
new = 'name = "kujo"\npath = "src/main.rs"\ncrate-type = ["cdylib"]'
data = manifest.read_text()
assert data.count(old) == 1
manifest.write_text(data.replace(old, new))

source = Path("src/main.rs")
marker = '    let fast_run_cli = parse_fast_run_cli();'
data = source.read_text()
assert data.count(marker) == 1
data = data.replace(marker, '''    runtime_main();
    std::process::ExitCode::SUCCESS
}

#[no_mangle]
pub extern "C" fn kujo_embedded_runtime_v1() {
    runtime_main();
}

fn runtime_main() {
''' + marker)
old = '    std::process::ExitCode::SUCCESS\n}\n\nasync fn async_main'
assert data.count(old) == 1
source.write_text(data.replace(old, '}\n\nasync fn async_main'))
PYTHON

cargo build "${common[@]}" --features runtime-network --lib
cp target/release/libkujo.so "$output/runtime.so"
nm -D "$output/runtime.so" | grep -w kujo_embedded_runtime_v1
python3 - "$output" <<'PYTHON'
from pathlib import Path
import shutil
import struct
import sys

output = Path(sys.argv[1])
with (output / "kujo").open("wb") as executable:
    for name in ("launcher", "runtime.so"):
        with (output / name).open("rb") as source:
            shutil.copyfileobj(source, executable)
    executable.write(struct.pack("<Q8s", (output / "runtime.so").stat().st_size, b"KUJODSO1"))
(output / "kujo").chmod(0o755)
PYTHON
