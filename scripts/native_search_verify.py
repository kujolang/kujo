#!/usr/bin/env python3
"""Compare native search entry points with a pinned ripgrep release.

Python's standard library provides binary process capture, fixtures and per-child
wait4 measurements. This script is development tooling only.
"""

import argparse
import base64
import bz2
import dataclasses
import gzip
import hashlib
import json
import lzma
import os
from pathlib import Path
import platform
import random
import shutil
import signal
import statistics
import subprocess
import sys
import tempfile
import time


UPSTREAM_VERSION = b"ripgrep 16.0.0 (rev 669cb4c755)"
REPOSITORY = Path(__file__).resolve().parent.parent
LONG_LINES = b"pre1234567\nfoo fooqwertyfoo\nlast444444\nxxfoo\nxfoo\nx\n"


@dataclasses.dataclass(frozen=True)
class Case:
    name: str
    args: tuple
    stdin: bytes | None = None
    config: bool = False
    json_lines: bool = False
    broken_pipe: bool = False
    requires: tuple = ()
    isolated_path: bool = False
    unordered_separator: bytes | None = None


PASSTHRU_LINES = b"   nope\n\tfoo x\nfoo y\n  other\nfoo z\n       more\n"


def examples():
    return [
        Case("default-roots", ("-j1", "--sort=path", "TODO")),
        Case("explicit-dot", ("--sort=path", "TODO", ".")),
        Case("no-match", ("missing", "src/main.kujo")),
        Case("missing-file", ("TODO", "absent")),
        Case("quiet-suppresses-error-exit", ("-q", "TODO", "absent", "src/main.kujo")),
        Case("quiet-no-match", ("-q", "missing", "src/main.kujo")),
        Case("fixed", ("-F", "[exit]", "src/main.kujo")),
        Case("fixed-empty", ("-Fo", "", "src/main.kujo")),
        Case("explicit-patterns", ("-eTODO", "-eFIXME", "src/main.kujo")),
        Case("pattern-file", ("-f", "patterns", "src/main.kujo")),
        Case("pattern-stdin", ("-f", "-", "src/main.kujo"), b"TODO\nFIXME\n"),
        Case("empty-pattern-file", ("-f", "empty", "src/main.kujo")),
        Case("argument-termination", ("--", "-leading", "src/main.kujo")),
        Case("short-flags", ("-inH", "todo", "src/main.kujo")),
        Case("case-order", ("-i", "-s", "todo", "src/main.kujo")),
        Case("smart-case", ("-S", "todo", "src/main.kujo")),
        Case("smart-case-regex-class", ("-S", "[a-z]+", "upper")),
        Case("smart-case-class-name", ("-S", "[[:lower:]]", "upper")),
        Case("smart-case-across-patterns", ("-S", "-e", "todo", "-e", "FIXME", "src/main.kujo")),
        Case("word", ("-w", "TODO", "src/main.kujo")),
        Case("line", ("-x", "TODO", "src/main.kujo")),
        Case("case-unicode", ("-in", "café", "unicode")),
        Case("regex-captures-replace", ("-r", "${name}=$2", r"(?<name>TODO)(!)?", "src/main.kujo")),
        Case("regex-newline-rejected", (r"TODO\n", "src/main.kujo")),
        Case("regex-invalid", ("[", "src/main.kujo")),
        Case("pcre2-lookbehind", ("-Po", r"(?<=TO)DO", "src/main.kujo")),
        Case("pcre2-backreference", ("-Po", r"(TODO)!\s+\1", "src/main.kujo")),
        Case("auto-regex-engine", ("--engine=auto", "-o", r"TODO(?=!)", "src/main.kujo")),
        Case("context", ("-n", "-C1", "TODO", "src/main.kujo")),
        Case("context-override", ("-C1", "-A0", "-B2", "TODO", "src/main.kujo")),
        Case("context-separator", ("-C0", "--context-separator=sep", "TODO", "src/main.kujo")),
        Case("context-separator-binary", ("-n", "-C1", r"--context-separator=\xFF", "hit", "-"), b"hit\none\nskip\ntwo\nhit\n"),
        Case("context-max-count", ("-m1", "-A2", "TODO", "src/main.kujo")),
        Case("max-count-match-in-trailing-context", ("-m1", "-A3", "-n", "^a$", "-"), b"a\nb\na\nb\nc\n"),
        Case("line-offsets-only-matching", ("-nbo", "TODO", "src/main.kujo")),
        Case("columns", ("--column", "TODO", "src/main.kujo")),
        Case("colors-invalid-style", ("--colors=path:style:strike", "TODO", "-"), b"TODO\n"),
        Case("hyperlink-invalid-scheme", ("--hyperlink-format={path}", "TODO", "-"), b"TODO\n"),
        Case("generate-invalid-kind", ("--generate=invalid",)),
        Case("colors-none", ("--color=always", "-Hn", "--column", "--colors=line:none", "--colors=match:none", "--colors=path:none", "TODO", ".presentation #$%.txt")),
        Case("colors-highlight-context", ("--color=always", "-nC1", "--colors=highlight:bg:yellow", "TODO", ".presentation #$%.txt")),
        Case("colors-intense-adjacent", ("--color=always", "--colors=match:style:intense", "--colors=match:fg:blue", "a", ".presentation #$%.txt")),
        Case("colors-rgb-override", ("--color=always", "--colors=match:style:underline", "--colors=match:fg:42", "--colors=match:fg:0x23,0x61,0xA3", "TODO", ".presentation #$%.txt")),
        Case("colors-replacement", ("--color=always", "--colors=match:fg:green", "-r", "CHANGED", "TODO", ".presentation #$%.txt")),
        Case("hyperlink-prefix", ("--color=always", "-Hnb", "--column", "--hyperlink-format=demo:{path}:{line}:{column}", "TODO", ".presentation #$%.txt")),
        Case("hyperlink-heading", ("--color=always", "-Hn", "--heading", "--hyperlink-format=demo:{path}:{line}:{column}", "TODO", ".presentation #$%.txt")),
        Case("hyperlink-only-matches", ("--color=always", "-Hno", "--hyperlink-format=demo:{path}:{line}:{column}", "TODO", ".presentation #$%.txt")),
        Case("hyperlink-file-list", ("--color=always", "--files", "--hyperlink-format=default", ".presentation #$%.txt")),
        Case("hyperlink-no-color", ("--color=never", "-Hn", "--hyperlink-format=vscode", "TODO", ".presentation #$%.txt")),
        Case("regex-limit-reject", ("--regex-size-limit=1K", r"\w{500}", "-"), PASSTHRU_LINES),
        Case("regex-limit-literals", ("--regex-size-limit=0", "-F", "foo", "-"), PASSTHRU_LINES),
        Case("regex-limit-invalid", ("--regex-size-limit=2k", "foo", "-"), PASSTHRU_LINES),
        Case("dfa-cache-zero", ("--dfa-size-limit=0", r"[a-z]+", "-"), PASSTHRU_LINES),
        Case("trim-context", ("--trim", "-nC1", "foo", "-"), PASSTHRU_LINES),
        Case("trim-capture-replacement", ("--trim", "-o", "-r", "    $0", "foo", "-"), PASSTHRU_LINES),
        Case("trim-colored-max-columns", ("--trim", "--color=always", "-M4", "foo", "-"), b"   foo\n"),
        Case("trim-negation", ("--trim", "--no-trim", "foo", "-"), PASSTHRU_LINES),
        Case("passthru", ("--passthru", "-n", "foo", "-"), PASSTHRU_LINES),
        Case("passthru-overridden", ("--passthrough", "-A1", "-n", "foo", "-"), PASSTHRU_LINES),
        Case("passthru-json-nomatch", ("--passthru", "--json", "absent", "-"), PASSTHRU_LINES, json_lines=True),
        Case("passthru-json-max-count", ("--passthru", "--json", "-m1", "foo", "-"), PASSTHRU_LINES, json_lines=True),
        Case("passthru-count-max-count", ("--passthru", "-c", "-m1", "foo", "-"), PASSTHRU_LINES),
        Case("stop-on-nonmatch", ("--stop-on-nonmatch", "-A3", "-n", "foo", "-"), PASSTHRU_LINES),
        Case("stop-on-nonmatch-count", ("--stop-on-nonmatch", "-c", "foo", "-"), PASSTHRU_LINES),
        Case("stop-on-inverted-nonmatch", ("--stop-on-nonmatch", "-nv", "foo", "-"), PASSTHRU_LINES),
        Case("stop-overridden-multiline", ("--stop-on-nonmatch", "-U", "foo", "-"), PASSTHRU_LINES),
        Case("stop-passthru", ("--stop-on-nonmatch", "--passthru", "-n", "foo", "-"), PASSTHRU_LINES),
        Case("max-columns-omit", ("-M5", "foo", "-"), LONG_LINES),
        Case("max-columns-omit-match-count", ("-M5", "--column", "foo", "-"), LONG_LINES),
        Case("max-columns-preview", ("-M5", "--max-columns-preview", "foo", "-"), LONG_LINES),
        Case("max-columns-preview-reset", ("-M5", "--max-columns-preview", "--no-max-columns-preview", "foo", "-"), LONG_LINES),
        Case("max-columns-disabled", ("-M3", "-M0", "foo", "-"), LONG_LINES),
        Case("max-columns-preview-graphemes", ("-M3", "--max-columns-preview", "foo", "-"), "👩‍💻foo on long line\ncafé foo zzz\nfoo\n".encode()),
        Case("max-columns-crlf-omission", ("--crlf", "-M2", "foo", "-"), b"foo\nfoo\r\nfoo"),
        Case("field-separators-binary", ("-nH", "-C1", r"--field-match-separator=\t", r"--field-context-separator=\xFF", "TODO", "-"), b"before\nTODO\nafter\n"),
        Case("plain-prefix-null-and-offsets", ("-Hnb0", "--column", "-C1", r"--field-match-separator=\t", "TODO", "-"), b"before\n  TODO\nafter\n"),
        Case("literal-dictionary-spans", ("-Fno", "-eabc", "-eabcd", "-ecafé", "-"), ("no\n" * 400 + "abcd café\n").encode()),
        Case("field-separators-count", ("-H", "-c", r"--field-match-separator=\t", "TODO", "src/main.kujo")),
        Case("buffering-last-option-wins", ("--block-buffered", "--line-buffered", "TODO", "-"), b"TODO\n"),
        Case("buffering-negated-options", ("--line-buffered", "--no-line-buffered", "--block-buffered", "--no-block-buffered", "TODO", "-"), b"TODO\n"),
        Case("count-lines", ("-c", "--sort=path", "TODO", "src", "notes")),
        Case("count-regex-sparse-prefix", ("-c", r"needle[A-Z]+", "-"),
             b"haystack\n" * 10000 + b"needle?\nneedleA needleB\n" + b"haystack\n" * 10000 + b"needleC"),
        Case("count-regex-prefix-missing", ("-c", r"needle[A-Z]+", "-"), b"haystack\n" * 12000),
        Case("reverse-sort-across-roots", ("--files", "--sortr=path", "notes", "src")),
        Case("sort-modified", ("--files", "--sort=modified", ".timestamps/late", ".timestamps/early")),
        Case("reverse-sort-accessed", ("--files", "--sortr=accessed", ".timestamps/late", ".timestamps/early")),
        Case("count-matches", ("--count-matches", "TODO", "src/main.kujo")),
        Case("include-zero-count-lines", ("--include-zero", "-c", "-e", "absent", "src/main.kujo")),
        Case("include-zero-count-matches", ("--include-zero", "--count-matches", "absent", "src/main.kujo")),
        Case("invert-count", ("-vc", "TODO", "src/main.kujo")),
        Case("max-count-zero", ("-m0", "TODO", "src/main.kujo")),
        Case("files-without-match", ("--files-without-match", "missing", "src/main.kujo")),
        Case("files-with-match-null", ("-l0", "--sort=path", "TODO", "src")),
        Case("parallel-tree-list", ("-j4", "--files", "src"), unordered_separator=b"\n"),
        Case("parallel-tree-list-null", ("-j4", "--files", "-0", "src"), unordered_separator=b"\0"),
        Case("parallel-tree-list-broken-pipe", ("-j4", "--files", "--no-ignore", ".long-filenames"), broken_pipe=True),
        Case("parallel-tree-plain-records", ("-j4", "-Fnb", "TODO", "src"), unordered_separator=b"\n"),
        Case("parallel-tree-offsets-without-line-numbers", ("-j4", "-Fb", "TODO", "src"), unordered_separator=b"\n"),
        Case("parallel-tree-count", ("-j4", "-c", "--include-zero", "TODO", "src"), unordered_separator=b"\n"),
        Case("parallel-tree-files-with-match", ("-j4", "-Fl0", "TODO", "src"), unordered_separator=b"\0"),
        Case("parallel-tree-files-without-match", ("-j4", "--files-without-match", "missing", "src"), unordered_separator=b"\n"),
        Case("recursive-fixed-count-binary-and-bom", ("-j1", "-Fc", "--null", "--include-zero", "--sort", "path", "a", "small")),
        Case("recursive-fixed-count-binary-as-text", ("-j1", "-Fca", "--null", "--include-zero", "--sort", "path", "a", "small")),
        Case("small-file-encoding-and-binary", ("-j4", "-Fl", "a", "small"), unordered_separator=b"\n"),
        Case("small-file-literal-text-override", ("-j1", "-aFl", "a", "small"), unordered_separator=b"\n"),
        Case("binary-inverse-list-status", ("-j1", "-F", "--files-without-match", "a", ".binary-only")),
        Case("binary-inverse-list-parallel", ("-j4", "-F", "--files-without-match", "a", ".binary-only")),
        Case("binary-inverse-list-regex", ("-j1", "--files-without-match", "[a-z]+", ".binary-only")),
        Case("binary-inverse-list-quiet", ("-q", "--files-without-match", "a", ".binary-only")),
        Case("small-file-literal-excluded", ("-j4", "-F", "--files-without-match", "a", "small"), unordered_separator=b"\n"),
        Case("explicit-files", ("--files", "--sort=path", "src")),
        Case("ignore-precedence", ("--files", "--sort=path", ".")),
        Case("ignore-required-extension", ("--files", "--sort=path", ".extension-ignores")),
        Case("ignore-bounded-globs", ("--files", "--sort=path", "--no-ignore-vcs", ".bounded-ignores")),
        Case("serial-ignore-small", ("-j1", "--files", ".serial-ignores/small"), unordered_separator=b"\n"),
        Case("serial-ignore-wide", ("-j1", "--files", ".serial-ignores/wide"), unordered_separator=b"\n"),
        Case("serial-ignore-case-alias", ("-j1", "-Fl", "TODO", ".serial-ignores/case-alias"), unordered_separator=b"\n"),
        Case("ignore-no-vcs", ("--files", "--sort=path", "--no-ignore-vcs", "src")),
        Case("ignore-no-parent", ("--files", "--sort=path", "--no-ignore-parent", "src")),
        Case("ignore-overrides", ("--files", "--sort=path", "--no-ignore", "--ignore-dot", "src")),
        Case("hidden-no-ignore", ("--files", "--sort=path", "--hidden", "--no-ignore", "src")),
        Case("hidden-explicit", ("TODO", "src/.hidden")),
        Case("glob", ("--files", "--sort=path", "-g*.kujo", "-g!bad*", "src")),
        Case("iglob", ("--files", "--sort=path", "--iglob=*.KUJO", "src")),
        Case("types", ("--files", "--sort=path", "--type-add=test:*.kujo", "-ttest", "src")),
        Case("depth", ("--files", "--sort=path", "--max-depth=1", "src")),
        Case("size", ("--files", "--sort=path", "--max-filesize=10", "src")),
        Case("stdin", ("-n", "TODO"), b"start\nTODO\nend"),
        Case("explicit-stdin", ("-H", "TODO", "-"), b"start\nTODO\n"),
        Case("null-data", ("--null-data", "-no", "TODO"), b"start\0TODO\0second TODO\0"),
        Case("null-data-count-lines", ("--null-data", "-c", "TODO", "-"), b"TODO\0TODO TODO\0"),
        Case("null-data-count-occurrences", ("--null-data", "--count-matches", "TODO", "-"), b"TODO\0TODO TODO\0"),
        Case("null-data-matching-filename", ("--null-data", "-l", "TODO", "src/main.kujo")),
        Case("null-data-nonmatching-filename", ("--null-data", "--files-without-match", "absent", "src/main.kujo")),
        Case("null-data-enumeration-newlines", ("--null-data", "--files", "--sort=path", "src")),
        Case("crlf-count-lines", ("--crlf", "-c", "TODO", "crlf")),
        Case("crlf-matching-filename", ("--crlf", "-l", "TODO", "crlf")),
        Case("crlf-null-filename", ("--crlf", "--null", "-l", "TODO", "crlf")),
        Case("null-data-literal-newlines", ("--null-data", "-o", "^TODO"), b"start\nTODO\0"),
        Case("null-data-dot-newlines", ("--null-data", "-o", "start.TODO"), b"start\nTODO\0"),
        Case("multiline-null-data-anchors", ("-U", "--null-data", "^TODO$", "-"), b"TODO\0a\0"),
        Case("colored-crlf-mixed-source-endings", ("--crlf", "--color=always", "--trim", "foo", "-"), b" foo\n foo\r\n foo"),
        Case("crlf-null-data-only-match", ("--crlf", "--null-data", "-o", "foo", "-"), b"foo\0foo"),
        Case("crlf-unterminated-last-record", ("--crlf", "-n", "match", "-"), b"first\r\nmatch\r\nlast match"),
        Case("crlf-unterminated-replace", ("--crlf", "-r", "x", "foo", "-"), b"foo\nfoo\r\nfoo"),
        Case("crlf", ("--crlf", "-nx", "TODO", "crlf")),
        Case("crlf-literal-rejected", ("--crlf", r"\r", "crlf")),
        Case("regex-line-terminator-class", ("-o", r"[\r\n]", "crlf")),
        Case("multiline", ("-Un", r"TODO\nnext", "multi")),
        Case("multiline-replace-trailing-lf", ("-Ur", "x", r"foo\n", "multiline-trailing-lf")),
        Case("multiline-vimgrep-replace-trailing-lf", ("-U", "--vimgrep", "-r", "x", r"foo\n", "multiline-trailing-lf")),
        Case("multiline-only-matching-trailing-lf", ("-Uo", r"foo\n", "multiline-trailing-lf")),
        Case("multiline-only-matching-replace-trailing-lf", ("-Uor", "x", r"foo\n", "multiline-trailing-lf")),
        Case("multiline-offset", ("-Ub", r"TODO\nnext", "multi")),
        Case("multiline-dotall", ("-U", "--multiline-dotall", "TODO.+next", "multi")),
        Case("utf8-bom", ("-b", "TODO", "bom")),
        Case("utf16-bom", ("-b", "TODO", "utf16")),
        Case("utf8-bom-no-sniff", ("-b", "--encoding", "none", "TODO", "bom")),
        Case("json-utf16-bom-binary", ("--json", "TODO", "utf16-binary"), json_lines=True),
        Case("json-utf16-bom-overrides-encoding", ("--json", "--encoding", "windows-1252", "TODO", "utf16-binary"), json_lines=True),
        Case("legacy-encoding", ("--encoding", "windows-1252", "café", "latin1")),
        Case("binary-explicit", ("TODO", "binary")),
        Case("binary-text", ("-a", "TODO", "binary")),
        Case("invalid-utf8", ("-a", "-b", "TODO", "invalid")),
        Case("broken-pipe-small", ("-j1", "TODO", "src/main.kujo"), broken_pipe=True),
        Case("broken-pipe-long-line", ("-j1", "TODO", ".long-line"), broken_pipe=True),
        Case("json", ("--json", "-C1", "TODO", "src/main.kujo"), json_lines=True),
        Case("json-no-match", ("--json", "missing", "src/main.kujo"), json_lines=True),
        Case("json-max-count-zero", ("--json", "-m0", "a", "-"), b"a", json_lines=True),
        Case("json-max-count-trailing-context", ("--json", "-m1", "-A3", "^a$", "-"), b"a\nb\na\nb\nc\n", json_lines=True),
        Case("json-invalid-utf8", ("--json", "-a", "TODO", "invalid"), json_lines=True),
        Case("json-multiline", ("--json", "-U", r"TODO\nnext", "multi"), json_lines=True),
        Case("max-bytes-repeated", ("--max-bytes=1", "--max-bytes=4", "-n", "TODO", "multi")),
        Case("max-bytes-zero", ("--max-bytes=0", "TODO", "multi")),
        Case("max-bytes-stdin", ("--json", "--max-bytes=4", "TODO", "-"), b"TODOafter\n", json_lines=True),
        Case("max-bytes-before-decoding", ("--max-bytes=8", "TODO", "utf16")),
        Case("max-bytes-multiline", ("--max-bytes=4", "-U", r"TODO\nnext", "multi")),
        Case("max-bytes-decompressed", ("--json", "--max-bytes=8", "-z", "^line wit$", ".external/input.gz"), json_lines=True, requires=("gzip",)),
        Case("json-binary-explicit", ("--json", "TODO", "binary"), json_lines=True),
        Case("json-binary-explicit-buffered", ("--json", "--no-mmap", "TODO", "binary"), json_lines=True),
        Case("json-binary-multiline", ("--json", "-U", r"binary.*TODO\nend", "binary-multi"), json_lines=True),
        Case("json-binary-multiline-buffered", ("--json", "--no-mmap", "-U", r"binary.*TODO\nend", "binary-multi"), json_lines=True),
        Case("json-binary-multiline-single-line", ("--json", "-U", "TODO", "binary-multi"), json_lines=True),
        Case("config", ("todo", "src/main.kujo"), config=True),
        Case("config-override", ("--no-config", "todo", "src/main.kujo"), config=True),
        Case("compress-gzip-members", ("-z", "TODO", ".external/members.gz"), requires=("gzip",)),
        Case("compress-gzip-unavailable", ("-z", "TODO", ".external/input.gz"), isolated_path=True),
        Case("compress-gzip", ("-z", "TODO", ".external/input.gz"), requires=("gzip",)),
        Case("compress-gzip-magic", ("--search-zip", "TODO", ".external/magic"), requires=("gzip",)),
        Case("compress-bzip2", ("-z", "TODO", ".external/input.bz2"), requires=("bzip2",)),
        Case("compress-xz", ("-z", "TODO", ".external/input.xz"), requires=("xz",)),
        Case("compress-lzma", ("-z", "TODO", ".external/input.lzma"), requires=("xz",)),
        Case("compress-lz4", ("-z", "TODO", ".external/input.lz4"), requires=("lz4",)),
        Case("compress-brotli", ("-z", "TODO", ".external/input.br"), requires=("brotli",)),
        Case("compress-zstd", ("-z", "TODO", ".external/input.zstd"), requires=("zstd",)),
        Case("compress-unix", ("-z", "TODO", ".external/input.Z"), requires=("uncompress",)),
        Case("compress-gzip-json", ("--json", "-z", "TODO", ".external/input.gz"), json_lines=True, requires=("gzip",)),
        Case("compress-raw-binary-json", ("--json", "-z", "TODO", "binary"), json_lines=True),
        Case("compress-raw-binary-json-no-decoder", ("--json", "-z", "TODO", "binary"), json_lines=True, isolated_path=True),
        Case("buffered-adjacent-output", ("-F", "TODO", ".adjacent-output")),
        Case("buffered-numbered-byte-offset", ("-FnHb", "--field-match-separator=::", "TODO", ".adjacent-output")),
        Case("buffered-prefixed-broken-pipe", ("-j1", "-FHn", "TODO", ".adjacent-output"), broken_pipe=True),
        Case("parallel-compressed-records", ("-j4", "-zFn", "TODO", ".external/tree"),
             requires=("gzip",), unordered_separator=b"\n"),
        Case("compress-disabled", ("-z", "--no-search-zip", "TODO", ".external/input.gz")),
        Case("preprocessor-explicit", ("--pre", sys.executable, "^PREPROCESSED$", ".external/with space.py")),
        Case("recursive-literal-filenames-with-preprocessor",
             ("--pre", sys.executable, "--pre-glob=*.py", "-Fl", "PREPROCESSED", ".external"),
             unordered_separator=b"\n"),
        Case("preprocessor-glob", ("--pre", sys.executable, "--pre-glob=*.py", "--sort=path", "^PREPROCESSED$", ".external/with space.py", ".external/raw")),
        Case("preprocessor-overrides-compression", ("-z", "--pre", sys.executable, "^PREPROCESSED$", ".external/with space.py")),
        Case("compression-overrides-preprocessor", ("--pre", sys.executable, "-z", "TODO", ".external/input.gz"), requires=("gzip",)),
    ]


