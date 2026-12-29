// Render the same paired measurements as the dashboard, using the utility series artwork.
const { chromium } = require('playwright-core')
const fs = require('node:fs')
const { execFileSync } = require('node:child_process')
const assert = require('node:assert/strict')
const path = require('node:path')
process.chdir(path.resolve(__dirname, '../output/share/public'))
const asset = (file, mime) =>
    'data:' + mime + ';base64,' + fs.readFileSync(file).toString('base64')
const logo = asset('k.svg', 'image/svg+xml')
const font = asset('DepartureMono-Regular.woff2', 'font/woff2')
const css = `
@font-face{font-family:Departure;src:url(${font}) format('woff2')}
*{box-sizing:border-box}
body{margin:0;background:#090b0d;color:#f6f7f8;font:26px Departure;letter-spacing:-.035em;padding:56px 62px}
header,footer,aside,.bar,.key,section div{display:flex;align-items:center;justify-content:space-between}
img{width:64px;height:64px;filter:invert(1);background:white;margin-right:17px}
b{font-weight:400;display:flex;align-items:center;font-size:46px}
aside{color:#b4bdca;font-size:23px;letter-spacing:.01em;border:2px solid #39414c;border-radius:50px;padding:10px 20px}
h1{font-size:76px;line-height:1.12;font-weight:400;margin:49px 0 16px;letter-spacing:-.065em}
p{color:#b0b8c3;margin:0;line-height:1.45}
.key{margin:35px 0 18px;justify-content:flex-start;gap:36px}
.key span:before{content:'';display:inline-block;width:20px;height:20px;margin-right:12px;background:currentColor}
em{font-style:normal;margin-left:auto;color:#adb6c1;font-size:23px}
.k{color:#70efbd}.p{color:#91a7ff}
section{border-top:2px solid #2a3036;padding:16px 0}
section header{font-size:30px;margin-bottom:10px}
.bar{margin-top:7px;font-size:24px}
.bar div{width:75%;background:#1c2127;height:21px}
i{height:100%;background:currentColor}
article{position:absolute;bottom:49px;width:calc(100% - 124px);border-top:2px solid #39414c;padding-top:23px}
article p,footer{font-size:22px;line-height:1.45}
footer{margin-top:18px}
strong{font-size:118px;font-weight:400;letter-spacing:-.08em}
.overview{margin-top:36px}
.overview section{display:flex;align-items:center;gap:40px;padding:32px 0}
.overview section div{display:block}.overview p{font-size:25px}
.overview header{font-size:35px}
.shift{display:grid;grid-template-columns:200px 1fr 300px;align-items:center;margin:6px 0}
.shift .track{height:14px;background:#1c2127;position:relative}
.track i{position:absolute;height:100%;left:0}
.track b{position:absolute;top:-4px;height:22px;width:4px;background:#fff}
.shift>span:last-child{text-align:right}
.shift>span{font-size:24px}
.changes section{padding:11px 0}
.changes section header{font-size:28px;margin-bottom:8px}
.changes .key{margin:28px 0 20px;font-size:23px}
`
const revision = fs
    .readFileSync('index.html', 'utf8')
    .match(/commit\/([a-f0-9]{40})/)[1]
    .slice(0, 8)
const runtime =
    '10 runs per script · Fresh processes include startup.<br>Intel Mac · Kujo main ' +
    revision +
    ' · CPython 3.10.5'
const agent =
    'gpt-5.6-sol · One trial per language and task · Up to 2 retries.<br>Includes failed attempts. Asterisk marks an unsolved task.'
const fmt = (n) => n.toLocaleString('en-US')
const title = (label, sub) => '<h1>' + label + '</h1><p>' + sub + '</p>'
const key = (unit) =>
    '<div class="key"><span class="k">Kujo</span><span class="p">Python</span><em>' +
    unit +
    '</em></div>'
const bar = (x, y, c, label) =>
    '<div class="bar ' +
    c +
    '"><div><i style="width:' +
    (100 * x) / Math.max(x, y, 1) +
    '%"></i></div>' +
    label +
    '</div>'
// The vertical tick is the baseline. Each pair shares a scale.
function changeRow(label, before, after, statuses = ['', '']) {
    const peak = Math.max(1, ...before, ...after)
    return (
        '<section><header>' +
        label +
        '</header>' +
        ['Kujo', 'Python']
            .map(
                (lang, i) =>
                    `<div class="shift ${i ? 'p' : 'k'}"><span>${lang}${statuses[i]}</span><div class="track"><i style="width:${(after[i] * 100) / peak}%"></i><b style="left:${(before[i] * 100) / peak}%"></b></div><span>${fmt(before[i])} → ${fmt(after[i])}</span></div>`,
            )
            .join('') +
        '</section>'
    )
}
const changeKey =
    '<div class="key">White tick = before <em>Bar = after · Scale per pair</em></div>'
