import {spawnSync} from 'node:child_process';
import {strict as assert} from 'node:assert';
import {resolve, join} from 'node:path';
import {mkdtempSync, rmSync, writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';

const executables = process.argv.slice(2).map(p => resolve(p));
assert(executables.length > 0, 'Provide at least one Kujo executable');
const cwd = mkdtempSync(join(tmpdir(), 'kujo-filters-'));

function measure(args, input, expected) {
    const results = executables.map(() => []);
    const order = executables.map((_,i) => i);
    for (let i = 0; i < 6; i++) {
        order.reverse();
        for (const k of order) {
            const start = performance.now();
            const result = spawnSync(executables[k], args, {cwd, input, maxBuffer: 40 << 20});
            const elapsed = performance.now() - start;
            assert.equal(result.status, 0, String(result.error || result.stderr));
            assert.equal(result.stderr.length, 0);
            assert(result.stdout.equals(expected), args.join(' '));
            if (i) results[k].push(Math.round(elapsed * 10) / 10);
        }
    }
    results.forEach((ms,k) => {
        const median = [...ms].sort((a,b) => a-b)[2];
        console.log(JSON.stringify({args, executable: k, bytes:expected.length, ms, median}));
    });
}

try {
    const groups = 60000;
    const expected = Buffer.from('alpha two words omega\n'.repeat(groups));
    measure(['xargs','-0','-n3'], Buffer.from('alpha\0two words\0omega\0'.repeat(groups)), expected);
    measure(['xargs','-L1'], Buffer.from("alpha 'two words' omega\n".repeat(groups)), expected);
    const csv = 'abc,def,' + 'value,'.repeat(254) + 'last\n';
    writeFileSync(join(cwd,'wide'),csv.repeat(8192));
    measure(['cut','-d,','-f1,2','wide'], undefined, Buffer.from('abc,def\n'.repeat(8192)));
    const block = '0123456789abcdef';
    const count = 131072;
    writeFileSync(join(cwd,'blocks'),block.repeat(count));
    const offsets = width => Array.from({length:count}, (_,i) => (i*16).toString(16).padStart(width,'0'));
    const hex = '  30 31 32 33 34 35 36 37  38 39 61 62 63 64 65 66  |0123456789abcdef|\n';
    measure(['hexdump','-Cv','blocks'], undefined,
        Buffer.from(offsets(8).map(v=>v+hex).join('')+'00200000\n'));
    const words = ' 3130 3332 3534 3736 3938 6261 6463 6665\n';
    measure(['hexdump','-v','blocks'], undefined,
        Buffer.from(offsets(7).map(v=>v+words).join('')+'0200000\n'));
    const text = '012abcXYZ'.repeat(1<<20);
    measure(['tr','a-z','A-Z'], Buffer.from(text), Buffer.from(text.toUpperCase()));
} finally {
    rmSync(cwd, {recursive:true,force:true});
}
