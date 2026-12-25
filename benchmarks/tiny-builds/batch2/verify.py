"""Linux differential and timing harness. Run from a private directory of ELFs."""
import base64
import hashlib
import json
import os
from pathlib import Path
import platform
import signal
import statistics
import subprocess as sp
import tempfile
import time

tools = 'echo yes head uniq base64 hexdump sort'.split()
root = Path.cwd()
env = {'PATH': '/usr/bin:/bin', 'LC_ALL': 'C'}
refs = {}
report = {'cpu': next(x.split(':', 1)[1].strip() for x in Path('/proc/cpuinfo').read_text().splitlines() if x.startswith('model name')),
          'kernel': platform.release(), 'tools': {}}
for t in tools:
    ref = Path('/usr/bin/gnu'+t)
    if not ref.exists():
        ref = Path('/usr/bin')/t
    if os.environ.get('GNU_BIN') and t != 'hexdump':
        ref = Path(os.environ['GNU_BIN']).resolve() / t
    refs[t] = ref
    version = sp.check_output([ref, '--version'], env=env).decode().splitlines()[0]
    assert ('util-linux' if t == 'hexdump' else 'GNU coreutils') in version, version
    elf = sp.check_output(['readelf','-hlWd',root/t],env=env).decode()
    assert 'X86-64' in elf and 'LOAD' in elf
    assert not any(s in elf for s in ('INTERP','DYNAMIC','NEEDED','RWE'))
    report['tools'][t] = dict(version=version, reference=str(ref), passed=0, failures=[], identity=[],
        sizes=[p.stat().st_size for p in (root/t,ref)],
        sha256=[hashlib.sha256(p.read_bytes()).hexdigest() for p in (root/t,ref)])

def timeout(signum, frame):
    raise TimeoutError("comparison timed out")

signal.signal(signal.SIGALRM, timeout)

def run(t, path, args, data=b'', bounded=0, devnull=False):
    if bounded:
        with sp.Popen([t,*args],executable=path,env=env,stdin=sp.DEVNULL,stdout=sp.PIPE,stderr=sp.PIPE) as proc:
            signal.alarm(8)
            try:
                buf = proc.stdout.read(bounded)
                proc.stdout.close()
                code = proc.wait()
                return code, buf, proc.stderr.read()
            finally:
                signal.alarm(0)
    # Popen.wait(timeout) can poll in millisecond steps. Block normally
    # during timing and let an independent alarm bound a stuck child.
    signal.alarm(10)
    try:
        r = sp.run([t,*args],executable=path,env=env,input=data,
                   stdout=sp.DEVNULL if devnull else sp.PIPE,stderr=sp.PIPE)
    finally:
        signal.alarm(0)
    return r.returncode,r.stdout,r.stderr

def case(t,args,data=b'',bounded=0):
    r=report['tools'][t]
    a,b=(run(t,path,args,data,bounded) for path in (root/t,refs[t]))
    if a==b:
        r['passed']+=1
        return
    def result(v):
        return [v[0],len(v[1]),repr(v[1][:90]),repr(v[2][:200])]
    r['failures'].append([env['LC_ALL'],args,len(data),result(a),result(b)])

