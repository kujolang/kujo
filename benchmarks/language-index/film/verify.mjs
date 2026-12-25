// Check the published dither film copy against Speed Lab's unrounded summaries.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const read = (path) => readFileSync(new URL(path, import.meta.url), 'utf8');
const data = JSON.parse(
    read('../site/public/data.js').trim().slice('const snapshot = '.length, -1),
);
const { chapters } = JSON.parse(read('story.json'));
assert.equal(Object.keys(data.tasks).length, 96);
const metrics = [
    ['direct', 4],
    ['light-final', 2],
    ['vm-final', 3],
    ['native-final', 0],
];
assert.equal(chapters.length, metrics.length);
for (const [i, [key, metric]] of metrics.entries()) {
    const { bars, stat, source } = chapters[i];
    assert.equal(source, 'benchmarks/language-index/evidence/linux/' + key);
    const [before, after] = data.rounds[key].map((arm) => arm[0][metric]);
    assert.deepEqual(
        bars.map((row) => row[1]),
        [before, after].map((n) => n.toFixed(metric === 2 ? 1 : 3)),
    );
    assert.equal(
        stat,
        metric === 2
            ? (100 * (1 - after / before)).toFixed(1) + '%'
            : (before / after).toFixed(2) + '×',
    );
}
console.log('Four paired comparisons match the 96-program snapshot.');
