"""Compare identical argv, stdout, stderr and status. GNU identity text is recorded separately from Kujo branding checks."""
import json
import os
import hashlib
import resource
from pathlib import Path
import subprocess
import sys
import tempfile

BIN = Path(sys.argv[1]).resolve()
TOOLS = sys.argv[2:] or ["cat", "wc", "grep"]


HELP = {
    "cat": b"Usage: cat [-AbeEnstTuv] [FILE]...\nConcatenate files to standard output. Use - for standard input.\n",
    "wc": b"Usage: wc [-clmwL] [FILE]...\nCount lines, words, characters, bytes and maximum display width.\n",
    "grep": b"Usage: grep [-EFGPivnwcxbHhlLaoqszr] PATTERNS [FILE]...\nSelect matching records. The native regex engine implements a subset of GNU syntax.\n",
}


def cases(tool):
    data = b"one\n\n\ntwo\r\n\tthree\r\x00\x7f\x80\xff\nnext"
    text = "café\t世界\nnaïve\u00a0test\n🐕\n".encode()
    log = b"alpha\nBeta\naab\nfoo\nbeta\naaa\nabc\nfoo bar\n1234\n"
    prefix = ["alpha"] if tool == "grep" else []
    for args in [[], ["-"], ["a"], ["a", "b"], ["-", "a", "-", "b"], ["--", "-a"],
                 ["missing"], ["dir"], ["a", "missing", "b"], ["a/file"]]:
        yield prefix + args, log
    for arg in ["--help", "--version", "-Q", "--bad"]:
        yield [arg], b""
    if tool == "cat":
        for flag in ["-A", "-b", "-e", "-E", "-n", "-s", "-t", "-T", "-u", "-v",
                     "--show-all", "--number-nonblank", "--show-ends", "--number",
                     "--squeeze-blank", "--show-tabs", "--show-nonprinting",
                     "-bsn", "-nsvET", "-ns", "-bA", "--num", "--show-a"]:
            yield [flag], data
            yield [flag, "a", "b"], data
        yield ["a", "-n", "b"], data
        yield ["-A"], bytes(range(256)) * 300
        yield ["-nEs"], b"x" * 65535 + b"\r\n\n\nend"
    if tool == "wc":
        for flag in ["", "-c", "-m", "-w", "-l", "-L", "-clmwL", "-lc", "-wl", "--chars",
                     "--bytes", "--lines", "--words", "--max-line-length", "--total=only",
                     "--total=never", "--total=always", "--total=auto", "--total=bad"]:
            args = [flag] if flag else []
            yield args, text
            yield args + ["a", "b"], data
        yield ["--files0-from=names"], b""
        yield ["--files0-from=-"], b"a\0b\0"
        yield ["-mLw"], b"x" * 65535 + text
        yield ["-cm"], data
        yield ["a", "-c", "b"], data
    if tool == "grep":
        for args in [[], ["alpha"], ["missing"], [""], ["-F", "a."], ["-aF", "--", "alpha"],
                     ["^a.*a$"], ["a.b"], ["a*b"], ["[a-z]"], ["[^a]"], ["a\\+"],
                     ["-E", "^(alpha|Beta)$"], ["-E", "a+b?"], ["-E", "[0-9]{2,4}"],
                     ["-P", r"\d+"], ["-G", "a.*"], ["-i", "beta"], ["-v", "alpha"],
                     ["-n", "alpha"], ["-w", "a"], ["-x", "foo"], ["-c", "foo"],
                     ["-q", "foo"], ["-o", "a"], ["-B1", "foo"], ["-A1", "foo"],
                     ["-C1", "foo"], ["-m", "1", "foo"], ["-e", "foo", "-e", "Beta"],
                     ["-f", "patterns"], ["-H", "alpha"], ["-h", "alpha", "a", "b"],
                     ["-l", "alpha", "a", "b"], ["-L", "alpha", "a", "b"],
                     ["-r", "alpha", "dir"], ["-s", "x", "missing"], ["["], ["a\nb"],
                     ["--color=never", "alpha"], ["--fixed-strings", "alpha"], ["-b", "foo"]]:
            yield args, log
        yield ["-z", "alpha"], b"alpha\0beta\0"
        yield ["alpha"], b"alpha\0beta\n"
        yield ["-F", "alpha"], b"x" * 300000 + b"alpha"
        yield ["-i", "CAFÉ"], text

    # Include cases outside the known implementation subset. Do not normalize errors.
    yield prefix + ["missing path"], log
    yield prefix + [""], log
    yield prefix + ["not-a-file", "a", "not-a-file"], log
    if tool == "cat":
        for flag in ["-ve", "-Es", "-sb", "-Abnsv", "-Tn", "-bn", "-nb", "-vE", "-vT"]:
            yield [flag, "a", "-", "b"], b"\r\n\x00\n\t\n\n\n\n"
        yield ["-E"], b"\r" * 8192 + b"\n"
        yield ["--show"], log
        yield ["--number=1"], log
        yield ["-"], bytes(range(256)) * 2049
    if tool == "wc":
        for args in [["-l", "a", "b"], ["-mwL"], ["--total=only", "a", "b"], ["--total=only", "missing"],
                     ["--files0-from=missing"], ["--files0-from", "names"], ["-wc", "--total=never", "a", "b"],
                     ["--bytes", "a", "missing"], ["-L", "a", "b"], ["--total=always", "-c"]]:
            yield args, b"one\ttwo\b\r123\v\n"
        for s in ["A\u0301\t안녕하세요\r\n", "👨‍👩‍👧‍👦\n", "¡Hola!\u3000x\n", "a\u202fb\u2007c\n", "🐕字\n", "a\t\tb\n"]:
            yield ["-clmwL"], s.encode()
        yield ["--files0-from=-"], b""
        yield ["-cmwL"], b"a\xc3\x80 b\xff\n"
    if tool == "grep":
        for args in [["-iE", "alpha|BETA"], ["-E", "a(b|c)c"], ["--count", "a"], ["-nC1", "foo"],
                     ["-iv", "beta"], ["-E", "(ab)+"], ["-E", "[[:digit:]]+"], ["--max-count=1", "a"],
                     ["--regexp=foo"], ["-P", "(?<=foo) bar"], ["-P", r"^(\w+)\1$"], ["-E", "a{2,}"],
                     ["-o", "a.*a"], ["-Fi", "ALPHA"], ["-q", "alpha", "missing", "a"], ["-c", "foo", "a", "b"],
                     ["-v", "^$"], ["-w", "foo"], ["-m0", "foo"], ["-f", "missing"], ["-Fx", "foo"],
                     ["--exclude=log", "-r", "alpha", "dir"], ["--color=always", "foo"], ["-e", "abc", "-e", "^Beta"],
                     ["-o", "a*"], ["-e", "a", "-n", "a", "b"], ["-F", "foo", "--", "-a"],
                     ["-n", "-e", "alpha", "-e", "last", "a", "b"], ["-x", ".*"], ["-s", "abc", "dir"]]:
            yield args, log
        yield ["-E", "^(ab)+$"], b"ab\nabab\nx\n"
        yield ["-P", r"^(\w+)\1$"], b"abcabc\nx\n"
        yield ["-o", "."], "é字\n".encode()
        yield ["-i", "Δ"], "δ\n".encode()

    if tool == "cat":
        yield ["quote'file"], b""
        yield ["--s"], log
        yield ["--show-nonprinting", "-"], data
        yield ["--number-nonblank", "-"], data
        yield ["-n", "-b", "--", "-", "-a"], data
        yield ["-vTE"], bytes(range(256)) * 513
    if tool == "wc":
        for names in [b"-\0", b"a\0\0b\0", b"\0a\0", b"a\0b", b"a\0a\0"]:
            yield ["--files0-from=-"], names
        yield ["--files0-from=names", "a"], data
        yield ["-Lcmw"], "foo\t𠀀\n".encode()
        yield ["-mLw"], "a\u200db\ufe0f\n".encode()
        yield ["-Lm"], "a\u2060b\n".encode()
        yield ["--total", "only", "a", "b"], data
    if tool == "grep":
        for n in (8191, 8192, 8193, 16383, 16384, 16385, 131071):
            yield ["-nb", "alpha"], b"x\n" + b"y" * n + b"alpha\nalpha\n" + b"z" * n + b"alpha"
        yield ["-P", r"foo(?= bar)"], log
        yield ["-P", r"(?i)beta"], log
        yield ["-oP", r"foo\K bar"], log
        yield ["-E", r"^(ab){2,3}$"], b"ab\nabab\nababab\n"
        yield ["-E", r"^(a|b)+$"], b"a\nab\nb\nbbaa\n"
        yield ["-i", "И"], "и\n".encode()
        yield ["-F", "-e", "alpha", "-e", "beta"], log
        yield ["-Zl", "alpha", "a", "b"], log
        yield ["-E", "[[:punct:]]+"], b"letters\n.!?\n"
        yield ["--include=*.txt", "-r", "alpha", "dir"], log
        yield ["--line-buffered", "foo"], log
        yield ["-oE", "(a|aa)"], b"aa\n"
        yield ["-I", "hit"], b"hit\0a\n"
        yield ["-P", r"\p{L}+"], "café\n".encode()
        yield ["-P", r"\p{Greek}+"], "δ\n".encode()
        yield ["-P", r"(?<key>[a-z]+)=\k<key>"], b"foo=foo\n"