def verify():
    Path('a').write_bytes(b'one\ntwo\nthree\n')
    Path('b').write_bytes(b'four\nfive')
    for t in tools:
        r=report['tools'][t]
        for flag in ('--help','--version'):
            a,b=(run(t,path,[flag]) for path in (root/t,refs[t]))
            assert a[0]==0 and not a[2] and (b'Usage:' if flag=='--help' else b'Kujo Tiny Builds') in a[1]
            r['identity'].append([env['LC_ALL'],flag,a[1].decode(),b[1].decode()])
        if t!='echo':
            case(t,['-Q'])
            case(t,['--not-an-option'])
        if t not in ('echo','yes'):
            case(t,['missing'])
            case(t,['a'])
            case(t,['--','a'])
            case(t,['-'],b'abc\n')
    for args in [[],[''],['abc','two words',''],['🐾','é'],['-n'],['-ne','a\\tb'],['-E','\\n'],
                 ['--','foo'],['-no'],['-e','\\a\\b\\e\\f\\n\\r\\t\\v\\\\'],['-e','\\0110\\x69\\0\\x1Z'],
                 ['-e','ab\\cdef','ghi'],['-e','\\x\\q\\'],['--help','x'],['-nE','-e','\\n']]:
        case('echo',args)
    case('echo',['-e',r'\33\033\0033'])
    env['POSIXLY_CORRECT']='1'
    for args in [['-n','-E',r'foo\n'],['--version'],['-nE','foo']]:
        case('echo',args)
    del env['POSIXLY_CORRECT']
    env['_POSIX2_VERSION']='199209'
    case('uniq',['+1'],b'abc\nzbc\n')
    del env['_POSIX2_VERSION']
    for args in [[],[''],['hello','world'],['--','-n'],['hi','🐾'],['a'*65000]]:
        case('yes',args,b'',131073)
    samples=[b'',b'\n',b'\0',b'last',b'1\n2\n3',b'\n\n\nx\nx',b'\x00\xff\nx\0y\n',
             b'a'*262145+b'\n'+b'a'*262145+b'\nb',b'X\n'*70000+b'Y\n']
    for data in samples:
        for args in [[],['-n','0'],['-1'],['-n2'],['-n','-1'],['-c0'],['-c','3'],['-c-2'],['-z','-n1'],['--lines=2'],['--bytes=4']]:
            case('head',args,data)
        for args in [[],['-c'],['-di'],['-u'],['-D'],['-z'],['-s1'],['-f','1'],['-w','2']]:
            case('uniq',args,data)
        for args in [[],['-r'],['-ru'],['-z'],['-n'],['-f'],['-b']]:
            case('sort',args,data)
    for flag in ['--lines=-1', '--bytes=-2']:
        case('head',[flag,'---presume-input-pipe'],b'ab\ncd\nef')
    for arg in ['-1c','-1b','-2k','-2','-n-2','--bytes=-3']:
        case('head',[arg],b'one\ntwo\nthree\n'*10000)
    for args in [['--group'],['--group=prepend'],['--group=both'],['--group=append'],
                 ['--all-repeated=prepend'],['--all-repeated=separate'],['-1'],['--group','-c']]:
        case('uniq',args,b'abc\nabc\nabc\nc\nc\nd\n')
    for args in [['a','b'],['-q','a','b'],['-v','a'],['-n','oops'],['-c','bad'],['-n'],['a','missing','b']]:
        case('head',args)
    for args in [['a','b'],['-nru'],['-sn'],['-fu'],['-bn']]:
        case('sort',args,b'100\n22\n-12\n10.50\n10.7\n10\n-0.23\n2\nABC\nabc\n')
    for args in [['-ci'],['-cd'],['-du'],['-cD'],['--skip-fields=1'],['-s','1','-w1']]:
        case('uniq',args,b'a AB\na ab\nb ab\nz ab\n')
    for args,data in [
        (['-k2,2n'],b'x 8\ny 2\nz 12\n'),(['-t,','-k2,2'],b'a,bb\nb,aa\n'),
        (['-sg'],b'1e100\n-1e-4\n10.0\n1.2e1\n'),(['-V'],b'v1.10\nv1.2\nv2.0\n'),
        (['-M'],b'Feb\nJAN\nDEC\n'),(['-m','a','b'],b''),(['-c'],b'a\nb\n'),
        (['-C'],b'b\na\n'),(['-c'],b'b\na\n')]:
        case('sort',args,data)
    case("sort", ["--files0-from=-"], b"a\0b\0")
    case("sort", ["--files0-from=-"], b"\0")
    case("sort", ["-sV"], b"a-10.tgz\na-2.tgz\na-2.1.tar.gz\n")
    case("sort", ["-r"], b"".join(str((i * 337) % 8191).encode()+b"\n" for i in range(20000)))
    # Exercise packed ranks across different per-column high nibbles.
    # One outlier must disable grouping for its pass, including at EOF.
    grouped = [bytes((0x80+i%13, 0x20+i%5, 0x50+i%7, 0x90+i%11,
                      0xa0+i%16, 0x60+i%9)) for i in range(9000)]
    for tail in [grouped[1], b'\x80 P\xff\xa0a']:
        for flags in [[],['-rs'],['-u'],['-zr']]:
            case('sort',flags,(b'\0' if '-zr' in flags else b'\n').join(grouped+[tail]))
    for width in (1,2,8,32,33):
        records = [bytes([128 + i%117]) + bytes([1 + i%7])*(width-1) for i in range(579)]
        for delimiter,opts in [(b'\n',[]),(b'\0',['-z'])]:
            for flags in [[],['-r'],['-su'],['-ru']]:
                case('sort',opts+flags,delimiter.join(records))
    case('sort',[],b'a\nbbb\n'*256)
    case('sort',['--parallel=2','-S','10b','-u'],b'abc\n'*3000)
    case('sort',['-m','--batch-size=2','a','b'])
    for arg in ['0','1','-1','a']:
        case('sort',['--batch-size='+arg])
    case('sort',['-h'],b'5K\n1M\n-3k\n0\n22\n-2G\n-1\n0T\n')
    case('sort',['--human-numeric-sort'],b'1T\n3.2G\n-1Y\n2P\n')
    for args in [['-k2,2h','-k1,1r'], ['-k1.2,2.1'], ['-b','-k2.2,2.2'],
                 ['-dfu'], ['-iu'], ['-s','+0','-1'], ['--sort=numeric'],
                 ['--sort=general-numeric'], ['-k1,1','-k2nr'], ['-k2,2d','-k1,1r']]:
        case('sort',args,b'b 22M\na 1G\nc 22M\nc! 22M\nc 22M\nc 1K\na 2M\n')
    case('sort',['-t',r'\0','-k2,2'],b'x\x00b\ny\x00a\n')
    case('sort',['--compress-program=gzip','-S','16K'],b'a 2\nb 3\na 0\n'*4096)
    if env['LC_ALL']=='C':
        for args in [['-k0'],['-k1.0'],['-k2,'],['-hn'],['-cC'],['-c','a','b'],
                     ['-c','-o','dest'],['-nR'],['-o','x','-o','y'],['--debug','-c']]:
            case('sort',args)
        for args in [['-s','-k2g'], ['-s','-k1M'],['-b'],['-s','-n'],['-k1,1r']]:
            case('sort',['--debug',*args],b'1\t22\n2\t1\n3\t33\n')
    for t,args in [('sort',['-o','result','b']),('uniq',['a','result'])]:
        outputs=[]
        for path in (root/t,refs[t]):
            Path('result').write_bytes(b'old content'*50)
            outputs.append((run(t,path,args),Path('result').read_bytes()))
        assert outputs[0]==outputs[1] and outputs[0][0][0]==0,outputs
    for n in [*range(20),31,32,33,48,56,57,58,76,255,4095,4096,4097,65535,65536,65537,131073]:
        data=(bytes(range(256))*(n//256+1))[:n]
        for args in [[],['-w0'],['--wrap=5'],['-w','1']]:
            case('base64',args,data)
        case('base64',['-d'],base64.b64encode(data))
        case('base64',['--decode'],base64.encodebytes(data))
        for args in [[],['-C'],['-vC'],['-C','-n','13']]:
            case('hexdump',args,data)
    for s in [b'Z',b'Zg',b'Zg=',b'Zg==',b'!!!',b'Zg===',b'Zm9v$Zm9v',b'Zm9v\r\n',b'Zg==Zg==',b'Zg=\n=',b'=AAA',b'AA=A']:
        for args in [['-d'],['-di']]:
            case('base64',args,s)
    case('base64',['-w','x'])
    for args in [['-C'],[],['-v'],['-vC'],['-C','a','b'],['-C','-s','2','a']]:
        case('hexdump',args,b'\0'*64+b'K'*48+b'\xff')

def timing():
    fixtures={
        'echo':(['Kujo','tiny builds'],b'',0),
        'yes':(['Kujo'],b'',1048576),
        'head':(['-n','10'],b'',0),
        'uniq':([],b'alpha\nalpha\nbeta\n'*4096,0),
        'base64':(['-w0'],bytes(range(256))*256,0),
        'hexdump':(['-C'],bytes(range(256))*256,0),
        'sort':([],b'kiwi\napple\nplum\npear\n'*1024,0)}
    for t,(args,data,bound) in fixtures.items():
        if t=='head':
            data=b'row\n'*16384
        if data:
            Path('input').write_bytes(data)
            args=args+['input']
        paths=(root/t,refs[t])
        actual,expected=[run(t,p,args,bounded=bound) for p in paths]
        assert actual==expected and actual[0]==(-13 if bound else 0) and actual[1],t
        times=[[],[]]
        for i in range(34):
            for j in (i%2,1-i%2):
                start=time.perf_counter_ns()
                status,_,err=run(t,paths[j],args,bounded=bound,devnull=True)
                elapsed=time.perf_counter_ns()-start
                assert status==expected[0] and not err
                if i>=4:
                    times[j].append(elapsed)
        report['tools'][t].update(argv=args,bytes=bound or len(data),samples_ns=times,
            medians_ns=list(map(statistics.median,times)))

with tempfile.TemporaryDirectory() as work:
    os.chdir(work)
    for locale in ('C','C.utf8'):
        env['LC_ALL']=locale
        verify()
    env['LC_ALL']='C'
    timing()
for t,r in report['tools'].items():
    print(t,r['sizes'],r['passed'],len(r['failures']),r['medians_ns'],flush=True)
    for diff in r['failures'][:2]:
        print(diff)
for line in json.dumps(report,indent=2).splitlines(): print("BATCH2_JSON "+line)
(root/'run.json').write_text(json.dumps(report,indent=2)+'\n')
assert not any(r['failures'] for r in report['tools'].values())