def write_fixture(root):
    files = {
        ".git/HEAD": b"ref: refs/heads/main\n",
        ".git/info/exclude": b"excluded.kujo\n",
        ".gitignore": b"*.txt\n",
        ".ignore": b"!keep.txt\nkeep.log\n",
        ".rgignore": b"!keep.log\n",
        "src/.hidden": b"TODO hidden\n",
        "src/main.kujo": b"preamble\nTODO! TODO\nnext\nlowercase todo\nFIXME\nmiddle\n- leading\n-leading\nTODOISH\nTODO",
        "src/other.kujo": b"TODO\n",
        "src/bad.kujo": b"TODO bad\n",
        "src/excluded.kujo": b"TODO excluded\n",
        "src/drop.txt": b"TODO drop\n",
        "src/keep.txt": b"TODO whitelisted\n",
        "src/keep.log": b"TODO whitelisted\n",
        "src/deep/nested.kujo": b"TODO nested\n",
        "notes/plan.md": b"TODO notes\n",
        ".extension-ignores/.ignore": b"temp-*.rs\n!temp-keep.rs\n**/cache-*.json\n",
        ".extension-ignores/temp-drop.rs": b"excluded\n",
        ".extension-ignores/temp-keep.rs": b"included\n",
        ".extension-ignores/temp-drop.txt": b"different extension\n",
        ".extension-ignores/nested/cache-data.json": b"excluded\n",
        ".extension-ignores/nested/keep.json": b"included\n",
        ".bounded-ignores/.ignore": b"**/a[bc]*.txt\na/**/[!b]?.txt\n!a/**/z?.txt\nb/**\n",
        ".bounded-ignores/a/ab.txt": b"ignored by starred class\n",
        ".bounded-ignores/a/deep/x1.txt": b"ignored by recursive class\n",
        ".bounded-ignores/a/deep/z1.txt": b"included by later rule\n",
        ".bounded-ignores/a/deep/b1.txt": b"included by negative class\n",
        ".bounded-ignores/b/deep/ignored.txt": b"ignored by recursive suffix\n",
        "small/scoped/match": b"a\nx\0a\n",
        "small/scoped/no-match": b"x\na\0a\n",
        ".binary-only/early": b"\0a\n",
        ".binary-only/late": b"x" * 4096 + b"\0a\n",
        "small/utf16": b"\xff\xfe" + "a\n".encode("utf-16le"),
        "small/utf8": b"\xef\xbb\xbfa\n",
        "small/bom-only": b"\xef\xbb\xbf",
        "small/short": b"a",
        "small/scoped/binary-at-probe-end": b"a\n\0a\n",
        "small/scoped/binary-after-probe": b"a\nx\0a\n",
        "small/scoped/no-terminator": b"loooong a",
        "small/scoped/literal-boundary": b"123a\n",
        "small/scoped/short-utf16-bom": b"\xff\xfe",
        "patterns": b"TODO\nFIXME\n",
        "empty": b"",
        "upper": b"ONLY\n",
        "crlf": b"TODO\r\nnext\r\n",
        "multi": b"before\nTODO\nnext\nlast\n",
        "multiline-trailing-lf": b"foo\nbar\n",
        "bom": b"\xef\xbb\xbfTODO\n",
        "utf16": b"\xff\xfe" + "TODO\nnext\n".encode("utf-16le"),
        "utf16-binary": b"\xff\xfe" + "TODO\nbinary\0TODO\n".encode("utf-16le"),
        "unicode": "CAFÉ\ncafÉ\nother\n".encode(),
        "latin1": b"caf\xe9\n",
        "binary": b"TODO\nbinary\0TODO\n",
        "binary-multi": b"TODO\nbinary\0TODO\nend\n",
        "invalid": b"prefix\xffTODO\n",
        ".adjacent-output": b"TODO adjacent output\n" * 3300 + b"miss\nTODO final record",
        ".long-line": b"TODO" + b"x" * 1_000_000,
        ".presentation #$%.txt": b"one TODO rest TODO\nno\naabac\n",
        ".rgrc": b"# A comment and blank line are ignored.\n\n--ignore-case\n--line-number\n",
    }
    for name, content in files.items():
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(content)
    long_filenames = root / ".long-filenames"
    long_filenames.mkdir()
    for index in range(640):
        (long_filenames / f"{index:04d}-{'path' * 29}.txt").touch()
    for scope, total in (("small", 4), ("wide", 70), ("case-alias", 4)):
        directory = root / ".serial-ignores" / scope
        directory.mkdir(parents=True)
        rule = ".IGNORE" if scope == "case-alias" else ".ignore"
        (directory / rule).write_text("entry-003.kujo\n", encoding="utf-8")
        for index in range(total):
            (directory / f"entry-{index:03}.kujo").write_bytes(b"TODO\n")
    (root / ".timestamps").mkdir()
    for name, accessed, modified in (("early", 1_700_000_004, 1_700_000_001), ("late", 1_700_000_003, 1_700_000_002)):
        path = root / ".timestamps" / name
        path.write_bytes(b"content\n")
        os.utime(path, (accessed, modified))
    write_external_fixtures(root)


