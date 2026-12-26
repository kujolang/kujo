"""Linux differential tests. Pass the directory containing the Kujo ELFs."""
import hashlib
import os
from pathlib import Path
import random
import subprocess
import sys
import tempfile

os.environ["LC_ALL"] = "C"
BIN = Path(sys.argv[1]).resolve()
TOOLS = ("cat", "wc", "grep")


def command(tool, args, gnu):
    if gnu:
        if tool == "wc-l":
            return ["/usr/bin/wc", "-l", *args]
        if tool == "grep":
            args = ["-aF", "--", *args]
        return ["/usr/bin/" + tool, *args]
    return [str(BIN / tool), *args]


def run(cmd, data=b"", sink=subprocess.PIPE):
    p = subprocess.run(cmd, input=data, stdout=sink, stderr=subprocess.PIPE, timeout=10)
    return p.returncode, p.stdout, bool(p.stderr)


def check():
    checks = 0
    rng = random.Random(2301)
    samples = [b"", b"\n", b"abc", b"abc\n", b"a\r\n\n\n", b"\x00\xffhit\0\n",
               b"\t \v\f\r\n", b"hit hit\nno\nhit\nhit", "café 🐕\n".encode(),
               bytes(range(256)) * 3, b"z" * 131071, b"x" * 131071 + b"\n",
               b"hit\n" * 70000, b"\n" * 1000, b"a.b\nab\n.a\n"]
    samples.extend(rng.randbytes(n) for n in (15, 16, 17, 127, 8191, 65536, 350001))
    # Split a word at every position within a vector and a literal across both read sizes.
    for boundary in (65536, 131072):
        for i in range(17):
            samples.append(b"x\n" + b" " * (boundary - i - 2) + b"hitabcdefghijklmnop\nlast")
    for tool in (*TOOLS, "wc-l"):
        elf = (BIN / tool).read_bytes()
        assert elf[:7] == b"\x7fELF\x02\x01\x01" and elf[16:20] == b"\x02\0>\0"
        assert elf[56:58] == b"\x01\0" and elf[64:72] == b"\x01\0\0\0\x05\0\0\0"
        assert int.from_bytes(elf[96:104], "little") == len(elf)
        print(tool, len(elf), hashlib.sha256(elf).hexdigest(), flush=True)
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp) / "two words"
        def compare(tool, args, data=b""):
            nonlocal checks
            expected = run(command(tool, args, True), data)
            actual = run(command(tool, args, False), data)
            if actual != expected:
                def short(t):
                    return t[0], len(t[1]), t[1][:90], t[2]
                raise AssertionError((tool, args, len(data), short(expected), short(actual)))
            checks += 1

        for data in samples:
            path.write_bytes(data)
            for suffix, stdin in [([], data), ([str(path)], b"")]:
                compare("cat", suffix, stdin)
                compare("wc-l", suffix, stdin)
                for mode in [[], ["-l"], ["-w"], ["-c"]]:
                    compare("wc", mode + suffix, stdin)
                for needle in ["hit", "", "a.b", "not-in-fixture", "abc", "-"]:
                    compare("grep", [needle, *suffix], stdin)
        compare("wc-l", [str(path) + ".missing"])
        compare("wc-l", ["-"], b"a\n")
        for tool in TOOLS:
            args = ["hit"] if tool == "grep" else []
            compare(tool, args + ["-"], b"hit\n")
            compare(tool, args + [tmp])
            compare(tool, args + [str(path) + ".missing"])
            with open("/dev/full", "wb") as sink:
                result = run(command(tool, args, False), b"hit\n", sink)
                assert result == (2 if tool == "grep" else 1, None, True), result
        for args, data in [([], b""), (["x\ny"], b""), (["x"], b"x" * 262144)]:
            assert run(command("grep", args, False), data)[0] == 2
    print(f"{checks} GNU comparisons passed, plus 3 write failures and 3 grep limits")


if __name__ == "__main__":
    check()