def limit_output():
    resource.setrlimit(resource.RLIMIT_FSIZE, (65536, 65536))


def invoke(exe, tool, args, data, locale, sink):
    cmd = [tool, *args]
    options = dict(executable=exe, input=data, stderr=subprocess.PIPE,
                   timeout=10, env={"LC_ALL": locale, "PATH": "/usr/bin"})
    if sink == "open-stdin":
        with subprocess.Popen(cmd, executable=exe, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                              stderr=subprocess.PIPE, env=options["env"]) as proc:
            proc.stdin.write(data)
            proc.stdin.flush()
            try:
                proc.wait(timeout=3)
            except subprocess.TimeoutExpired:
                proc.kill()
                proc.wait()
                return -1, b"", b"timeout"
            return proc.returncode, proc.stdout.read(), proc.stderr.read()
    if sink == "pipe":
        p = subprocess.run(cmd, stdout=subprocess.PIPE, **options)
        return p.returncode, p.stdout, p.stderr
    if sink == "same-file":
        Path("self").write_bytes(data)
        with open("self", "ab") as f:
            p = subprocess.run(cmd, stdout=f, preexec_fn=limit_output, **options)
        return p.returncode, Path("self").read_bytes(), p.stderr
    with open("/dev/full", "wb") as f:
        p = subprocess.run(cmd, stdout=f, **options)
    return p.returncode, b"", p.stderr


