'use strict'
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
    before: '#afb9c6',
    after: '#70efbd',
    go_run: '#d1a8ff',
}
const langs = Object.keys(names)
const fmt = (x) => x.toLocaleString('en-US', { maximumFractionDigits: 2 })
const sum = (a) => a.reduce((x, y) => x + y, 0)
function median(a) {
    a = [...a].sort((x, y) => x - y)
    return (a[Math.floor(a.length / 2)] + a[Math.floor((a.length - 1) / 2)]) / 2
}
const label = (l) =>
    '<span style="color:' + colors[l] + '">' + names[l] + '</span>'
function menu(id, options, value) {
    $(id).replaceChildren(
        ...Object.entries(options).map(([v, t]) => new Option(t, v)),
    )
    if (value) $(id).value = value
}
function table(id, heads, rows, best = []) {
    const cells = (tag, values) =>
        '<tr>' +
        values
            .map(
                (v, i) =>
                    '<' +
                    tag +
                    (best[i] != null && best[i] === v ? ' class="win"' : '') +
                    '>' +
                    (typeof v === 'number' ? fmt(v) : v) +
                    '</' +
                    tag +
                    '>',
            )
            .join('') +
        '</tr>'
    $(id).innerHTML =
        '<table><thead>' +
        cells('th', heads) +
        '</thead><tbody>' +
        rows.map((r) => cells('td', r)).join('') +
        '</tbody></table>'
}
const counts = {
    source_tokens: 'Source tokens',
    source_lines: 'Lines of code',
    source_bytes: 'Source bytes',
    agent_total: 'Total agent tokens',
    agent_input: 'Input tokens',
    agent_cached: 'Cached input tokens',
    agent_output: 'Output tokens',
    agent_reasoning: 'Reasoning tokens',
    agent_text: 'Output less reasoning',
    attempts: 'Submissions',
    retries: 'Repairs',
    retry_tokens: 'Repair tokens',
    retry_output: 'Repair output tokens',
    first: 'First passes',
    passed: 'Final solves',
}
const metrics = {
    wall_ms: 'Execution time · ms',
    cpu_ms: 'CPU time · ms',
    user_ms: 'User CPU · ms',
    system_ms: 'System CPU · ms',
    rss_bytes: 'Peak memory · MiB',
}
for (const k of ['wall_ms', 'rss_bytes', 'user_ms', 'system_ms']) {
    const [title, unit] = metrics[k].split(' · ')
    for (const suffix of ['p95', 'p90', 'min', 'max', 'mad'])
        metrics[k + '_' + suffix] =
            title + ' ' + suffix.toUpperCase() + ' · ' + unit
}
Object.assign(metrics, counts)
const val = (r, k) => r[k] / (k.startsWith('rss_bytes') ? 1048576 : 1)
const total = (rows, l, k) =>
    (k in counts ? sum : median)(
        rows.filter((r) => r.language === l).map((r) => val(r, k)),
    )