def write_external_fixtures(root):
    external = root / ".external"
    external.mkdir()
    (external / "raw").write_bytes(b"PREPROCESSED\n")
    (external / "raw-with-suffix.gz").write_bytes(b"TODO uncompressed\n")
    (external / "with space.py").write_bytes(
        b"import pathlib, sys\n"
        b"assert len(sys.argv) == 1\n"
        b"assert sys.stdin.buffer.read() == pathlib.Path(sys.argv[0]).read_bytes()\n"
        b"print('PRE' + 'PROCESSED')\n"
    )
    source = b"line without a marker\n" * 20 + b"TODO compressed\n"
    compressed_gzip = gzip.compress(source, mtime=0)
    files = {
        "input.gz": compressed_gzip,
        "members.gz": compressed_gzip * 2,
        "magic": compressed_gzip,
        "input.bz2": bz2.compress(source),
        "input.xz": lzma.compress(source),
        "input.lzma": lzma.compress(source, format=lzma.FORMAT_ALONE),
        # Encoded from source above with lz4 -q -c, brotli -c, zstd -q -c and
        # compress -c. Replaying these fixtures requires only the decoder.
        "input.lz4": bytes.fromhex(
            "04224d186440a72e000000ff076c696e6520776974686f75742061206d61726b65720a1600ff90f001"
            "544f444f20636f6d707265737365640a00000000a450d1ff"
        ),
        "input.br": bytes.fromhex(
            "1fc701a08c54b5bf1e6b7b93530a65c89003f64b5be0115be0212bf99f4c4664008b9eeba0cf5446b65f01"
        ),
        "input.zstd": bytes.fromhex(
            "28b52ffd045875010064026c696e6520776974686f75742061206d61726b65720a544f444f20636f6d707265737365640a"
            "01003e539d4d208e2c15"
        ),
        "input.Z": bytes.fromhex(
            "1f9d906cd2b82903e24e1a3a68ded4a103220c883661e4ac29234741c081050f265cd8f061c489152f12348850214387102552b"
            "42870a446931d5382648991e4c6931e55866c99b12447941f578aec793366d09d355ffecc3973a84d984075d274e913a74ca13"
            "c9f2ebd8a946ad1a84db32ab57a742a51a84cb126ad6a54aad3b16dc3aefd9ab6ebd9ad65dfb205abd62b5aae0aa83c21f204"
            "c498376de0c82933674e19320a00"
        ),
    }
    for name, content in files.items():
        (external / name).write_bytes(content)
    tree = external / "tree"
    tree.mkdir()
    (tree / "plain.txt").write_bytes(b"plain\nTODO ordinary\n")
    (tree / "input.gz").write_bytes(compressed_gzip)
    (tree / "members.gz").write_bytes(compressed_gzip * 2)
    (tree / "bom.gz").write_bytes(gzip.compress(b"\xef\xbb\xbfTODO UTF-8\n", mtime=0))
    (external / "empty-path").mkdir()


