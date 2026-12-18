from pathlib import Path
import random, subprocess, tempfile
base=Path.cwd()
rng=random.Random(987)
rules=['*.txt','!keep*.txt','keep?.txt','!keep[0-9].txt','!*.rs','tmp*/','*.log','/scope/keep2.txt','sub/*.txt','!sub/keep3.txt','!.*.txt','*.tmp','!*.tmp','keep??*.rs','**/sub/*.txt','a*/keep*.txt']
with tempfile.TemporaryDirectory() as d:
    root=Path(d)
    scope=root/'scope'
    (root/'.git').mkdir()
    folders=[scope,scope/'sub',scope/'abc',scope/'sub/nested',scope/'tmp1',scope/'tmp1/deeper']
    for folder in folders:
        folder.mkdir(parents=True)
        for name in ['.hidden.txt','other.log','data.tmp','keep2.txt','keep3.txt','keep13.rs','one.txt','keepé.txt','keep\n.txt','keep\udcff.txt']:
            (folder/name).touch()
    for iteration in range(120):
        for folder in [root,scope,scope/'sub']:
            for filename in ['.gitignore','.ignore','.fdignore']:
                (folder/filename).write_text(''.join(rule+'\n' for rule in rng.sample(rules,rng.randrange(4))))
        for cwd, path in [(scope,'.'), (root,'scope'), (root,'./scope'), (root,str(scope))]:
            def output(threads, extra):
                args=['-j',threads,'-t','f','-0',*extra,'',path]
                return sorted(subprocess.check_output([base/'target/release/native-find-probe',*args],cwd=cwd).split(b'\0'))
            expected = output('1',['--show-errors'])
            for threads in ('1','8'):
                actual = output(threads,[])
                assert expected == actual, (iteration,path,threads,set(expected)^set(actual))
print('960 seeded Linux discovery comparisons passed')
