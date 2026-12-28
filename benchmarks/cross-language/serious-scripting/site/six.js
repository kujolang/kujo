const $ = (id) => document.getElementById(id)
const names = {
    kujo: 'Kujo',
    python: 'Python',
    go: 'Go',
    javascript: 'Node.js',
    ruby: 'Ruby',
    php: 'PHP',
}
const colors = {
    kujo: '#70efbd',
    python: '#91a7ff',
    go: '#61dafb',
    javascript: '#f3d975',
    ruby: '#ff908c',
    php: '#c6a8ff',
}
const langs = Object.keys(names)
const metrics = {
    wall_ms: 'Median time (ms)',
    wall_ms_p95: 'P95 time (ms)',
    rss_bytes: 'Peak RSS (MiB)',
    source_tokens: 'Source tokens',
    agent_output: 'Output tokens',
    agent_text: 'Output less reasoning',
    agent_reasoning: 'Reasoning tokens',
    agent_input: 'Input tokens',
    agent_cached: 'Cached input',
    agent_total: 'Input + output',
    retries: 'Retries',
    retry_tokens: 'Retry tokens',
}
const median = (values) => {
    const a = [...values].sort((x, y) => x - y)
    return (a[Math.floor(a.length / 2)] + a[Math.floor((a.length - 1) / 2)]) / 2
}
const fmt = (x, n = 0) =>
    x.toLocaleString('en-US', { maximumFractionDigits: n })
const title = (lang) =>
    `<span style="color:${colors[lang]}">${names[lang]}</span>`
const row = (cells, tag = 'td') =>
    '<tr>' + cells.map((v) => `<${tag}>${v}</${tag}>`).join('') + '</tr>'
const head = (cells) => row(cells, 'th')
const bar = (lang, v, max) =>
    `<div class="bar"><i style="background:${colors[lang]};width:${(100 * v) / Math.max(max, 0.001)}%"></i></div>`
