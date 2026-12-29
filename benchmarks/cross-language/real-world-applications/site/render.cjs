// NODE_PATH=<node_modules> node render.cjs URL OUTPUTDIR
const {chromium} = require('playwright-core');
const fs = require('node:fs');
const path = require('node:path');
const assert = require('node:assert/strict');
const [, , url, dir] = process.argv;

function charts(){
    const result = [];
    for (const key of graphics) {
        const available = [...groups.values()].filter(rows=>rows.every(r=>Number.isFinite(value(r,key))));
        for (const rows of available) result.push({name:chartName(rows[0],key),key,sets:[rows]});
        if (key==="wall_ms") for (let i=0; i<available.length; i+=10)
            result.push({name:"overview-"+i,key,sets:available.slice(i,i+10)});
    }
    for(const [i,report] of window.runtimeControls.entries()){
        for(const key of ["wall_ms","rss_mib","cpu_ms"]){
            const sets=report.changes.filter(r=>r.metric===key&&/^\d\d-/.test(r.task)).map(row=>{
                const match=[...groups.values()].find(([r])=>r.app===row.task && r.n===1000 && r.c===1 && !r.seconds && r.profile==="default" && r.track==="A" || row.task.startsWith("02-")&&r.app===row.task&&r.n===10000&&r.profile==="default"&&r.track==="A");
                if(!match)throw Error("missing control "+row.task);
                return ["before","after"].map((phase,j)=>({...match[j],revision:report.revision,metrics:{[key]:{median:row[phase]}}}));
            });
            result.push({key,sets,name:"runtime-"+i+"-"+key,change:i?"HTTP dispatch":"SQLite execution",builds:report.hashes});
        }
    }
    return result;
}

