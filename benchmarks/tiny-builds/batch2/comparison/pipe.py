"""Exercise the fast pipe path, short transfers and ordinary write fallback."""
import os
from pathlib import Path
import signal
import subprocess as sp

root = Path.cwd()
gnu = Path(os.environ.get('GNU_BIN', '/usr/bin'))
env = {'LC_ALL': 'C', 'PATH': '/usr/bin:/bin'}
for capacity in (4096, 65536):
    for args in ([], [''], ['Kujo'], ['one', '', 'two'], ['x'*4096], ['y'*65537]):
        line = (' '.join(args or ['y'])+'\n').encode()
        length = (1 << 20) + 37
        expected = (line * (1 + length // len(line)))[:length]
        for binary in (root/'yes', gnu/'yes'):
            with sp.Popen([binary,*args], stdout=sp.PIPE, stderr=sp.PIPE, env=env,
                          pipesize=capacity, bufsize=0) as proc:
                chunks = bytearray()
                while len(chunks) < length:
                    chunk = proc.stdout.read(min(5011, length - len(chunks)))
                    assert chunk
                    chunks.extend(chunk)
                proc.stdout.close()
                assert proc.wait(timeout=5) == -signal.SIGPIPE
                assert chunks == expected and not proc.stderr.read()
    print('yes matched 6 line layouts and SIGPIPE at pipe capacity', capacity)

with open('/dev/full','wb') as sink:
    for binary in (root/'yes', gnu/'yes'):
        result = sp.run([binary], stdout=sink, stderr=sp.PIPE, env=env, timeout=5)
        assert result.returncode == 1 and result.stderr.endswith(b'standard output: No space left on device\n')
print('yes reported ENOSPC on /dev/full')
