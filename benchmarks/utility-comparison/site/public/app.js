'use strict';

const tools = {
  du:  {original:'GNU du', cases:['summary','directories']},
  awk: {original:'GNU awk', cases:['filter','group']},
  jq:  {original:'jq', cases:['extract','construct']},
  find:{original:'GNU find', cases:['all','alias']},
  grep:{original:'GNU grep', cases:['dense','sparse']}
};
const byId = id => document.getElementById(id);
const parse = csv => csv.trim().split('\n').slice(1).map(line => {
  const [name, n, sink, ...values] = line.split(',');
  const tool = Object.keys(tools).find(key => tools[key].cases.includes(name));
  const nums = values.map(Number);
  return {name, tool, n, sink, median:nums.slice(0,3), p95:nums.slice(3,6), rss:nums.slice(6)};
});
let rows;
function selectBatch() {
  const index = +byId('snapshot').value;
  const {cpu,csv} = snapshots[index];
  rows = parse(csv);
  const link = byId('csv');
  if (link.href) URL.revokeObjectURL(link.href);
  link.href = URL.createObjectURL(new Blob([csv], {type:'text/csv'}));
  link.download = 'kujo-utilities-run-'+(index+1)+'.csv';
  byId('batch').textContent = 'Run '+(index+1);
  const wins = rows.filter(r=>r.median[2]<Math.min(r.median[0],r.median[1])).length;
  byId('headline').textContent = 'The Kujo release candidate beat both Blood and the original tools in '+wins+' of 60 cases on '+cpu+'.';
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
  const labels = [tools[tool].original, tool === 'find' ? 'bfd' : 'b'+tool, 'kujo '+tool];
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
      const unit = ['du','find'].includes(r.tool) ? 'file' : 'row';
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

byId('comparison').innerHTML = snapshots.map(({cpu,csv,job},i)=>{
  const cases = parse(csv);
  const count = cases.filter(r=>r.median[2]<Math.min(r.median[0],r.median[1])).length;
  const speed = relative(cases,2);
  return '<tr><th scope="row"><a href="https://github.com/kujolang/kujo/actions/runs/51648542361/job/'+job+'">Run '+(i+1)+' ↗</a><small>'+cpu+' · '+count+'/60 wins</small></th>'+
    '<td>'+speed.toFixed(2)+'×</td><td>'+(speed/relative(cases,1)).toFixed(2)+'×</td></tr>';
}).join('');