const changeFoot =
    'gpt-5.6-sol · 1 trial · Kujo --typed-builtins · Updated reference<br>Includes retries. New sessions for both languages.'
function compare(label, a, b, format = fmt, note = '', marks = ['', '']) {
    return (
        '<section><header>' +
        label +
        '<em>' +
        note +
        '</em></header>' +
        bar(a, b, 'k', format(a) + marks[0]) +
        bar(b, a, 'p', format(b) + marks[1]) +
        '</section>'
    )
}
const line = (num, label, detail) =>
    '<section><strong class="k">' +
    num +
    '</strong><div><header>' +
    label +
    '</header><p>' +
    detail +
    '</p></div></section>'
async function render() {
    const browser = await chromium.launch({ channel: 'chrome', headless: true })
    try {
        const page = await browser.newPage()
        const files = []
        async function card(
            name,
            badge,
            body,
            note,
            width = 1080,
            height = 1350,
        ) {
            await page.setViewportSize({ width, height })
            await page.setContent(`<!doctype html><meta charset=utf-8><style>${css}</style>
        <header><b><img src="${logo}">Kujo × Python</b><aside>${badge}</aside></header>
        <main>${body}</main><article><p>${note}</p>
        <footer><span class=k>kujolang.ai</span><span>Serious scripting / 25 tasks</span></footer></article>`)
            await page.evaluate(() => document.fonts.ready)
            const fit = await page.evaluate(
                () =>
                    document.fonts.check('26px Departure') &&
                    document.querySelector('img').naturalWidth > 0 &&
                    document.documentElement.scrollWidth <= innerWidth &&
                    document.querySelector('article').getBoundingClientRect()
                        .top -
                        document.querySelector('main').getBoundingClientRect()
                            .bottom >=
                        8,
            )
            assert(fit, name + ' layout')
            await page.screenshot({ path: name + '.png' })
            files.push(name + '.png')
        }
        const rows = JSON.parse(
            fs
                .readFileSync('index.html', 'utf8')
                .split('const rows=')[1]
                .split(';\n')[0],
        )
        const pairs = rows
            .filter((r) => r.language === 'kujo')
            .map((k) => [
                k,
                rows.find((p) => p.task === k.task && p.language === 'python'),
            ])
        assert.equal(pairs.length, 25)
        const groups = [...new Set(pairs.map(([k]) => k.group))]
        const wins = (field) =>
            pairs.filter(([k, p]) => k[field] < p[field]).length
        const sum = (set, field) =>
            [0, 1].map((i) => set.reduce((s, pair) => s + pair[i][field], 0))
        const losses = (field) =>
            pairs
                .filter(([k, p]) => k[field] > p[field])
                .map(([k]) => k.task)
                .join(', ')
        const times = wins('wall_ms'),
            rss = wins('rss_bytes')
        const [ks, ps] = sum(pairs, 'source_tokens')
        await card(
            'overview',
            'LOCAL RUN',
            title('Serious scripting', '25 paired scripts on one Intel Mac') +
                '<div class="overview">' +
                line(
                    times + '/25',
                    'Lower median time',
                    'Python led on ' + losses('wall_ms'),
                ) +
                line(
                    rss + '/25',
                    'Lower peak memory',
                    'Python led on ' + losses('rss_bytes'),
                ) +
                line(
                    wins('source_tokens') + '/25',
                    'Shorter Kujo source',
                    fmt(ks) + ' vs ' + fmt(ps) + ' source tokens',
                ) +
                '</div>',
            runtime,
        )
        await card(
            'preview',
            'LOCAL RUN',
            title(
                'Faster on ' + times + ' of 25 tasks',
                'Kujo had lower median wall time. Python led on prime counting.',
            ),
            runtime,
            1200,
            630,
        )
        await card(
            'source',
            'REFERENCE SCRIPTS',
            title('Source tokens', 'Checked-in scripts grouped by workload') +
                key('o200k_base') +
                groups
                    .map((g) =>
                        compare(
                            g,
                            ...sum(
                                pairs.filter(([k]) => k.group === g),
                                'source_tokens',
                            ),
                        ),
                    )
                    .join(''),
            fmt(ks) +
                ' Kujo vs ' +
                fmt(ps) +
                ' Python tokens across 25 scripts.<br>Source size excludes agent prompts, reasoning and retries.',
        )
        for (const [i, g] of groups.entries()) {
            const selected = pairs.filter(([k]) => k.group === g)
            for (const [field, unit, label, div] of [
                ['wall_ms', 'Median time · ms', 'time', 1],
                ['rss_bytes', 'Median peak RSS · MiB', 'memory', 1048576],
            ]) {
                await card(
                    label + '-' + (i + 1),
                    '0' + (i + 1) + ' / 05',
                    title(g, 'Five scripts · Lower values are better') +
                        key(unit) +
                        selected
                            .map(([k, p]) =>
                                compare(
                                    k.task,
                                    k[field] / div,
                                    p[field] / div,
                                    (v) => v.toFixed(2),
                                ),
                            )
                            .join(''),
                    runtime,
                )
            }
            if (rows[0].agent_output != null) {
                await card(
                    'agent-' + (i + 1),
                    'BEFORE 0' + (i + 1) + ' / 05',
                    title(g, 'Agent output including reasoning and retries') +
                        key('Output tokens') +
                        selected
                            .map(([k, p]) =>
                                compare(
                                    k.task,
                                    k.agent_output,
                                    p.agent_output,
                                    fmt,
                                    'Attempts ' +
                                        k.attempts +
                                        ' / ' +
                                        p.attempts,
                                    [k, p].map((r) => (r.passed ? '' : '*')),
                                ),
                            )
                            .join(''),
                    agent,
                )
            }
        }
        if (rows[0].agent_output != null) {
            await card(
                'authoring',
                'BEFORE',
                title(
                    'Writing 25 scripts',
                    'Same model and reference for both languages',
                ) +
                    key('All attempts') +
                    [
                        ['First-pass solves', 'first'],
                        ['Final solves', 'passed'],
                        ['Attempts', 'attempts'],
                        ['Output tokens', 'agent_output'],
                        ['Input + output tokens', 'agent_total'],
                    ]
                        .map(([title, field]) =>
                            compare(title, ...sum(pairs, field)),
                        )
                        .join(''),
                'gpt-5.6-sol · One trial per task · Up to 2 retries.<br>Totals include Codex context, cached input and failed attempts.',
            )
        }
        const afterPairs = pairs.map((pair) => pair.map((r) => r.after))
        await card(
            'efficiency',
            'TOKEN BREAKDOWN',
            title(
                'Writing 25 scripts',
                'Output tokens by component · Including retries',
            ) +
                '<div class="changes">' +
                changeKey +
                [
                    ['Output excluding reasoning', 'agent_text'],
                    ['Reasoning tokens', 'agent_reasoning'],
                    ['Retry output (subset)', 'retry_output'],
                    ['Total output', 'agent_output'],
                    ['First-pass solves', 'first'],
                ]
                    .map(([caption, field]) =>
                        changeRow(
                            caption,
                            sum(pairs, field),
                            sum(afterPairs, field),
                        ),
                    )
                    .join('') +
                '</div>',
            changeFoot,
        )
        const summary = [
            ['First-pass solves', 'first'],
            ['Final solves', 'passed'],
            ['Retries', 'retries'],
            ['Output tokens', 'agent_output'],
            ['Input + output tokens', 'agent_total'],
        ]
        await card(
            'changes',
            'AGENT TRIAL',
            title(
                'Before and after',
                '25 scripts · All submissions including retries',
            ) +
                '<div class="changes">' +
                changeKey +
                summary
                    .map(([caption, field]) =>
                        changeRow(
                            caption,
                            sum(pairs, field),
                            sum(afterPairs, field),
                        ),
                    )
                    .join('') +
                '</div>',
            changeFoot,
        )
        await card(
            'after-authoring',
            'AFTER',
            title(
                'Writing 25 scripts',
                'Fresh agent trial with typed Kujo builtins',
            ) +
                key('All attempts') +
                summary
                    .map(([caption, field]) =>
                        compare(caption, ...sum(afterPairs, field)),
                    )
                    .join(''),
            changeFoot,
        )
        for (const [i, g] of groups.entries()) {
            await card(
                'change-' + (i + 1),
                'CHANGE 0' + (i + 1) + ' / 05',
                title(g, 'Output tokens before and after · Including retries') +
                    '<div class="changes">' +
                    changeKey +
                    pairs
                        .filter(([k]) => k.group === g)
                        .map((pair) =>
                            changeRow(
                                pair[0].task,
                                pair.map((r) => r.agent_output),
                                pair.map((r) => r.after.agent_output),
                                pair.map((r) =>
                                    r.after.passed ? '' : ' (failed)',
                                ),
                            ),
                        )
                        .join('') +
                    '</div>',
                changeFoot,
            )
        }
        fs.rmSync('graphics.zip', { force: true })
        execFileSync('zip', ['-qX', 'graphics.zip', ...files])
        console.log(files.length + ' graphics')
    } finally {
        await browser.close()
    }
}
render().catch((err) => {
    console.error(err)
    process.exitCode = 1
})
