"""Compare the previous and current ELF files on one guest with GNU 9.4."""
import hashlib
import itertools
import json
import os
from pathlib import Path
import statistics
import subprocess as sp
import tempfile
import time

root = Path.cwd()
baseline = json.loads((root/'baseline'/'local.json').read_text())
current = json.loads((root/'run.json').read_text())
sizes = json.loads((root/'resources.json').read_text())
report = dict(cpu=current['cpu'], kernel=current['kernel'],
              columns=['previous', 'current', 'GNU control'], tools={})
env = {'LC_ALL':'C','PATH':'/usr/bin:/bin'}
orders = list(itertools.permutations(range(3)))

def digest(data):
    return hashlib.sha256(data).hexdigest()

def read_pipe(command):
    with sp.Popen(command, env=env, stdin=sp.DEVNULL, stdout=sp.PIPE) as proc:
        data = proc.stdout.read(16 << 20)
        proc.stdout.close()
        assert len(data) == 16 << 20 and proc.wait(timeout=5) == -13
        return data

with tempfile.TemporaryDirectory() as wd:
    os.chdir(wd)
    name, data = 'yes', b''
    fixture = sizes[name]
    assert digest(data) == fixture['input_sha256']
    binaries = [root/'baseline'/name, root/name, Path(current['tools'][name]['reference'])]
    hashes = [digest(p.read_bytes()) for p in binaries]
    assert hashes == [baseline['tools'][name]['sha256'][0], *current['tools'][name]['sha256']]
    commands = [[p,*fixture['argv']] for p in binaries]
    for command in commands:
        out = read_pipe(command)
        assert digest(out) == fixture['output_sha256']
    samples = [[],[],[]]
    for pair in range(24):
        for k in orders[pair % len(orders)]:
            start = time.perf_counter_ns()
            read_pipe(commands[k])
            elapsed = time.perf_counter_ns()-start
            if pair >= 6:
                samples[k].append(elapsed)
    medians = list(map(statistics.median,samples))
    report['tools'][name] = dict(sha256=hashes, input_sha256=digest(data),
                                 output_sha256=digest(out), samples_ns=samples,
                                 medians_ns=medians, speedup=medians[0]/medians[1])
print(json.dumps(report,indent=2))
