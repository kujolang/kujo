import { spawnSync } from 'node:child_process';
import { mkdtempSync, rmSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { resolve, join } from 'node:path';
import { strict as assert } from 'node:assert';

const exe = resolve(process.argv[2]);
const cwd = mkdtempSync(join(tmpdir(), 'kujo-throughput-'));
function measure(args, expected, status = 0, fileOutput) {
    const output = Buffer.from(expected);
    const ms = [];
    for (let i = 0; i < 6; i++) {
        if (fileOutput !== undefined) rmSync(join(cwd,'result'), {force:true});
        const start = performance.now();
        const result = spawnSync(exe, args, { cwd, maxBuffer: 40 << 20 });
        const elapsed = performance.now() - start;
        assert.equal(result.status, status, String(result.error || result.stderr));
        assert.equal(result.stderr.length, 0);
        assert(result.stdout.equals(output), args.join(' '));
        if (fileOutput !== undefined) assert(readFileSync(join(cwd,'result')).equals(Buffer.from(fileOutput)));
        if (i) ms.push(Math.round(elapsed * 10) / 10);
    }
    const median = [...ms].sort((a,b) => a-b)[2];
    console.log(JSON.stringify({args, bytes: fileOutput?.length ?? output.length, ms, median}));
}
try {
    const row = 'alpha beta gamma '.repeat(15) + '\n';
    const n = 65536;
    writeFileSync(join(cwd, 'rows'), row.repeat(n));
    measure(['wc','-c','rows'], '16777216 rows\n');
    measure(['wc','-l','rows'], '65536 rows\n');
    measure(['wc','rows'], '   65536  2949120 16777216 rows\n');
    measure(['cat','-E','rows'], (row.slice(0,-1)+'$\n').repeat(n));
    measure(['cut','-b1-5,245-','--output-delimiter=:','rows'], ('alpha:'+row.slice(244)).repeat(n));
    writeFileSync(join(cwd, 'runs'), 'a\na\na\nb\nb\n'.repeat(200000));
    measure(['uniq','runs'], 'a\nb\n'.repeat(200000));
    const lines = side => Array.from({length: 3000}, (_,i) =>
        'x'.repeat(1024) + side + String(i).padStart(4,'0') + '\n');
    const a = lines('A'), b = lines('B');
    writeFileSync(join(cwd,'a'), a.join(''));
    writeFileSync(join(cwd,'b'), b.join(''));
    measure(['diff','a','b'], '1,3000c1,3000\n' + a.map(v=>'< '+v).join('') +
        '---\n' + b.map(v=>'> '+v).join(''), 1);
    measure(['diff','-q','a','b'], 'Files a and b differ\n', 1);
    const fixed = '1234567890abcdef'.repeat(8);
    const records = Array.from({length: 65536}, (_,i) =>
        fixed + ':' + String((i*997)%65536).padStart(5,'0') + '\n');
    writeFileSync(join(cwd, 'keys'), records.join(''));
    const sorted = records.sort().join('');
    measure(['sort','-t:', '-k2,2','keys'], sorted);
    measure(['sort','-S512K','keys'], sorted);
    const sample = records.slice(0,4096);
    writeFileSync(join(cwd, 'small'), sample.slice().reverse().join(''));
    measure(['sort','-o','result','small'], '', 0, sample.join(''));
    writeFileSync(join(cwd,'groups'), 'a\na\nb\n'.repeat(2048));
    measure(['uniq','groups','result'], '', 0, 'a\nb\n'.repeat(2048));
    measure(['tail','-n5','runs'], 'a\na\na\nb\nb\n');
    measure(['head','-n-5','runs'], 'a\na\na\nb\nb\n'.repeat(199999));
    const payload = Buffer.from('0123456789ABCDEF'.repeat(524288));
    writeFileSync(join(cwd, 'encoded'), payload.toString('base64'));
    measure(['base64','-d','encoded'], payload);
    writeFileSync(join(cwd, 'blocks'), payload);
    measure(['hexdump','-C','blocks'], '00000000  30 31 32 33 34 35 36 37  38 39 41 42 43 44 45 46  |0123456789ABCDEF|\n*\n00800000\n');
} finally {
    rmSync(cwd, {recursive:true, force:true});
}