def additional_cases(root):
    cases, skips = [], []
    lists = root / ".pattern-lists"
    lists.mkdir()
    keys = [f"prefix__{index:04}" for index in range(80)]
    ordered = lists / "ordered"
    ordered.write_bytes(("\r\n".join(keys + keys[-1:]) + "\r\n").encode())
    inputs = lists / "data"
    inputs.write_bytes(b"prefix__0003 prefix__0080\nprefix__0079\nother\n")
    split = lists / "split"
    split.write_bytes(b"x\n" * 65536 + "café\nMarker\n".encode())
    cases.extend([
        Case("ordered-pattern-dictionary", ("-Fo", "-f", str(ordered), str(inputs))),
        Case("pattern-list-inversion", ("-Fo", "-f", str(ordered), "-eprefix__000", "-eother", str(inputs))),
        Case("two-anchor-unicode-count", ("-Fc", "-eMarker", "-ecafé", str(split))),
        Case("recursive-affix-precedence", ("--files", "--sort=path", "-gsrc/**", "-g!**/src/main.kujo", "-g**/src/main.kujo", "src")),
    ])
    if sys.platform.startswith("linux"):
        rules = root / ".directory-only"
        for child in ("skip", "keep", "nested"):
            (rules / child).mkdir(parents=True)
            (rules / child / "item").write_bytes(b"TODO\n")
        (rules / ".ignore").write_text("skip/\nkeep/\n!keep/\nitem/\n")
        (rules / "nested/.ignore").write_text("item\n!other\n")
        (rules / "nested/other").write_bytes(b"TODO\n")
        cases.append(Case("directory-only-and-nested-file-rules", ("-j1", "-Fl", "TODO", str(rules))))
        output = root / ".publication"
        output.mkdir()
        for index, size in enumerate((1, 16384, 32768, 65535, 65536, 65537, 131072)):
            (output / str(index)).write_bytes(b"TODO " + b"x" * size + b"\n")
        cases.append(Case("parallel-publication-boundaries", ("-j4", "-F", "TODO", str(output)), unordered_separator=b"\n"))
        wide = root / ".wide-search"
        wide.mkdir()
        (wide / "root.txt").write_bytes(b"TODO\n")
        (wide / ".ignore").write_text("*.tmp\n")
        (wide / ".git").mkdir()
        (wide / ".gitignore").write_text("*.generated\n")
        for index in range(18):
            child = wide / f"sub-{index}"
            child.mkdir()
            (child / ".ignore").write_text("!show.tmp\n")
            for name in ("keep.txt", "show.tmp", "skip.tmp", ".hidden", "skip.generated"):
                (child / name).write_bytes(b"TODO\nTODO")
        many = wide / "many"
        many.mkdir()
        for index in range(82):
            (many / f"file-{index}.txt").write_bytes(b"TODO\n")
        (many / ".rgignore").write_text("file-*.txt\n!file-76.txt\n")
        deep = wide / "a/b/c/d/e/f"
        deep.mkdir(parents=True)
        (deep / "skip.tmp").write_bytes(b"TODO\n")
        (deep.parent / ".rgignore").write_text("!visible.tmp\n")
        (deep / "visible.tmp").write_bytes(b"TODO\n")
        cases.extend([
            Case("serial-directory-rules", ("-j1", "-Fl", "TODO", str(wide))),
            Case("serial-directory-rules-count", ("-j1", "-Fc", "-g*.tmp", "TODO", str(wide))),
            Case("serial-directory-rules-no-parent", ("-j1", "-Fl", "--no-ignore-parent", "TODO", str(wide))),
            Case("serial-directory-rules-parent", ("-j1", "-Fl", "TODO", str(wide / "sub-1"))),
            Case("parallel-directory-list", ("-j4", "-Fl", "--no-ignore", "TODO", str(wide)), unordered_separator=b"\n"),
            Case("parallel-directory-count", ("-j4", "-Fc", "--no-ignore", "--hidden", "TODO", str(wide)), unordered_separator=b"\n"),
        ])
        base = root / ".serial-rule-free"
        for depth in range(12):
            parent = base.joinpath(*(["child"] * depth))
            parent.mkdir(parents=True, exist_ok=True)
            for name in ("test.rs", ".hidden.rs", "data.txt", "skip.rs"):
                (parent / name).write_bytes(b"TODO\nTODO")
        cases.extend([
            Case("serial-sparse-spelling", ("-j1", "-Fl", "--no-ignore", "TODO", str(base) + "/.//")),
            Case("serial-sparse-globs", ("-j1", "-Fc", "--no-ignore", "-g*.rs", "-g!skip.rs", "TODO", str(base))),
            Case("serial-sparse-hidden", ("-j1", "-Fl0", "--no-ignore", "--hidden", "-g!*.txt", "TODO", str(base))),
        ])
    try:
        (root / "linked.kujo").symlink_to("src/main.kujo")
        (root / "src" / "cycle").symlink_to(".", target_is_directory=True)
    except OSError as error:
        skips.append({"case": "symlink selection and cycle tests", "reason": error.strerror})
    else:
        cases.extend([
            Case("symlink-explicit", ("TODO", "linked.kujo")),
            Case("symlink-do-not-follow", ("--files", "--sort=path", "-g*.kujo", ".")),
            Case("symlink-cycle", ("--files", "-L", "--sort=path", "src")),
        ])
    if os.name == "posix":
        host_helper = root / ".external" / "hostname"
        host_helper.write_bytes(b"#!/bin/sh\nprintf '  kujo-example.invalid \n'\n")
        host_helper.chmod(0o700)
        cases.append(Case("hyperlink-hostname-command", ("--color=always", "-H", "--hostname-bin=./.external/hostname", "--hyperlink-format=file", "TODO", ".presentation #$%.txt")))
        cases.append(Case("compression-missing-decoder", ("-z", "TODO", ".external/raw-with-suffix.gz"), isolated_path=True))
        name = b"invalid-\xff-name"
        try:
            with open(os.fsencode(root) + b"/" + name, "wb") as out:
                out.write(b"TODO bytes\n")
        except OSError as error:
            skips.append({"case": "non-UTF-8 filename", "reason": error.strerror})
        else:
            path = os.fsdecode(name)
            cases.extend([
                Case("byte-filename", ("-H", "TODO", path)),
                Case("byte-filename-json", ("--json", "TODO", path), json_lines=True),
            ])
    else:
        skips.append({"case": "non-UTF-8 filename", "reason": "requires POSIX byte paths"})
    return cases, skips


