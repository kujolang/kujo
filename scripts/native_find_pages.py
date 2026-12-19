"""Linux post-timing diagnostic. Trace our own child at exit before it unmaps.

Report file offsets, never process addresses. A present PTE includes fault-around
neighbors. Cached offsets from mincore also include speculative read-ahead.
Neither is a count of executed instructions or of major faults.
"""
import ctypes as c
import json
import mmap
import os
from pathlib import Path
import sys

LIBC = c.CDLL(None, use_errno=True)
PAGE = mmap.PAGESIZE
TRACEME, CONT, SETOPTIONS = 0, 7, 0x4200
TRACEEXIT, EXITKILL, EVENT_EXIT = 0x40, 0x100000, 6


def trace(request, pid, data=0):
    if LIBC.ptrace(request, pid, 0, data) == -1:
        raise OSError(c.get_errno(), "ptrace")


def snapshot(pid):
    proc = Path(f"/proc/{pid}")
    files = {}
    with (proc / "pagemap").open("rb") as pages:
        for line in (proc / "maps").read_text().splitlines():
            fields = line.split(maxsplit=5)
            if len(fields) != 6 or not fields[5].startswith("/"):
                continue
            span, _, offset, _, _, path = fields
            start, end = (int(n, 16) // PAGE for n in span.split("-"))
            pages.seek(start * 8)
            flags = memoryview(pages.read((end - start) * 8)).cast("Q")
            assert len(flags) == end - start
            result = files.setdefault(path, set())
            result.update(int(offset, 16) + i * PAGE for i, flag in enumerate(flags)
                          if flag >> 63)
    return {name: sorted(items) for name, items in files.items()}


def cached(path):
    with open(path, "rb") as f, mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_COPY) as area:
        vector = (c.c_ubyte * ((len(area) + PAGE - 1) // PAGE))()
        if LIBC.mincore(c.byref(c.c_char.from_buffer(area)), c.c_size_t(len(area)), vector):
            raise OSError(c.get_errno(), "mincore")
        return [i * PAGE for i, flag in enumerate(vector) if flag & 1]


def measure(argv):
    exe = str(Path(argv[0]).resolve())
    pid = os.fork()
    if not pid:
        try:
            os.dup2(os.open(os.devnull, os.O_WRONLY), 1)
            trace(TRACEME, 0)
            os.execv(exe, argv)
        finally:
            os._exit(127)
    try:
        _, status = os.waitpid(pid, 0)
        if not os.WIFSTOPPED(status):
            raise RuntimeError(f"exec failed: {status}")
        trace(SETOPTIONS, pid, TRACEEXIT | EXITKILL)
        trace(CONT, pid)
        while True:
            _, status = os.waitpid(pid, 0)
            if not os.WIFSTOPPED(status):
                raise RuntimeError(f"missing exit stop: {status}")
            if status >> 16 == EVENT_EXIT:
                break
            trace(CONT, pid, os.WSTOPSIG(status))
        present = snapshot(pid)
        if not present.get(exe):
            raise RuntimeError("missing executable pages")
        trace(CONT, pid)
        _, status = os.waitpid(pid, 0)
        if status:
            raise RuntimeError(f"search failed: {status}")
        return dict(page_size=PAGE, executable=exe, present=present, cached=cached(exe))
    finally:
        try:
            if os.waitpid(pid, os.WNOHANG)[0] == 0:
                os.kill(pid, 9)
                os.waitpid(pid, 0)
        except ChildProcessError:
            pass


if __name__ == "__main__":
    print(json.dumps(measure(sys.argv[1:])))
