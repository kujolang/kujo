const $ = selector => document.querySelector(selector)
const chart = $('#chart')
const number = n => n.toLocaleString('en-US')
function add(parent, tag, className, text) {
  const el = document.createElement(tag)
  if (className) el.className = className
  if (text !== undefined) el.textContent = text
  parent.append(el)
  return el
}

async function load(name) {
  const response = await fetch(name)
  if (!response.ok) throw Error(name)
  const data = (await response.text()).trim()
  return name.endsWith('.jsonl') ? data.split('\n').map(line => JSON.parse(line)) : JSON.parse(data)
}

function start([cli, regex, [header, ...times], refs]) {
  let view = 'size'
  const options = {size: ['Bytes', 'KiB'], time: ['File', 'Stdin'], checks: []}
  const selection = {size: 0, time: 0}
  const tools = Object.keys(refs)
  const identities = cli.flatMap(row => row.identity.map(i => ({...i, tool: row.tool, locale: row.locale})))
  const sum = (rows,key) => rows.reduce((total,row) => total + row[key],0)
  function checks() {
    const rows = [...cli,...regex]
    $('#heading').textContent = number(sum(rows,'passed')) + ' / ' + number(sum(rows,'cases')) + ' behavior checks passed'
    $('#subtitle').textContent = 'Exact stdout, stderr and exit status across C and C.utf8'
    for (const tool of tools) {
      const group = cli.filter(r => r.tool === tool)
      if (tool === 'grep') group.push(...regex)
      const row = add(chart,'div','row')
      add(row,'div','command',tool)
      add(row,'div','bars', tool === 'grep' ? 'CLI + GNU Spencer BRE and ERE' : 'CLI comparisons')
      add(row,'div','delta',sum(group,'passed') + ' / ' + sum(group,'cases'))
    }
    add(chart,'p','identity',identities.filter(i=>i.passed).length + ' of ' + identities.length +
      ' Kujo identity checks passed. ' + identities.filter(i=>!i.same).length + ' banners differ from GNU.')
    for (const item of identities) {
      const detail = add(chart,'details')
      add(detail,'summary','',[item.tool,item.arg,'·',item.locale,item.same?'· identical':'· different'].join(' '))
      add(detail,'pre','','Kujo\n' + item.kujo + '\nGNU\n' + item.gnu)
    }
    $('#note').textContent = 'Identity checks are separate. These results cover the listed cases only. Full GNU compatibility remains unverified.'
  }

  function render() {
    chart.replaceChildren()
    if (view === 'checks') return checks()
    const size = view === 'size'
    const other = selection[view]
    const matching = times.filter(r => r.mode === (other?'stdin':'file'))
    const rows = size ? tools.map(tool => [tool, '', cli.find(r=>r.tool===tool).bytes,refs[tool].bytes]) :
      matching.map(r => {
        const [path,...args] = r.commands[0]
        if (!other) args.pop()
        return [path.split('/').pop(),args.join(' '),...r.median_ns]
      })
    $('#heading').textContent = size ? 'Executable size' : 'Median run time'
    $('#subtitle').textContent = size ? 'Full file, including headers and data' :
      header.bytes/1048576 + ' MiB · 10 paired trials · lower is faster'
    const fmt = n => size ? (other ? (n/1024).toFixed(2)+' KiB' : number(n)+' B') : (n/1e6).toFixed(2)+' ms'
    const max = Math.max(...rows.flatMap(r=>r.slice(2)))
    for (const [name,flags,k,g] of rows) {
      const row = add(chart,'div','row')
      const cmd = add(row,'div','command',name)
      if (flags) add(cmd,'small','',flags)
      const bars = add(row,'div','bars')
      for(const [brand,value] of [['Kujo',k],['GNU',g]]) {
        const bar = add(bars,'div','bar')
        bar.setAttribute('aria-label',brand + ' ' + fmt(value))
        add(add(bar,'div','rail'),'div','fill').style.width = value*100/max + '%'
        add(bar,'span','',fmt(value))
      }
      const pct = 100 * Math.abs(k-g) / Math.max(k,g)
      const delta = add(row,'div','delta',k===g?'Tie':(pct<0.1?'<0.1':pct.toFixed(1))+'%')
      if (k!==g) add(delta,'small','',(k<g?'Kujo':'GNU')+(size?' smaller':' less time'))
    }
    if (!size) {
      const details = add(chart,'details')
      add(details,'summary','','View measured ranges')
      for (const [i,run] of matching.entries()) {
        const range = group => {
          const ns = group.slice(1).map(sample=>sample[0])
          return fmt(Math.min(...ns)) + ' – ' + fmt(Math.max(...ns))
        }
        const line = add(details,'p')
        line.textContent = rows[i].slice(0,2).join(' ') + ' · Kujo ' + range(run.kujo) + ' · GNU ' + range(run.gnu)
      }
    }
    $('#note').textContent = size ?
      'Installed GNU file sizes exclude shared libraries. The Kujo builds are experimental and full GNU compatibility is unverified.' :
      'Bars start at zero and share one scale. Small gaps can reflect VM noise. See the raw samples for run-to-run variation.'
  }

  function select(key) {
    view = key
    for (const button of document.querySelectorAll('[data-view]'))
      button.setAttribute('aria-pressed',button.dataset.view === view)
    $('.legend').hidden = view === 'checks'
    const controls = $('#controls')
    controls.replaceChildren()
    options[view].forEach((label,i) => {
      const button = add(controls,'button','',label)
      button.setAttribute('aria-pressed',selection[view] === i)
      button.onclick = () => {
        selection[view] = i
        for (const b of controls.children) b.setAttribute('aria-pressed',b===button)
        render()
      }
    })
    render()
  }
  for (const button of document.querySelectorAll('[data-view]')) button.onclick = () => select(button.dataset.view)
  select(view)
}
Promise.all(['strict.jsonl','sp.jsonl','sample.jsonl','references.json'].map(load))
  .then(start).catch(() => { chart.textContent = 'Could not load the comparison. Download the raw results below.' })
