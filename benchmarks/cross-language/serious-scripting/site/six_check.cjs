const { chromium } = require('playwright-core')
const assert = require('node:assert/strict')
async function verify() {
    const browser = await chromium.launch({ channel: 'chrome', headless: true })
    try {
        const page = await browser.newPage()
        const errors = []
        page.on('pageerror', (e) => errors.push(e.message))
        page.on('response', (r) => {
            if (r.status() >= 400) errors.push(r.url())
        })
        for (const width of [1390, 390]) {
            await page.setViewportSize({ width, height: 920 })
            await page.goto(process.argv[2])
            await page.waitForSelector('#overall tr')
            await page.evaluate(() => document.fonts.ready)
            const complete = (await page.locator('#agents tr').count()) === 7
            const expanded = process.argv[3] === 'signatures'
            if (expanded) {
                assert.equal(
                    await page.locator('#signatureTable tr').count(),
                    7,
                )
                assert.match(
                    await page.locator('#signatureTable').innerText(),
                    /→/,
                )
            }
            const partial = process.argv[3] === 'partial'
            if (partial) {
                assert.equal(await page.locator('#partialTable tr').count(), 7)
                assert.equal(
                    await page.locator('#signatures').isVisible(),
                    false,
                )
                assert.match(
                    await page.locator('#coverage').innerText(),
                    /150 scripts/,
                )
            }
            const driver = expanded || partial || process.argv[3] === 'control'
            const paired = driver || process.argv[3] === 'paired'
            if (driver)
                assert.equal(await page.locator('#control tr').count(), 27)
            if (paired || process.argv[3] === 'full') assert(complete)
            if (paired) {
                assert.equal(await page.locator('#deltas tr').count(), 7)
                assert.match(await page.locator('#revisions').innerText(), /→/)
                assert.match(await page.locator('#deltas').innerText(), /→/)
            }
            const metrics = await page
                .locator('#metric option')
                .evaluateAll((options) => options.map((o) => o.value))
            assert.equal(metrics.length, complete ? 12 : 4)
            assert.equal(await page.locator('#comparison tr').count(), 6)
            assert.equal(await page.locator('#against option').count(), 5)
            for (const metric of metrics) {
                await page.selectOption('#metric', metric)
                assert.equal(await page.locator('#overall tr').count(), 7)
                assert.equal(await page.locator('#tasks tr').count(), 26)
                assert.doesNotMatch(
                    await page.locator('main').innerText(),
                    /NaN|Infinity|undefined/,
                )
                assert(
                    await page.evaluate(
                        () =>
                            document.documentElement.scrollWidth <= innerWidth,
                    ),
                )
            }
            for (let i = 0; i < 5; i++) {
                await page.selectOption('#group', { index: i + 1 })
                await page.selectOption('#against', { index: i })
                assert.equal(await page.locator('#tasks tr').count(), 6)
                const first = page.locator('#tasks button').first()
                await first.click()
                assert.equal(await page.locator('#tasks table tr').count(), 6)
                await first.click()
            }
            await page.selectOption('#group', { index: 0 })
            await page.selectOption('#metric', 'wall_ms')
            await page.selectOption('#against', 'go')
            await page.evaluate(() =>
                Promise.all(
                    [...document.images].map((img) => {
                        img.loading = 'eager'
                        return img.decode()
                    }),
                ),
            )
            assert.equal(
                await page.locator('#gallery img').count(),
                driver
                    ? expanded || partial
                        ? 10
                        : 9
                    : paired
                      ? (await page.locator('#fixed tr').count()) === 9
                          ? 9
                          : 8
                      : complete
                        ? 7
                        : 4,
            )
            await page.evaluate(() => window.scrollTo(0, 0))
            await page.screenshot({ path: '/tmp/k6dash' + width + '.png' })
            console.log(width + 'px', metrics.length, 'metrics passed')
        }
        assert.deepEqual(errors, [])
    } finally {
        await browser.close()
    }
}
verify().catch((e) => {
    console.error(e)
    process.exitCode = 1
})
