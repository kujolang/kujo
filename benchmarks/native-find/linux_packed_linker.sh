#!/usr/bin/env bash
# Create a linker driver that uses the GCC archive for Rust's -lgcc_s.
set -euo pipefail
output=$(realpath -m "$1")
gcc_dir=$(dirname "$(cc -print-libgcc-file-name)")
test -r "$gcc_dir/libgcc.a"
test -r "$gcc_dir/libgcc_eh.a"
mkdir -p "$output"
printf 'GROUP ( "%s/libgcc_eh.a" "%s/libgcc.a" )\n' "$gcc_dir" "$gcc_dir" \
  > "$output/libgcc_s.so"
cat > "$output/cc" <<'LINKER'
#!/usr/bin/env bash
set -eu
exec cc -L"$(dirname "$0")" "$@"
LINKER
chmod +x "$output/cc"
