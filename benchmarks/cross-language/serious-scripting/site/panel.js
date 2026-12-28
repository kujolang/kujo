const $ = (id) => document.getElementById(id)
const costMetrics = {
    agent_output: 'Output tokens',
    agent_total: 'Input + output tokens',
    agent_input: 'Input tokens',
    agent_cached: 'Cached input tokens',
    agent_reasoning: 'Reasoning output tokens',
    agent_text: 'Output excluding reasoning',
    retry_output: 'Retry output tokens',
    retry_tokens: 'Retry input + output',
    attempts: 'Attempts',
    retries: 'Retries',
}
const languages = ['kujo', 'python']
const formatted = (x) => x.toLocaleString('en-US')
const selected = () =>
    rows.filter((r) => group.value === 'All' || group.value === r.group)
const measureAt = (row, period) => (period === 'after' ? row.after : row)
const periods = ['before', 'after']
const label = { kujo: 'Kujo', python: 'Python' }
const signed = (n) => (n > 0 ? '+' : '') + formatted(n)
function update() {
    const comparing =
        location.hash === '#agents' && $('period').value === 'compare'
    $('chart').classList.toggle('compare', comparing)
    if (location.hash !== '#agents') {
        $('note').textContent = ''
        draw()
        return
    }
    const data = selected()
    const count = data.length / 2
    const total = (lang, period, key) =>
        data
            .filter((r) => r.language === lang)
            .reduce((sum, r) => sum + measureAt(r, period)[key], 0)
    $('highlights').innerHTML = [
        ['First pass', 'first'],
        ['Retries', 'retries'],
        ['Output tokens', 'agent_output'],
    ]
        .map(([title, key]) => {
            const pair = (lang) =>
                periods
                    .map(
                        (p) =>
                            formatted(total(lang, p, key)) +
                            (key === 'first' ? '/' + count : ''),
                    )
                    .join(' → ')
            return `<div><small>${title}</small><b class="kujo">${pair('kujo')}</b><small>Python ${pair('python')}</small></div>`
        })
        .join('')
    const delta = (key) =>
        total('kujo', 'after', key) - total('python', 'after', key)
    const output = total('python', 'after', 'agent_output')
    const campaignDelta = (key) =>
        total('kujo', 'after', key) - total('kujo', 'before', key)
    const relative = output
        ? ((100 * Math.abs(delta('agent_output'))) / output).toFixed(1) +
          '% ' +
          (delta('agent_output') < 0 ? 'fewer' : 'more')
        : ''
    $('comparison-summary').textContent =
        (output && delta('agent_output')
            ? 'Kujo used ' +
              relative +
              ' output tokens than Python in the new trial. '
            : '') +
        'Including input, the Kujo difference versus Python was ' +
        signed(delta('agent_total')) +
        ' tokens. ' +
        'Compared with its previous run, Kujo input changed by ' +
        signed(campaignDelta('agent_input')) +
        ' and output by ' +
        signed(campaignDelta('agent_output')) +
        '.'
    const fields = [
        'first',
        'passed',
        'retries',
        'agent_input',
        'agent_output',
        'agent_total',
    ]
    $('results').innerHTML =
        '<table><tr><th>Trial</th><th>First</th><th>Solved</th><th>Retries</th><th>Input</th><th>Output</th><th>Total</th></tr>' +
        languages
            .map((lang) =>
                periods
                    .map(
                        (p) =>
                            `<tr><td class="${lang}">${label[lang]} ${p}</td>` +
                            fields
                                .map(
                                    (k) =>
                                        `<td>${formatted(total(lang, p, k))}</td>`,
                                )
                                .join('') +
                            '</tr>',
                    )
                    .join(''),
            )
            .join('') +
        '</table>'
    const field = metric.value
    const period = $('period').value
    const cell = (r) =>
        `<td>${formatted(r[field])}<small>${r.passed ? 'Pass' : 'Failed'} · ${r.attempts} ${r.attempts === 1 ? 'try' : 'tries'}</small></td>`
    const change = (r) =>
        `<td class="${r.language}">${formatted(r[field])} → ${formatted(r.after[field])}<span class="delta">Δ ${signed(r.after[field] - r[field])}</span><small>${r.passed ? 'Pass' : 'Failed'} → ${r.after.passed ? 'Pass' : 'Failed'}</small></td>`
    const pairRow = (k, p) => {
        if (comparing)
            return `<tr><td>${k.task}</td>${change(k)}${change(p)}</tr>`
        const a = measureAt(k, period),
            b = measureAt(p, period)
        const bars = [a, b]
            .map(
                (r) =>
                    `<i class="${r.language}" style="width:${(100 * r[field]) / Math.max(1, a[field], b[field])}%"></i>`,
            )
            .join('')
        return `<tr><td>${k.task}</td><td>${bars}</td>${cell(a)}${cell(b)}<td>${a[field] ? (b[field] / a[field]).toFixed(2) + '×' : '—'}</td></tr>`
    }
    const head = comparing
        ? '<th>Task</th><th class="kujo">Kujo</th><th class="python">Python</th>'
        : '<th>Task</th><th></th><th class="kujo">Kujo</th><th class="python">Python</th><th>P/K</th>'
    $('chart').innerHTML = groups
        .filter((g) => data.some((r) => r.group === g))
        .map(
            (g) =>
                `<h2>${g}</h2><table><tr>${head}</tr>` +
                data
                    .filter((r) => r.group === g && r.language === 'kujo')
                    .map((r) =>
                        pairRow(
                            r,
                            data.find(
                                (p) =>
                                    p.task === r.task &&
                                    p.language === 'python',
                            ),
                        ),
                    )
                    .join('') +
                '</table>',
        )
        .join('')
    $('note').textContent = comparing
        ? 'Δ shows after minus before. Both values include all submitted attempts.'
        : ''
}
$('period').onchange = update
function switchView() {
    const agent = location.hash === '#agents'
    $('agents').setAttribute('aria-pressed', agent)
    $('runtime').setAttribute('aria-pressed', !agent)
    document.querySelector('header p').hidden = agent
    $('agent-panel').hidden = !agent
    $('runtime-panel').hidden = agent
    metric.replaceChildren()
    for (const [k, v] of Object.entries(agent ? costMetrics : metrics))
        metric.add(new Option(v, k))
    update()
}
$('agents').onclick = () => (location.hash = 'agents')
$('runtime').onclick = () => (location.hash = 'runtime')
metric.onchange = group.onchange = update
const cards = [
    'efficiency',
    'changes',
    'after-authoring',
    ...groups.map((_, i) => 'change-' + (i + 1)),
    'overview',
    'source',
    'authoring',
    'preview',
    ...['time', 'memory', 'agent'].flatMap((kind) =>
        groups.map((_, i) => kind + '-' + (i + 1)),
    ),
]
document.body.insertAdjacentHTML(
    'beforeend',
    '<details id="gallery"><summary>Shareable graphics · PNG</summary><div id="cards">' +
        cards
            .map(
                (name) =>
                    '<a href="' +
                    name +
                    '.png" download><img loading="lazy" alt="' +
                    name +
                    '" src="' +
                    name +
                    '.png">' +
                    name +
                    '</a>',
            )
            .join('') +
        '</div></details>',
)
document.querySelector('a[href="#gallery"]').onclick = (e) => {
    e.preventDefault()
    $('gallery').open = true
    $('gallery').scrollIntoView()
}
window.onhashchange = switchView
switchView()