def generated_cases():
    """Bounded, seeded input and option combinations with replayable stdout/stderr."""
    rng = random.Random(6690)
    alphabet = (b"a", b"b", b"x", b"A", b" ", b"\n", b"\r", b"\xff", b"\0")
    patterns = ("a+", "A?", "a|b", "x[AB]", "^b", "b$", "[a-z]+", "", r"\bA\b")
    cases = []
    for index in range(24):
        opts = rng.choice(((), ("-i",), ("-S",), ("-F",), ("-i", "-s")))
        output = rng.choice(((), ("-b",), ("-o",), ("-n", "-C1"), ("-c",), ("-v",)))
        data = b"".join(rng.choices(alphabet, k=rng.randrange(0, 256)))
        cases.append(Case(f"generated-{index:02}", ("-a", *opts, *output, rng.choice(patterns), "-"), data))
    return cases


def base_environment(root):
    env = os.environ.copy()
    for key in list(env):
        if key.startswith(("RIPGREP_", "BGREP_", "GIT_CONFIG_")) or key in ("NO_COLOR", "GREP_COLORS", "KUJO_EXPERIMENT_WORKER_EOF", "KUJO_EXPERIMENT_RAW_DIRECTORY_WALK"):
            env.pop(key)
    env.update(
        HOME=str(root), USERPROFILE=str(root), XDG_CONFIG_HOME=str(root),
        TERM="dumb", LC_ALL="C", GIT_CONFIG_NOSYSTEM="1",
    )
    return env


def normalize_json_lines(data):
    """Retain event order, field presence and timing value types."""
    def object_with_unique_keys(pairs):
        obj = dict(pairs)
        if len(obj) != len(pairs):
            raise ValueError("duplicate JSON object member")
        return obj

    if data and not data.endswith(b"\n"):
        raise ValueError("JSON Lines output has no final newline")
    events = [json.loads(line, object_pairs_hook=object_with_unique_keys) for line in data.split(b"\n")[:-1]]
    for event in events:
        body = event.get("data", {})
        for container, field in ((body, "elapsed_total"), (body.get("stats", {}), "elapsed")):
            if field not in container:
                continue
            duration = container[field]
            if not isinstance(duration, dict):
                raise ValueError(f"{field} is not a timing object")
            for key, expected in (("secs", int), ("nanos", int), ("human", str)):
                if key in duration:
                    if type(duration[key]) is not expected:
                        raise ValueError(f"{field}.{key} has unexpected type")
                    duration[key] = expected()
    return json.dumps(events, sort_keys=True, allow_nan=False)


def compare(case, upstream, candidate):
    differences = []
    if upstream.returncode != candidate.returncode:
        differences.append("exit_status")
    if upstream.stderr != candidate.stderr:
        differences.append("stderr")
    if case.json_lines:
        try:
            if normalize_json_lines(upstream.stdout) != normalize_json_lines(candidate.stdout):
                differences.append("stdout_json")
        except (ValueError, TypeError, AttributeError):
            differences.append("stdout_invalid_json")
    elif case.unordered_separator is not None:
        def records(data):
            if data and not data.endswith(case.unordered_separator):
                raise ValueError("unterminated record")
            return sorted(data.split(case.unordered_separator))
        try:
            if records(upstream.stdout) != records(candidate.stdout):
                differences.append("stdout")
        except ValueError:
            differences.append("stdout_unterminated")
    elif upstream.stdout != candidate.stdout:
        differences.append("stdout")
    return differences


def encode_output(result):
    return {
        "exit_status": result.returncode,
        "stdout_b64": base64.b64encode(result.stdout).decode("ascii"),
        "stderr_b64": base64.b64encode(result.stderr).decode("ascii"),
    }


def execute(command, case, root, env):
    env = env.copy()
    if case.config:
        env["RIPGREP_CONFIG_PATH"] = str(root / ".rgrc")
    if case.isolated_path:
        env["PATH"] = str(root / ".external" / "empty-path")
    if case.broken_pipe:
        read_end, write_end = os.pipe()
        os.close(read_end)
        try:
            result = subprocess.run(
                [*command, *case.args], stdin=subprocess.DEVNULL, stdout=write_end,
                stderr=subprocess.PIPE, cwd=root, env=env, timeout=30, check=False,
            )
            result.stdout = b""
            return result
        finally:
            os.close(write_end)
    stdin = {"stdin": subprocess.DEVNULL} if case.stdin is None else {"input": case.stdin}
    return subprocess.run(
        [*command, *case.args], **stdin, capture_output=True,
        cwd=root, env=env, timeout=30, check=False,
    )


def differential(commands, root, env, *, tool_environment=None):
    write_fixture(root)
    results = []
    execution_env = {tool: dict(env, **(tool_environment or {}).get(tool, {})) for tool in commands}
    platform_cases, skips = additional_cases(root)
    for case in examples() + platform_cases + generated_cases():
        absent = [name for name in case.requires if not shutil.which(name, path=env.get("PATH"))]
        if absent:
            skips.append({"case": case.name, "reason": "missing optional decoder: " + ", ".join(absent)})
            continue
        runs = {name: execute(command, case, root, execution_env[name]) for name, command in commands.items()}
        differences = {
            "kujo_grep_vs_upstream": compare(case, runs["upstream"], runs["kujo_grep"]),
            "kujo_rg_vs_upstream": compare(case, runs["upstream"], runs["kujo_rg"]),
            "kujo_rg_vs_kujo_grep": compare(case, runs["kujo_grep"], runs["kujo_rg"]),
        }
        results.append({
            "case": case.name, "args": case.args,
            "stdin_b64": None if case.stdin is None else base64.b64encode(case.stdin).decode("ascii"),
            "uses_config": case.config, "compares_json": case.json_lines,
            "broken_pipe": case.broken_pipe, "isolated_path": case.isolated_path, "differences": differences,
            "outputs": {name: encode_output(result) for name, result in runs.items()},
        })
    failed = sum(any(result["differences"].values()) for result in results)
    return {"passing": len(results) - failed, "failing": failed, "skipped": skips, "cases": results}