def all_cases(tool):
    for args, data in cases(tool):
        yield args, data, "pipe"
    args = ["alpha"] if tool == "grep" else []
    yield args, b"alpha\n", "full"
    if tool == "grep":
        yield ["-q", "alpha"], b"alpha\n", "open-stdin"
    if tool != "wc":
        yield args + ["self"], b"alpha\n", "same-file"
    for path in ("bulk", "uneven"):
        yield args + [path], b"", "pipe"
        if tool == "wc":
            for flags in ("-l", "-w", "-cm", "-lc"):
                yield [flags, path], b"", "pipe"
        if tool == "grep":
            for pattern in ("eta", "alpha", "absent", "z"):
                yield ["-aF", pattern, path], b"", "pipe"
    if tool == "grep":
        for pattern in ("alpha", "^alpha", "absent", "x", "alphabet"):
            yield ["-E", pattern, "sparse"], b"", "pipe"
        yield ["-F", "alpha", "bulk"], b"", "pipe"
        yield ["--line-buffered", "-F", "alpha", "sparse"], b"", "pipe"
        yield ["-F", "alpha", "binary"], b"", "pipe"
        for pat, text in [(r"\p{L}+", "123 abc"), (r"\p{Greek}+", "Ω alpha"),
                          (r"\p{Lu}+", "x ABC"), (r"\p{Nd}+", "abc42"),
                          (r"\P{L}+", "123abcd"), (r"\p{Cyrillic}+", "Latin"),
                          (r"(?<tag>[a-z]+):\k<tag>", "qq:qq"),
                          (r"(?<name>[a-z]+)=\k<name>", "cat=dog"),
                          (r"(?<x>[a-z]+)-(?<y>[a-z]+)-\k<y>", "abc-def-def")]:
            yield ["-P", pat], (text + "\n").encode(), "pipe"


