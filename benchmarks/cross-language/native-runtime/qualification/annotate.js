// Render trusted, validated numerical measurements. Hosted timing is advisory.
'use strict';
const assert = require('node:assert/strict');
const fs = require('node:fs');
const data = JSON.parse(fs.readFileSync(process.argv[2], 'utf8'));
assert.equal(data.revision, process.env.GITHUB_SHA);
const lines = [];
function show(label, text, review) {
  lines.push('| ' + label + ' | ' + text + ' | ' + (review ? 'Review' : '') + ' |');
  if (review) process.stderr.write(`::warning::${label} requires performance review (${text})\n`);
}
for (const k of ['first', 'compile', 'setup', 'parse']) {
  const r = data[k];
  show(k, `candidate/base ${r.median_ratio.toFixed(3)} median, ${r.p95_ratio.toFixed(3)} p95`, r.review);
}
for (const k of ['weighted', 'generated']) {
  const r = data[k];
  show(k, `${r.overhead_percent.toFixed(2)}% peak overhead`, !r.peak_pass);
}
for (const k of ['arithmetic','calls','short','fib','lucas','tree','fixed8','strided7','dynamic','invoice']) {
  const [signal, speedup] = data.warm[k];
  assert(Number.isFinite(speedup) && speedup > 0);
  assert(/^[a-z_-]+$/.test(signal));
  show(k, `base/candidate ${speedup.toFixed(3)}× (${signal})`, signal === 'regression' || speedup < 1 / 1.05);
}
console.log('| Measurement | Result | Advisory |\n|---|---|---|\n' + lines.join('\n'));