const high = (k) => ['first', 'passed', 'jobs_s'].includes(k)
const distinct = (rows, key) => [...new Set(rows.map((r) => r[key]))]
const logo = new Image()
logo.src = '../k.svg'
function panel(id) {
    $(id).innerHTML =
        '<div class="charthead"><h3></h3><button type="button">Download PNG ↓</button></div><div class="plot"><canvas role="img" width="2160" height="1180"></canvas></div><div class="scroll" id="' +
        id +
        'Table"></div>'
    const canvas = $(id).querySelector('canvas')
    $(id).querySelector('button').onclick = () => {
        const a = document.createElement('a')
        a.download = canvas.dataset.file + '.png'
        a.href = canvas.toDataURL()
        a.click()
    }
}
function frame(id, file, title, subtitle, foot) {
    const canvas = $(id).querySelector('canvas')
    canvas.dataset.file = file
    canvas.setAttribute(
        'aria-label',
        title + ' · ' + subtitle + '. Exact numbers in following table.',
    )
    $(id).querySelector('h3').textContent = title
    const c = canvas.getContext('2d')
    c.setTransform(2, 0, 0, 2, 0, 0)
    function text(t, x, y, size, color = '#f4f7fa', align = 'left', max = 990) {
        c.font = size + 'px Departure'
        c.fillStyle = color
        c.textAlign = align
        c.fillText(t, x, y, max)
    }
    c.fillStyle = '#101619'
    c.fillRect(0, 0, 1080, 590)
    c.fillStyle = '#101619'
    c.fillRect(38, 30, 38, 38)
    c.filter = 'invert(1)'
    c.drawImage(logo, 38, 30, 38, 38)
    c.filter = 'none'
    text('KUJO  /  BENCHMARK CENTER', 90, 57, 20, colors.kujo)
    text(file.split('-')[0].toUpperCase(), 1040, 57, 18, '#aab8c3', 'right')
    text(title, 38, 118, 40)
    text(subtitle, 38, 156, 21, '#bbc7cf')
    c.fillStyle = '#3a454b'
    c.fillRect(38, 520, 1004, 1)
    text(foot, 38, 560, 18, '#bbc7cf')
    return { c, text }
}
function bars(id, file, title, subtitle, foot, items, larger = false) {
    const { c, text } = frame(id, file, title, subtitle, foot)
    const max = Math.max(...items.map((r) => r[2]), 1)
    items.sort((a, b) => (larger ? -1 : 1) * (a[2] - b[2]))
    items.forEach(([key, name, v], i) => {
        const y = 187 + ((i + 0.5) * 310) / items.length
        text(name, 38, y + 8, 24, colors[key], 'left', 230)
        c.fillStyle = '#253138'
        c.fillRect(275, y - 10, 565, 20)
        c.fillStyle = colors[key]
        c.fillRect(275, y - 10, (565 * v) / max, 20)
        text(fmt(v), 1040, y + 8, 24, colors[key], 'right', 180)
    })
    table(
        id + 'Table',
        ['Language or build', title],
        items.map(([k, name, v]) => [name, v]),
    )
}
function curve(id, data, options) {
    const task = $(id + 'Task').value,
        k = $(id + 'Metric').value
    const sample = data.filter((r) => r.task === task),
        levels = distinct(sample, 'level')
    const parallel = id === 'parallel'
    const rows = langs.map((l) =>
        levels.map((n) =>
            val(
                sample.find((r) => r.language === l && r.level === n),
                k,
            ),
        ),
    )
    const { c, text } = frame(
        id,
        id + '-' + task + '-' + k,
        task + ' / ' + options[k],
        parallel
            ? '8 jobs per batch · concurrent processes · 100× input'
            : 'Input multiplier · ' +
                  fmt(sample[0].input_bytes) +
                  ' bytes at 1×',
        'Median of 5 runs · 1 warmup · Intel Mac · Prebuilt Go · ' +
            (high(k) ? 'Higher' : 'Lower') +
            ' is better',
    )
    const peak = Math.max(...rows.flat())
    for (let i = 0; i <= 4; i++) {
        const y = 465 - i * 66
        c.fillStyle = '#354049'
        c.fillRect(123, y, 620, 1)
        text(fmt((peak * i) / 4), 110, y + 6, 16, '#becbd2', 'right', 92)
    }
    levels.forEach((n, i) =>
        text(
            n + (parallel ? '' : '×'),
            130 + 201 * i,
            495,
            18,
            '#becbd2',
            'center',
        ),
    )
    rows.forEach((r, j) => {
        const l = langs[j]
        c.lineWidth = j === 0 ? 4 : 2.5
        c.strokeStyle = colors[l]
        c.beginPath()
        r.forEach((v, i) => c.lineTo(130 + i * 201, 465 - (v / peak) * 264))
        c.stroke()
        r.forEach((v, i) => {
            c.beginPath()
            c.arc(130 + i * 201, 465 - (v / peak) * 264, 5, 0, 2 * Math.PI)
            c.fillStyle = colors[l]
            c.fill()
        })
        text(names[l], 800, 221 + j * 48, 21, colors[l])
        text(fmt(r.at(-1)), 1038, 221 + j * 48, 21, colors[l], 'right')
    })
    text('Final level', 1038, 187, 15, '#becbd2', 'right')
    table(
        id + 'Table',
        [
            'Language',
            ...levels.map((x) => x + (parallel ? ' workers' : '×')),
            'Last ÷ first',
        ],
        rows.map((r, j) => [label(langs[j]), ...r, fmt(r.at(-1) / r[0]) + '×']),
    )
}
function reductions(data) {
    const current = data.revision.slice(0, 8)
    const previous = data.previous.slice(0, 8)
    const cases = {
        1: '64 integers',
        10: '640 integers',
        100: '6,400 integers',
        1000: '64,000 integers',
        repeated: '64,000 · repeated',
        signed: '64,000 · signed',
        sparse: '64,000 · sparse',
    }
    const units = {
        wall: 'Median time · ms',
        memory: 'Peak RSS · MiB',
        cpu: 'CPU time · ms',
        mad: 'Time MAD · ms',
    }
    const trials = data.trials
    const { kujo, go, before } = trials.find((t) => t.case === '1000').stats
    const rank =
        1 +
        langs.filter(
            (k) =>
                trials.find((t) => t.case === '1000').stats[k].wall < kujo.wall,
        ).length
    $('reduceSummary').textContent =
        '64,000 integers · Kujo ' +
        previous +
        ' took ' +
        fmt(before.wall) +
        ' ms. ' +
        current +
        ' took ' +
        fmt(kujo.wall) +
        ' ms and ranked ' +
        rank +
        ' of 6. Go took ' +
        fmt(go.wall) +
        ' ms. Both Kujo builds ran the same script.'
    menu('reduceInput', cases, '1000')
    menu('reduceMetric', units)
    panel('reductionPlot')
    function render() {
        const key = $('reduceInput').value
        const metric = $('reduceMetric').value
        const { stats, rounds } = trials.find((t) => t.case === key)
        const list = Object.entries(stats).map(([l, measures]) => [
            l,
            l === 'before' ? 'Kujo prior' : names[l],
            measures[metric],
        ])
        bars(
            'reductionPlot',
            'reductions-' + key + '-' + metric,
            'Pair counting · ' + units[metric],
            cases[key] + ' · ' + rounds + ' measured runs each · Go prebuilt',
            'Kujo ' +
                previous +
                ' → ' +
                current +
                ' · Same sources · Includes startup, input and output',
            list,
        )
        table(
            'reductionPlotTable',
            ['Build', 'Median ms', 'MAD ms', 'CPU ms', 'Peak MiB'],
            list.map(([l, name]) => [
                name,
                stats[l].wall,
                stats[l].mad,
                stats[l].cpu,
                stats[l].memory,
            ]),
        )
    }
    $('reduceInput').onchange = render
    $('reduceMetric').onchange = render
    render()
    const suite = trials.filter((t) => t.case === 'suite')
    const slower = suite.filter(
        (t) => t.stats.kujo.wall > t.stats.before.wall,
    ).length
    $('reduceSuite').textContent =
        slower +
        ' of 25 tasks had higher median elapsed time. Two warmups and ten alternating measurements per build. Small differences can reflect host noise. Negative changes mean less elapsed time.'
    table(
        'reduceTasks',
        [
            'Script',
            previous + ' ms',
            current + ' ms',
            'Time change',
            'Prior MiB',
            'Current MiB',
        ],
        suite.map(({ task, stats: { before, kujo } }) => [
            task,
            before.wall,
            kujo.wall,
            fmt(100 * (kujo.wall / before.wall - 1)) + '%',
            before.memory,
            kujo.memory,
        ]),
    )
    $('reductions').hidden = false
    $('archiveTitle').hidden = false
}

