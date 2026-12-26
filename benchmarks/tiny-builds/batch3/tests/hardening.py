"""Linux regression checks. Run from the ELF directory with a verified diffutils tree."""
from pathlib import Path
import os
import resource
import subprocess as sp
import tempfile

if not __debug__:
    raise RuntimeError("verification requires enabled assertions")

root = Path.cwd()
gnu = Path(os.environ.get("GNU_BIN", "/usr/bin")).absolute()
env = dict(LC_ALL="C", PATH="/usr/bin:/bin")
limit = 64 * 1024 * 1024

def cap():
    resource.setrlimit(resource.RLIMIT_AS, (limit, limit))

def run(cmd, *args, data=b""):
    p = sp.run([cmd, *args], input=data, capture_output=True, env=env,
               preexec_fn=cap, timeout=45)
    return p.returncode, p.stdout, p.stderr

def match(tool, *args, data=b""):
    expected = run(gnu/tool, *args, data=data)
    actual = run(root/tool, *args, data=data)
    assert expected[0] == 0 and actual == expected, (tool, args[:3], actual[0], actual[2][:160])

with tempfile.TemporaryDirectory() as d:
    os.chdir(d)
    for name in ("one", "two", "three"):
        Path(name).mkdir()
        Path(name, "child").write_bytes(b"example")
    paths = ["one", "two/child", "three"] * 32
    packed = b"".join(os.fsencode(p) + b"\0" for p in paths)
    match("du", "-abl", *paths)
    match("du", "-abl", "--files0-from=-", data=packed)
    match("find", *paths, "-type", "f")
    match("find", "-files0-from", "-", "-name", "child", "-print0", data=packed)
    print("walker workspace: 4 GNU comparisons under 64 MiB", flush=True)

    match("xargs", "-r", "./absent", data=b"")
    match("xargs", "-r", "./absent", data=b"  \n\t")
    match("xargs", "-I{}", "./absent", data=b"")
    assert run(root/"xargs","-r","./absent",data=b"go\n")[0] == 127
    print("xargs: defer command lookup until dispatch", flush=True)

    # Invalid input must not silently select all roots or run an action.
    for expr in (["-false","-a","-bogus","x"],["-exec","touch","ran",";","-bogus","x"]):
        rc,out,err = run(root/"find","one",*expr)
        assert rc == 1 and not out and err and not Path("ran").exists()
    match("find","-files0-from","-","-type","d",data=packed)
    print("find: validate predicates before traversal and preserve file-list filters", flush=True)

    # Exercise the packed decision boundaries with either input as the shorter one.
    for n in (1, 7, 8, 9, 15, 16, 17):
        for m in (7, 8, 9, 16):
            Path("a").write_bytes(b"old\n"*n)
            Path("b").write_bytes(b"new\n"*m)
            expected = run(gnu/"diff","a","b")
            assert expected[0] == 1 and run(root/"diff","a","b") == expected
    print("diff: 28 GNU comparisons at bit boundaries", flush=True)

    # Checking a pipeline's last stage alone missed a failed diff in large-subopt.
    fixtures = root/"diffutils-3.10"/"tests"
    left, right = [(fixtures/("large-subopt.in" + i)).read_bytes() for i in ("1","2")]
    for a,b in ((left,right),(right,left)):
        Path("a").write_bytes(a)
        Path("b").write_bytes(b)
        rc,patch,err = run(root/"diff","-u","a","b")
        assert rc == 1 and patch and not err, (rc,err[:160])
        applied = run("patch","--batch","--fuzz=0","--silent","a",data=patch)
        assert applied == (0,b"",b"") and Path("a").read_bytes() == b, applied
    print("diff: forward and reverse patches reproduced the targets under 64 MiB", flush=True)
