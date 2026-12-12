#!/usr/bin/env python3
"""Regenerate the Kujo search CLI inventory from the pinned ripgrep source."""

import argparse
import ast
import json
from pathlib import Path
import re
import subprocess
import sys


REPOSITORY = Path(__file__).resolve().parents[1]
DESTINATION = REPOSITORY / "docs/search/compatibility.json"
UPSTREAM_COMMIT = "669cb4c755db20b26c3af3d923c042ae224c7496"
UPSTREAM_VERSION = "16.0.0"
DEFINITIONS = "crates/core/flags/defs.rs"

DEFAULTS = {
    "after-context": 0,
    "before-context": 0,
    "binary": "Automatic detection. Explicit input can report a binary match.",
    "block-buffered": "Automatic from output destination.",
    "case-sensitive": "Case-sensitive matching.",
    "color": "auto",
    "colors": "Built-in styles by output field.",
    "column": "Enabled by --vimgrep.",
    "context": 0,
    "context-separator": "--",
    "dfa-size-limit": "Default regex engine cache limit.",
    "encoding": "auto",
    "engine": "default",
    "field-context-separator": "-",
    "field-match-separator": ":",
    "heading": "Enabled with terminal stdout unless --vimgrep.",
    "hostname-bin": "Platform fallback when hostname-based hyperlinks are requested.",
    "hyperlink-format": "None.",
    "line-buffered": "Automatic from output destination.",
    "line-number": "Normal terminal output except stdin. Also implied by columns or vimgrep.",
    "max-bytes": "Unlimited.",
    "max-columns": "Unlimited.",
    "max-count": "Unlimited.",
    "max-bytes": "Unlimited.",
    "max-depth": "Unlimited.",
    "max-filesize": "Unlimited.",
    "mmap": "Automatic heuristic.",
    "path-separator": "Platform path separator.",
    "pcre2": "Default regex engine.",
    "regex-size-limit": "Default compiled regex size limit.",
    "sort": "none",
    "sortr": "none",
    "threads": "RIPGREP_THREADS or available parallelism up to 12, subject to serial modes.",
    "with-filename": "Enabled for multiple paths, a directory root, or vimgrep.",
}

REPEATED = {
    "colors", "file", "glob", "glob-not", "iglob", "ignore-file", "in", "in0",
    "regexp", "type", "type-add", "type-clear", "type-not",
}

OVERRIDES = {
    "after-context": "Overrides --context for trailing lines regardless of argument order.",
    "before-context": "Overrides --context for leading lines regardless of argument order.",
    "binary": "Last binary mode wins across --binary, --text, and their negations.",
    "case-sensitive": "Last case mode wins across --case-sensitive, --ignore-case, and --smart-case.",
    "context": "Fallback for leading or trailing context when the corresponding one-sided flag was omitted.",
    "count": "Last search output mode wins. With -o, count matches instead of matching records.",
    "count-matches": "Last search output mode wins. With -v, count selected records.",
    "crlf": "Last positive record terminator mode wins across --crlf and --null-data.",
    "engine": "Last regex engine selection wins across --engine, --pcre2, and --auto-hybrid-regex.",
    "files": "Overrides search output modes at any position. Last non-search mode wins.",
    "files-with-matches": "Last search output mode wins.",
    "files-without-match": "Last search output mode wins.",
    "glob": "Later rules within the same glob family take precedence. --iglob rules are applied after --glob rules.",
    "glob-not": "Flips the negation of its argument before appending to the --glob family.",
    "iglob": "Applied after the --glob family. Later rules within the same family take precedence.",
    "ignore-case": "Last case mode wins across --case-sensitive, --ignore-case, and --smart-case.",
    "line-number": "Last of --line-number and --no-line-number wins.",
    "line-regexp": "Last boundary mode wins across --line-regexp and --word-regexp.",
    "no-ignore": "Sets every implicit ignore source. Later source-specific flags can re-enable individual sources.",
    "no-line-number": "Last of --no-line-number and --line-number wins.",
    "null-data": "Last positive record terminator mode wins across --null-data and --crlf.",
    "pcre2": "Last regex engine selection wins across --engine, --pcre2, and --auto-hybrid-regex.",
    "pretty": "Sets color always, headings and line numbers. Later individual settings take precedence.",
    "smart-case": "Last case mode wins across --case-sensitive, --ignore-case, and --smart-case.",
    "text": "Last binary mode wins across --binary, --text, and their negations.",
    "threads": "Zero restores environment or automatic selection. Explicit sorting forces serial execution.",
    "type-list": "Overrides search output modes at any position. Last non-search mode wins.",
    "unrestricted": "Up to three occurrences. The first disables implicit ignores, the second enables hidden files, and the third selects binary search.",
    "with-filename": "Last of --with-filename and --no-filename wins.",
    "no-filename": "Last of --no-filename and --with-filename wins.",
    "word-regexp": "Last boundary mode wins across --line-regexp and --word-regexp.",
}

