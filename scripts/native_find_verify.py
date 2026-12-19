#!/usr/bin/env python3
"""Run an fd differential suite against either or both Native Find executables."""

import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile


def run(argv, root):
    result = subprocess.run(argv, cwd=root, capture_output=True, timeout=15)
    return result.returncode, sorted(result.stdout.split(b"\0")), result.stderr


def cases(root):
    return {
        "default ignore precedence": [""],
        "ignore disabled": ["-I", ""],
        "VCS ignore disabled": ["--no-ignore-vcs", ""],
        "hidden": ["-H", ""],
        "unrestricted": ["-u", ""],
        "regex smart case": [r"^hello\..+$"],
        "regex smart case uppercase": [r"^HELLO\..+$"],
        "regex class smart case": [r"^[H]ello\..+$"],
        "regex escaped uppercase token": [r"^\S+\.rs$"],
        "case-insensitive": ["-i", r"^HELLO\..+$"],
        "case-sensitive": ["-s", r"^hello\..+$"],
        "glob": ["-g", "*.rs"],
        "glob full path": ["-g", "-p", "**/nested/*.rs"],
        "fixed": ["-F", "li[te]ral"],
        "pattern conjunction": ["--and", "ete", "rs$"],
        "raw byte name": ["raw"],
        "newline name": [r"^new.line"],
        "files": ["-t", "f", ""],
        "directories": ["-t", "d", ""],
        "mixed types": ["-t", "d", "-t", "f", ""],
        "empty": ["-t", "e", ""],
        "executables": ["-t", "x", ""],
        "executable files and dirs": ["-t", "x", "-t", "d", ""],
        "executable regular files": ["-t", "x", "-t", "f", ""],
        "empty entries and link filter": ["-t", "e", "-t", "l", ""],
        "symlinks": ["-t", "l", ""],
        "followed symlink types": ["-L", "-t", "l", ""],
        "followed directory links": ["-L", "-t", "f", ""],
        "hidden extension-only path": ["-H", "-e", "rs", ""],
        "one-file-system": ["--one-file-system", ""],
        "extensions": ["-e", "RS", "-e", "txt", ""],
        "Unicode extensions": ["-e", "bïn", "-e", "ks", ""],
        "max depth": ["-d", "1", ""],
        "min depth": ["--min-depth", "2", ""],
        "exact depth": ["--exact-depth", "2", ""],
        "size exact": ["-S", "4b", ""],
        "size upper/lower": ["-S", "-4b", "-S", "+2b", ""],
        "changed within": ["--changed-within", "1d", ""],
        "changed before": ["--changed-before", "@1000000000", ""],
        "absolute paths": ["-a", ""],
        "forced stripped prefix": ["--strip-cwd-prefix=always", ""],
        "full paths": ["-p", "nested/"],
        "exclude anchored": ["-E", "/nested/", "", "."],
        "exclude within root": ["-E", "ignored", "", "src"],
        "multiple roots": ["", "src", "other"],
        "mixed path roots": ["", "src", str(root / "other")],
        "early stop with unique match": ["--max-results", "1", "^unique$"],
        "no match": ["^missing-match$"],
    }


def fixture(root):
    for directory in (".git", "src/nested", "src/ignored", "other", "ignored", "empty-dir"):
        (root / directory).mkdir(parents=True, exist_ok=True)
    for name, body in {
        ".git/HEAD": b"ref: refs/heads/main\n",
        ".gitignore": b"*.log\n",
        ".ignore": b"ignored/\n!keep.log\n",
        ".fdignore": b"omit.txt\n",
        "src/hello.rs": b"four",
        "src/HELLO.txt": b"eight!!!",
        "src/ete.rs": b"",
        "src/nested/été.RS": b"data",
        "src/nested/li[te]ral.txt": b"",
        "src/nested/new\nline.txt": b"",
        "src/nested/dot-after-newline\n.rs": b"",
        "src/nested/dot-after-newline\n.bïn": b"",
        "src/nested/é.bÏn": b"",
        "src/nested/é.Kſ": b"",
        "src/nested/unique": b"x",
        "src/ignored/no.txt": b"",
        "src/keep.log": b"",
        "src/bad.log": b"",
        "src/omit.txt": b"",
        "other/extra.txt": b"",
        "ignored/no.txt": b"",
        ".hidden": b"",
        ".rs": b"",
        "old": b"ok",
        "run": b"#!/bin/sh\nexit 0\n",
    }.items():
        (root / name).write_bytes(body)
    (root / "run").chmod(0o755)
    os.utime(root / "old", (900000000, 900000000))
    os.symlink("src", root / "linked")
    os.symlink("missing", root / "dangling")
    for name in (b"raw-\xff", b"invalid-stem-\xff.rs", b"valid-stem-\xffx.rs"):
        raw = os.path.join(os.fsencode(root), name)
        try:
            with open(raw, "wb"):
                pass
        except (UnicodeError, OSError):
            # Some macOS volumes reject ill-formed UTF-8 at file creation.
            pass


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--fd", type=Path, required=True)
    parser.add_argument("--kujo", type=Path)
    parser.add_argument("--kujo-fd", type=Path)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    tools = {}
    if args.kujo:
        tools["kujo"] = [str(args.kujo.resolve()), "find"]
    if args.kujo_fd:
        tools["kujo_fd"] = [str(args.kujo_fd.resolve())]
    if not tools:
        parser.error("at least one Kujo entry point is required")
    rows = []
    with tempfile.TemporaryDirectory() as temp:
        root = Path(temp).resolve()
        fixture(root)
        for threads in (1, 4):
            for name, flags in cases(root).items():
                flags = ["-0", "-j", str(threads), *flags]
                expected = run([str(args.fd.resolve()), *flags], root)
                for tool, binary in tools.items():
                    actual = run([*binary, *flags], root)
                    row = {"name": name, "threads": threads, "tool": tool, "pass": actual == expected}
                    if actual != expected:
                        row["reference"] = repr(expected)
                        row["actual"] = repr(actual)
                    rows.append(row)
    args.output.write_text(json.dumps(rows, indent=2) + "\n")
    return int(any(not row["pass"] for row in rows))


if __name__ == "__main__":
    raise SystemExit(main())
