"""Linux test harness only. Every measured executable is compiled from Kujo."""
import hashlib
import json
import os
from pathlib import Path
import platform
import signal
from statistics import median
import subprocess as sp
import tempfile
import time

if not __debug__:
    raise RuntimeError("verification requires enabled assertions")

root = Path.cwd()
refs = Path(os.environ.get("GNU_BIN", "/usr/bin")).absolute()
env = {"LC_ALL":"C", "PATH":"/usr/bin:/bin"}
names = "cut tr tail diff find du xargs".split()
report = dict(kernel=platform.release(), cpu=next(x.split(':',1)[1].strip() for x in
    Path('/proc/cpuinfo').read_text().splitlines() if x.startswith('model name')),tools={})
def digest(data):
    return hashlib.sha256(data).hexdigest()

def paths(t):
    return (root/t, refs/t)

def invoke(program,args,data):
    run = sp.run([program,*args],input=data,capture_output=True,env=env,timeout=15)
    return run.returncode,run.stdout,run.stderr

def check(t,args,data=b'',*,source=None):
    if source is None:
        pair = [invoke(p,args,data) for p in paths(t)]
    else:
        pair = []
        for program in paths(t):
            with open(source, 'rb') as f:
                result = sp.run([program,*args],env=env,stdin=f,capture_output=True,timeout=15)
            pair.append((result.returncode,result.stdout,result.stderr))
    if pair[0] != pair[1]:
        print('mismatch',t,args,[(rc,out[:90],err[:90]) for rc,out,err in pair],flush=True)
        report['tools'][t]['failed'] += 1
    else:
        report['tools'][t]['passed'] += 1
    return pair[1]

def checks():
    for data in (b'',b'\n',b'no separator',b'a:b:c\n1::\n:xyz\nlonely\n',b'a:b\0c:d\0',
                 bytes(range(256))*2,b'abc:def:ghi\n'*12000,b'A'*150000+b':end\n'):
        for args in (['-c1-3'],['-b','2,5-7'],['--complement','-b2-3'],['-d:', '-f2'],
                     ['-d:', '-f1,3','-s'],['-f2-','-d:', '--output-delimiter=::'],['-z','-b3-']):
            check('cut',args,data)
        for args in ([],['-n0'],['-n','2'],['-n+2'],['-c','-3'],['-c+3'],['-z','-n1']):
            check('tail',args,data)
        for args in (['a-z','A-Z'],['[:upper:]','[:lower:]'],['-s','a-z'],['-d','[:digit:]'],
                     ['-cd','[:alnum:]'],['-ds',r'\000',':'],['-t','abc','Z'],['abc','XYZ']):
            check('tr',args,data)
    for args in (['-c5','small'],['-n1','small','other'],['-q','small','other'],['-v','small']):
        check('tail',args)
    for a,b in ((b'',b''),(b'',b'a\n'),(b'1\n2\n',b'2\n'),(b'abc',b'ABC'),
                (b'a\nb\nc\nd\n',b'a\nB\nc\nD\n'),(b'\0abc',b'\0abd'),(b'test\n',b'test')):
        Path('a').write_bytes(a)
        Path('b').write_bytes(b)
        for flags in ([],['-q'],['-s'],['-i'],['-a']):
            check('diff',[*flags,'a','b'])
    for args in ([],['-type','f'],['-type','d'],['-type','l'],['-iname','*.TXT'],
                 ['-mindepth','1','-maxdepth','2'],['-name','?1*','-print0']):
        check('find',['tree',*args])
    for args in ([],['-b'],['-a'],['-ab'],['-s'],['--inodes'],['-d1'],['-sk'],['-cl']):
        check('du',[*args,'tree'])
    for data in (b'',b"a b\nc\n",b"abc 'two words' \"\" back\\ slash\n",b"x\ny\n"*100):
        for flags in ([],['-r'],['-n2'],['-n','3'],['-P','2','-n1','/bin/true']):
            check('xargs',flags,data)
    for args,data in ((['-0','-n1'],b'a b\0x\0\0'),(['-d:'],b'x:y:z'),
                      (['-I{}','echo','item={}'],b'abc def\nx\n'),
                      (['/bin/false'],b'abc\n')):
        check('xargs',args,data)