def main():
    failed = 0
    with tempfile.TemporaryDirectory() as tmp:
        os.chdir(tmp)
        Path("a").write_bytes(b"alpha\n\nlast")
        Path("b").write_bytes(b"part\n\n\nalpha\n")
        Path("-a").write_bytes(b"alpha\n")
        Path("names").write_bytes(b"a\0b\0")
        Path("patterns").write_bytes(b"Beta\nfoo\n")
        Path("bulk").write_bytes((b"alpha " + b"z" * 57 + b"\n") * 4096)
        Path("uneven").write_bytes(b"alpha\n" + bytes(range(256)) * 731 + b"eta")
        Path("sparse").write_bytes((b"x" * 62 + b"\nalpha alpha\n") * 1800 + b"alpha" + b"x" * 19000)
        Path("binary").write_bytes(b"x" * 65535 + b"\0alpha\n" + b"x" * 65536)
        Path("dir").mkdir()
        Path("dir/log").write_bytes(b"alpha\n")
        for tool in TOOLS:
            for locale in ("C", "C.utf8"):
                failures = []
                identity = []
                for total, (args, data, sink) in enumerate(all_cases(tool), 1):
                    expected = invoke("/usr/bin/" + tool, tool, args, data, locale, sink)
                    actual = invoke(BIN / tool, tool, args, data, locale, sink)
                    if args in (["--version"], ["--help"]):
                        label = tool.encode()
                        ok = actual[0] == 0 and not actual[2]
                        if args == ["--version"]:
                            ok = ok and actual[1] == label + b" (Kujo Tiny Builds) experimental\n"
                        else:
                            ok = ok and actual[1] == HELP[tool]
                        identity.append(dict(case=total, arg=args[0], passed=ok, gnu=expected[1].decode(),
                                             kujo=actual[1].decode(), same=expected == actual))
                        failed += int(not ok)
                        continue
                    if actual != expected:
                        fields = [key for key, x, y in zip(["status", "stdout", "stderr"], expected, actual) if x != y]
                        failures.append([total, args, fields, sink])
                        if os.getenv("DETAIL"):
                            print(tool, locale, args, str(expected)[:130], str(actual)[:130], file=sys.stderr)
                if len(identity) != 2:
                    raise RuntimeError("Missing banner comparison")
                total -= len(identity)
                artifact = (BIN / tool).read_bytes()
                print(json.dumps(dict(tool=tool, locale=locale, cases=total, passed=total-len(failures),
                                      sha256=hashlib.sha256(artifact).hexdigest(), bytes=len(artifact),
                                      failures=failures, identity=identity)), flush=True)
                failed += len(failures)
    return int(failed > 0)


if __name__ == "__main__":
    sys.exit(main())
