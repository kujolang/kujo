import fs from 'node:fs';
import { once } from 'node:events';
import { setTimeout as pause } from 'node:timers/promises';
const edit = JSON.parse(fs.readFileSync('edit.json'));
const keyframes = edit.flatMap(([s, i], k) =>
    i < 0 ? [] : [Math.ceil((s - 3.2 * (k - i)) * 24 - 1e-6)],
);
for (let j = 0; j < 2112; j++) {
    const k = edit.findLastIndex((a) => Math.round(a[0] * 24) <= j);
    const [start, idx] = edit[k];
    const rel = j - Math.round(start * 24);
    const file =
        'rush/' +
        (idx < 0
            ? 'l' + (-idx - 1) + '-' + rel
            : String(
                  Math.min(keyframes[idx] + rel, keyframes[idx + 1] - 1),
              ).padStart(5, '0')) +
        '.jpg';
    let n = 0;
    while (!fs.existsSync(file)) {
        if (++n > 1500) throw Error('Missing ' + file);
        await pause(350);
    }
    const frame = fs.readFileSync(file);
    if (frame.at(-1) !== 217) throw Error(file);
    if (!process.stdout.write(frame)) await once(process.stdout, 'drain');
}
