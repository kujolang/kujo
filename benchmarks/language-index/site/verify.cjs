const { chromium } = require('playwright');
const { pathToFileURL } = require('node:url');
const assert = require('node:assert/strict');
const path = require('node:path');
const file = path.resolve(process.argv[2] || __dirname + '/public/index.html');
(async () => {
    const browser = await chromium.launch(
        process.env.CHROME ? { executablePath: process.env.CHROME } : {},
    );
    try {
        const page = await browser.newPage();
        const errors = [];
        page.on('pageerror', (e) => errors.push(e.message));
        page.on('requestfailed', (r) => errors.push(r.url().slice(0, 70)));
        await page.goto(pathToFileURL(file).href);
        await page.evaluate(() => document.fonts.ready);
        assert.equal(await page.locator('#list button').count(), 96);
        for (const width of [1280, 390, 320, 768]) {
            await page.setViewportSize({ width, height: 980 });
            if (process.env.SHOTS)
                await page.screenshot({ path: process.env.SHOTS + '/' + width + '.png' });
            assert(
                await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth),
                String(width),
            );
        }
        for (let i = 0; i < 10; i++) {
            await page.locator('#rounds button').nth(i).click();
            for (let m = 0; m < 5; m++) {
                await page.locator('#metrics button').nth(m).click();
                assert.equal(await page.locator('#bars .track').count(), 2);
                assert.equal(await page.locator('#list button').count(), 96);
                assert(!/undefined|NaN|Infinity/.test(await page.locator('main').innerText()));
            }
        }
        await page.click('#back');
        await page.locator('#rounds button').nth(7).click();
        await page.locator('#metrics button').first().click();
        await page.fill('#search', 'edit');
        assert.equal(await page.locator('#list button').count(), 1);
        assert.match(await page.locator('#list').innerText(), /3\.413[\s\S]*0\.909/);
        await page.click('#list button');
        assert.equal(await page.locator('.history > div').count(), 10);
        await page.selectOption('#compare', 'original');
        assert.match(await page.innerText('#notice'), /Different hosts/);
        await page.click('#reset');
        await page.selectOption('#family', 'Ordering');
        assert.equal(await page.locator('#list button').count(), 3);
        await page.selectOption('#compare', 'paired');
        await page.selectOption('#sort', 'loss');
        const csv = await page.evaluate(async () =>
            (await fetch(document.getElementById('csv').href)).text(),
        );
        assert.equal(csv.split('\n').length, 7);
        await page.click('#play');
        await page.waitForFunction(() =>
            document.querySelector('#stage').textContent.startsWith('Phase 0'),
        );
        await page.click('#play');
        await page.locator('#gallery').scrollIntoViewIfNeeded();
        await page.evaluate(() => Promise.all([...document.images].map((img) => img.decode())));
        assert(
            await page.evaluate(() =>
                [...document.querySelectorAll('#gallery img')].every(
                    (i) => i.naturalWidth === 1200 && i.naturalHeight === 630,
                ),
            ),
        );
        assert.deepEqual(errors, []);
        console.log(
            '10 rounds, 5 metrics, 96 programs, 4 widths, filters, CSV, playback and share images passed.',
        );
    } finally {
        await browser.close();
    }
})();
