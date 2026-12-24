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

function start([cli, regex, [header, ...times], refs, hosted, local, suites, mappedHosted, mappedLocal, smallHosted, smallLocal, previousHosted, previousLocal, previousSuites]) {
  const leads = run => run.rows.filter(r => r.median_ns[1] < r.median_ns[2]).length
  const outcomes = suites.flatMap(s => Object.values(s.tests))
  const failures = outcomes.filter(r => r[1] === 'FAIL').length
  const errors = outcomes.filter(r => r[1] === 'ERROR').length
  const skipped = outcomes.filter(r => r[1] === 'SKIP').length
  $('.intro p').textContent = 'Kujo led ' + leads(hosted) + ' of 10 timing medians on GitHub and ' +
    leads(local) + ' of 10 locally. The upstream suites found ' + failures + ' failures, ' + errors + ' errors and ' + skipped + ' skips. These tools are experimental.'
  let view = 'time'
  const machine = $('#machine')
  const revision = $('#revision')
  machine.onchange = () => {
    if (machine.value !== 'published' && revision.disabled) revision.value = '1'
    render()
  }
  revision.onchange = render
  const options = {size: ['Bytes', 'KiB'], time: ['File', 'Stdin'], checks: [], suites: []}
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
    $('#note').textContent = 'Identity checks are separate. These results cover the listed cases only. The GNU suites found additional failures.'
  }

  function showSuites() {
    $('#heading').textContent = 'GNU test results'
    $('#subtitle').textContent = 'Full default check targets · includes supporting libraries and other tools'
    const regressions = previousSuites.flatMap(previous => {
      const now = suites.find(s => s.name === previous.name).tests
      return Object.entries(previous.tests)
        .filter(([,r]) => r[0] === 'PASS' && ['FAIL','ERROR'].includes(r[1]))
        .map(([name]) => now[name])
    })
    const fixed = regressions.filter(([control,current]) => control === 'PASS' && current === 'PASS').length
    add(chart,'p','identity',fixed+' of '+regressions.length+' previous failures or errors now pass in both runs.')
    for (const suite of suites) {
      const results = Object.entries(suite.tests)
      add(chart,'h3','',suite.name)
      const table=add(chart,'table')
      const head=add(table,'tr')
      for(const label of ['Outcome','GNU control','With Kujo']) add(head,'th','',label)
      for(const label of ['PASS','FAIL','SKIP','XFAIL','XPASS','ERROR','MISSING']) {
        const counts=[0,1].map(i=>results.filter(([,pair])=>pair[i]===label).length)
        if (!counts.some(Boolean)) continue
        const row=add(table,'tr',label==='FAIL'?'danger':'')
        add(row,'td','',label)
        for(const n of counts) add(row,'td','',n)
      }
      const lost=results.filter(([,r])=>r[0]==='PASS'&&['FAIL','ERROR'].includes(r[1]))
      const details=add(chart,'details')
      add(details,'summary','',lost.length+' GNU passes became failures or errors')
      add(details,'pre','',lost.map(([name])=>name).join('\n') || 'None')
      const all=add(chart,'details')
      add(all,'summary','','All '+results.length+' outcomes')
      add(all,'pre','',results.map(([name,pair])=>pair.join(' → ')+'  '+name).join('\n'))
    }
    $('#note').textContent='The two grep version checks expect GNU’s version number and a PCRE2 usage claim. Kujo uses its own engine. Package totals include unrelated tests. A skip leaves behavior unverified.'
  }

  function render() {
    chart.replaceChildren()
    $('#filter').hidden = view !== 'time'
    if (view === 'checks') return checks()
    if (view === 'suites') return showSuites()
    const size = view === 'size'
    const other = selection[view]
    const published = machine.value === 'published'
    revision.disabled = published
    if (published) revision.value = '0'
    const index = Number(revision.value)
    const data = {hosted,local,mappedHosted,mappedLocal,smallHosted,smallLocal,previousHosted,previousLocal}[machine.value] || local
    const trialRows = published ? times : data.rows.map(r=>({
      mode:r.mode,commands:[[r.tool,...r.args]],
      median_ns:[r.median_ns[index],r.median_ns[2]],
      kujo:[null,...r.samples.map(values=>[values[index]])],
      gnu:[null,...r.samples.map(values=>[values[2]])],
      wins:r.paired_wins[index]
    }))
    const wins=trialRows.filter(r=>r.median_ns[0]<r.median_ns[1]).length
    $('#wins').textContent=wins+' / 10 lower Kujo medians'
    const matching = trialRows.filter(r => r.mode === (other?'stdin':'file'))
    const rows = size ? tools.map(tool => [tool, '', cli.find(r=>r.tool===tool).bytes,refs[tool].bytes]) :
      matching.map(r => {
        const [path,...args] = r.commands[0]
        if (!other) args.pop()
        return [path.split('/').pop(),args.join(' '),...r.median_ns]
      })
    $('#heading').textContent = size ? 'Executable size' : 'Median run time'
    $('#subtitle').textContent = size ? 'Full file, including headers and data' :
      header.bytes/1048576 + ' MiB · '+(published?10:18)+' trials · each pair scaled from zero'
    const fmt = n => size ? (other ? (n/1024).toFixed(2)+' KiB' : number(n)+' B') : (n/1e6).toFixed(2)+' ms'
    const max = Math.max(...rows.flatMap(r=>r.slice(2)))
    for (const [rowIndex,[name,flags,k,g]] of rows.entries()) {
      const row = add(chart,'div','row')
      const cmd = add(row,'div','command',name)
      if (flags) add(cmd,'small','',flags)
      const bars = add(row,'div','bars')
      for(const [brand,value] of [['Kujo',k],['GNU',g]]) {
        const bar = add(bars,'div','bar')
        bar.setAttribute('aria-label',brand + ' ' + fmt(value))
        add(add(bar,'div','rail'),'div','fill').style.width = value*100/(size ? max : Math.max(k,g)) + '%'
        add(bar,'span','',fmt(value))
      }
      const pct = 100 * Math.abs(k-g) / Math.max(k,g)
      const delta = add(row,'div','delta',k===g?'Tie':(pct<0.1?'<0.1':pct.toFixed(1))+'%')
      if (k!==g) add(delta,'small','',(k<g?'Kujo':'GNU')+(size?' smaller':' less time'))
      if (!size && !published) add(delta,'small','',matching[rowIndex].wins+'/18 Kujo wins')
    }
    if (!size) {
      const details = add(chart,'details')
      add(details,'summary','','Measured ranges and paired wins')
      for (const [i,run] of matching.entries()) {
        const range = group => {
          const ns = group.slice(1).map(sample=>sample[0])
          return fmt(Math.min(...ns)) + ' – ' + fmt(Math.max(...ns))
        }
        const line = add(details,'p')
        line.textContent = rows[i].slice(0,2).join(' ') + ' · Kujo ' + range(run.kujo) + ' · GNU ' + range(run.gnu) + (published?'':' · Kujo faster in '+run.wins+'/18 pairs')
      }
    }
    $('#note').textContent = size ?
      'Latest local binaries. GNU sizes exclude shared libraries. Kujo grep includes its Unicode tables. Full GNU compatibility remains unverified.' :
      (published?'Historical result. ':'Wins count individual pairs. ') +
      'A lower median can occur with fewer pair wins. Small gaps can reflect host load.' +
      (!published && data.rows.some(r=>!r.same_gnu)?' This runner used the same GNU versions but different coreutils binary hashes.':'')
  }

  function select(key) {
    view = key
    for (const button of document.querySelectorAll('[data-view]'))
      button.setAttribute('aria-pressed',button.dataset.view === view)
    $('.legend').hidden = !['size','time'].includes(view)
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
Promise.all(['verification/new.jsonl','verification/regex.jsonl','sample.jsonl','verification/references.json','verification/hosted.json','verification/local.json','verification/suites.json','verification/mapped-hosted.json','verification/mapped-local.json','verification/small-hosted.json','verification/small-local.json','verification/previous-hosted.json','verification/previous-local.json','verification/previous-suites.json'].map(load))
  .then(start).catch(() => { chart.textContent = 'Could not load the comparison. Download the raw results below.' })