def follow(program):
    import select
    Path('stream').write_bytes(b'old\nlast\n')
    with sp.Popen([program,'-n1','-f','stream'],stdout=sp.PIPE,stderr=sp.PIPE,env=env) as proc:
        try:
            for chunk in (b'last\n',b'added\n'):
                if chunk == b'added\n':
                    with open('stream','ab') as f:
                        f.write(chunk)
                assert select.select([proc.stdout],[],[],5)[0]
                assert os.read(proc.stdout.fileno(),100) == chunk
        finally:
            proc.terminate()
            proc.wait(timeout=5)

def bench(t,args,source,label):
    # Preflight with the very same stdin type as the timed run (file or /dev/null).
    failures = report['tools'][t]['failed']
    rc,out,err = check(t,args,source=source or '/dev/null')
    assert rc == 0 and not err and report['tools'][t]['failed'] == failures
    samples = [[],[]]
    for i in range(18):
        for j in (i%2,1-i%2):
            with open(source or '/dev/null','rb') as f:
                start = time.perf_counter_ns()
                result = sp.run([paths(t)[j],*args],env=env,stdin=f,stdout=sp.DEVNULL,
                       stderr=sp.PIPE,check=True)
                elapsed = time.perf_counter_ns()-start
            assert not result.stderr, (t,args,result.stderr[:160])
            if i>=3:
                samples[j].append(elapsed)
    report['tools'][t]['runs'].append(dict(label=label,argv=args,stdin=source,
        stdout_sha256=digest(out),samples_ns=samples,medians_ns=list(map(median,samples))))

with tempfile.TemporaryDirectory() as tmp:
    os.chdir(tmp)
    for t in names:
        bins = paths(t)
        elf = sp.check_output(['readelf','-hlWd',bins[0]]).decode()
        assert 'X86-64' in elf and 'LOAD' in elf and not any(x in elf for x in ('INTERP','DYNAMIC','NEEDED','RWE'))
        banners = {}
        for flag in ('--version','--help'):
            both = [invoke(p,[flag],b'') for p in bins]
            assert all(rc==0 and out and not err for rc,out,err in both)
            banners[flag] = [r[1].decode() for r in both]
        assert 'Kujo Tiny Builds' in banners['--version'][0] and 'GNU' in banners['--version'][1]
        report['tools'][t] = dict(passed=0,failed=0,banners=banners,runs=[],
             sizes=[p.stat().st_size for p in bins],sha256=[digest(p.read_bytes()) for p in bins])
    Path('small').write_bytes(b'one:two:three\n'*8)
    Path('other').write_bytes(b'first\nlast')
    Path('tree/sub').mkdir(parents=True)
    Path('tree/a.txt').write_bytes(b'A')
    Path('tree/sub/z1.txt').write_bytes(b'xyz')
    os.link('tree/a.txt','tree/hard')
    os.symlink('sub','tree/link')
    for locale in ('C','C.utf8'):
        env['LC_ALL']=locale
        checks()
    env['LC_ALL']='C'
    for binary in paths('tail'):
        follow(binary)
    Path('copy').write_bytes(Path('small').read_bytes())
    Path('large').write_bytes((b'alpha:beta:gamma:delta:01234567\n')*131072)
    Path('equal').write_bytes(Path('large').read_bytes())
    Path('items').write_bytes(b'alpha\0beta\0gamma\0'*1024)
    Path('wide').mkdir()
    for i in range(1024):
        Path('wide',str(i)+'.txt').touch()
    for t,short,long in [
        ('cut', (['-d:', '-f2','small'],None,'8 rows'), (['-d:', '-f2','large'],None,'131,072 rows')),
        ('tr', (['a-z','A-Z'],'small','112 bytes'), (['a-z','A-Z'],'large','4 MiB')),
        ('tail', (['-n3','small'],None,'Last 3 lines'), (['-n100','large'],None,'Last 100 / 4 MiB')),
        ('diff', (['small','copy'],None,'Equal / 112 B'), (['large','equal'],None,'Equal / 4 MiB')),
        ('find', (['tree','-type','f'],None,'Small tree'), (['wide','-type','f'],None,'1,024 files')),
        ('du', (['-s','tree'],None,'Small tree'), (['-s','wide'],None,'1,024 files')),
        ('xargs', (['/bin/echo'],'small','8 arguments'), (['-0','/bin/echo'],'items','3,072 arguments'))]:
        bench(t,*short)
        bench(t,*long)
        r = report['tools'][t]
        print(t,r['sizes'],r['passed'],r['failed'],[w['medians_ns'] for w in r['runs']],flush=True)
(root/'report.json').write_text(json.dumps(report,indent=2)+'\n')
assert not any(r['failed'] for r in report['tools'].values())
