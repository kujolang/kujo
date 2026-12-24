// Usage: node summarize.cjs paired.json > mac.csv
'use strict';
const fs = require('node:fs');
const report = JSON.parse(fs.readFileSync(process.argv[2], 'utf8'));
function median(values) {
    const sorted = [...values].sort((a, b) => a - b);
    return (sorted[Math.floor(sorted.length / 2)] + sorted[Math.floor((sorted.length - 1) / 2)]) / 2;
}
const workloads = Object.entries(report.workloads);
if (report.failures.length || !workloads.length || !Number.isSafeInteger(report.pairs) || report.pairs < 1)
    throw Error('invalid or failed run');
const rows = ['case,metric,baseline_ms,branch_ms,median_paired_delta_pct,slower_pairs,pairs,mad_pp'];
for (const [name, pairs] of workloads) {
    if (pairs.length !== report.pairs) throw Error('incomplete workload ' + name);
    for (const key of Object.keys(pairs[0][0])) {
        if (pairs.some(pair => pair.length !== 2 || pair.some(x => !Number.isFinite(x[key]) || x[key] <= 0)))
            throw Error('invalid sample ' + name + ' ' + key);
        if (key.endsWith('_bytes')) {
            if (pairs.some(([x, y]) => x[key] !== y[key])) throw Error('size changed ' + key);
            continue;
        }
        const unit = key.endsWith('_ns') ? 1e6 : 1e3;
        const times = [0, 1].map(i => (median(pairs.map(pair => pair[i][key])) / unit).toFixed(4));
        const changes = pairs.map(([x, y]) => (y[key] / x[key] - 1) * 100);
        const delta = median(changes);
        const mad = median(changes.map(v => Math.abs(v - delta)));
        rows.push([name, key, ...times, delta.toFixed(2), changes.filter(x => x > 0).length,
            pairs.length, mad.toFixed(2)].join(','));
    }
}
console.log(rows.join('\n'));
