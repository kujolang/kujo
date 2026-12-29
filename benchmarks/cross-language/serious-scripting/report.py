"""Offline, self-contained charts with per-task scales and exact values."""

import html
import json


def render(dest, manifest, summary):
    title = f"{manifest['revision'][:12]} · {manifest['kujo']} / {manifest['python_impl']} {manifest['python'].split()[0]} · {manifest['os']}"
    text = (
        f"{manifest['rounds']} measured pairs per task · {manifest['warmups']} warmups · "
        f"scale {manifest['scale']} · seed {manifest['seed']} · {manifest['utc'][:10]}"
    )
    (dest / "report.html").write_text(
        PAGE.replace("@title", html.escape(title))
        .replace("@meta", html.escape(text))
        .replace("@rows", json.dumps(summary)),
        encoding="utf8",
    )


PAGE = """<!doctype html>
<html lang=en><meta charset=utf-8><meta name=viewport content="width=device-width, initial-scale=1">
<title>Kujo × Python | Serious scripting</title>
<style>
body{margin:4vw auto;padding:0 4vw;max-width:1030px;font:16px/1.5 system-ui;color:#142839;background:#f6f7f4}
h1{font-size:clamp(30px,5vw,62px);letter-spacing:-.055em;margin:0}
header{border-left:5px solid #007363;padding-left:20px}
small,p{color:#465762}select{padding:9px;border:1px solid #b6c6c4;border-radius:6px;background:white;font:inherit}
nav{display:flex;gap:12px;flex-wrap:wrap;align-items:center;margin:26px 0}
table{width:100%;border-collapse:collapse;font-variant-numeric:tabular-nums}
td,th{text-align:right;border-bottom:1px solid #dce3e0;padding:8px}
td:first-child,th:first-child{text-align:left}
td:nth-child(2){width:36%}i{display:block;height:9px;margin:3px 0;border-radius:2px}
.kujo{color:#006457}.python{color:#5545ad}i.kujo{background:#007363}i.python{background:#7460cf}
h2{font-size:18px;margin:26px 0 4px}section{overflow:auto}
@media(max-width:600px){td,th{padding:5px;font-size:13px}td:nth-child(2){width:20%}}
</style>
<header><b>LOCAL BENCHMARK &nbsp; / &nbsp; 25 PAIRED TASKS</b>
<h1>Kujo × Python</h1><strong>Serious scripting</strong><p>@title<br>@meta</p></header>
<nav><label>Metric <select id=metric></select></label>
<label>Workload <select id=group><option>All</option></select></label></nav>
<p id=note></p><section id=chart></section>
<p>Each row scales to its larger value. P/K divides Python by Kujo. A ratio above 1 means a lower Kujo value.
Fresh processes include runtime startup, imports, input and JSON output. See samples.csv for individual trials and summary.csv for dispersion.
Generated source length cannot establish agent effort. These local observations do not establish an overall winner.</p>
<script>
const rows=@rows;
const metrics={wall_ms:'Median wall · ms',wall_ms_p95:'P95 wall · ms',rss_bytes:'Median peak RSS · MiB',
user_ms:'Median user CPU · ms',system_ms:'Median system CPU · ms',source_bytes:'Source bytes',source_lines:'Source lines'};
if(rows[0].source_tokens!==null) metrics.source_tokens='Source tokens · o200k_base';
const groups=[...new Set(rows.map(r=>r.group))];
const metric=document.querySelector('#metric'),group=document.querySelector('#group');
for(const [k,v] of Object.entries(metrics))metric.add(new Option(v,k));
for(const g of groups)group.add(new Option(g));
function draw(){
 const key=metric.value,divisor=key==='rss_bytes'?1048576:1;
 const fmt=x=>key.startsWith('source')?x:x.toFixed(3);
 let output='';
 for(const g of groups.filter(g=>group.value==='All'||group.value===g)){
   output+='<h2>'+g+'</h2><table><tr><th>Task</th><th></th><th class=kujo>Kujo</th><th class=python>Python</th><th>P/K</th></tr>';
   for(const row of rows.filter(r=>r.group===g&&r.language==='kujo')){
     const a=row[key]/divisor,b=rows.find(r=>r.task===row.task&&r.language==='python')[key]/divisor;
     const bar=(x,c)=>'<i class="'+c+'" style="width:'+100*x/(Math.max(a,b)||1)+'%"></i>';
     output+='<tr><td>'+row.task+'</td><td>'+bar(a,'kujo')+bar(b,'python')+'</td><td>'+fmt(a)+'</td><td>'+fmt(b)+'</td><td>'+(a?(b/a).toFixed(2)+'×':'—')+'</td></tr>';
   }
   output+='</table>';
 }
 document.querySelector('#chart').innerHTML=output;
}
metric.onchange=group.onchange=draw;draw();
</script></html>"""
