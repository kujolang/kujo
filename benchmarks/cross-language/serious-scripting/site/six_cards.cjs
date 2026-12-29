const fs = require('node:fs')
const path = require('node:path')
const { execFileSync } = require('node:child_process')
const { chromium } = require('playwright-core')
const assert = require('node:assert/strict')
const out = path.resolve(__dirname, '../output/share/public/six')
process.chdir(out)
const { rows, manifest, before, replays, control, signatures, partial } =
    JSON.parse(fs.readFileSync('data.json'))
const labels = {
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
const languages = Object.keys(labels)
const encode = (f, m) =>
    'data:' + m + ';base64,' + fs.readFileSync('../' + f).toString('base64')
const logo = encode('k.svg', 'image/svg+xml')
const font = encode('DepartureMono-Regular.woff2', 'font/woff2')
const median = (values) => values.sort((a, b) => a - b)[12]
const sum = (values) => values.reduce((a, b) => a + b, 0)
const complete = rows.every((r) => r.agent_output != null)
const runtime =
    'Intel Mac · Fresh processes · 10 runs per task<br>Go precompiled. Startup included. Median across task medians.'
const agent =
    'gpt-5.6-sol · Low effort · One trial per task and language<br>Original scores include retries. 15 s per fixture on a shared Mac.'
const cards = [
    [
        'speed',
        'Execution time',
        'Milliseconds per script · Lower is better',
        'wall_ms',
        median,
        runtime,
    ],
    [
        'memory',
        'Peak memory',
        'Peak RSS in MiB · Lower is better',
        'rss_bytes',
        median,
        runtime,
    ],
    [
        'source',
        'Source tokens',
        '25 standalone scripts · o200k_base',
        'source_tokens',
        sum,
        'Checked-in examples, including imports and formatting.<br>Source size excludes agent context, reasoning and retries.',
    ],
    ...(complete
        ? [
              [
                  'output',
                  'Output tokens',
                  'Writing 25 scripts · Includes reasoning',
                  'agent_output',
                  sum,
                  agent,
              ],
              [
                  'total',
                  'Total tokens',
                  'Input + output · Includes cached input',
                  'agent_total',
                  sum,
                  agent,
              ],
              [
                  'accuracy',
                  'First-pass solves',
                  'Correct on both fixtures · Higher is better',
                  'first',
                  sum,
                  agent,
              ],
          ]
        : []),
]
const style = `
@font-face{font-family:Departure;src:url(${font})}
*{box-sizing:border-box}body{margin:0;background:#090b0d;color:#f6f7f8;font:26px Departure;letter-spacing:-.035em;padding:55px 62px}
header,footer,.line{display:flex;align-items:center;justify-content:space-between}
img{width:62px;background:white;filter:invert(1);margin-right:18px}
b{display:flex;align-items:center;font-weight:400;font-size:42px}em{font-style:normal;border:2px solid #39414c;color:#b4bdca;padding:12px 19px;border-radius:30px;font-size:22px}
h1{font-size:76px;line-height:1.1;letter-spacing:-.06em;font-weight:400;margin:49px 0 18px}
p{margin:0;color:#b4bdca;line-height:1.5}
main{margin-top:36px}
section{border-top:2px solid #2a3036;padding:17px 0}
.line{font-size:32px}small{color:#b4bdca;font-size:22px;margin-left:auto;margin-right:24px}
.bar{height:17px;background:#1c2127;margin-top:12px}
i{display:block;height:100%;background:currentColor}
article{position:absolute;width:calc(100% - 124px);bottom:50px;font-size:22px;border-top:2px solid #39414c;padding-top:24px}
footer{margin-top:19px;color:#c2cbd7}a{color:#70efbd}
`
async function render() {
    const browser = await chromium.launch({ channel: 'chrome', headless: true })
    try {
        const page = await browser.newPage({
            viewport: { width: 1080, height: 1200 },
        })
        const files = []
        for (const [file, heading, caption, key, reduce, foot] of cards) {
            const series = languages
                .map((lang) => {
                    const data = rows.filter((r) => r.language === lang)
                    assert.equal(data.length, 25)
                    return {
                        lang,
                        was: before
                            ? reduce(
                                  before.rows
                                      .filter((r) => r.language === lang)
                                      .map((r) => r[key]),
                              ) / (key === 'rss_bytes' ? 1048576 : 1)
                            : undefined,
                        x:
                            reduce(data.map((r) => r[key])) /
                            (key === 'rss_bytes' ? 1048576 : 1),
                        solved: sum(data.map((r) => r.passed ?? 0)),
                    }
                })
                .sort((a, b) => (key === 'first' ? b.x - a.x : a.x - b.x))
            const max = Math.max(...series.map((r) => r.x))
            const lines = series
                .map(
                    ({ lang, x, solved, was }) =>
                        `<section style="color:${colors[lang]}"><div class="line">${labels[lang]}<small>${foot === agent ? solved + '/25 solved · ' : ''}${before ? 'Before ' + was.toLocaleString('en-US', { maximumFractionDigits: 2 }) + ' →' : ''}</small><span>${x.toLocaleString('en-US', { maximumFractionDigits: 2 })}${key === 'first' ? '/25' : ''}</span></div><div class="bar"><i style="width:${(100 * x) / max}%"></i></div></section>`,
                )
                .join('')
            await page.setContent(
                `<!doctype html><style>${style}</style><header><b><img src="${logo}">Kujo × 5</b><em>SERIOUS SCRIPTING / 25 TASKS</em></header><h1>${heading}</h1><p>${caption}</p><main>${lines}</main><article><p>${foot}</p><footer><a>kujolang.ai</a>Kujo main ${manifest.revision.slice(0, 8)}</footer></article>`,
            )
            await page.evaluate(() => document.fonts.ready)
            assert(
                await page.evaluate(
                    () =>
                        document.fonts.check('26px Departure') &&
                        document.querySelector('img').naturalWidth > 0 &&
                        document.documentElement.scrollWidth <= innerWidth &&
                        document
                            .querySelector('article')
                            .getBoundingClientRect().top >
                            document
                                .querySelector('main')
                                .getBoundingClientRect().bottom +
                                10,
                ),
                file,
            )
            await page.screenshot({ path: file + '.png' })
            files.push(file + '.png')
        }
        if (before) {
            const kujo = (source) => source.filter((r) => r.language === 'kujo')
            const headings = [
                ['Median time (ms)', 'wall_ms', median],
                ['Peak RSS (MiB)', 'rss_bytes', (a) => median(a) / 1048576],
                ['First pass / 25', 'first', sum],
                ['Solved / 25', 'passed', sum],
                ['Retries', 'retries', sum],
                ['Output tokens', 'agent_output', sum],
                ['Total tokens', 'agent_total', sum],
            ]
            const entries = headings
                .map(([label, k, reduce]) => {
                    const metric = (source) =>
                        reduce(kujo(source).map((r) => r[k])).toLocaleString(
                            'en-US',
                            { maximumFractionDigits: 2 },
                        )
                    return (
                        '<tr><td>' +
                        label +
                        '</td><td>' +
                        metric(before.rows) +
                        '</td><td>' +
                        metric(rows) +
                        '</td></tr>'
                    )
                })
                .join('')
            await page.setContent(`<!doctype html><style>${style}
            table{width:100%;border-collapse:collapse;font-size:32px}
            th,td{padding:19px 3px;text-align:right;border-bottom:2px solid #30383e}
            th{font-size:24px;color:#aebbc7;font-weight:400}
            td:first-child,th:first-child{text-align:left}td:last-child{color:#70efbd}
            </style><header><b><img src="${logo}">Kujo</b><em>SERIOUS SCRIPTING / 25 TASKS</em></header>
            <h1>Kujo before and after</h1><p>Same tasks · Same prompts · Fresh generations</p>
            <main><table><tr><th>Measure</th><th>Before</th><th>After</th></tr>${entries}</table></main>
            <article><p>Intel Mac · Process medians across 25 hand-written scripts<br>gpt-5.6-sol · One trial per task · All retries included</p>
            <footer><a>kujolang.ai</a>main ${before.manifest.revision.slice(0, 8)} → ${manifest.revision.slice(0, 8)}</footer></article>`)
            await page.evaluate(() => document.fonts.ready)
            assert(
                await page.evaluate(
                    () =>
                        document.documentElement.scrollWidth <= innerWidth &&
                        document.querySelector('main').getBoundingClientRect()
                            .bottom +
                            10 <
                            document
                                .querySelector('article')
                                .getBoundingClientRect().top,
                ),
            )
            await page.screenshot({ path: 'progress.png' })
            files.push('progress.png')
        }
        if (replays) {
            const ms = (x) =>
                x == null
                    ? '≥15,000'
                    : x.toLocaleString('en-US', { maximumFractionDigits: 1 })
            const labels = {
                graph: 'Graph traversal',
                primes: 'Prime counting',
                replay: 'Tape replay',
            }
            const cells = replays
                .filter((r) => r.scale === 2)
                .map(
                    (r) =>
                        '<tr><td>' +
                        labels[r.task] +
                        (r.task === 'replay' ? ' #' + r.attempt : '') +
                        '</td><td>' +
                        ms(r.before) +
                        '</td><td>' +
                        ms(r.after) +
                        '</td></tr>',
                )
                .join('')
            const count = (k) => sum(replays.map((r) => r[k + '_passes']))
            await page.setContent(`<!doctype html><style>${style}
            table{width:100%;border-collapse:collapse;font-size:33px}
            th,td{padding:20px 3px;text-align:right;border-bottom:2px solid #30383e}
            th{font-size:26px;color:#aebbc7;font-weight:400}
            td:first-child,th:first-child{text-align:left}td:last-child{color:#70efbd}
            </style><header><b><img src="${logo}">Kujo</b><em>SERIOUS SCRIPTING / REPLAY</em></header>
            <h1>Timeout recheck</h1><p>Original scripts · Larger fixture · Median ms</p>
            <main><table><tr><th>Script</th><th>Before</th><th>After</th></tr>${cells}</table>
            <p style="margin-top:32px">Both fixtures · Passed within 15 seconds</p>
            <b>${count('before')}/24 → ${count('after')}/24</b></main>
            <article><p>Intel Mac · Three runs per fixture with alternating order<br>≥15,000 means at least two runs exceeded the limit.</p>
            <footer><a>kujolang.ai</a>main ${before.manifest.revision.slice(0, 8)} → ${manifest.revision.slice(0, 8)}</footer></article>`)
            await page.evaluate(() => document.fonts.ready)
            assert(
                await page.evaluate(
                    () =>
                        document.documentElement.scrollWidth <= innerWidth &&
                        document.querySelector('main').getBoundingClientRect()
                            .bottom +
                            10 <
                            document
                                .querySelector('article')
                                .getBoundingClientRect().top,
                ),
            )
            await page.screenshot({ path: 'timeouts.png' })
            files.push('timeouts.png')
        }
        if (control) {
            const ms = (k) => median(control.map((r) => r[k])).toFixed(2)
            const entries = [
                ['Kujo before', 'before'],
                ['Kujo after', 'after'],
                ['Go binary', 'go'],
                ['go run', 'go_run'],
            ]
                .map(
                    ([name, k]) =>
                        `<tr><td>${name}</td><td>${ms(k)} ms</td><td>${control.filter((r) => r[k] === Math.min(r.go, r.go_run, r.after, r.before)).length}/25</td></tr>`,
                )
                .join('')
            await page.setContent(`<!doctype html><style>${style}
            table{width:100%;border-collapse:collapse;font-size:33px}
            th,td{padding:27px 3px;text-align:right;border-bottom:2px solid #30383e}
            th{font-size:26px;color:#aebbc7;font-weight:400}
            td:first-child,th:first-child{text-align:left}tr:nth-child(3){color:#70efbd}
            </style><header><b><img src="${logo}">Kujo × Go</b><em>SERIOUS SCRIPTING / 25 TASKS</em></header>
            <h1>From launch to exit</h1><p>Median across 25 task medians · Lower is faster</p>
            <main><table><tr><th>Command</th><th>Elapsed</th><th>Fastest</th></tr>${entries}</table>
            <p style="margin-top:36px">Kujo runs source. Go binary excludes build time.<br>go run uses a warm build cache.</p></main>
            <article><p>Intel Mac · Rotating order · 10 fresh launches per task<br>All outputs checked against identical fixtures.</p>
            <footer><a>kujolang.ai</a>main ${before.manifest.revision.slice(0, 8)} → ${manifest.revision.slice(0, 8)}</footer></article>`)
            await page.evaluate(() => document.fonts.ready)
            assert(
                await page.evaluate(
                    () =>
                        document.documentElement.scrollWidth <= innerWidth &&
                        document.querySelector('main').getBoundingClientRect()
                            .bottom +
                            10 <
                            document
                                .querySelector('article')
                                .getBoundingClientRect().top,
                ),
            )
            await page.screenshot({ path: 'go.png' })
            files.push('go.png')
        }
        if (partial) {
            const lines = languages
                .map((lang) => {
                    const s = partial.scores[lang]
                    return `<section style="color:${colors[lang]}"><div class="line">${labels[lang]}<small>${s.passed}/${partial.tasks.length} passed</small><span>${(s.input + s.output).toLocaleString('en-US')}</span></div></section>`
                })
                .join('')
            await page.setContent(`<!doctype html><style>${style}section{padding:26px 0}</style>
            <header><b><img src="${logo}">Kujo × 5</b><em>PARTIAL TRIAL · ${partial.received}/150 SCRIPTS</em></header>
            <h1>First-attempt tokens</h1><p>${partial.tasks.length} of 25 tasks with all six answers · Expanded API reference</p>
            <main>${lines}</main>
            <article><p>gpt-5.6-sol · Input + output, including cached tokens and reasoning<br>First attempts only · Full trial paused before repairs</p>
            <footer><a>kujolang.ai</a>Kujo main ${manifest.revision.slice(0, 8)}</footer></article>`)
            await page.evaluate(() => document.fonts.ready)
            assert(
                await page.evaluate(
                    () =>
                        document.documentElement.scrollWidth <= innerWidth &&
                        document.querySelector('main').getBoundingClientRect()
                            .bottom <
                            document
                                .querySelector('article')
                                .getBoundingClientRect().top,
                ),
            )
            await page.screenshot({ path: 'partial.png' })
            files.push('partial.png')
        }
        if (signatures) {
            const cells = languages
                .map((l) => {
                    const total = (set, k) =>
                        sum(
                            set
                                .filter((r) => r.language === l)
                                .map((r) => r[k]),
                        ).toLocaleString('en-US')
                    const change = (k) =>
                        total(rows, k) + ' → ' + total(signatures, k)
                    return `<tr style="color:${colors[l]}"><td>${labels[l]}</td><td>${change('first')}</td><td>${change('agent_total')}</td></tr>`
                })
                .join('')
            await page.setContent(`<!doctype html><style>${style}
            table{width:100%;border-collapse:collapse;font-size:31px}
            th,td{padding:22px 3px;text-align:right;border-bottom:2px solid #30383e}
            th{font-size:24px;color:#aebbc7;font-weight:400}
            td:first-child,th:first-child{text-align:left}
            </style><header><b><img src="${logo}">Kujo × 5</b><em>AGENT TRIAL / 25 TASKS</em></header>
            <h1>Showing return types</h1><p>Original → expanded vector API reference</p>
            <main><table><tr><th>Language</th><th>First / 25</th><th>Total tokens</th></tr>${cells}</table></main>
            <article><p>gpt-5.6-sol · One fresh trial per task per reference<br>Includes cached input, reasoning and all repairs.</p>
            <footer><a>kujolang.ai</a>Kujo main ${manifest.revision.slice(0, 8)}</footer></article>`)
            await page.evaluate(() => document.fonts.ready)
            assert(
                await page.evaluate(
                    () =>
                        document.documentElement.scrollWidth <= innerWidth &&
                        document.querySelector('main').getBoundingClientRect()
                            .bottom +
                            10 <
                            document
                                .querySelector('article')
                                .getBoundingClientRect().top,
                ),
            )
            await page.screenshot({ path: 'signatures.png' })
            files.push('signatures.png')
        }
        const rivals = languages.slice(1)
        const score = rivals
            .map((l) => {
                const pairs = rows
                    .filter((r) => r.language === l)
                    .map((r) => [
                        rows.find(
                            (k) => k.task === r.task && k.language === 'kujo',
                        ),
                        r,
                    ])
                const wins = (k) => pairs.filter(([a, b]) => a[k] < b[k]).length
                return (
                    '<tr style="color:' +
                    colors[l] +
                    '"><td>' +
                    labels[l] +
                    '</td><td>' +
                    wins('wall_ms') +
                    '</td><td>' +
                    wins('rss_bytes') +
                    '</td><td>' +
                    wins('source_tokens') +
                    '</td></tr>'
                )
            })
            .join('')
        await page.setContent(`<!doctype html><style>${style}table{width:100%;border-collapse:collapse;font-size:37px}td,th{text-align:right;padding:28px 4px;border-bottom:2px solid #30383e}th{font-size:26px;color:#aebbc7;font-weight:400}td:first-child,th:first-child{text-align:left}</style>
 <header><b><img src="${logo}">Kujo × 5</b><em>SERIOUS SCRIPTING / 25 TASKS</em></header>
 <h1>Kujo head to head</h1><p>Tasks where Kujo led each opponent, out of 25</p><main>
 <table><tr><th>Opponent</th><th>Faster</th><th>Less RSS</th><th>Fewer source<br>tokens</th></tr>${score}</table></main>
 <article><p>Intel Mac · Median time and peak RSS · 10 runs per task<br>Go precompiled. Startup included. Source uses o200k_base.</p>
 <footer><a>kujolang.ai</a>Kujo main ${manifest.revision.slice(0, 8)}</footer></article>`)
        await page.evaluate(() => document.fonts.ready)
        assert(
            await page.evaluate(
                () =>
                    document.documentElement.scrollWidth <= innerWidth &&
                    document.querySelector('main').getBoundingClientRect()
                        .bottom <
                        document
                            .querySelector('article')
                            .getBoundingClientRect().top,
            ),
        )
        await page.screenshot({ path: 'matchups.png' })
        files.push('matchups.png')
        fs.rmSync('graphics.zip', { force: true })
        execFileSync('zip', ['-qX', 'graphics.zip', ...files])
        console.log(files.length, 'cards verified')
    } finally {
        await browser.close()
    }
}
render().catch((e) => {
    console.error(e)
    process.exitCode = 1
})