async function paint({name,key,sets,change,builds}){
    const esc = s => String(s).replaceAll("&","&amp;").replaceAll("<","&lt;").replaceAll(">","&gt;");
    const height = 212+sets.length*266;
    const items = [];
    const label = (x,y,size,text,color="#f2f6f8") => {
        if(String(text).length*size*.61+x>1180) throw Error("Long label: "+text);
        items.push('<text x="'+x+'" y="'+y+'" font-size="'+size+'" fill="'+color+'">'+esc(text)+'</text>');
    };
    const rect = (x,y,w,h,color)=>items.push('<rect x="'+x+'" y="'+y+'" width="'+w+'" height="'+h+'" fill="'+color+'"/>');
    const mint="#70efbd", grey="#afbbc4", gold="#f8c678";
    rect(0,0,1200,height,"#090c0e");
    label(44,52,24,"KUJO  /  REAL-WORLD APPLICATIONS     •     VERIFIED MEDIANS",mint);
    label(44,108,34,(change?change+" · ":"")+caption(key));
    sets.forEach((rows,i)=>{
        const y=140+i*266;
        rect(40,y,1120,246,"#12181c");
        const {ratio,max,env,meta}=pair(rows,key);
        const a=rows[0];
        label(60,y+38,28,a.app.replaceAll("-"," "));
        label(890,y+38,24,change?ratio.replace("K/P","old/new"):ratio);
        label(60,y+74,20,change?"n "+a.n+"  ·  15 paired trials  ·  builds "+builds.before.slice(0,10)+" / "+builds.after.slice(0,10):meta,grey);
        rows.forEach((r,j)=>{
            const n=value(r,key);
            const color=j?gold:mint;
            label(60,y+119+j*42,24,change?(j?"After":"Before"):(j?"Python":"Kujo"),color);
            rect(190,y+100+j*42,700,19,"#252e35");
            rect(190,y+100+j*42,max?700*n/max:0,19,color);
            label(920,y+119+j*42,24,fmt(n),color);
        });
        label(60,y+198,17,change?a.kujo+" · "+a.os+" · "+a.arch:env,grey);
        label(60,y+226,17,a.date+"  /  "+(change?a.revision.slice(0,12):"VM "+a.runtime.slice(0,8)+" / suite "+a.revision.slice(0,8))+"  /  independent scale per pair",grey);
    });
    label(44,height-32,19,url,mint);
    const svg='<svg xmlns="http://www.w3.org/2000/svg" font-family="monospace" width="1200" height="'+height+'" viewBox="0 0 1200 '+height+'">'+items.join("")+'</svg>';
    const image = new Image();
    image.src = URL.createObjectURL(new Blob([svg],{type:"image/svg+xml"}));
    try {
        await image.decode();
        const canvas=document.createElement("canvas");
        canvas.width=2400;
        canvas.height=height*2;
        const ctx=canvas.getContext("2d");
        ctx.drawImage(image,0,0,canvas.width,canvas.height);
        // Index anti-aliased text into four ramps for a compact archive.
        const rgb=ctx.getImageData(0,0,canvas.width,canvas.height).data;
        const palette=[];
        for(const base of [[9,12,14],[18,24,28]]) {
            for(const ink of [[242,246,248],[112,239,189],[248,198,120],[175,187,196]]) {
                for(let i=0;i<32;i++) {
                    palette.push(...base.map((c,j)=>Math.round(c+(ink[j]-c)*i/31)));
                }
            }
        }
        const seen=new Map();
        const pixels=new Uint8Array((canvas.width+1)*canvas.height);
        const colors=new Uint32Array(rgb.buffer);
        for(let i=0;i<colors.length;i++){
            let index=seen.get(colors[i]);
            if(index===undefined){
                let best=Infinity;
                for(let j=0;j<palette.length;j+=3){
                    const distance=(palette[j]-rgb[i*4])**2+(palette[j+1]-rgb[i*4+1])**2+
                        (palette[j+2]-rgb[i*4+2])**2;
                    if(distance<best){best=distance;index=j/3}
                }
                seen.set(colors[i],index);
            }
            pixels[i+1+Math.floor(i/canvas.width)]=index;
        }
        const packed=new Response(new Blob([pixels]).stream().pipeThrough(new CompressionStream("deflate")));
        const bytes=new Uint8Array(await packed.arrayBuffer());
        let binary="";
        for(let i=0;i<bytes.length;i+=16384) binary+=String.fromCharCode(...bytes.subarray(i,i+16384));
        const png={palette,rows:btoa(binary),height:canvas.height};
        canvas.width=canvas.height=0;
        return {svg,png};
    } finally { URL.revokeObjectURL(image.src); }
}
function encode({palette,rows,height}) {
    const {crc32}=require("node:zlib");
    function u32(n) {const b=Buffer.alloc(4); b.writeUInt32BE(n); return b}
    function chunk(tag,payload=[]) {
        const body=Buffer.concat([Buffer.from(tag),Buffer.from(payload)]);
        return Buffer.concat([u32(payload.length),body,u32(crc32(body))]);
    }
    const header=Buffer.concat([u32(2400),u32(height),Buffer.from([8,3,0,0,0])]);
    return Buffer.concat([Buffer.from("89504e470d0a1a0a","hex"),chunk("IHDR",header),
        chunk("PLTE",palette),chunk("IDAT",Buffer.from(rows,"base64")),chunk("IEND")]);
}
async function run(){
    assert(url&&dir);
    fs.mkdirSync(dir,{recursive:true});
    const browser=await chromium.launch({channel:"chrome",headless:true});
    try {
        const page=await browser.newPage();
        const errors=[];
        page.on("pageerror",e=>errors.push(e.message));
        page.on("console",m=>{if(m.type()==="error")console.error(m.text())});
        page.on("response",r=>{if(r.status()>=400)errors.push(r.url())});
        await page.goto(url);
        await page.waitForFunction(()=>window.ready);
        await page.evaluate(()=>document.fonts.ready);
        for(const width of [390,1400]){
            await page.setViewportSize({width,height:900});
            await page.evaluate(()=>{
                $("filters").open=true;
                function check(){
                    if(document.documentElement.scrollWidth>innerWidth ||
                        /NaN|undefined|Infinity/.test(document.body.innerText) ||
                        [...document.querySelectorAll(".bar b,h3")].some(el=>el.scrollWidth>el.clientWidth+1))
                        throw Error("Layout at "+innerWidth+" / "+$("metric").value);
                }
                for (const key of keys) {
                    $("metric").value=key;
                    draw();
                    check();
                }
                for(const btn of $("views").children) {btn.click();check()}
                $("views").firstChild.click();
                for(const key in filters){
                    $(key).selectedIndex=1;
                    draw();
                    check();
                    if(!$("panels").children.length) throw Error("Filter "+key);
                    $(key).selectedIndex=0;
                }
                draw();
            });
        }
        const queue=await page.evaluate(charts);
        for(const card of queue) {
            assert(/^[\w.-]+$/.test(card.name));
            const {svg,png}=await page.evaluate(paint,card);
            const bytes=encode(png);
            assert(bytes.length>5000);
            await page.evaluate(async src=>{
                const img=new Image();
                img.src=src;
                await img.decode();
                if(img.width!==2400) throw Error("PNG failed");
            },"data:image/png;base64,"+bytes.toString("base64"));
            fs.writeFileSync(path.join(dir,card.name+".svg"),svg);
            fs.writeFileSync(path.join(dir,card.name+".png"),bytes);
        }
        assert.deepEqual(errors,[]);
        console.log("Desktop and mobile passed;",queue.length,"SVG and PNG pairs");
    } finally { await browser.close(); }
}
run().catch(e=>{console.error(e);process.exitCode=1});
