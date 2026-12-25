"""Extra Linux checks for the streaming and memory contracts, outside timing."""
import os
from pathlib import Path
import signal
import subprocess as sp
import tempfile

root = Path.cwd()
gnu = Path(os.environ.get('GNU_BIN', '/usr/bin'))
env = {'LC_ALL': 'C', 'PATH': '/usr/bin:/bin'}
with tempfile.TemporaryDirectory() as work:
    os.chdir(work)
    for t in ('head', 'yes'):
        for binary in (root / t, gnu / t):
            # Even the first record cannot fit before the reader closes.
            with sp.Popen([binary], stdin=sp.PIPE, stdout=sp.PIPE, stderr=sp.PIPE, env=env) as child:
                child.stdout.close()
                _, err = child.communicate(b'a' * 262145 + b'\n', timeout=5)
                assert child.returncode == -signal.SIGPIPE and not err, (binary, child.returncode, err)
        print(t, 'closed reader SIGPIPE matches GNU')
    for n in (0, 1, 2, 3, 65537, 1048577):
        data = (bytes(range(256)) * (n // 256 + 1))[:n]
        encoded = sp.check_output([root/'base64','-w0'], input=data, timeout=10)
        assert sp.check_output([root/'base64','-d'], input=encoded, timeout=10) == data
    print('base64 6 round trips passed')
    for block in (b'\n' * 4194305, b'a' * 67108864):
        # An unterminated final record needs one additional delimiter.
        p = sp.run([root/'sort'], input=block, capture_output=True, timeout=15)
        assert (p.returncode, p.stdout, p.stderr) == (2, b'', b'sort: input exceeds 64 MiB or 4194304 records\n')
    print('sort rejected record and byte overflow before output')

with tempfile.TemporaryDirectory() as work:
    os.chdir(work)
    data = b''.join(b'%d\n' % (i%211) for i in range(2000))
    Path('seed').write_bytes(bytes(range(64)))
    def shuffle(*opts):
        return sp.check_output([root/'sort','-R',*opts], input=data, timeout=10)
    first = shuffle('--random-source=seed')
    assert first == shuffle('--random-source=seed')
    assert shuffle() != shuffle()
    assert sorted(first.splitlines()) == sorted(data.splitlines())
    assert len(shuffle('-u').splitlines()) == 211
    print('sort -R permutation, seed reproducibility and equal-key grouping passed')
