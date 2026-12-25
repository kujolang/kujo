"""Use GNU grep 3.11's own BRE and ERE data. Never execute downloaded scripts."""
import hashlib
import json
import sys
import tarfile
from pathlib import Path
from parity import BIN, invoke

archive = Path(sys.argv[2])
sha = hashlib.sha256(archive.read_bytes()).hexdigest()
if sha != "1db2aedde89d0dea42b16d9528f894c8d15dae4e190b59aecc78f5a951276eab":
    sys.exit("Expected the pinned GNU grep 3.11 source release")
failed = 0
with tarfile.open(archive, "r:xz") as source:
    for suite, flags in [("bre", ["-e"]), ("ere", ["-E", "-e"])]:
        raw = source.extractfile("grep-3.11/tests/" + suite + ".tests").read()
        for locale in ("C", "C.utf8"):
            count = 0
            differences = []
            for line, row in enumerate(raw.split(b"\n"), 1):
                fields = row.split(b"@")
                # Match the active rows selected by bre.awk and ere.awk.
                if row.startswith(b"#") or len(fields) != 3:
                    continue
                count += 1
                _, pattern, text = fields
                args = flags + [pattern]
                expected = invoke("/usr/bin/grep", "grep", args, text + b"\n", locale, "pipe")
                actual = invoke(BIN / "grep", "grep", args, text + b"\n", locale, "pipe")
                if actual != expected:
                    fields = [k for k, a, b in zip(["status", "stdout", "stderr"], actual, expected) if a != b]
                    differences.append([line, fields])
                    if locale == "C":
                        print(suite, line, pattern, str(expected)[:100], str(actual)[:100], file=sys.stderr)
            print(json.dumps(dict(suite=suite, locale=locale, cases=count, passed=count-len(differences),
                                  differences=differences, binary=hashlib.sha256((BIN/"grep").read_bytes()).hexdigest())))
            failed += len(differences)
sys.exit(int(failed > 0))
