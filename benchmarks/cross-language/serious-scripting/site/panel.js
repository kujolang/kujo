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
function update() {
    if (location.hash !== '#agents') {
        draw()
        return
    }
    const data = selected()
    const total = (lang, key) =>
        formatted(
            data
                .filter((r) => r.language === lang)
                .reduce((s, r) => s + r[key], 0),
        )
    $('results').innerHTML =
        '<table><tr><th>All attempts</th><th>First pass</th><th>Solved</th><th>Retries</th><th>Input</th><th>Output</th><th>Total</th></tr>' +
        languages
            .map(
                (lang, i) =>
                    '<tr><td class="' +
                    lang +
                    '">' +
                    ['Kujo', 'Python'][i] +
                    '</td>' +
                    [
                        'first',
                        'passed',
                        'retries',
                        'agent_input',
                        'agent_output',
                        'agent_total',
                    ]
                        .map(
                            (k) =>
                                '<td>' +
                                total(lang, k) +
                                (k === 'first' || k === 'passed'
                                    ? ' / ' + data.length / 2
                                    : '') +
                                '</td>',
                        )
                        .join('') +
                    '</tr>',
            )
            .join('') +
        '</table>'
    const field = metric.value
    const cell = (r) =>
        '<td>' +
        formatted(r[field]) +
        '<small>' +
        (r.passed ? 'Pass' : 'Failed') +
        ' · ' +
        r.attempts +
        (r.attempts === 1 ? ' try' : ' tries') +
        '</small></td>'
    const bars = (a, b) =>
        [a, b]
            .map(
                (r) =>
                    '<i class="' +
                    r.language +
                    '" style="width:' +
                    (100 * r[field]) / Math.max(1, a[field], b[field]) +
                    '%"></i>',
            )
            .join('')
    $('chart').innerHTML = groups
        .filter((g) => data.some((r) => r.group === g))
        .map(
            (g) =>
                '<h2>' +
                g +
                '</h2><table><tr><th>Task</th><th></th><th class=kujo>Kujo</th><th class=python>Python</th><th>P/K</th></tr>' +
                data
                    .filter((r) => r.group === g && r.language === 'kujo')
                    .map((a) => {
                        const b = data.find(
                            (r) => r.task === a.task && r.language === 'python',
                        )
                        return (
                            '<tr><td>' +
                            a.task +
                            '</td><td>' +
                            bars(a, b) +
                            '</td>' +
                            cell(a) +
                            cell(b) +
                            '<td>' +
                            (a[field]
                                ? (b[field] / a[field]).toFixed(2) + '×'
                                : '—') +
                            '</td></tr>'
                        )
                    })
                    .join('') +
                '</table>',
        )
        .join('')
}
function switchView() {
    const agent = location.hash === '#agents'
    $('agents').setAttribute('aria-pressed', agent)
    $('runtime').setAttribute('aria-pressed', !agent)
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