function show({
    rows,
    manifest,
    before,
    replays,
    control,
    archive,
    signatures,
    partial,
}) {
    if (partial) {
        $('partial').hidden = false
        $('coverage').textContent =
            `Received ${partial.received}/150 scripts with both vector return types listed. Only the ${partial.tasks.length} tasks with answers from all six languages appear here.`
        $('partialTable').innerHTML =
            head([
                'Language',
                'Passed',
                'Input',
                'Output',
                'First-attempt tokens',
            ]) +
            langs
                .map((l) => {
                    const s = partial.scores[l]
                    return row([
                        title(l),
                        s.passed + '/' + partial.tasks.length,
                        fmt(s.input),
                        fmt(s.output),
                        fmt(s.input + s.output),
                    ])
                })
                .join('')
    }
    if (signatures) {
        $('signatures').hidden = false
        const columns = [
            'first',
            'passed',
            'retries',
            'agent_output',
            'agent_total',
        ]
        $('signatureTable').innerHTML =
            head([
                'Language',
                'First',
                'Solved',
                'Retries',
                'Output',
                'Total',
                'Dot attempts',
            ]) +
            langs
                .map((l) => {
                    const select = (source) =>
                        source.filter((r) => r.language === l)
                    const value = (source, k) =>
                        fmt(select(source).reduce((n, r) => n + r[k], 0))
                    const dot = (source) =>
                        select(source).find((r) => r.task === 'dot').attempts
                    return row([
                        title(l),
                        ...columns.map(
                            (k) =>
                                value(rows, k) + ' → ' + value(signatures, k),
                        ),
                        dot(rows) + ' → ' + dot(signatures),
                    ])
                })
                .join('')
    }
    if (archive === 'six-five') $('archive').href = '../six-five/'
    if (control) {
        $('driver').hidden = false
        const modes = ['before', 'after', 'go', 'go_run']
        $('control').innerHTML =
            head([
                'Script',
                'Kujo before',
                'Kujo after',
                'Go binary',
                'go run',
            ]) +
            row([
                'Median',
                ...modes.map((k) => fmt(median(control.map((r) => r[k])), 2)),
            ]) +
            control
                .map((r) => row([r.task, ...modes.map((k) => fmt(r[k], 2))]))
                .join('')
    }
    if (replays) {
        $('replays').hidden = false
        const ms = (x) => (x == null ? '≥15,000' : fmt(x, 1))
        $('fixed').innerHTML =
            head([
                'Task',
                'Attempt',
                'Scale',
                'Before (ms)',
                'Passed',
                'After (ms)',
                'Passed',
            ]) +
            replays
                .map((r) =>
                    row([
                        r.task,
                        r.attempt,
                        r.scale,
                        ms(r.before),
                        r.before_passes + '/3',
                        ms(r.after),
                        r.after_passes + '/3',
                    ]),
                )
                .join('')
    }
    const prior = new Map(
        before?.rows.map((r) => [r.language + '/' + r.task, r]),
    )
    const prev = (r) => prior.get(r.language + '/' + r.task)
    if (before) {
        $('change').hidden = $('audit').hidden = false
        $('revisions').textContent =
            'Main ' +
            before.manifest.revision.slice(0, 8) +
            ' → ' +
            manifest.revision.slice(0, 8) +
            ' · Each row compares the same tasks in the two runs.'
    }
    const complete = rows.every((r) => r.agent_output != null)
    $('build').textContent =
        'The median warm-cache Go build took ' +
        fmt(manifest.go_build_median_ms, 1) +
        ' ms across 25 programs. This time is excluded from execution scores.'
    const groups = [...new Set(rows.map((r) => r.group))]
    for (const [k, v] of Object.entries(metrics))
        if (rows[0][k] != null) $('metric').add(new Option(v, k))
    for (const g of groups) $('group').add(new Option(g, g))
    for (const l of langs.slice(1)) $('against').add(new Option(names[l], l))
    $('against').value = 'go'
    $('intro').textContent = complete
        ? 'Compare startup, memory and the tokens it took one model to write the same scripts.'
        : 'Runtime and source results are verified. Agent trials are in progress.'
    $('host').textContent =
        manifest.cpu +
        ' · ' +
        manifest.platform +
        ' · main ' +
        manifest.revision.slice(0, 8)
    $('versions').innerHTML = langs
        .map((l) => '<li>' + names[l] + ' · ' + manifest.versions[l] + '</li>')
        .join('')
    $('source').href =
        'https://github.com/kujolang/kujo/tree/' +
        manifest.revision +
        '/benchmarks/cross-language/serious-scripting/tasks'
    for (const el of document.querySelectorAll('#scorecard,#protocol,.trial'))
        el.hidden = !complete
    const cards = [
        ...(before ? ['progress'] : []),
        ...(replays ? ['timeouts'] : []),
        ...(control ? ['go'] : []),
        ...(signatures ? ['signatures'] : []),
        ...(partial ? ['partial'] : []),
        'matchups',
        'speed',
        'memory',
        'source',
        ...(complete ? ['output', 'total', 'accuracy'] : []),
    ]
    $('gallery').innerHTML = cards
        .map(
            (c) =>
                `<a href="${c}.png"><img loading="lazy" src="${c}.png" alt="${c} comparison"></a>`,
        )
        .join('')
    function draw() {
        const data = rows.filter(
            (r) => !$('group').value || r.group === $('group').value,
        )
        const metric = $('metric').value,
            op = $('against').value
        const pairs = [...new Set(data.map((r) => r.task))].map((t) =>
            Object.fromEntries(
                data.filter((r) => r.task === t).map((r) => [r.language, r]),
            ),
        )
        const v = (r) => r[metric] / (metric === 'rss_bytes' ? 1048576 : 1)
        const digits = metric.includes('ms') || metric === 'rss_bytes' ? 2 : 0
        const series = (l) => pairs.map((p) => v(p[l]))
        const totals = (l, k) => pairs.reduce((sum, p) => sum + p[l][k], 0)
        const cmp = (a, b) => pairs.filter((p) => v(p[a]) < v(p[b])).length
        const kw = cmp('kujo', op),
            ow = cmp(op, 'kujo')
        const card = (label, val) => `<div>${label}<b>${val}</b></div>`
        $('summary').innerHTML =
            card('Kujo lower', kw + '/' + pairs.length) +
            card(names[op] + ' lower', ow + '/' + pairs.length) +
            card('Tied', pairs.length - kw - ow)
        const relative = pairs.every((p) => v(p.kujo) > 0 && v(p[op]) > 0)
            ? median(pairs.map((p) => v(p[op]) / v(p.kujo)))
            : null
        $('note').textContent =
            (relative
                ? 'Median task ratio (' +
                  names[op] +
                  ' ÷ Kujo) ' +
                  fmt(relative, 3) +
                  '×. '
                : '') +
            'Lower values win the selected measure.' +
            (complete
                ? ' Check final solves before comparing token counts.'
                : '')
        const aggregate = digits ? median : (a) => a.reduce((n, x) => n + x, 0)
        const items = langs
            .map((l) => [l, aggregate(series(l))])
            .sort((a, b) => a[1] - b[1])
        if (before) {
            const tally = (l, k) =>
                pairs.reduce((n, p) => n + prev(p[l])[k], 0) +
                ' → ' +
                totals(l, k)
            $('deltas').innerHTML =
                head([
                    'Language',
                    'Before',
                    'After',
                    'Change',
                    'First pass',
                    'Retries',
                ]) +
                items
                    .map(([l, x]) => {
                        const was = aggregate(pairs.map((p) => v(prev(p[l]))))
                        const delta =
                            was === 0
                                ? x === 0
                                    ? '0%'
                                    : '—'
                                : (x > was ? '+' : '') +
                                  fmt((100 * (x - was)) / was, 2) +
                                  '%'
                        return row([
                            title(l),
                            fmt(was, digits),
                            fmt(x, digits),
                            delta,
                            tally(l, 'first'),
                            tally(l, 'retries'),
                        ])
                    })
                    .join('')
            $('change').querySelector('h2').textContent =
                'Before and after · ' + metrics[metric]
        }
        $('overall').innerHTML =
            head([
                'Language',
                '',
                (digits ? 'Median of tasks' : 'Sum') + ' · ' + metrics[metric],
                'Lowest or tied',
            ]) +
            items
                .map(([l, x]) =>
                    row([
                        title(l),
                        bar(l, x, items.at(-1)[1]),
                        fmt(x, digits),
                        pairs.filter(
                            (p) =>
                                v(p[l]) ===
                                Math.min(...Object.values(p).map(v)),
                        ).length +
                            ' / ' +
                            pairs.length,
                    ]),
                )
                .join('')
        $('explain').textContent = digits
            ? 'Each bar shows the median of the selected task measurements. Each comparison above counts tasks individually.'
            : 'Bars show the sum over all selected tasks. Ties count for each language in the last column.'
        const extra = complete ? ['agent_output', 'agent_total'] : []
        $('comparisonHelp').textContent =
            'Tasks where Kujo used less time, memory or tokens out of ' +
            pairs.length +
            ' in this selection. Source refers to the hand-written programs.' +
            (complete
                ? ' Agent counts include all graded attempts. See the scorecard for correctness.'
                : '')
        $('comparison').innerHTML =
            head([
                'Opponent',
                'Faster',
                'Time ratio',
                'Less RSS',
                'Shorter source',
                ...(complete ? ['Less output', 'Less total'] : []),
            ]) +
            langs
                .slice(1)
                .map((l) => {
                    const wins = (key) =>
                        pairs.filter((p) => p.kujo[key] < p[l][key]).length
                    return row([
                        title(l),
                        wins('wall_ms'),
                        fmt(
                            median(
                                pairs.map((p) => p[l].wall_ms / p.kujo.wall_ms),
                            ),
                            2,
                        ) + '×',
                        wins('rss_bytes'),
                        wins('source_tokens'),
                        ...extra.map(wins),
                    ])
                })
                .join('')
        $('tasks').innerHTML =
            head(['Task', ...langs.map(title)]) +
            pairs
                .map((p, i) => {
                    const vals = langs.map((l) => v(p[l]))
                    return (
                        '<tr><td><button aria-expanded="false" data-n="' +
                        i +
                        '">+ ' +
                        p.kujo.task +
                        '</button></td>' +
                        langs
                            .map(
                                (l, j) =>
                                    `<td style="--accent:${colors[l]}" class="${vals[j] === Math.min(...vals) ? 'best ' : ''}${l === op ? 'selected' : ''}">${fmt(vals[j], digits)}${complete && !digits && metric !== 'source_tokens' && !p[l].passed ? ' *' : ''}</td>`,
                            )
                            .join('') +
                        '</tr>'
                    )
                })
                .join('')
        $('tasks')
            .querySelectorAll('button')
            .forEach(
                (btn) =>
                    (btn.onclick = () => {
                        const tr = btn.closest('tr'),
                            p = pairs[btn.dataset.n],
                            open = btn.getAttribute('aria-expanded') === 'true'
                        btn.setAttribute('aria-expanded', !open)
                        btn.textContent = (open ? '+ ' : '− ') + p.kujo.task
                        if (open) {
                            tr.nextElementSibling.remove()
                            return
                        }
                        tr.insertAdjacentHTML(
                            'afterend',
                            '<tr><td colspan="7"><table>' +
                                langs
                                    .map((l) =>
                                        row([
                                            title(l),
                                            bar(
                                                l,
                                                v(p[l]),
                                                Math.max(
                                                    ...Object.values(p).map(v),
                                                ),
                                            ),
                                            ...(before
                                                ? [
                                                      'Before ' +
                                                          fmt(
                                                              v(prev(p[l])),
                                                              digits,
                                                          ),
                                                  ]
                                                : []),
                                            (before ? 'After ' : '') +
                                                fmt(v(p[l]), digits),
                                            complete
                                                ? (p[l].passed
                                                      ? 'Pass'
                                                      : 'Failed') +
                                                  ' · ' +
                                                  p[l].attempts +
                                                  ' attempts'
                                                : '',
                                        ]),
                                    )
                                    .join('') +
                                '</table></td></tr>',
                        )
                    }),
            )
        if (complete)
            $('agents').innerHTML =
                head([
                    'Language',
                    'First',
                    'Solved',
                    'Retries',
                    'Input',
                    'Reasoning',
                    'Other output',
                    'Output',
                    'Total',
                ]) +
                langs
                    .map((l) =>
                        row([
                            title(l),
                            ...[
                                'first',
                                'passed',
                                'retries',
                                'agent_input',
                                'agent_reasoning',
                                'agent_text',
                                'agent_output',
                                'agent_total',
                            ].map((k) => fmt(totals(l, k))),
                        ]),
                    )
                    .join('')
    }
    for (const id of ['group', 'metric', 'against']) $(id).onchange = draw
    draw()
}
fetch('data.json')
    .then((r) => r.json())
    .then(show)
    .catch((e) => {
        $('intro').textContent =
            'Could not load the measurements. Please reload.'
        console.error(e)
    })