# The mutually exclusive modes below resolve by precedence; they are not
# invalid combinations. An empty hard-conflict list means none is recorded.
EXCLUSIVE = [
    {"binary", "text"},
    {"case-sensitive", "ignore-case", "smart-case"},
    {"count", "count-matches", "files-with-matches", "files-without-match", "json"},
    {"crlf", "null-data"},
    {"engine", "pcre2", "auto-hybrid-regex"},
    {"line-number", "no-line-number"},
    {"line-regexp", "word-regexp"},
    {"sort", "sortr", "sort-files"},
    {"with-filename", "no-filename"},
]

PARTIAL = {
    "after-context": "Advanced context interactions lack full differential coverage.",
    "auto-hybrid-regex": "Fallback requires the optional search-pcre2 build feature.",
    "before-context": "Advanced context interactions lack full differential coverage.",
    "binary": "Binary diagnostics and behavior depend on match location and discovery mode; parity remains unverified.",
    "color": "ANSI styles are configurable. Automatic Windows console and TTY behavior need direct verification.",
    "debug": "Reports Kujo search and dependency diagnostics. Diagnostic text and source locations differ.",
    "trace": "Reports Kujo search and dependency diagnostics. Diagnostic text and source locations differ.",
    "generate": "Outputs a Kujo man page and option completion scripts. Generated text and upstream value completions differ.",
    "hyperlink-format": "OSC 8 output passes forced ANSI cases. Terminal support and platform path edge cases need verification.",
    "context": "Advanced context interactions lack full differential coverage.",
    "encoding": "Encoding and binary detection interactions remain unverified.",
    "engine": "PCRE2 requires the optional search-pcre2 build feature.",
    "fixed-strings": "Advanced multiline, smart-case and empty-pattern interactions require differential verification.",
    "follow": "Symlink and race behavior require platform verification.",
    "heading": "Terminal layout lacks TTY verification.",
    "help": "Describes available Kujo options. Upstream help text and short help presentation differ.",
    "ignore-file": "Ignore precedence and portability require expanded fixture coverage.",
    "json": "Timing is nondeterministic. Binary, byte offsets and event ordering require further verification.",
    "line-buffered": "Interactive flush and broken-pipe behavior require verification.",
    "mmap": "Only the --no-mmap negation is accepted. Eligible line-oriented binary JSON uses the upstream slice layout with buffered I/O. Forced memory maps are unavailable.",
    "multiline": "Some multiline combinations and large-input resource behavior require verification.",
    "multiline-dotall": "Default-engine and PCRE2 interactions require differential verification.",
    "no-ignore-global": "Git configuration and path resolution require platform verification.",
    "no-unicode": "Unicode and invalid-byte interactions require expanded differential verification.",
    "one-file-system": "Mount boundaries require native platform verification.",
    "pcre2": "PCRE2 requires the optional search-pcre2 build feature.",
    "pcre2-version": "Reports PCRE2 only when the optional search-pcre2 feature is enabled.",
    "pretty": "Interactive consumer and TTY behavior remain unverified.",
    "quiet": "Early-exit and mixed I/O errors require expanded differential coverage.",
    "regexp": "Default regex compilation diagnostics differ. Advanced regex syntax requires expanded verification.",
    "replace": "Raw bytes in replacement arguments are unavailable.",
    "smart-case": "Regex syntax and Unicode interactions require expanded differential verification.",
    "pre": "Uses direct program execution and an already-opened file. External command failure diagnostics and Windows executable resolution can differ.",
    "search-zip": "Requires optional codecs on PATH. Decoder selection and failures are not fully verified across platforms.",
    "sort": "Path and timestamp keys are available. Timestamp availability and ordering need native platform qualification.",
    "sortr": "Path and timestamp keys are available. Timestamp availability and ordering need native platform qualification.",
    "stats": "Elapsed time is nondeterministic. Counters and edge cases need differential coverage.",
    "threads": "Search workers use bounded batches with whole-file output. Traversal and interactive modes differ.",
    "version": "Identifies Kujo and reports the reference release. Consumer version-check compatibility is unverified.",
    "vimgrep": "Output interactions and actual editor consumers remain unverified.",
}

