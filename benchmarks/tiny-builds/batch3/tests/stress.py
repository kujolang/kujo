"""Deterministic supplemental local tests, independent of the timing fixtures."""
import itertools
import os
from pathlib import Path
import random
import subprocess
import tempfile

if not __debug__:
    raise RuntimeError("verification requires enabled assertions")

root = Path.cwd()
refs = Path(os.environ.get('GNU_BIN','/usr/bin')).absolute()
rng = random.Random(309)
counts = {}
def compare(name,args,data=b''):
    runs = [subprocess.run([folder/name,*args],input=data,capture_output=True,
            env={'LC_ALL':'C','PATH':'/usr/bin:/bin'},timeout=10) for folder in (root,refs)]
    assert len({(r.returncode,r.stdout,r.stderr) for r in runs})==1,(name,args,len(data),[(r.returncode,r.stdout[:60],r.stderr[:60]) for r in runs])
    counts[name] = counts.get(name,0)+1

with tempfile.TemporaryDirectory() as wd:
    os.chdir(wd)
    for n in (0,1,15,16,17,4096,4097,65535,65536,65537,131072,131073):
        data = rng.randbytes(n)
        Path('file').write_bytes(data)
        for args in (['-b1-5'],['-b-3,8-10'],['-d:', '-f2'],['-z','-f1,2','-d:','-s']):
            compare('cut',args,data)
        for args in (['a-z','A-Z'],['A-Z','a-z'],['a-z','n-za-m'],['-s','[:space:]'],['-d',r'\000']):
            compare('tr',args,data)
        for args in (['-c10'],['-n1'],['-n+3'],['-z','-n10'],['-c+4097']):
            compare('tail',args,data)
            compare('tail',args+['file'])
    for n in (1,4,50,1000):
        lines = [b'%d\n'%i for i in range(n)]
        Path('a').write_bytes(b''.join(lines))
        for start,amount in itertools.product((0,n//2,n),(0,1,3)):
            Path('b').write_bytes(b''.join(lines[:start]+[b'insert\n']+lines[start+amount:]))
            compare('diff',['a','b'])
    Path('tree').mkdir()
    for i in range(4):
        d = Path('tree',str(i))
        d.mkdir()
        for j in range(310):
            (d/str(j)).write_bytes(b'abc')
    for n in range(4):
        compare('find',['tree','-maxdepth',str(n),'-name','?2*'])
        compare('du',['--max-depth='+str(n),'-b','tree'])
    for n in (1,10,200,12000):
        data=b'quoted text\0'*n
        for args in (['-0','/bin/echo'],['-0','-n100','-P2','/bin/true']):
            compare('xargs',args,data)
for name,count in counts.items():
    print(name,count,'passed')
