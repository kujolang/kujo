"use strict";
const $ = id => document.getElementById(id);
function node(parent, tag, text, props = {}) {
    const child = document.createElement(tag);
    if (text != null) child.textContent = text;
    Object.assign(child, props);
    parent.append(child);
    return child;
}
const labels = {
    wall_ms:"Wall time · ms", rss_mib:"Peak RSS · MiB", cpu_ms:"CPU · ms",
    units_s:"Input units / second", rps:"Requests / second", p95_ms:"p95 latency · ms",
    files:"Source files", lines:"Source lines", bytes:"Source bytes", tokens:"Source tokens",
    dependencies:"Dependencies"
};
const filters = {app:"Application", profile:"Profile", track:"Track", language:"Language", runtime:"Runtime revision", revision:"Suite revision",
    python:"Python", os:"OS", arch:"Architecture", n:"Input size", c:"Concurrency",
    seconds:"Window · s", date:"Date"};
const fmt = n => Number.isFinite(n) ? n.toLocaleString("en-US",{maximumSignificantDigits:4}) : "—";
const lang = row => row.language.toLowerCase();
const value = (r,key) => r.metrics[key]?.median ?? r.source?.[key];
const better = key => /^(rps|units_s|.*_per_s|jobs_s)$/.test(key) ? "higher is better"
    : key.endsWith("_ms") || key==="rss_mib" ? "lower is better" : "descriptive";
