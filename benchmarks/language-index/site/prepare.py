"""Generate a static snapshot with the pinned index's Python sampling and analysis code."""
import gzip
import json
from hashlib import sha256
from pathlib import Path
from statistics import median, geometric_mean
from evaluation.matched import analysis, run, startup

here = Path(__file__).resolve().parent
base = here.parent / 'evidence/linux'
archive = '20261223T211537049602Z.json.gz'
raw = Path('data/runs', archive).read_bytes()
digest = sha256(raw).hexdigest()
assert digest == 'e59026d29c9b34c97a3acb80cf68bfe52b1b76b2cfe5c2fa3358ce139ed5b9c8'
probe = json.loads(gzip.decompress(Path('data/startup', archive).read_bytes()))
assert probe['archive'] == digest
tasks = list(analysis.TASKS)
expected = {(s,t,b):sha256(out).hexdigest() for s,t,b,_,_,out in run.schedule() if b >= 0}
assert len(tasks) == 96 and len(expected) == 768
rounds = {}


def read(path):
    with gzip.open(path, 'rt') as source:
        yield from map(json.loads, source)


def rows(folder, i, mode):
    if folder == 'original':
        for row in json.loads(gzip.decompress(raw))['rows']:
            if row[3] == mode:
                yield row
        for s,b,n,ns,h in probe['rows']:
            if n == mode:
                yield [s,'startup',b,n,ns,h]
    elif folder.startswith('main-check'):
        for s,t,b,m,n,*rest in read(base/folder/f'pair-{i}.jsonl.gz'):
            if m == folder.split('/')[-1] and n == mode:
                yield [s,t,b,n,*rest]
    elif folder in ('native-final','edit-final'):
        for name in ('trial','extra'):
            for r in read(base/folder/f'{name}-{i}.jsonl.gz'):
                if r[3] == mode and (name == 'trial' or r[1] == 'startup'):
                    yield r
    else:
        for kind,n,*rest in read(base/folder/f'trial-{i}.jsonl.gz'):
            if n == mode:
                if kind == 'batch':
                    yield rest
                elif kind == 'startup':
                    yield [rest[0],'startup',rest[1],n,*rest[2:]]


def p95(xs):
    return sorted(xs)[(95*len(xs)-1)//100]


def reduce_trial(folder, i, mode):
    batch, starts, seen = [], {}, set()
    for row in rows(folder,i,mode):
        s,t,b,n,ns = row[:5]
        if b < 0:
            continue
        assert ns > 0 and (s,t,b) not in seen
        seen.add((s,t,b))
        if t == 'startup':
            assert row[-1] == sha256(startup.ANSWER).hexdigest()
            starts[s,b] = ns/1e6
        else:
            assert expected[s,t,b] == row[-1] and min(row[5:7]) > 0
            batch.append(row)
    assert len(batch) == 768 and len(starts) == 600
    sessions = analysis.session_costs(batch)
    key = batch[0][3]
    costs = {t:list(map(median,zip(sessions[1,t,key],sessions[2,t,key]))) for t in tasks}
    families = [list(map(geometric_mean,zip(*(costs[t] for t in members))))
                for members in analysis.FAMILIES.values()]
    totals = list(map(median,zip(*families))) + [p95([r[4]/1e6 for r in batch])]
    start = median(starts.values()) if folder.startswith('main-check') else median(
        median(v for (s,_),v in starts.items() if s == sid) for sid in (1,2))
    for t in tasks:
        costs[t].append(p95([r[4]/1e6 for r in batch if r[1] == t]))
    return [totals + [start,p95(starts.values())], *costs.values()]


def add(folder, left, right):
    arms = []
    for mode in (left,right):
        trials = [reduce_trial(folder,i,mode) for i in range(1 if folder=='original' else 3)]
        arms.append([[round(median(v),8) for v in zip(*group)] for group in zip(*trials)])
    print(folder, arms[0][0], arms[1][0])
    rounds[folder] = arms


add('original','C','Kujo')
for name in ['release','direct','artifact','light-final','vm-final']:
    add(name,'off','warm')
add('native-final','phase4','native')
add('edit-final','phase5','native')
add('main-check/final/native','before','after')
add('main-check/final/source','before','after')
data = dict(tasks=analysis.TASKS, rounds=rounds)
(here/'public/data.js').write_text('const snapshot = '+json.dumps(data,separators=(',',':'))+';\n')