PLATFORM_NOTES = {
    "color": "TTY color and Windows console behavior lack verification.",
    "encoding": "Non-UTF-8 content and paths are distinct. Windows path representation requires verification.",
    "engine": "Optional PCRE2 package must be available for the target build.",
    "follow": "Symlink semantics depend on OS and filesystem.",
    "one-file-system": "Filesystem identity and mount behavior depend on OS and filesystem.",
    "path-separator": "Default differs across Unix and Windows.",
    "pcre2": "Optional PCRE2 package must be available for the target build.",
}


def rust_method(block, method):
    match = re.search(r"    fn " + method + r"\([^\n]*\n(.*?)^    }", block, re.MULTILINE | re.DOTALL)
    return match.group(1).strip() if match else ""


def strings(value):
    # The inventory methods use plain Rust strings with ASCII flag metadata.
    return [json.loads(token) for token in re.findall(r'"(?:[^"\\]|\\.)*"', value)]


def upstream_flags(source):
    order = re.search(r"const FLAGS: .*?= &\[(.*?)\];", source, re.DOTALL)
    if not order:
        raise ValueError("could not find the authoritative upstream flag registry")
    names = re.findall(r"^    &(\w+),", order.group(1), re.MULTILINE)
    definitions = dict(re.findall(r"impl Flag for (\w+) \{\n(.*?)^}", source, re.MULTILINE | re.DOTALL))
    if len(names) != len(set(names)) or set(names) != set(definitions):
        raise ValueError("upstream registry and flag definitions disagree")
    result = []
    for name in names:
        block = definitions[name]
        long, = strings(rust_method(block, "name_long"))
        short = re.search(r"Some\(b'(.)'\)", rust_method(block, "name_short"))
        negations = strings(rust_method(block, "name_negated"))
        aliases = strings(rust_method(block, "aliases"))
        is_switch = rust_method(block, "is_switch")
        if is_switch not in {"true", "false"}:
            raise ValueError(f"unrecognized flag arity for --{long}")
        value = {"kind": "switch"} if is_switch == "true" else {"kind": "argument"}
        if is_switch == "false":
            metavars = strings(rust_method(block, "doc_variable"))
            value["metavar"] = metavars[0] if metavars else None
            choices = rust_method(block, "doc_choices")
            if choices.startswith("&["):
                value["choices"] = strings(choices)
            elif choices:
                value["choices"] = "Computed by upstream."
        result.append({
            "long": "--" + long,
            "short": "-" + short.group(1) if short else None,
            "aliases": ["--" + alias for alias in aliases],
            "negations": ["--" + negation for negation in negations],
            "accepted_values": value,
        })
    return result


def parser_options():
    parser_source = (REPOSITORY / "src/search/args.rs").read_text()
    apply = parser_source.split("    fn apply(", 1)[1].split("    fn finish(", 1)[0]
    # Only record top-level semantic arms, excluding auxiliary nested choices.
    arms = re.findall(r'^ {12}((?:"[a-z0-9-]+"(?:\s*\|\s*)?)+)', apply, re.MULTILINE)
    return {name for arm in arms for name in strings(arm)}


def fixture_invocations():
    verification = REPOSITORY / "scripts/native_search_verify.py"
    source = ast.parse(verification.read_text())
    for node in ast.walk(source):
        if (
            isinstance(node, ast.Call)
            and isinstance(node.func, ast.Name)
            and node.func.id == "Case"
            and len(node.args) >= 2
            and isinstance(node.args[0], ast.Constant)
            and isinstance(node.args[0].value, str)
            and isinstance(node.args[1], ast.Tuple)
        ):
            yield node.args[0].value, tuple(
                entry.value if isinstance(entry, ast.Constant) and isinstance(entry.value, str)
                else "<dynamic>"
                for entry in node.args[1].elts
            )


def fixture_flags(arguments, by_spelling):
    args = iter(arguments)
    for arg in args:
        if arg == "--":
            break
        if arg.startswith("--"):
            spelling, equals, _ = arg.partition("=")
            flag = by_spelling.get(spelling)
            if not flag:
                continue
            yield flag["long"]
            if not equals and flag["accepted_values"]["kind"] == "argument" and spelling not in flag["negations"]:
                next(args, None)
        elif arg.startswith("-"):
            for index, short in enumerate(arg[1:], start=1):
                flag = by_spelling.get("-" + short)
                if not flag:
                    break
                yield flag["long"]
                if flag["accepted_values"]["kind"] == "argument":
                    if index == len(arg) - 1:
                        next(args, None)
                    break


