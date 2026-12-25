"""Recompute the README summary from raw records. Run in batch2."""
from pathlib import Path
from statistics import median
import json
import hashlib

def load(key):
    return json.loads(Path('results', key+'.json').read_text())
primary = [load(k)['tools'] for k in ('hosted','local')]
large = [load(k+'-resources') for k in ('hosted','local')]
parts = {t:int(n) for t,h,c,d,n in (l.split() for l in Path('results/elf.txt').read_text().splitlines()[1:])}
print()
print('Pair order is Kujo / reference. Times are median milliseconds. Large uses the supplementary inputs, including the same one-line launch for echo. A smaller value wins that workload.')
print()
print('| Tool | Bytes hosted | Short hosted | Short VM | Large hosted | Large VM |')
print('|---|---:|---:|---:|---:|---:|')
for t,info in primary[0].items():
    line=[t,' / '.join(map(str,info['sizes']))]
    assert parts[t] == info['sizes'][0]
    binary=Path('../../../target/batch2',t)
    if binary.exists():
        assert hashlib.sha256(binary.read_bytes()).hexdigest()==info['sha256'][0]
    for run in primary:
        r=run[t]
        assert not r['failures'] and len(r['identity'])==4
        assert r['sha256'][0]==info['sha256'][0]
        assert all(len(s)==30 for s in r['samples_ns'])
        assert list(map(median,r['samples_ns']))==r['medians_ns']
        line.append(' / '.join('%.3f'%(n/1e6) for n in r['medians_ns']))
    for extras in large:
        r=extras[t]
        assert r['output_sha256']==large[0][t]['output_sha256']
        assert all(len(s)==10 for s in r['samples'])
        line.append(' / '.join('%.3f'%(median(x[0] for x in s)/1e6) for s in r['samples']))
    print('| '+' | '.join(line)+' |')