function launch(data) {
    const suite = data.trials.filter((t) => t.case === 'suite')
    const previous = data.previous.slice(0, 8),
        current = data.revision.slice(0, 8)
    const start = suite.find((t) => t.task === 'startup').stats
    const wins = suite.filter((t) => t.stats.kujo.wall < t.stats.go.wall).length
    $('status').textContent =
        'Runtime comparison · ' +
        previous +
        ' → ' +
        current +
        ' · Six languages · Intel Mac'
    $('launchSummary').textContent =
        'Startup changed from ' +
        fmt(start.before.wall) +
        ' to ' +
        fmt(start.kujo.wall) +
        ' ms. Go took ' +
        fmt(start.go.wall) +
        ' ms. Kujo finished faster than Go on ' +
        wins +
        ' of 25 scripts.'
    const total = (l) => sum(suite.map((t) => t.stats[l].wall))
    $('suiteSummary').textContent =
        'Sum of 25 median times · Prior Kujo ' +
        fmt(total('before')) +
        ' ms · Kujo ' +
        fmt(total('kujo')) +
        ' ms · Go ' +
        fmt(total('go')) +
        ' ms. Kujo improved on ' +
        suite.filter((t) => t.stats.kujo.wall < t.stats.before.wall).length +
        ' of 25 scripts.'
    $('launchSamples').href = data.samples || 'launch.csv'
    const cases = {
        all: '25 scripts',
        ...Object.fromEntries(
            data.trials.map((t) =>
                t.case === 'suite'
                    ? [t.task, t.task]
                    : [
                          'pairs-' + t.case,
                          'Pairs · ' +
                              (Number(t.case)
                                  ? fmt(64 * Number(t.case)) + ' integers'
                                  : t.case),
                      ],
            ),
        ),
    }
    menu('launchScope', cases, 'startup')
    menu('launchMetric', {
        wall: 'Wall time',
        cpu: 'CPU time',
        memory: 'Peak RSS',
        mad: 'Wall time MAD',
    })
    panel('launchPlot')
    function render() {
        const key = $('launchScope').value,
            metric = $('launchMetric').value
        const all = key === 'all'
        const trials = all
            ? suite
            : data.trials.filter(
                  (t) =>
                      (t.case === 'suite' ? t.task : 'pairs-' + t.case) === key,
              )
        const aggregate = (lang, k) => {
            const values = trials.map((t) => t.stats[lang][k])
            return k === 'memory'
                ? Math.max(...values)
                : k === 'mad'
                  ? median(values)
                  : sum(values)
        }
        const list = Object.keys(trials[0].stats).map((l) => [
            l,
            l === 'before' ? 'Kujo prior' : names[l],
            aggregate(l, metric),
        ])
        const units = {
            wall: 'Wall time · ms',
            cpu: 'CPU time · ms',
            memory: 'Peak RSS · MiB',
            mad: 'Wall time MAD · ms',
        }
        const how = all
            ? { memory: 'Maximum of medians', mad: 'Median of MADs' }[metric] ||
              'Sum of medians'
            : 'Per process'
        bars(
            'launchPlot',
            (data.samples ? 'launch-' + current + '-' : 'launch-') +
                key +
                '-' +
                metric,
            cases[key] + ' / ' + units[metric],
            how +
                ' · ' +
                trials[0].rounds +
                ' timed runs per script · Prebuilt Go',
            'Kujo ' +
                previous +
                ' → ' +
                current +
                ' · Intel Mac · Fresh processes · Lower is better',
            list,
        )
        table(
            'launchPlotTable',
            ['Build', 'Wall ms', 'CPU ms', 'Peak MiB', 'MAD ms'],
            list.map(([l, name]) => [
                name,
                ...['wall', 'cpu', 'memory', 'mad'].map((k) => aggregate(l, k)),
            ]),
        )
    }
    $('launchScope').onchange = render
    $('launchMetric').onchange = render
    render()
    table(
        'launchTasks',
        ['Script', 'Prior ms', 'Kujo ms', 'Change', 'Go ms', 'Kujo rank / 6'],
        suite.map(({ task, stats }) => [
            task,
            stats.before.wall,
            stats.kujo.wall,
            fmt(100 * (stats.kujo.wall / stats.before.wall - 1)) + '%',
            stats.go.wall,
            1 + langs.filter((l) => stats[l].wall < stats.kujo.wall).length,
        ]),
    )
    $('launch').hidden = false
}

