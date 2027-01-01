import { spawnSync } from 'node:child_process';
import { strict as assert } from 'node:assert';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { resolve, join } from 'node:path';

const executables = process.argv.slice(2).map(p => resolve(p));
assert(executables.length, 'Provide one or more Kujo executables');
const cwd = mkdtempSync(join(tmpdir(), 'kujo-fs-'));

function measure(name, source, flags) {
    writeFileSync(join(cwd, 'main.kujo'), source + '\nio_emit("ok")\n');
    const times = executables.map(() => []);
    const order = executables.map((_,i) => i);
    for (let run = 0; run < 6; run++) {
        order.reverse();
        for (const i of order) {
            const start = performance.now();
            const result = spawnSync(executables[i], ['run', '--vm', ...flags, 'main.kujo'], {cwd});
            const elapsed = performance.now() - start;
            assert.equal(result.status, 0, String(result.error || result.stderr));
            assert.equal(result.stderr.length, 0);
            assert.equal(result.stdout.toString(), 'ok');
            if (run) times[i].push(Math.round(elapsed * 10) / 10);
        }
    }
    times.forEach((ms,executable) => {
        const median = [...ms].sort((a,b) => a-b)[2];
        console.log(JSON.stringify({name, executable, ms, median}));
    });
}

try {
    mkdirSync(join(cwd, 'tree'));
    for (let i = 0; i < 32; i++) {
        const dir = join(cwd,'tree','dir'+String(i).padStart(2,'0'));
        mkdirSync(dir);
        for (let j = 127; j >= 0; j--) {
            writeFileSync(join(dir, 'item'+String(j).padStart(3,'0')+'.txt'), 'data');
        }
    }
    measure('repeated glob', `
        for i in range(0,500) {
            assert_true(glob_match("src/**/test_*.kujo","src/lib/test_text.kujo"))
            assert_false(glob_match("src/**/test_*.kujo","src/lib/x.kujo"))
        }`, ['--untrusted']);
    measure('tree listing', `
        for i in range(0,6) {
            let rows := tree_list("tree")
            assert_equal(len(rows),4128)
            assert_equal(rows[0],"dir00")
            assert_equal(rows[129],"dir01")
        }`, ['--allow-fs-read']);
    measure('unchanged watch', `
        let w := watch_start("tree")
        for i in range(0,6) { assert_equal(watch_poll(w),[]) }
        watch_cancel(w)`, ['--allow-fs-read']);
    measure('changing watch', `
        let w := watch_start("tree")
        for i in range(0,3) {
            write_file("tree/added","new")
            assert_equal(watch_poll(w),["added"])
            delete_file("tree/added")
            assert_equal(watch_poll(w),["added"])
        }
        watch_cancel(w)`, ['--allow-fs-read','--allow-fs-write','--allow-fs-delete']);
} finally {
    rmSync(cwd,{recursive:true,force:true});
}
