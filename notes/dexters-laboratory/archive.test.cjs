const { chromium } = require("playwright-core");
const assert = require("node:assert/strict");
const { pathToFileURL } = require("node:url");
const { mkdirSync } = require("node:fs");
mkdirSync("verification", { recursive: true });
(async () => {
    const browser = await chromium.launch({ channel: "chrome" });
    try {
        const p = await browser.newPage({
            viewport: { width: 844, height: 390 },
            hasTouch: true,
            isMobile: true,
            deviceScaleFactor: 1.5,
            reducedMotion: "no-preference",
        });
        const errors = [];
        p.on("pageerror", (e) => {
            console.error(e.message);
            errors.push(e.message);
        });
        p.setDefaultTimeout(30000);
        const shot = async (n) => {
            await p.screenshot({ path: "verification/archive-" + n + ".jpg", scale: "css" });
            console.log(n);
        };
        await p.goto(process.argv[2] || pathToFileURL(process.cwd() + "/Laboratory.html").href, {
            timeout: 90000,
        });
        await p.waitForSelector("#loading", { state: "hidden", timeout: 60000 });
        await shot("bench");
        await p.touchscreen.tap(596, 297);
        await p.waitForSelector("#report.paper[open]");
        await p.waitForTimeout(520);
        await shot("printout");
        assert.match(await p.innerText("#heading"), /Blood report/i);
        await p.tap("#report [data-close]");
        await p.touchscreen.tap(172, 89);
        await p.waitForSelector("#microscope[open]");
        await shot("microscope");
        await p.tap("#microNext");
        await p.tap("#loadPhoto");
        assert.match(await p.innerText("#benchLabel"), /Red cells/i);
        await p.tap("#inspect");
        for (let i = 13; i <= 17; i++) {
            await p.selectOption("#choose", String(i));
            assert.ok(await p.isVisible("#photoCredit a"));
            assert.ok(await p.isHidden("#reveal"));
        }
        await p.tap("aside [data-go=bench]");
        await p.waitForTimeout(1300);
        await p.touchscreen.tap(400, 202);
        await p.waitForSelector("#film", { state: "visible", timeout: 3000 });
        await p.waitForTimeout(850);
        await shot("flow");
        await p.waitForTimeout(710);
        await shot("cover");
        await p.waitForSelector("#film", { state: "hidden", timeout: 3700 });
        assert.deepEqual(errors, []);
        console.log("photo archive and three Easter eggs passed");
    } finally {
        await browser.close();
    }
})();