const caption = key => (labels[key] || key.replaceAll("_"," ")) + " · " + better(key);
const groups = new Map();
const keys = new Set();
const url = "https://kujo-python-benchmarks-848b6113.devio-digital.workers.dev/center/applications/";
function pair(rows,key) {
    const [a,b] = rows;
    const x = value(a,key), y = b && value(b,key);
    const ratio = b && Number.isFinite(x) && Number.isFinite(y) && y>0 ? fmt(x/y)+"× K/P" : "—";
    const max = Math.max(0,...rows.map(r=>value(r,key)).filter(Number.isFinite));
    const env = [a.kujo || "Kujo VM", "Python "+a.python.split(" ")[0], a.os, a.arch].join(" · ");
    const meta = a.profile+" · n "+a.n+"  ·  c "+a.c+(a.seconds?"  ·  "+a.seconds+" s window":"")+"  ·  "+a.rounds+" run"+(a.rounds===1?"":"s")+"  ·  track "+a.track;
    return {ratio,max,env,meta};
}
function control(key,title,options,primary) {
    const label = node($(primary?"primary":"extra"),"label",title);
    const select = node(label,"select",null,{id:key,onchange:draw});
    if(key!=="metric") node(select,"option","All",{value:""});
    for(const option of options) node(select,"option",option.text,{value:option.id});
}
let view = "Overview";
const views = {
    Overview:r=>true, Scaling:r=>true, Concurrency:r=>["01","04","07","10"].includes(r.app.slice(0,2)),
    Endurance:r=>r.app.startsWith("10"), Ecosystem:r=>r.track==="B", Optimizations:r=>r.track==="C"
};
function draw() {
    const key = $("metric").value;
    const active = [...groups.values()].map(rows=>rows.filter(r=>views[view](r) &&
        Object.keys(filters).every(k=>!$(k).value || String(r[k])===$(k).value)))
        .filter(rows=>rows.length);
    active.sort(([a],[b])=>a.app.localeCompare(b.app) ||
        (view==="Concurrency"?a.c-b.c:a.n-b.n) || a.c-b.c || a.seconds-b.seconds);
    $("panels").replaceChildren();
    curves(active,key);
    if(view==="Endurance") intervals(active);
    $("selection").textContent = active.length ? active.length+" configurations · "+caption(key)+
        " · — means unavailable" : "No verified observations match this selection.";
    for(const button of $("views").children) button.setAttribute("aria-pressed",button.textContent===view);
    for(const rows of active) {
        const a = rows[0];
        const {ratio,max,env,meta} = pair(rows,key);
        const card = node($("panels"),"article");
        const header = node(card,"div",null,{className:"charthead"});
        node(header,"h3",a.app.replaceAll("-"," "));
        node(header,"strong",ratio);
        node(card,"p",meta+" · verified");
        for(const row of rows) {
            const n = value(row,key);
            const line = node(card,"div",null,{className:"bar "+lang(row)});
            node(line,"label",lang(row)==="kujo"?"Kujo":"Python");
            const bar = node(line,"div");
            if(Number.isFinite(n)) node(bar,"span").style.width = (max ? n/max*100 : 0)+"%";
            else bar.style.background = "none";
            node(line,"b",fmt(n));
        }
        node(card,"small",env+" · "+a.date+" · VM "+a.runtime.slice(0,8)+" · suite "+a.revision.slice(0,8));
        const nav = node(card,"nav");
        node(nav,"a","Samples",{href:a.raw});
        node(nav,"a","Source",{href:"https://github.com/kujolang/kujo/tree/"+a.revision+
            "/benchmarks/cross-language/real-world-applications/"+(a.track==="C"?"optimizations/":"applications/")+a.app});
        if (graphics.has(key) && rows.length===2 && rows.every(r=>Number.isFinite(value(r,key)))) {
            const name = chartName(a,key);
            for(const ext of ["svg","png"]) node(nav,"a",ext.toUpperCase(),{href:"graphics/"+name+"."+ext,download:""});
        }
    }
}
function chartName(r,key) {return "pair-"+[...groups.keys()].indexOf(r.raw)+"-"+key}
function init(data) {
    if(!Array.isArray(data)||!data.length) throw Error("No observations");
    for(const r of data) {
        if (!/^[\w./-]+$/.test(r.raw)||r.raw.includes("..")||r.ok===false||r.verified!==true ||
            !["kujo","python"].includes(lang(r))) throw Error("Invalid observation");
        if(!groups.has(r.raw)) groups.set(r.raw,[]);
        groups.get(r.raw).push(r);
        for(const key of [...Object.keys(r.metrics),...Object.keys(r.source||{})])
            if(Number.isFinite(value(r,key))) keys.add(key);
    }
    for(const rows of groups.values()) {
        rows.sort((a,b)=>lang(a).localeCompare(lang(b)));
        if(rows.length!==2||lang(rows[0])===lang(rows[1])||Object.keys(filters).some(k=>
            k!=="language"&&rows[0][k]!==rows[1][k])) throw Error("Unmatched pair");
    }
    $("status").textContent = new Set(data.map(r=>r.app)).size+" applications · "+
        groups.size+" verified configurations · fresh processes · medians";
    control("metric","Measurement",[...new Set([...Object.keys(labels),...keys])]
        .filter(k=>keys.has(k)).map(id=>({id,text:labels[id]||id})),true);
    for(const [k,title] of Object.entries(filters)) {
        const ids = [...new Set(data.map(r=>String(r[k])))].sort((a,b)=>a.localeCompare(b,"en",{numeric:true}));
        control(k,title,ids.map(id=>({id,text:["runtime","revision"].includes(k)?id.slice(0,10):id})),["app","track"].includes(k));
    }
    for(const key of Object.keys(views)) node($("views"),"button",key,{onclick:()=>{
        for(const k in filters) $(k).value="";
        view=key;
        $("metric").value=key==="Endurance"&&keys.has("rps")?"rps":"wall_ms";
        draw();
    }});
    draw();
    Promise.all(["controls.json","http-controls.json"].map(path=>fetch(path).then(r=>r.json()))).then(reports=>{
        window.runtimeControls=reports;
        const version=node($("control-select"),"select",null,{title:"Runtime change"});
        version.setAttribute("aria-label","Runtime change");
        node(version,"option","SQLite execution",{value:"0"});
        node(version,"option","HTTP handler dispatch",{value:"1"});
        const select=node($("control-select"),"select",null,{title:"Runtime comparison metric"});
        select.setAttribute("aria-label","Runtime comparison metric");
        for(const k of ["wall_ms","cpu_ms","rss_mib"])node(select,"option",labels[k],{value:k});
        function update(){
            $("changes").replaceChildren();
            const rows=reports[version.value].changes.filter(r=>r.metric===select.value);
            if(rows.length!==27) throw Error("Incomplete controls");
            for(const r of rows){
                const tr=node($("changes"),"tr");
                for(const val of [r.task,fmt(r.before),fmt(r.after),fmt((r.paired-1)*100)+"%",r.review?"Review":"—"])node(tr,"td",val);
            }
        }
        select.onchange=version.onchange=update;
        update();
        window.ready=true;
    });
}
fetch("summary.json").then(r=>r.json()).then(init).catch(e=>{
    $("status").textContent="Unable to verify campaign data.";
    console.error(e);
});
const graphics = new Set(["wall_ms","rss_mib","units_s","cpu_ms","p95_ms","tokens","rps"]);