def corpus(root):
    trees = root / "tree"
    trees.mkdir()
    (trees / ".ignore").write_text("ignored/\n")
    (trees / "ignored").mkdir()
    (trees / "ignored" / "ignored.txt").write_text("KUJO_SEARCH_NEEDLE\n")
    common = b"another ordinary source line with several ASCII words\n"
    rare = b"line with KUJO_SEARCH_NEEDLE and caf\xc3\xa9\n"
    for directory in range(12):
        parent = trees / f"scope-{directory:02}"
        parent.mkdir()
        for entry in range(16):
            (parent / f"source-{entry:02}.txt").write_bytes((common * 50 + rare) * 2)
    big = root / "large.txt"
    with big.open("wb") as out:
        for _ in range(32):
            out.write(common * 10_000)
            out.write(rare)
    return trees, big


def measure(command, args, stdin_path, env, stdout_path=os.devnull):
    start = time.monotonic_ns()
    if not hasattr(os, "wait4") or not hasattr(os, "posix_spawn"):
        with open(stdin_path, "rb") as stdin, open(stdout_path, "wb") as stdout:
            status = subprocess.run(
                [*command, *args], stdin=stdin, stdout=stdout,
                stderr=subprocess.DEVNULL, env=env, timeout=60, check=False,
            ).returncode
        return {"wall_ns": time.monotonic_ns() - start, "exit_status": status}

    io_actions = [
        (os.POSIX_SPAWN_OPEN, 0, str(stdin_path), os.O_RDONLY, 0),
        (os.POSIX_SPAWN_OPEN, 1, str(stdout_path), os.O_WRONLY | os.O_TRUNC | os.O_CREAT, 0o600),
        (os.POSIX_SPAWN_OPEN, 2, os.devnull, os.O_WRONLY, 0),
    ]
    def timeout(_signum, _frame):
        raise TimeoutError(f"benchmark command exceeded 60 seconds: {command[0]}")

    old_handler = signal.signal(signal.SIGALRM, timeout)
    try:
        child = os.posix_spawn(command[0], [*command, *args], env, file_actions=io_actions)
        # POSIX spawn includes opening and truncating the previous output.
        # Keep this in the full score and report the return time separately.
        spawn_ns = time.monotonic_ns() - start
        signal.setitimer(signal.ITIMER_REAL, 60)
        try:
            _, status, usage = os.wait4(child, 0)
        except TimeoutError:
            try:
                os.kill(child, signal.SIGKILL)
            except ProcessLookupError:
                pass
            os.wait4(child, 0)
            raise
    finally:
        signal.setitimer(signal.ITIMER_REAL, 0)
        signal.signal(signal.SIGALRM, old_handler)
    sample = {
        "wall_ns": time.monotonic_ns() - start,
        "spawn_ns": spawn_ns,
        "user_seconds": usage.ru_utime, "system_seconds": usage.ru_stime,
        "minor_faults": usage.ru_minflt,
        "voluntary_context_switches": usage.ru_nvcsw,
        "involuntary_context_switches": usage.ru_nivcsw,
        "exit_status": os.waitstatus_to_exitcode(status),
    }
    if sys.platform == "darwin":
        sample["peak_rss_bytes"] = usage.ru_maxrss
    return sample


def gnu_time_path(env):
    executable = shutil.which("time", path=env.get("PATH"))
    if executable is None:
        return None
    try:
        version = subprocess.run(
            [executable, "--version"], env=env, capture_output=True, timeout=5, check=False,
        )
    except (OSError, subprocess.TimeoutExpired):
        return None
    if version.returncode == 0 and b"GNU Time" in version.stdout:
        return executable
    return None


