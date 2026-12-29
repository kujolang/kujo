// Smoke-test the generated page from disk or the deployed Worker.
const { chromium } = require('playwright-core')
const assert = require('node:assert/strict')
const path = require('node:path')
const { pathToFileURL } = require('node:url')
async function check() {
    const url =
        process.argv[2] ||
        pathToFileURL(
            path.resolve(__dirname, '../output/share/public/index.html'),
        ).href
    const browser = await chromium.launch({ channel: 'chrome', headless: true })
    try {
        const page = await browser.newPage()
        const errors = []
        page.on('pageerror', (e) => errors.push(e.message))
        page.on('response', (r) => {
            if (r.status() >= 400) errors.push(r.url())
        })
        for (const width of [1320, 390]) {
            await page.setViewportSize({ width, height: 925 })
            await page.goto(url + '#agents')
            await page.evaluate(() => document.fonts.ready)
            assert.equal(await page.locator('#results tr').count(), 5)
            for (const tab of ['agents', 'runtime']) {
                await page.locator('#' + tab).click()
                await page.waitForSelector('#' + tab + '[aria-pressed=true]')
                const fields = await page
                    .locator('#metric option')
                    .evaluateAll((all) => all.map((el) => el.value))
                assert.equal(fields.length, tab === 'agents' ? 10 : 8)
                for (const field of fields) {
                    await page.selectOption('#metric', field)
                    assert.equal(await page.locator('#chart tr').count(), 30)
                    assert.doesNotMatch(
                        await page.locator('#chart').innerText(),
                        /undefined|NaN|Infinity/,
                    )
                    assert(
                        await page.evaluate(
                            () =>
                                document.documentElement.scrollWidth <=
                                innerWidth,
                        ),
                    )
                }
                if (tab === 'agents') {
                    await page.selectOption('#metric', 'agent_output')
                    assert.equal(await page.locator('.delta').count(), 50)
                    for (const period of ['before', 'after', 'compare']) {
                        await page.selectOption('#period', period)
                        const expected = await page.evaluate((period) => {
                            const row = rows.find(
                                (r) =>
                                    r.language === 'kujo' && r.task === 'graph',
                            )
                            return period === 'compare'
                                ? row.agent_output +
                                      ' → ' +
                                      row.after.agent_output
                                : String(
                                      (period === 'after' ? row.after : row)
                                          .agent_output,
                                  )
                        }, period)
                        assert(
                            (
                                await page
                                    .locator('#chart tr')
                                    .filter({ hasText: 'graph' })
                                    .innerText()
                            ).includes(expected),
                        )
                    }
                }
                await page.selectOption('#group', 'Agent workflows')
                assert.equal(await page.locator('#chart tr').count(), 6)
                await page.selectOption('#group', 'All')
            }
            await page.locator('a[href="#gallery"]').click()
            assert.equal(await page.locator('#gallery img').count(), 27)
            await page.evaluate(() =>
                Promise.all([...document.images].map((img) => img.decode())),
            )
            console.log(width, 'px passed')
        }
        assert.deepEqual(errors, [])
    } finally {
        await browser.close()
    }
}
check().catch((e) => {
    console.error(e)
    process.exitCode = 1
})