// Avoid joining configurations that differ in more than the plotted axis.
function curves(active,key) {
    const xKey = {Scaling:"n", Concurrency:"c", Endurance:"seconds"}[view];
    if (!xKey) return;
    const sets = new Map();
    for (const pairRows of active) {
        const r = pairRows[0];
        const id = JSON.stringify(Object.keys(filters).filter(k=>k!==xKey).map(k=>r[k]));
        if (!sets.has(id)) sets.set(id,[]);
        if (pairRows.every(r=>Number.isFinite(value(r,key)))) sets.get(id).push(pairRows);
    }
    for (const set of sets.values()) {
        if (set.length<2 || new Set(set.map(([r])=>r[xKey])).size!==set.length) continue;
        set.sort(([a],[b])=>a[xKey]-b[xKey]);
        const a=set[0][0];
        const maxX=set.at(-1)[0][xKey], maxY=Math.max(...set.flat().map(r=>value(r,key)));
        if(maxX<=0 || maxY<=0) continue;
        const card=node($("panels"),"article");
        node(card,"h3",a.app.replaceAll("-"," ")+" · "+filters[xKey]);
        node(card,"p",pair(set[0],key).env+" · "+a.revision.slice(0,10)+" · Track "+a.track+
             " · "+["n","c","seconds"].filter(k=>k!==xKey).map(k=>k+" "+a[k]).join(" · "));
        const svg=document.createElementNS("http://www.w3.org/2000/svg","svg");
        svg.setAttribute("viewBox","0 0 640 180");
        svg.setAttribute("aria-hidden","true");
        svg.style.width="100%";
        card.append(svg);
        function mark(tag,attrs) {
            const item=document.createElementNS(svg.namespaceURI,tag);
            for (const [name,v] of Object.entries(attrs)) item.setAttribute(name,v);
            svg.append(item);
        }
        mark("polyline",{points:"6,6 6,174 634,174",stroke:"#afbbc4",fill:"none"});
        set[0].forEach((r,j)=>{
            const color=lang(r)==="kujo"?"#70efbd":"#f8c678";
            const points=set.map(rows=>[6+628*rows[j][xKey]/maxX,174-168*value(rows[j],key)/maxY]);
            mark("polyline",{points:points.join(" "),stroke:color,fill:"none","stroke-width":3});
            for(const [cx,cy] of points) mark("circle",{cx,cy,r:4,fill:color});
            const line=node(card,"p",r.language+" · "+set.map(rows=>
                rows[j][xKey]+" → "+fmt(value(rows[j],key))).join("   /   "));
            line.style.color=color;
        });
        node(card,"small",filters[xKey]+" 0–"+maxX+" · "+(labels[key]||key)+" 0–"+fmt(maxY));
    }
}

function intervals(active) {
    for (const rows of active) {
        if(!rows[0].seconds) continue;
        for (const key of ["rss_kib","rps","p95_ms","fd","threads"]) {
            const series=rows.flatMap(r=>r.intervals.map(data=>({data,language:r.language})));
            const points=series.flatMap(s=>s.data).filter(p=>Number.isFinite(p[key]));
            if(!points.length)continue;
            const end=Math.max(...points.map(p=>p.elapsed_s)), peak=Math.max(...points.map(p=>p[key]));
            const card=node($("panels"),"article");
            node(card,"h3","Server · "+key.replaceAll("_"," "));
            node(card,"p","VM "+rows[0].runtime.slice(0,8)+" · "+rows[0].seconds+" s window · "+rows[0].c+" clients · 0 to "+fmt(peak));
            const svg=document.createElementNS("http://www.w3.org/2000/svg","svg");
            svg.setAttribute("viewBox","0 0 640 180");
            svg.setAttribute("aria-hidden","true");
            svg.style.width="100%";
            card.append(svg);
            for(const s of series){
                const color=s.language==="kujo"?"#70efbd":"#f8c678";
                const values=s.data.filter(p=>Number.isFinite(p[key]));
                if(!values.length)continue;
                const line=document.createElementNS(svg.namespaceURI,"polyline");
                line.setAttribute("points",values.map(p=>[6+628*p.elapsed_s/end,174-168*p[key]/(peak||1)]).join(" "));
                line.setAttribute("stroke",color);
                line.setAttribute("stroke-width","2");
                line.setAttribute("fill","none");
                svg.append(line);
                node(card,"p",s.language+" · first "+fmt(values[0][key])+" · last "+fmt(values.at(-1)[key])+" · peak "+fmt(Math.max(...values.map(v=>v[key])))).style.color=color;
            }
            node(card,"a","All intervals · 0 to "+fmt(end)+" s",{href:rows[0].raw});
        }
    }
}
