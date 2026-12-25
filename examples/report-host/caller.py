"""POSIX consumer test. The report and its input policy live in Kujo."""
import json
import os
import select
import subprocess
import sys
import tempfile
import time


def reject(reason):
    print(json.dumps({"host_error": reason}))
    sys.exit(6)


runner, entry, milliseconds, *cancel = sys.argv[1:]
raw = sys.stdin.buffer.read(65537)
if len(raw) > 65536:
    reject("input")
deadline = time.monotonic() + int(milliseconds) / 1000
with tempfile.TemporaryFile() as source:
    source.write(raw)
    source.seek(0)
    with subprocess.Popen(
        [runner, "run", "--untrusted", "--isolated-imports", entry],
        env={"KUJO_MODULE_PATH": os.path.abspath("modules")},
        stdin=source, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
    ) as child:
        output = bytearray()
        eof = False
        try:
            while not eof or child.poll() is None:
                if cancel and os.path.exists(cancel[0]):
                    reject("cancelled")
                if time.monotonic() >= deadline:
                    reject("timeout")
                if eof:
                    time.sleep(0.005)
                elif select.select([child.stdout], [], [], 0.01)[0]:
                    block = os.read(child.stdout.fileno(), 8193 - len(output))
                    eof = not block
                    output.extend(block)
                    if len(output) > 8192:
                        reject("oversize")
        finally:
            if child.poll() is None:
                child.kill()
            child.wait()

try:
    reply = json.loads(output.decode("utf-8"))
except ValueError:
    reject("protocol")
if not isinstance(reply, dict) or type(reply.get("v")) is not int or reply["v"] != 1:
    reject("protocol")

def position(n):
    return n is None or (type(n) is int and n > 0)


failure = reply.get("error")
success = (
    child.returncode == 0 and reply.get("ok") is True
    and isinstance(reply.get("results"), list) and "error" not in reply
)
rejected = (
    child.returncode == 4 and reply.get("ok") is False and "results" not in reply
    and isinstance(failure, dict) and isinstance(failure.get("code"), str)
    and failure["code"] and "call" in failure and "row" in failure
    and position(failure["call"]) and position(failure["row"])
)
if not (success or rejected):
    reject("protocol")
sys.stdout.buffer.write(output)
sys.exit(child.returncode)
