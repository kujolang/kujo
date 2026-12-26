const names = {quote:'Message pricing',filter:'Text filter',spills:'Register pressure'}
function parse(text) {
  const [header,...rows] = text.trim().split(/\r?\n/).map(l=>l.split('\t'))
  return Object.entries(names).map(([key,name])=>{
    const row = rows.find(r=>r[0]===key)
    if (!row || row.length!==header.length || row.at(-1)!=='PASS') throw Error(key)
    const values = row.slice(1,-1).map(Number)
    if (!values.every(n=>Number.isFinite(n) && n>=0)) throw Error(key)
    const r = Object.fromEntries(values.map((v,i)=>[header[i+1],v]))
    if(r.header_B+r.code_B+r.literal_B!==r.elf_B || !r.vm_per_s) throw Error(key)
    return {...r,name,ratio:r.elf_per_s/r.vm_per_s}
  })
}
const fmt = x=>x.toLocaleString('en-US',{maximumFractionDigits:2})
const metrics = [
  ['Complete executable','Bytes on disk, including headers and literals. Stack spills use memory at runtime.','elf_B',null,'B'],
  ['Warm launches per second','Higher is better. Each engine started 31 fresh processes in alternating order. Ratios use total runs divided by total elapsed time.','elf_per_s','vm_per_s','runs/s'],
  ['Cold start','Median of 11 fresh launches after requesting file cache eviction. Shared libraries and other caches may remain warm. Lower is better.','elf_cold_ms','vm_cold_ms','ms'],
  ['Compilation time','Median of 11 compiler invocations, including writing the executable. Lower is better.','compile_ms',null,'ms'],
  ['Peak resident memory','Maximum of three GNU time readings per program and engine. Lower is better.','elf_kib','vm_kib','KiB']
]
function dashboard(data) {
  const buttons = document.querySelectorAll('#metrics button')
  function show(index) {
    const [title,description,native,vm,unit] = metrics[index]
    const max = Math.max(...data.flatMap(r=>[r[native],r[vm]||0]))
    const bar = (v,label)=>`<div class="measure"><span>${label}</span><div><i style="width:${100*v/max}%"></i></div><span>${unit==='ms'?v.toFixed(3):fmt(v)} ${unit}</span></div>`
    const rows = data.map(r=>{
      const detail = [
        `${r.header_B} header + ${fmt(r.code_B)} code + ${r.literal_B} literal bytes`,
        `${r.ratio.toFixed(1)}× VM throughput`,
        `${(r.vm_cold_ms/r.elf_cold_ms).toFixed(1)}× as long on VM`,
        '',`Compiler peak ${fmt(r.compile_kib)} KiB`
      ][index]
      return `<section><h3>${r.name}<small>${detail}</small></h3>${bar(r[native],index===3?'Compiler':'Native')}${vm?bar(r[vm],'VM'):''}</section>`
    })
    document.querySelector('#results').innerHTML = `<h2>${title}</h2><p>${description}</p>${rows.join('')}`
    buttons.forEach((btn,i)=>btn.setAttribute('aria-pressed',i===index))
  }
  buttons.forEach((btn,i)=>btn.onclick=()=>show(i))
  show(0)
}
if(typeof module!=='undefined') module.exports={parse,fmt}
else fetch('phase5.tsv').then(r=>r.text()).then(parse).then(dashboard).catch(()=>{
  document.querySelector('#results').textContent='Measurements unavailable. See the verified run below.'
})
