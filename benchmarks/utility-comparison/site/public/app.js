'use strict';

const tools = {
  du:  {original:'GNU du', cases:['summary','directories']},
  awk: {original:'GNU awk', cases:['filter','group']},
  jq:  {original:'jq', cases:['extract','construct']}
};
const byId = id => document.getElementById(id);
const parse = csv => csv.trim().split('\n').slice(1).map(line => {
  const [name, n, sink, ...values] = line.split(',');
  const tool = Object.keys(tools).find(key => tools[key].cases.includes(name));
  const nums = values.map(Number);
  return {name, tool, n, sink, median:nums.slice(0,3), p95:nums.slice(3,6), rss:nums.slice(6)};
});
const batches = {latest:measurements,baseline};
let rows;
function selectBatch() {
  const id = byId('snapshot').value;
  const csv = batches[id];
  rows = parse(csv);
  const link = byId('csv');
  if (link.href) URL.revokeObjectURL(link.href);
  link.href = URL.createObjectURL(new Blob([csv], {type:'text/csv'}));
  const number = id === 'latest' ? '02' : '01';
  link.download = 'kujo-utilities-'+number+'.csv';
  byId('batch').textContent = 'Batch '+number;
  const wins = rows.filter(r => r.median[2] < Math.min(r.median[0],r.median[1])).length;
  byId('headline').textContent = 'Kujo’s optimized Linux build had the fastest median in '+wins+' of 36 cases against Blood and the originals. '+
    (id === 'latest' ? 'See how the seven large-input cases changed below.' : 'Blood led four large jq cases and three large du cases.');
  render();
}

const metrics = document.querySelectorAll('.switch button');
const inputs = ['tool','size','sink'].map(byId);
let metric = 'overall';

function relative(cases, index) {
  const logs = cases.map(r => Math.log(r.median[0] / r.median[index]));
  return Math.exp(logs.reduce((a,b) => a+b, 0) / cases.length);
}

function format(value) {
  if (metric === 'overall') return value.toFixed(2) + '×';
  if (metric === 'rss') return value.toLocaleString('en-US') + ' KiB';
  return value < 1000 ? value + ' µs' : (value/1000).toFixed(3) + ' ms';
}

function chart(tool, title, stamp, values) {
  const labels = [tools[tool].original, 'b'+tool, 'kujo '+tool];
  const classes = ['original','blood','kujo'];
  const bars = [2,1,0].map(i => {
    const width = 100 * values[i] / Math.max(...values);
    return `<div class="row ${classes[i]}">
      <span>${labels[i]}</span>
      <div class="rail" aria-hidden="true"><span style="width:${width}%"></span></div>
      <b>${format(values[i])}</b>
    </div>`;
  });
  return `<article><h3>${title}<span class="stamp">${stamp}</span></h3><div>${bars.join('')}</div></article>`;
}

function render() {
  const [tool,size,sink] = inputs;
  const overall = metric === 'overall';
  const rss = metric === 'rss';
  const key = overall ? 'median' : metric;
  for (const button of metrics) button.setAttribute('aria-pressed', button.value === metric);
  sink.disabled = rss;
  if (rss) sink.value = 'null';
  const cases = rows.filter(r => (!tool.value || r.tool === tool.value)
      && (!size.value || r.n === size.value) && (!sink.value || r.sink === sink.value));
  const wins = i => cases.filter(r => r[key][2] < r[key][i]).length;
  const first = cases.filter(r => r[key][2] < Math.min(r[key][0],r[key][1])).length;
  const score = (value,label) => `<div class="score"><strong>${value}</strong>${label}</div>`;
  byId('stats').innerHTML = (overall
    ? score(format(relative(cases,2)), 'Kujo vs original')
      + score(format(relative(cases,2)/relative(cases,1)), 'Kujo vs Blood')
    : score(first+'/'+cases.length, rss ? 'Kujo lowest RSS' : 'Kujo fastest')
      + score(wins(0)+'/'+cases.length, 'Wins vs original'))
    + (overall ? score(first+'/'+cases.length,'Kujo fastest') : score(wins(1)+'/'+cases.length,'Wins vs Blood'));

  if (overall) {
    byId('guide').textContent = '↑ Higher is faster · Geometric mean of median speedups. The original sets the 1× baseline in each chart.';
    byId('charts').innerHTML = Object.keys(tools).map(name => {
      const group = cases.filter(r => r.tool === name);
      return group.length ? chart(name, name, group.length+' cases', [1,relative(group,1),relative(group,2)]) : '';
    }).join('');
  } else {
    byId('guide').textContent = rss
      ? '↓ Lower is better · Peak resident memory, one sample per input with output discarded.'
      : '↓ Lower is faster · '+(key === 'median' ? 'Median' : '95th percentile')+' of 24 launches. Each chart has its own scale.';
    byId('charts').innerHTML = cases.map(r => {
      const unit = r.tool === 'du' ? 'file' : 'row';
      const count = Number(r.n).toLocaleString('en-US')+' '+unit+(r.n === '1' ? '' : 's');
      const output = r.sink === 'file' ? 'file' : '/dev/null';
      return chart(r.tool, r.tool+' / '+r.name, count+' → '+output, r[key]);
    }).join('');
  }
}

let previousSink = '';
function changeMetric(next) {
  if (metric !== 'rss') previousSink = inputs[2].value;
  if (metric === 'rss') inputs[2].value = previousSink;
  metric = next;
  render();
}
for (const button of metrics) button.onclick = () => changeMetric(button.value);
for (const input of inputs) input.onchange = render;
byId('snapshot').onchange = selectBatch;
byId('reset').onclick = () => {
  for (const input of inputs) input.value = '';
  metric = 'overall';
  render();
};
selectBatch();

// Compare each pair within its own run. Never combine timings across batches.
const latest = parse(measurements);
const previousLosses = parse(baseline).filter(r => r.median[1] < r.median[2]);
function speedCell(row) {
  const [,blood,kujo] = row.median;
  const label = 'Kujo '+(kujo/1000).toFixed(3)+' ms · Blood '+(blood/1000).toFixed(3)+' ms';
  return `<td class="${kujo < blood ? 'ahead' : 'behind'}">${(blood/kujo).toFixed(2)}×<small>${label}</small></td>`;
}
byId('comparison').innerHTML = previousLosses.map(old => {
  const current = latest.find(r => r.name === old.name && r.n === old.n && r.sink === old.sink);
  const output = old.sink === 'null' ? '/dev/null' : 'file';
  return `<tr><th scope="row">${old.tool} / ${old.name}<small>→ ${output}</small></th>
    ${speedCell(old)}${speedCell(current)}</tr>`;
}).join('');