async function start() {
    const response = await fetch('results.json')
    if (!response.ok) throw Error('results unavailable')
    const d = await response.json()
    await Promise.all([logo.decode(), document.fonts.load('18px Departure')])
    const { rows, manifest, development: dev } = d
    const revision = manifest.revision.slice(0, 8)
    const groups = distinct(rows, 'group'),
        tasks = distinct(rows, 'task')
    const items = (fn) => langs.map((l) => [l, names[l], fn(l)])
    const summary = (id, keys, heads, fn) => {
        const data = langs.map((l) => [label(l), ...keys.map((k) => fn(l, k))])
        table(id, ['Language', ...heads], data, [
            null,
            ...keys.map((k, i) =>
                (high(k) ? Math.max : Math.min)(...data.map((r) => r[i + 1])),
            ),
        ])
    }
    $('status').textContent =
        '25 reference scripts per language · 1,500 timed launches · 3 additional suites. Runtime revision ' +
        revision +
        '.'
    $('stats').innerHTML = [
        ['wall_ms', ' ms', 'Median time'],
        ['rss_bytes', ' MiB', 'Peak memory'],
        ['source_tokens', '', 'Source tokens'],
        ['first', '/25', 'First passes'],
    ]
        .map(
            ([k, u, t]) =>
                '<div><b>' +
                fmt(total(rows, 'kujo', k)) +
                u +
                '</b>Kujo · ' +
                t +
                '</div>',
        )
        .join('')
    summary(
        'standings',
        [
            'wall_ms',
            'wall_ms_p95',
            'cpu_ms',
            'rss_bytes',
            'source_tokens',
            'agent_output',
            'agent_total',
            'first',
        ],
        [
            'Time ms',
            'P95 ms',
            'CPU ms',
            'MiB',
            'Source',
            'Output',
            'Total tokens',
            'First /25',
        ],
        (l, k) => total(rows, l, k),
    )
    for (const id of ['primary', 'scale', 'parallel', 'development', 'history'])
        panel(id)
    menu('metric', metrics)
    menu('scope', {
        all: 'All 25 tasks',
        ...Object.fromEntries(
            [...groups, ...tasks].map((t) => [
                t,
                groups.includes(t) ? t : 'Task · ' + t,
            ]),
        ),
    })
    menu('vs', Object.fromEntries(langs.slice(1).map((l) => [l, names[l]])))
    function primary() {
        const k = $('metric').value,
            g = $('scope').value,
            peer = $('vs').value
        const sample = rows.filter(
            (r) => g === 'all' || r.task === g || r.group === g,
        )
        const selected = distinct(sample, 'task')
        const qualifier = k in counts ? 'Sum' : 'Median across tasks'
        const foot =
            k.startsWith('agent') ||
            [
                'attempts',
                'retries',
                'first',
                'passed',
                'retry_tokens',
                'retry_output',
            ].includes(k)
                ? 'gpt-5.6-sol · Includes every scored attempt · One trial per task'
                : 'Kujo ' +
                  revision +
                  ' · Intel Mac · Prebuilt Go · Checked-in scripts'
        bars(
            'primary',
            'baseline-' + k + '-' + g.replace(/[^a-z0-9]/gi, '_'),
            metrics[k],
            $('scope').selectedOptions[0].text + ' · ' + qualifier,
            foot,
            items((l) => total(sample, l, k)),
            high(k),
        )
        let wins = 0,
            losses = 0
        const detail = selected.map((t) => {
            const group = sample.filter((r) => r.task === t)
            const values = langs.map((l) => total(group, l, k))
            const gap =
                (values[0] - values[langs.indexOf(peer)]) * (high(k) ? 1 : -1)
            if (gap > 0) wins++
            if (gap < 0) losses++
            return [t, ...values]
        })
        const neutral = [
            'agent_cached',
            'source_lines',
            'source_bytes',
            'source_tokens',
        ].includes(k)
        $('match').textContent =
            'Kujo ' +
            (high(k) ? 'higher' : 'lower') +
            ' on ' +
            wins +
            ' tasks · ' +
            names[peer] +
            ' ' +
            (high(k) ? 'higher' : 'lower') +
            ' on ' +
            losses +
            ' · ' +
            (selected.length - wins - losses) +
            ' tied.' +
            (neutral ? ' A smaller count is descriptive.' : '')
        table('tasks', ['Task', ...Object.values(names)], detail)
        table(
            'pairs',
            ['Rival', 'Kujo lower', 'Equal', 'Kujo higher'],
            langs
                .slice(1)
                .map((other, i) => [
                    label(other),
                    detail.filter((r) => r[1] < r[i + 2]).length,
                    detail.filter((r) => r[1] === r[i + 2]).length,
                    detail.filter((r) => r[1] > r[i + 2]).length,
                ]),
        )
        table(
            'groups',
            ['All workloads', ...Object.values(names)],
            groups.map((t) => [
                t,
                ...langs.map((l) =>
                    total(
                        rows.filter((r) => r.group === t),
                        l,
                        k,
                    ),
                ),
            ]),
        )
    }
    for (const id of ['metric', 'scope', 'vs']) $(id).onchange = primary
    primary()
    for (const id of ['scale', 'parallel']) {
        const options =
            id === 'scale'
                ? {
                      wall_ms: 'Time · ms',
                      rss_bytes: 'Peak memory · MiB',
                      user_ms: 'User CPU · ms',
                      system_ms: 'System CPU · ms',
                  }
                : { jobs_s: 'Throughput · jobs/s', batch_ms: 'Batch time · ms' }
        menu(
            id + 'Task',
            Object.fromEntries(distinct(d[id], 'task').map((t) => [t, t])),
            id === 'scale' ? 'dot' : 'dispatch',
        )
        menu(id + 'Metric', options)
        const draw = () => curve(id, d[id], options)
        $(id + 'Task').onchange = draw
        $(id + 'Metric').onchange = draw
        draw()
    }
    for (const [id, series, level, key] of [
        ['large', d.scale, 1000, 'wall_ms'],
        ['wide', d.parallel, 8, 'jobs_s'],
    ]) {
        const titles = distinct(series, 'task')
        const values = langs.map((l) => [
            label(l),
            ...titles.map(
                (t) =>
                    series.find(
                        (r) =>
                            r.level === level &&
                            r.task === t &&
                            r.language === l,
                    )[key],
            ),
        ])
        table(id, ['Language', ...titles], values, [
            null,
            ...titles.map((_, i) =>
                (high(key) ? Math.max : Math.min)(
                    ...values.map((r) => r[i + 1]),
                ),
            ),
        ])
    }
    const stages = distinct(dev, 'stage')
    const devOptions = {
        total: 'Project tokens',
        first: 'First passes',
        passed: 'Stages solved',
        repairs: 'Repairs',
        input_tokens: 'Input tokens',
        cached_input_tokens: 'Cached input',
        output_tokens: 'Output tokens',
        reasoning_output_tokens: 'Reasoning tokens',
    }
    menu('stage', Object.fromEntries(['All', ...stages].map((t) => [t, t])))
    menu('devMetric', devOptions)
    const score = (l, k, stage = 'All', source = dev) =>
        sum(
            source
                .filter(
                    (r) =>
                        r.language === l &&
                        (stage === 'All' || stage === r.stage),
                )
                .map(
                    (r) =>
                        ({
                            first: r.attempt === 1 ? r.passed : 0,
                            passed: r.passed,
                            repairs: Number(r.attempt > 1),
                            total: r.input_tokens + r.output_tokens,
                        })[k] ?? r[k],
                ),
        )
    $('devIntro').textContent =
        dev[0].model +
        ' · One evolving incident reporting CLI per language. ' +
        dev.length +
        ' submissions across 18 stages. Read correctness alongside token spend. This is a separate trial from the 25 scripts above.'
    table(
        'stages',
        ['Language', ...stages, 'First /3', 'Solved /3', 'Repairs', 'Tokens'],
        langs.map((l) => [
            label(l),
            ...stages.map((s) =>
                score(l, 'passed', s)
                    ? score(l, 'repairs', s)
                        ? 'Pass · ' + (1 + score(l, 'repairs', s)) + ' tries'
                        : 'First pass'
                    : 'Failed',
            ),
            ...['first', 'passed', 'repairs', 'total'].map((k) => score(l, k)),
        ]),
    )
    const largest = dev.reduce((a, b) =>
        a.input_tokens > b.input_tokens ? a : b,
    )
    $('contextNote').textContent =
        'The largest single input was ' +
        fmt(largest.input_tokens) +
        ' tokens (' +
        names[largest.language] +
        ', ' +
        largest.stage +
        ', attempt ' +
        largest.attempt +
        '). The median was ' +
        fmt(median(dev.map((r) => r.input_tokens))) +
        '. All reported input counts are retained, including cached context. Context variation can dominate total usage.'
    table(
        'receipts',
        [
            'Language',
            'Stage',
            'Try',
            'Result',
            'Input',
            'Cached',
            'Output',
            'Reasoning',
            'Total',
        ],
        dev.map((r) => [
            label(r.language),
            r.stage,
            r.attempt,
            r.passed ? 'Pass' : 'Fail',
            r.input_tokens,
            r.cached_input_tokens,
            r.output_tokens,
            r.reasoning_output_tokens,
            r.input_tokens + r.output_tokens,
        ]),
    )
    function development() {
        const stage = $('stage').value,
            k = $('devMetric').value
        bars(
            'development',
            'project-' + k + '-' + stage,
            devOptions[k],
            stage + ' · Incident reporting CLI · ' + dev[0].model,
            'One project per language · Up to two repairs per stage · Check solves alongside tokens',
            items((l) => score(l, k, stage)),
            high(k),
        )
    }
    $('stage').onchange = development
    $('devMetric').onchange = development
    development()
    panel('comparison')
    const control = d.pairControl
    const last = control.at(-1)
    const oldDev = d.before.development
    const previous = d.before.manifest.revision.slice(0, 8)
    $('revisionSummary').textContent =
        '64,000 integers · Pair counting moved from ' +
        fmt(last.before) +
        ' to ' +
        fmt(last.after) +
        ' ms in alternating runs. Kujo solved ' +
        score('kujo', 'passed', 'All', oldDev) +
        '/3 development stages before and ' +
        score('kujo', 'passed') +
        '/3 with the API signature and ' +
        score('kujo', 'passed', 'All', d.guided) +
        '/3 with the guide.'
    menu('delta', {
        pairs: 'Kujo pair counting · controlled',
        scale: 'Pair counting · all six',
        parallel: 'Parallel pair counting',
        passed: 'Development · stages solved',
        first: 'Development · first passes',
        total: 'Development · tokens',
        repairs: 'Development · repairs',
    })
    function compare() {
        const k = $('delta').value
        const suite = k === 'scale' || k === 'parallel'
        const project = !suite && k !== 'pairs'
        const metric = k === 'scale' ? 'wall_ms' : 'jobs_s'
        const title = project
            ? devOptions[k]
            : k === 'parallel'
              ? 'Pairs · jobs/s at 8 workers'
              : 'Pair counting · ms'
        const series =
            k === 'pairs'
                ? control.map((r) => [fmt(r.level) + '×', r.before, r.after])
                : langs.map((l) => {
                      const v = (src) =>
                          project
                              ? score(l, k, 'All', src.development)
                              : src[k].find(
                                    (r) =>
                                        r.task === 'pairs' &&
                                        r.language === l &&
                                        r.level === (k === 'scale' ? 1000 : 8),
                                )[metric]
                      return [names[l], v(d.before), v(d)]
                  })
        const desc = project
            ? 'One project per language · ' +
              dev[0].model +
              ' · All scored attempts included'
            : suite
              ? 'Separate runs · 5 measured batches or launches per setting'
              : 'Same script and inputs · 10 alternating rounds · 2 warmups'
        const { c, text } = frame(
            'comparison',
            'revision-' + k,
            title,
            previous +
                ' → ' +
                revision +
                ' · ' +
                (project
                    ? 'Incident reporting CLI'
                    : k === 'parallel'
                      ? '100× input'
                      : suite
                        ? '64,000 integers'
                        : '1× to 1,000× input'),
            desc,
        )
        const peak = Math.max(...series.flatMap((r) => r.slice(1)), 1)
        text('Before', 815, 192, 17, colors.before, 'right')
        text('After', 1035, 192, 17, colors.after, 'right')
        series.forEach(([label, a, b], i) => {
            const y = 210 + ((i + 0.5) * 294) / series.length
            text(label, 38, y + 6, 21)
            for (const [v, offset, color, x] of [
                [a, -13, colors.before, 815],
                [b, 1, colors.after, 1035],
            ]) {
                c.fillStyle = color
                c.fillRect(185, y + offset, (440 * v) / peak, 10)
                text(fmt(v), x, y + 6, 22, color, 'right')
            }
        })
        table(
            'comparisonTable',
            [k === 'pairs' ? 'Input' : 'Language', 'Before', 'After', 'Change'],
            series.map(([name, a, b]) => [name, a, b, b - a]),
        )
        $('comparisonNote').textContent =
            desc +
            '. ' +
            (project
                ? 'All languages saw the new config_flag signature. Compare solved stages before token spend.'
                : suite
                  ? 'System load may differ between campaigns. Use the alternating Kujo control to compare VM revisions.'
                  : 'Both binaries ran against identical fixtures on the same host. Lower times are better.')
    }
    $('delta').onchange = compare
    compare()
    panel('local')
    const largestLocal = d.variant.at(-1)
    $('variantNote').textContent =
        'At 64,000 integers the original script took ' +
        fmt(largestLocal.before) +
        ' ms and the local variant took ' +
        fmt(largestLocal.after) +
        ' ms. This is a separate alternating measurement on the new binary.'
    bars(
        'local',
        'implementation-pairs',
        'Pair counting · 64,000 integers',
        'Same Kujo VM · milliseconds · lower is better',
        '10 measured rounds · 2 warmups · Identical input and result · ' +
            revision,
        [
            ['before', 'Original', largestLocal.before],
            ['after', 'Local keys', largestLocal.after],
        ],
    )
    table(
        'localTable',
        ['Input', 'Original ms', 'Local keys ms', 'Speedup'],
        d.variant.map((r) => [
            r.level + '×',
            r.before,
            r.after,
            fmt(r.before / r.after) + '×',
        ]),
    )
    panel('guided')
    const guided = d.guided
    $('guideNote').textContent =
        guided[0].model +
        ' · ' +
        guided.length +
        ' independent submissions including repairs. The same three stages were repeated with a short guide to legacy configuration. These scores do not replace the signature-only trial.'
    table(
        'guidedStages',
        ['Language', ...stages, 'First /3', 'Solved /3', 'Repairs', 'Tokens'],
        langs.map((l) => [
            label(l),
            ...stages.map((s) =>
                score(l, 'passed', s, guided)
                    ? score(l, 'repairs', s, guided)
                        ? 'Repaired'
                        : 'First pass'
                    : 'Failed',
            ),
            ...['first', 'passed', 'repairs', 'total'].map((k) =>
                score(l, k, 'All', guided),
            ),
        ]),
    )
    menu('guideMetric', {
        comparison: 'All trials · stages solved',
        passed: 'Stages solved',
        first: 'First passes',
        repairs: 'Repairs',
        total: 'Tokens including repairs',
    })
    function guide() {
        const k = $('guideMetric').value
        if (k === 'comparison') {
            const { text } = frame(
                'guided',
                'guide-comparison',
                'Project stages solved',
                'One project per language · ' +
                    guided[0].model +
                    ' · Includes repairs',
                'Same fixtures and repair limit · Shared reference changed between trials',
            )
            const headings = ['Original', 'API signature', 'With guide']
            headings.forEach((t, i) =>
                text(t, 465 + 280 * i, 201, 21, '#aab8c3', 'right'),
            )
            const entries = langs.map((l, i) => {
                const a = [oldDev, dev, guided].map((s) =>
                    score(l, 'passed', 'All', s),
                )
                const y = 242 + i * 47
                text(names[l], 40, y, 24, colors[l])
                a.forEach((n, j) =>
                    text(n + ' / 3', 465 + j * 280, y, 24, colors[l], 'right'),
                )
                return [label(l), ...a]
            })
            table('guidedTable', ['Language', ...headings], entries)
            return
        }
        bars(
            'guided',
            'guide-' + k,
            'Guided trial · ' + devOptions[k],
            guided[0].model +
                ' · 3 stages per language · Same configuration guide',
            'Fresh submissions · All attempts count · Compare solved stages alongside token usage',
            items((l) => score(l, k, 'All', guided)),
            high(k),
        )
        table(
            'guidedTable',
            ['Language', 'API signature only', 'With guide'],
            langs.map((l) => [
                label(l),
                score(l, k),
                score(l, k, 'All', guided),
            ]),
        )
    }
    $('guideMetric').onchange = guide
    guide()
    const both = Object.fromEntries(
        Object.entries(metrics).filter(
            ([k]) => k in d.before.rows[0] && !(k in counts),
        ),
    )
    menu('historyMetric', {
        control: 'Archived Go control · e43d1d39',
        warm_build_ms: 'Go warm builds · ms',
        binary_bytes: 'Go binary size · MiB',
        ...both,
    })
    function history() {
        const k = $('historyMetric').value
        const keys = ['before', 'after', 'go', 'go_run']
        if (k === 'warm_build_ms' || k === 'binary_bytes') {
            const metric = $('historyMetric').selectedOptions[0].text
            const byTask = d.build.map((r) => [
                r.task,
                Number(r[k]) / (k === 'binary_bytes' ? 1048576 : 1),
            ])
            const byGroup = groups.map((g) => [
                'go',
                g,
                median(
                    byTask
                        .filter(([task]) =>
                            rows.some((r) => r.group === g && r.task === task),
                        )
                        .map((r) => r[1]),
                ),
            ])
            bars(
                'history',
                'build-' + k,
                metric,
                'Median by workload · 5 scripts per category',
                'Go 1.27.4 · One warm build per script · Excluded from execution timing',
                byGroup,
            )
            table('historyTable', ['Task', metric], byTask)
            $('historyNote').textContent =
                'Builds use the local toolchain with a warm cache. Executable size is separate from peak memory.'
        } else if (k === 'control') {
            bars(
                'history',
                'control-go',
                'Archived Go control · e43d1d39',
                'Median task time · ms · 25 tasks · Rotating launch order',
                '10 rounds · 2 warmups · Prebuilt Go and warm go run measured separately',
                keys.map((key, i) => [
                    key,
                    ['Kujo before', 'Kujo after', 'Go binary', 'go run'][i],
                    median(d.control.map((r) => r[key])),
                ]),
            )
            $('historyNote').textContent =
                'The main suite compares prebuilt Go with script execution. Median warm Go build time was ' +
                fmt(manifest.go_build_median_ms) +
                ' ms, measured separately. The control alternated four modes on matching inputs.'
        } else {
            const previous = d.before.manifest.revision.slice(0, 8)
            bars(
                'history',
                'history-' + k,
                metrics[k],
                'Kujo · Previous and current campaigns',
                'Separate runs on the same host · Sampling and system load may differ',
                [
                    ['before', previous, total(d.before.rows, 'kujo', k)],
                    ['after', revision, total(rows, 'kujo', k)],
                ],
            )
            table(
                'historyTable',
                ['Language', previous, revision, 'Change'],
                langs.map((l) => {
                    const a = total(d.before.rows, l, k),
                        b = total(rows, l, k)
                    return [names[l], a, b, b - a]
                }),
            )
            $('historyNote').textContent =
                'Change is current minus previous. These independent campaigns include host and generation variation. Use the controlled comparison for revision timing.'
        }
    }
    $('historyMetric').onchange = history
    history()
    if (d.partial)
        $('partialNote').innerHTML =
            'The expanded reference experiment stopped at ' +
            d.partial.received +
            '/150 submissions. Its ' +
            d.partial.tasks.length +
            ' matched tasks are excluded from the rankings. <a href="../six/#partial">View partial results ↗</a>'
    $('method').textContent =
        manifest.cpu +
        ' · ' +
        manifest.platform +
        ' · ' +
        Object.values(manifest.versions).join(' · ')
    const files = {
        'baseline.csv': '25-task metrics',
        'runtime.csv': 'Current runtime samples',
        'builds.csv': 'Current Go builds',
        'pairs-control.csv': 'Alternating pair control',
        'previous-development.csv': 'Previous project attempts',
        'previous-scale.csv': 'Previous scale',
        'previous-parallel.csv': 'Previous parallel',
        'scale-summary.csv': 'Scaling',
        'parallel-summary.csv': 'Concurrency',
        'development.csv': 'Project attempts',
        'guided.csv': 'Guided trial attempts',
        'local-control.csv': 'Source control',
        'scale.csv': 'Scaling samples',
        'parallel.csv': 'Parallel batches',
        '../six/samples.csv': 'Original samples',
        '../six/agents.csv': 'Agent scores',
        '../six/attempts.csv': 'Agent attempts',
        '../six/go-builds.csv': 'Go builds',
        '../six/control.csv': 'Go control',
        '../six/changes.csv': 'History',
        'results.json': 'JSON',
    }
    $('links').innerHTML = Object.entries(files)
        .map(([f, t]) => '<a download href="' + f + '">' + t + ' ↓</a>')
        .join('')
    if (d.reductions) {
        reductions(d.reductions)
        $('archiveTitle').textContent =
            'Previous six-language campaign · ' + revision
        $('status').textContent =
            'Current pair-counting trial and 25-script Kujo comparison · Historical six-language campaign below.'
    }
    if (d.launch) {
        const history = [
            d.launch,
            ...(d.launch_history || []).slice().reverse(),
        ]
        menu(
            'campaign',
            Object.fromEntries(
                history.map((c, i) => [
                    i,
                    (i ? 'Earlier' : 'Latest') +
                        ' · ' +
                        c.previous.slice(0, 8) +
                        ' → ' +
                        c.revision.slice(0, 8),
                ]),
            ),
        )
        $('campaigns').hidden = history.length < 2
        $('campaign').onchange = () =>
            launch(history[Number($('campaign').value)])
        launch(d.launch)
    }
    document.body.dataset.ready = 'yes'
}
start().catch((e) => {
    $('status').textContent = 'Could not load results. Please refresh.'
    throw e
})
