"""Linux local supplementary measurements. No system-wide cache resets."""
import hashlib
import json
import os
from pathlib import Path
import subprocess as sp
import tempfile
import time

root = Path.cwd()
gnu = Path(os.environ.get('GNU_BIN','/usr/bin')).resolve()
env = {'LC_ALL':'C', 'PATH':'/usr/bin:/bin'}
report = {}
def trial(binary, args, sink):
    start = time.perf_counter_ns()
    child = sp.Popen([binary,*args], stdin=sp.DEVNULL, stdout=sink, env=env)
    if sink == sp.PIPE:
        assert len(child.stdout.read(16<<20)) == 16<<20
        child.stdout.close()
    _, code, usage = os.wait4(child.pid,0)
    child.returncode = os.waitstatus_to_exitcode(code)
    assert child.returncode == (-13 if sink == sp.PIPE else 0), binary
    return [time.perf_counter_ns()-start, round(usage.ru_utime*1e6),
            round(usage.ru_stime*1e6),usage.ru_maxrss]

with tempfile.TemporaryDirectory() as work:
    os.chdir(work)
    for t, args, block, reps in [
        ('echo',['hello'], b'',0), ('yes',['Kujo'],b'',0),
        ('head',['-c','16777216'],b'line\n',3355444),
        ('base64',['-w0'],bytes(range(256)),65536),
        ('hexdump',['-C'],bytes(range(256)),4096),
        ('sort',[], b''.join(b'%08d\n'%((i*1297)%65537) for i in range(65537)),1),
        ('uniq',[], b'alpha\nalpha\nbeta\n',65536)]:
        data = block*reps
        if data:
            Path('input').write_bytes(data)
            args = args+['input']
        paths = [root/t, (Path('/usr/bin') if t=='hexdump' else gnu)/t]
        def output(path):
            if t!='yes':
                return sp.check_output([path,*args],env=env,timeout=30)
            with sp.Popen([path,*args],stdout=sp.PIPE,env=env) as proc:
                buf = proc.stdout.read(16<<20)
                proc.stdout.close()
                assert proc.wait(timeout=5)==-13
                return buf
        result = output(paths[0])
        assert result == output(paths[1]),t
        rows = [[],[]]
        for i in range(12):
            for j in (i%2,1-i%2):
                sample=trial(paths[j],args,sp.PIPE if t=='yes' else sp.DEVNULL)
                if i>=2:
                    rows[j].append(sample)
        report[t]=dict(argv=args,input_bytes=len(data),output_bytes=len(result),
                       input_sha256=hashlib.sha256(data).hexdigest(),
                       output_sha256=hashlib.sha256(result).hexdigest(),
                       columns=['wall_ns','user_us','sys_us','maxrss_KiB'],samples=rows)
print(json.dumps(report,indent=2))