def measure_linux_rss(gnu_time, command, args, stdin_path, env, report_path, expected, stdout_path):
    # GNU time launches the workload from a fresh, small process. Linux
    # wait4 on the directly Python-spawned process can include pre-exec RSS.
    try:
        report_path.unlink(missing_ok=True)
        with open(stdin_path, "rb") as stdin, open(stdout_path, "wb") as stdout, subprocess.Popen(
            [gnu_time, "-q", "-f", "%M", "-o", str(report_path), "--", *command, *args],
            stdin=stdin, stdout=stdout, stderr=subprocess.DEVNULL,
            env=env, start_new_session=True,
        ) as child:
            try:
                result = child.wait(timeout=60)
            except subprocess.TimeoutExpired:
                try:
                    os.killpg(child.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
                return None, "GNU time peak RSS trial exceeded 60 seconds"
        if result != expected:
            return None, f"GNU time exited {result}, expected workload exit {expected}"
        rss_kib = int(report_path.read_text().strip())
        if rss_kib <= 0:
            return None, "GNU time did not report a positive peak RSS"
        return rss_kib * 1024, None
    except (OSError, ValueError) as error:
        return None, f"GNU time peak RSS unavailable ({type(error).__name__})"


def benchmark_scenarios(root, env, *, include_rgrep):
    trees, big = corpus(root)
    files = sorted(trees.glob("scope-*/*.txt"))
    source_bytes = sum(path.stat().st_size for path in files)
    dense_tree = root / "dense-tree"
    dense_tree.mkdir()
    dense_bytes = b"another ordinary source line with several ASCII words\n" * 16_000
    dense_files = 8
    for index in range(dense_files):
        (dense_tree / f"file-{index:02}.txt").write_bytes(dense_bytes)
    sparse_tree = root / "sparse-tree"
    sparse_tree.mkdir()
    sparse_count = 0
    sparse_size = 0
    for directory in range(64):
        parent = sparse_tree / f"component-{directory:02}"
        parent.mkdir()
        for index in range(20):
            body = f"component={directory:02} source={index:02} ordinary text\n".encode() * 4
            if directory % 2 == 0 and index == 0:
                body += b"KUJO_SEARCH_NEEDLE\n"
            (parent / f"source-{index:02}.txt").write_bytes(body)
            sparse_count += 1
            sparse_size += len(body)
    compressed_scenarios = []
    for codec, suffix in (("gzip", "gz"), ("zstd", "zst")):
        executable = shutil.which(codec, path=env.get("PATH"))
        if executable is None:
            continue
        tree = root / f"{codec}-tree"
        tree.mkdir()
        expanded_bytes = 0
        for index in range(40):
            source = (f"entry {index:02} without the marker\n".encode() * 1200
                      + b"KUJO_SEARCH_NEEDLE\n")
            if codec == "gzip":
                compressed = gzip.compress(source, mtime=0)
            else:
                compressed = subprocess.run(
                    [executable, "-q", "-c"], input=source, env=env, check=True, capture_output=True,
                ).stdout
            (tree / f"source-{index:02}.txt.{suffix}").write_bytes(compressed)
            expanded_bytes += len(source)
        compressed_scenarios.append(
            (f"tree-compressed-{codec}", ("-zF", "KUJO_SEARCH_NEEDLE", str(tree)),
             os.devnull, expanded_bytes, 40)
        )
    scenarios = [
        ("startup", ("-F", "absent", str(files[0])), os.devnull, files[0].stat().st_size, 1),
        ("large-literal", ("-j1", "-Fc", "KUJO_SEARCH_NEEDLE", str(big)), os.devnull, big.stat().st_size, 1),
        ("large-no-match", ("-j1", "-F", "not found anywhere", str(big)), os.devnull, big.stat().st_size, 1),
        ("large-literals", ("-j1", "-Fc", "-eKUJO_SEARCH_NEEDLE", "-ecafé", str(big)), os.devnull, big.stat().st_size, 1),
        ("large-regex", ("-j1", "-c", r"KUJO_[A-Z]+_NEEDLE", str(big)), os.devnull, big.stat().st_size, 1),
        ("common-count-lines", ("-j1", "-Fc", "ordinary", str(big)), os.devnull, big.stat().st_size, 1),
        ("common-output", ("-j1", "-F", "ordinary", str(big)), os.devnull, big.stat().st_size, 1),
        ("common-prefixed-output", ("-j1", "-FHn", "ordinary", str(big)), os.devnull, big.stat().st_size, 1),
        ("standard-input", ("-Fc", "KUJO_SEARCH_NEEDLE", "-"), big, big.stat().st_size, 1),
        ("tree-one-thread", ("-j1", "-Fl", "--no-ignore-parent", "KUJO_SEARCH_NEEDLE", str(trees)), os.devnull, source_bytes, len(files)),
        ("tree-four-threads", ("-j4", "-Fl", "--no-ignore-parent", "KUJO_SEARCH_NEEDLE", str(trees)), os.devnull, source_bytes, len(files)),
        ("tree-sparse-one-thread", ("-j1", "-Fl", "--no-ignore", "KUJO_SEARCH_NEEDLE", str(sparse_tree)), os.devnull, sparse_size, sparse_count),
        ("tree-sparse-four-threads", ("-j4", "-Fl", "--no-ignore", "KUJO_SEARCH_NEEDLE", str(sparse_tree)), os.devnull, sparse_size, sparse_count),
        ("tree-sparse-line-count", ("-j4", "-Fc", "--no-ignore", "KUJO_SEARCH_NEEDLE", str(sparse_tree)), os.devnull, sparse_size, sparse_count),
        ("tree-sparse-file-list", ("-j4", "--files", "--no-ignore", str(sparse_tree)), os.devnull, sparse_size, sparse_count),
        ("tree-dense-one-thread", ("-j1", "-Fn", "--no-ignore-parent", "ordinary", str(dense_tree)), os.devnull, dense_files * len(dense_bytes), dense_files),
        ("tree-dense-four-threads", ("-j4", "-Fn", "--no-ignore-parent", "ordinary", str(dense_tree)), os.devnull, dense_files * len(dense_bytes), dense_files),
        ("repo-fn-output", ("-F", "fn ", str(REPOSITORY / "src")), os.devnull, None, None),
        ("repo-fn-file-list", ("-Fl", "fn ", str(REPOSITORY / "src")), os.devnull, None, None),
        ("repo-fn-line-count", ("-Fc", "fn ", str(REPOSITORY / "src")), os.devnull, None, None),
        ("kujo-source-tree", ("-j1", "-Fc", "TODO", "-g*.rs", str(REPOSITORY / "src")), os.devnull, None, None),
    ]
    scenarios.extend(compressed_scenarios)
    pattern_sample = root / "pattern-list-input.txt"
    pattern_sample.write_bytes(
        b"request id=123 marker_000001_known\nordinary line with no marker\n"
    )
    for pattern_count in (1_000, 10_000):
        pattern_file = root / f"patterns-{pattern_count}.txt"
        pattern_file.write_bytes(b"".join(
            f"marker_{index:06}_known\n".encode("ascii")
            for index in range(1, pattern_count + 1)
        ))
        scenarios.append((
            f"fixed-pattern-file-{pattern_count}",
            ("-j1", "-F", "-f", str(pattern_file), str(pattern_sample)),
            os.devnull, pattern_sample.stat().st_size, 1,
        ))
    if include_rgrep:
        scenarios.append(("source-tree-file-list", ("-j1", "-Fl", "--no-ignore", "--hidden", "-g*.rs", "TODO", str(REPOSITORY / "src")), os.devnull, None, None))
    return scenarios, trees, sparse_tree, dense_tree


def trial_orders(tools, warmups, repeats, rng, balanced):
    # Legacy schedules retain the old RNG sequence. In isolated mode,
    # each complete cycle puts every tool in every launch slot once.
    order = list(tools)
    for i in range(warmups + repeats):
        if not balanced or i < warmups:
            rng.shuffle(order)
            yield order.copy()
            continue
        shift = (i - warmups) % len(order)
        if shift == 0:
            rng.shuffle(order)
        yield order[shift:] + order[:shift]


def benchmark(commands, root, env, repeats, warmups, *, tool_environment=None, fresh_output=False,
              order_seed=20261211):
    # Supplemental experiments can set child-only instrumentation without
    # introducing an extra process or changing the standard benchmark.
    execution_env = {tool: dict(env, **(tool_environment or {}).get(tool, {})) for tool in commands}
    load_start = os.getloadavg() if hasattr(os, "getloadavg") else None
    linux_time = gnu_time_path(env) if sys.platform.startswith("linux") else None
    if linux_time:
        rss_method = {"method": "gnu-time", "executable": linux_time, "separate_trials": True}
    elif sys.platform == "darwin" and hasattr(os, "wait4") and hasattr(os, "posix_spawn"):
        rss_method = {"method": "darwin-wait4", "separate_trials": False}
    else:
        reason = (
            "GNU time not available on PATH" if sys.platform.startswith("linux")
            else "no supported peak RSS collector on this platform"
        )
        rss_method = {"method": "unavailable", "reason": reason}
    scenarios, trees, sparse_tree, dense_tree = benchmark_scenarios(
        root, env, include_rgrep="rgrep" in commands,
    )
    results = []
    stdout_path = root / "benchmark.stdout"
    rng = random.Random(order_seed)
    for name, args, stdin_path, size, file_count in scenarios:
        with open(stdin_path, "rb") as stdin:
            stdin_bytes = stdin.read()
        case = Case(name, args, stdin_bytes)
        tool_args = {tool: args for tool in commands if tool != "rgrep"}
        if "rgrep" in commands:
            # GNU rgrep is serial and has no Git ignore processing. Match
            # the fixture selection explicitly and omit incompatible modes.
            if name == "tree-one-thread":
                tool_args["rgrep"] = ("--exclude-dir=ignored", "--exclude=.ignore", "-Fl", "KUJO_SEARCH_NEEDLE", str(trees))
            elif name == "tree-sparse-one-thread":
                tool_args["rgrep"] = ("-Fl", "KUJO_SEARCH_NEEDLE", str(sparse_tree))
            elif name == "tree-dense-one-thread":
                tool_args["rgrep"] = ("-Fn", "ordinary", str(dense_tree))
            elif name == "source-tree-file-list":
                tool_args["rgrep"] = ("-Fl", "--include=*.rs", "TODO", str(REPOSITORY / "src"))
            elif not name.startswith("tree-compressed-") and name not in (
                "tree-four-threads", "tree-dense-four-threads", "tree-sparse-four-threads",
                "tree-sparse-file-list", "tree-sparse-line-count", "kujo-source-tree", "repo-fn-line-count",
            ):
                grep_args = tuple(arg for arg in args if arg != "-j1")
                tool_args["rgrep"] = ("-E", *grep_args) if name == "large-regex" else grep_args
        outputs = {}
        bgrep_error = None
        for tool, arguments in tool_args.items():
            try:
                outputs[tool] = execute(
                    commands[tool], Case(name, arguments, stdin_bytes), REPOSITORY, execution_env[tool],
                )
            except (OSError, subprocess.TimeoutExpired) as error:
                if tool != "bgrep":
                    raise
                bgrep_error = str(error)
        oracle = outputs["upstream"]
        # Unsorted recursive selection may order complete file records differently.
        # Validate the exact multiset of records and keep status and stderr strict.
        if name.startswith(("tree-", "repo-fn-")) or name in ("kujo-source-tree", "source-tree-file-list"):
            for output in outputs.values():
                output.stdout = b"".join(sorted(output.stdout.splitlines(keepends=True)))
        deviations = {tool: compare(case, oracle, output) for tool, output in outputs.items()}
        result = {"name": name, "args": args, "tool_args": dict(tool_args), "bytes": size, "file_count": file_count, "deviations": deviations}
        results.append(result)
        # The pinned ripgrep comparison remains a gate. A competing tool can
        # differ in supported flags or semantics, so report that separately
        # and time it only on workloads with equivalent results.
        if bgrep_error is not None:
            tool_args.pop("bgrep")
            deviations["bgrep"] = ["execution"]
            result["bgrep_excluded"] = {"execution_error": bgrep_error}
        elif deviations.get("bgrep"):
            tool_args.pop("bgrep")
            candidate = outputs["bgrep"]
            result["bgrep_excluded"] = {
                "exit_status": candidate.returncode,
                "stderr": candidate.stderr.decode("utf-8", errors="backslashreplace"),
                "stdout_bytes": len(candidate.stdout),
                "expected_bytes": len(oracle.stdout),
                "stdout_sha256": hashlib.sha256(candidate.stdout).hexdigest(),
                "expected_sha256": hashlib.sha256(oracle.stdout).hexdigest(),
            }
        if any(deviations[tool] for tool in tool_args) or oracle.returncode not in (0, 1):
            result["skipped"] = "commands disagree on results or oracle returned an error"
            continue
        result["output_bytes"] = len(oracle.stdout)
        if name in ("tree-one-thread", "tree-four-threads"):
            result["files_with_matches"] = len(oracle.stdout.splitlines())
            if result["files_with_matches"] != file_count:
                result["skipped"] = "oracle did not search all synthetic source files"
                continue
        elif name.startswith("tree-compressed-"):
            records = len(oracle.stdout.splitlines())
            if records != file_count:
                result["skipped"] = "compressed fixture returned an unexpected number of matches"
                continue
            result["matched_lines"] = records
            result["expanded_bytes"] = size
        elif name.startswith("tree-sparse-"):
            records = len(oracle.stdout.splitlines())
            expected = file_count if name == "tree-sparse-file-list" else 32
            if records != expected:
                result["skipped"] = "sparse fixture returned an unexpected number of records"
                continue
            result["files_listed"] = records
        elif name in ("source-tree-file-list", "repo-fn-file-list"):
            result["files_with_matches"] = len(oracle.stdout.splitlines())
        elif name in ("large-literal", "large-literals", "large-regex", "standard-input", "kujo-source-tree", "common-count-lines", "repo-fn-line-count", "tree-sparse-line-count"):
            result["matched_lines"] = sum(int(line.rsplit(b":", 1)[-1]) for line in oracle.stdout.splitlines())
        else:
            result["matched_lines"] = len(oracle.stdout.splitlines())
        timings = {tool: [] for tool in tool_args}
        tools = list(tool_args)
        schedule = trial_orders(tools, warmups, repeats, rng, fresh_output)
        for iteration, order in enumerate(schedule):
            for tool in order:
                # Do not charge this tool for removing
                # the previous tool's output. File creation stays timed.
                if fresh_output:
                    stdout_path.unlink(missing_ok=True)
                sample = measure(
                    commands[tool], tool_args[tool], stdin_path, execution_env[tool], stdout_path,
                )
                if sample["exit_status"] != oracle.returncode or stdout_path.stat().st_size != len(oracle.stdout):
                    raise RuntimeError(f"{tool}: result changed during timing: {name}")
                if iteration >= warmups:
                    timings[tool].append(sample)
        if linux_time:
            for tool, samples in timings.items():
                for sample in samples:
                    rss, reason = measure_linux_rss(
                        linux_time, commands[tool], tool_args[tool], stdin_path, execution_env[tool],
                        root / "peak-rss-kib.txt", oracle.returncode, stdout_path,
                    )
                    if reason:
                        sample["peak_rss_unavailable"] = reason
                    else:
                        sample["peak_rss_bytes"] = rss
        result["samples"] = timings
        result["summary"] = {}
        upstream_median = statistics.median(sample["wall_ns"] for sample in timings["upstream"])
        for tool, samples in timings.items():
            wall = [sample["wall_ns"] for sample in samples]
            rss = [sample["peak_rss_bytes"] for sample in samples if "peak_rss_bytes" in sample]
            median = statistics.median(wall)
            result["summary"][tool] = {
                "median_wall_ns": median, "median_relative_to_upstream": median / upstream_median,
                "variance_wall_ns2": statistics.pvariance(wall),
                "min_wall_ns": min(wall), "max_wall_ns": max(wall),
                "median_peak_rss_bytes": statistics.median(rss) if rss else None,
                "peak_rss_samples": len(rss),
            }
    return {
        "cache": "warm", "repetitions": repeats, "warmups": warmups, "cwd": str(REPOSITORY),
        "load_average_start": load_start,
        "load_average_end": os.getloadavg() if hasattr(os, "getloadavg") else None,
        "peak_rss_measurement": rss_method,
        "order_seed": order_seed,
        "launch_order": "rotating" if fresh_output else "shuffled",
        "stdout_sink": ("regular file, created for every timed trial" if fresh_output
                        else "regular file, truncated for every trial"),
        "scenarios": results,
    }


def host_details():
    details = {"logical_cores": os.cpu_count()}
    if sys.platform == "darwin":
        for key in ("machdep.cpu.brand_string", "machdep.cpu.features", "machdep.cpu.leaf7_features", "hw.memsize"):
            result = subprocess.run(["/usr/sbin/sysctl", "-n", key], capture_output=True, text=True, check=False)
            if result.returncode == 0:
                details[key] = result.stdout.strip()
    elif sys.platform.startswith("linux"):
        cpuinfo = Path("/proc/cpuinfo")
        if cpuinfo.is_file():
            for line in cpuinfo.read_text().splitlines():
                key, sep, value = line.partition(":")
                key = key.strip()
                if sep and key in ("model name", "flags", "Features"):
                    details.setdefault(key, value.strip())
        meminfo = Path("/proc/meminfo")
        if meminfo.is_file():
            details["mem_total"] = meminfo.read_text().splitlines()[0]
    return details


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("differential", "benchmark"))
    parser.add_argument("--upstream", type=Path, required=True)
    parser.add_argument("--kujo", type=Path, help="required for differential mode and for full CLI benchmark coverage")
    parser.add_argument("--kujo-rg", type=Path, required=True)
    parser.add_argument("--rgrep", type=Path, help="GNU grep executable, run with -r for equivalent rgrep workloads")
    parser.add_argument("--bgrep", type=Path, help="Blood grep executable for output-verified comparisons")
    parser.add_argument("--before-kujo", type=Path, help="unchanged kujo executable for benchmark A/B")
    parser.add_argument("--before-rg", type=Path, help="unchanged Kujo rg executable for benchmark A/B")
    parser.add_argument("--report", type=Path, required=True)
    parser.add_argument("--repeat", type=int, default=9)
    parser.add_argument("--warmup", type=int, default=2)
    parser.add_argument("--candidate-profile", default="unspecified", help="record candidate build flags/profile")
    parser.add_argument("--worker-eof", action="store_true", help="enable the worker EOF experiment for candidate Kujo commands")
    walk_mode = parser.add_mutually_exclusive_group()
    walk_mode.add_argument("--standard-walk", action="store_true", help="use the general walker on Linux")
    walk_mode.add_argument("--raw-walk", action="store_true", help="enable Linux rule-free traversal")
    parser.add_argument("--order-seed", type=int, default=20261211)
    parser.add_argument("--fresh-output", action="store_true",
                        help="rotate launch positions and use a newly created output file per trial")
    options = parser.parse_args()
    if options.fresh_output and options.mode != "benchmark":
        parser.error("--fresh-output requires benchmark mode")
    if options.repeat < 1 or options.warmup < 0:
        parser.error("--repeat must be positive and --warmup must be nonnegative")
    if options.mode == "differential" and options.kujo is None:
        parser.error("differential mode requires --kujo")
    optional_tools = (
        ("rgrep", options.rgrep, ["-r"]),
        ("bgrep", options.bgrep, []),
        ("before_kujo_grep", options.before_kujo, ["grep"]),
        ("before_kujo_rg", options.before_rg, []),
    )
    if options.mode != "benchmark" and any(path for _, path, _ in optional_tools):
        parser.error("--rgrep, --bgrep and --before-* require benchmark mode")
    for binary in (options.upstream, options.kujo, options.kujo_rg, *(path for _, path, _ in optional_tools)):
        if binary is not None and not binary.is_file():
            parser.error(f"binary does not exist: {binary}")
    commands = {
        "upstream": [str(options.upstream.resolve())],
        "kujo_rg": [str(options.kujo_rg.resolve())],
    }
    if options.kujo is not None:
        commands["kujo_grep"] = [str(options.kujo.resolve()), "grep"]
    for name, path, arguments in optional_tools:
        if path is not None:
            commands[name] = [str(path.absolute()), *arguments]
    candidate_env = {}
    if options.worker_eof:
        candidate_env["KUJO_EXPERIMENT_WORKER_EOF"] = "1"
    if options.standard_walk:
        candidate_env["KUJO_EXPERIMENT_RAW_DIRECTORY_WALK"] = "0"
    if options.raw_walk:
        candidate_env["KUJO_EXPERIMENT_RAW_DIRECTORY_WALK"] = "1"
    overlay = {name: candidate_env for name in ("kujo_rg", "kujo_grep")} if candidate_env else {}
    rgrep_version = None
    bgrep = None
    with tempfile.TemporaryDirectory(prefix="kujo-native-search-") as directory:
        root = Path(directory)
        home = root / "home"
        home.mkdir()
        fixtures = root / "fixtures"
        fixtures.mkdir()
        env = base_environment(home)
        version = subprocess.run(
            [*commands["upstream"], "--version"], capture_output=True, check=True, env=env,
        ).stdout
        if version.splitlines()[0] != UPSTREAM_VERSION:
            parser.error(f"oracle must be {UPSTREAM_VERSION.decode()}; got {version.splitlines()[0]!r}")
        if options.rgrep is not None:
            rgrep_version = subprocess.check_output([*commands["rgrep"], "--version"], env=env, text=True)
            if "GNU grep" not in rgrep_version.splitlines()[0]:
                parser.error("--rgrep must identify itself as GNU grep")
        if options.bgrep is not None:
            bgrep_version = subprocess.check_output([*commands["bgrep"], "--version"], env=env, text=True)
            bgrep = {"version": bgrep_version, "sha256": hashlib.sha256(options.bgrep.read_bytes()).hexdigest()}
        if options.mode == "benchmark":
            report = benchmark(commands, fixtures, env, options.repeat, options.warmup,
                               tool_environment=overlay, fresh_output=options.fresh_output,
                               order_seed=options.order_seed)
        else:
            report = differential(commands, fixtures, env, tool_environment=overlay)
    metadata = {
        "kujo_commit": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=REPOSITORY, text=True).strip(),
        "kujo_worktree_clean": not subprocess.check_output(["git", "status", "--porcelain"], cwd=REPOSITORY),
        "upstream_version": version.decode(), "rgrep_version": rgrep_version, "bgrep": bgrep,
        "candidate_profile": options.candidate_profile, "tool_environment": overlay,
        "platform": platform.platform(), "machine": platform.machine(),
        "hardware": host_details(), "commands": commands,
        "python": platform.python_version(),
        "fixture_volume_free_bytes": shutil.disk_usage(tempfile.gettempdir()).free,
    }
    options.report.parent.mkdir(parents=True, exist_ok=True)
    options.report.write_text(json.dumps({"metadata": metadata, **report}, indent=2) + "\n")
    if options.mode == "differential":
        print(f"{report['passing']} passed, {report['failing']} failed. Report {options.report}")
        return int(report["failing"] > 0)
    skipped = sum("skipped" in result for result in report["scenarios"])
    print(f"{len(report['scenarios']) - skipped} timed, {skipped} skipped. Report {options.report}")
    return int(skipped > 0)


if __name__ == "__main__":
    sys.exit(main())
