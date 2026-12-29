const fs = require('node:fs')
const path = require('node:path')
const { execFileSync } = require('node:child_process')
const assert = require('node:assert/strict')
const { chromium } = require('playwright-core')
const folder = path.resolve(__dirname, '../output/share/public/center')
async function check() {
    const base = process.argv[2]
    const render = process.argv[3] === 'render'
    if (render) assert.equal(new URL(base).hostname, '127.0.0.1')
    const browser = await chromium.launch({ channel: 'chrome', headless: true })
    try {
        const page = await browser.newPage()
        const errors = []
        page.on('pageerror', (e) => errors.push(e.message))
        page.on('response', (r) => {
            if (!r.ok() && r.status() !== 304) errors.push(r.url())
        })
        await page.goto(base)
        await page.waitForSelector('body[data-ready=yes]', { timeout: 15000 })
        assert.equal(await page.locator('#standings tbody tr').count(), 6)
        assert.equal(await page.locator('#stages tbody tr').count(), 6)
        assert.equal(await page.locator('#tasks tbody tr').count(), 25)
        for (const width of [1390, 390]) {
            await page.setViewportSize({ width, height: 980 })
            assert(
                await page.evaluate(
                    () => document.documentElement.scrollWidth <= innerWidth,
                ),
            )
            if (render)
                await page.screenshot({ path: '/tmp/bc' + width + '.png' })
        }
        await page.selectOption('#scope', 'dot')
        assert.equal(await page.locator('#tasks tbody tr').count(), 1)
        await page.selectOption('#scope', 'all')
        await page.selectOption('#vs', 'go')
        const images = new Set()
        async function draw(id, selectors) {
            if (selectors.length) {
                const [first, ...rest] = selectors
                const values = await page
                    .locator('#' + first + ' option')
                    .evaluateAll((opts) => opts.map((o) => o.value))
                for (const value of values) {
                    await page.selectOption('#' + first, value)
                    await draw(id, rest)
                }
                return
            }
            const area = page.locator('#' + id)
            assert.doesNotMatch(
                await area.innerText(),
                /undefined|NaN|Infinity/,
            )
            const [file, png] = await area
                .locator('canvas')
                .evaluate(
                    (el, save) => [
                        el.dataset.file,
                        save ? el.toDataURL().split(',')[1] : null,
                    ],
                    render,
                )
            assert.match(file, /^[a-zA-Z0-9_-]+$/)
            assert(!images.has(file))
            images.add(file)
            if (render)
                fs.writeFileSync(
                    path.join(folder, file + '.png'),
                    Buffer.from(png, 'base64'),
                )
        }
        if (await page.locator('#launch').isVisible()) {
            assert.equal(
                await page.locator('#launchTasks tbody tr').count(),
                25,
            )
            assert.equal(
                await page.locator('#launchPlotTable tbody tr').count(),
                7,
            )
            if ((await page.locator('#campaign option').count()) > 1) {
                await page.selectOption('#campaign', '1')
                assert.match(
                    await page.locator('#launchSamples').getAttribute('href'),
                    /^launch-[0-9a-f]{12}\.csv$/,
                )
                await page.selectOption('#campaign', '0')
                assert.equal(
                    await page.locator('#launchSamples').getAttribute('href'),
                    'launch.csv',
                )
            }
            await draw('launchPlot', ['launchScope', 'launchMetric'])
        }
        const hasReductions = await page.locator('#reductions').isVisible()
        if (hasReductions) {
            await draw('reductionPlot', ['reduceInput', 'reduceMetric'])
            assert.equal(
                await page.locator('#reduceTasks tbody tr').count(),
                25,
            )
        }
        await draw('comparison', ['delta'])
        await draw('local', [])
        await draw('guided', ['guideMetric'])
        assert.equal(await page.locator('#guidedStages tbody tr').count(), 6)
        await draw('primary', ['metric'])
        await draw('scale', ['scaleTask', 'scaleMetric'])
        await draw('parallel', ['parallelTask', 'parallelMetric'])
        await draw('development', ['stage', 'devMetric'])
        await draw('history', ['historyMetric'])
        assert.deepEqual(errors, [])
        const event = page.waitForEvent('download')
        await page.locator('#primary button').click()
        const download = await event
        assert.match(download.suggestedFilename(), /\.png$/)
        if (render) {
            process.chdir(folder)
            for (const name of ['graphics.zip', 'data.zip'])
                fs.rmSync(name, { force: true })
            execFileSync('zip', [
                '-qX',
                'graphics.zip',
                ...[...images].map((f) => f + '.png'),
            ])
            execFileSync('zip', [
                '-qXj',
                'data.zip',
                'results.json',
                'project-reference.txt',
                'guide.txt',
                'incident.kujo.txt',
                'pairs-local.kujo.txt',
                ...fs.readdirSync('.').filter((f) => f.endsWith('.csv')),
                ...[
                    'samples',
                    'attempts',
                    'agents',
                    'go-builds',
                    'control',
                    'changes',
                ].map((f) => '../six/' + f + '.csv'),
            ])
            for (const name of ['graphics.zip', 'data.zip'])
                execFileSync('unzip', ['-tq', name])
        }
        console.log(images.size, 'charts · desktop and mobile checks passed')
    } finally {
        await browser.close()
    }
}
check().catch((e) => {
    console.error(e)
    process.exitCode = 1
})