def inventory(upstream):
    head = subprocess.check_output(["git", "-C", str(upstream), "rev-parse", "HEAD"], text=True).strip()
    if head != UPSTREAM_COMMIT:
        raise ValueError(f"upstream checkout must be {UPSTREAM_COMMIT}, found {head}")
    flags = upstream_flags((upstream / DEFINITIONS).read_text())
    by_spelling = {}
    for flag in flags:
        for spelling in [flag["long"], flag["short"], *flag["aliases"], *flag["negations"]]:
            if spelling is not None:
                by_spelling[spelling] = flag
    tests = {}
    for test, arguments in fixture_invocations():
        for name in set(fixture_flags(arguments, by_spelling)):
            tests.setdefault(name, []).append(test)

    parser = parser_options()
    for flag in flags:
        name = flag["long"][2:]
        spellings = [flag["long"], *flag["aliases"], *flag["negations"]]
        accepted = [spelling for spelling in spellings if spelling[2:] in parser]
        if flag["short"] and flag["long"] in accepted:
            accepted.append(flag["short"])
        flag["upstream_default"] = DEFAULTS.get(
            name,
            False if flag["accepted_values"]["kind"] == "switch" else None,
        )
        flag["mutually_exclusive_modes"] = [
            "--" + other for group in EXCLUSIVE if name in group for other in sorted(group - {name})
        ]
        flag["hard_conflicts"] = [
            {"when": "value is -", "with": "another consumer of the same stdin stream"},
        ] if name in {"file", "in", "in0"} else []
        flag["override_behavior"] = OVERRIDES.get(
            name,
            "Repeated occurrences accumulate in argument order." if name in REPEATED else "Last value or opposed switch wins.",
        )
        note = PARTIAL.get(name)
        if not accepted:
            status = "unsupported"
            note = "Rejected by the Kujo argument parser."
        elif note or len(accepted) < len(spellings) + bool(flag["short"]):
            status = "partial"
            note = note or "Some upstream spellings are currently unsupported."
        else:
            status = "implemented"
        flag["kujo"] = {
            "status": status,
            "accepted_spellings": accepted,
            "restricted_values": None,
            "platform_limitations": PLATFORM_NOTES.get(name),
            "known_deviations_or_open_checks": note,
            "differential_fixtures": sorted(tests.get(flag["long"], [])),
        }

    return {
        "schema_version": 1,
        "upstream": {
            "version": UPSTREAM_VERSION,
            "commit": UPSTREAM_COMMIT,
            "repository": "https://github.com/BurntSushi/ripgrep",
            "definitions": DEFINITIONS,
            "oracle_build": "cargo build --locked --release --features pcre2",
            "licenses": ["MIT", "Unlicense"],
        },
        "status_contract": {
            "implemented": "Every spelling reaches the parser and no known flag-specific gap is recorded. This status does not establish oracle parity.",
            "partial": "Some spellings, values, behavior, platforms, or required verification remain outstanding.",
            "unsupported": "No spelling is accepted.",
            "differential_fixtures": "Fixture coverage by argument spelling. Results are recorded by native_search_verify.py, not inferred from presence.",
        },
        "counts": {
            "logical_options": len(flags),
            "distinct_spellings": len(by_spelling),
            "implemented": sum(flag["kujo"]["status"] == "implemented" for flag in flags),
            "partial": sum(flag["kujo"]["status"] == "partial" for flag in flags),
            "unsupported": sum(flag["kujo"]["status"] == "unsupported" for flag in flags),
            "with_differential_fixture": sum(bool(flag["kujo"]["differential_fixtures"]) for flag in flags),
        },
        "options": flags,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("upstream", type=Path, help="local checkout of ripgrep 16.0.0")
    parser.add_argument("--check", action="store_true", help="fail if the committed manifest needs regeneration")
    options = parser.parse_args()
    try:
        content = json.dumps(inventory(options.upstream), indent=2) + "\n"
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        parser.error(str(error))

    if options.check:
        if not DESTINATION.is_file() or DESTINATION.read_text() != content:
            print(f"stale compatibility manifest: {DESTINATION}", file=sys.stderr)
            return 1
    else:
        DESTINATION.parent.mkdir(parents=True, exist_ok=True)
        DESTINATION.write_text(content)
    return 0


if __name__ == "__main__":
    sys.exit(main())
