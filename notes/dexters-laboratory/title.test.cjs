const { chromium } = require("playwright-core"),
    assert = require("node:assert/strict");
const { pathToFileURL } = require("node:url");
(async () => {
    const browser = await chromium.launch({ channel: "chrome" });
    try {
        const page = await browser.newPage({ viewport: { width: 1320, height: 820 }, hasTouch: true });
        page.on("pageerror", console.error);
        await page.goto(process.argv[2] || pathToFileURL(process.cwd() + "/Laboratory.html").href);
        await page.waitForSelector("#loading", { state: "hidden", timeout: 60000 });
        assert.ok(await page.evaluate(() => document.fonts.check('66px "Departure Mono"')));
        async function sample(width, height, touch) {
            await page.setViewportSize({ width, height });
            const h = page.locator("h1");
            await page.waitForTimeout(900);
            if (touch) await h.tap();
            else await h.hover();
            await page.waitForSelector("h1.bleeding", { timeout: 7000 });
            await page.waitForTimeout(740);
            const bounds = await h.boundingBox();
            assert.ok(bounds.x + bounds.width <= width);
            const alpha = (x = 0, w = 760) =>
                page.locator("#drips").evaluate(
                    (c, [x, w]) =>
                        c
                            .getContext("2d")
                            .getImageData(x, 64, w, 192)
                            .data.some((v, i) => i % 4 === 3 && v > 100),
                    [x, w],
                );
            assert.ok(await alpha(0, 220));
            assert.ok(await alpha(540, 220));
            await page.screenshot({
                path: "verification/title" + width + ".jpg",
                clip: { x: 0, y: 0, width, height: 240 },
            });
            await page.waitForSelector("h1.bleeding", { state: "detached", timeout: 9000 });
            assert.ok(!(await alpha()));
        }
        await sample(1320, 820, false);
        await sample(390, 844, true);
        console.log("Title font, hover, tap and cleanup passed");
    } finally {
        await browser.close();
    }
})();
