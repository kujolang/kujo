const { chromium } = require("playwright-core");
const assert = require("node:assert/strict");
const { pathToFileURL } = require("node:url");
const { mkdirSync } = require("node:fs");
(async () => {
    const browser = await chromium.launch({ channel: "chrome" });
    try {
        const p = await browser.newPage({
            viewport: { width: 390, height: 844 },
            isMobile: true,
            hasTouch: true,
        });
        const errors = [];
        p.on("pageerror", (e) => {
            console.log(e.message);
            errors.push(e.message);
        });
        mkdirSync("verification", { recursive: true });
        await p.goto(process.argv[2] || pathToFileURL(process.cwd() + "/Laboratory.html").href, {
            timeout: 90000,
        });
        await p.waitForSelector("#loading", { state: "hidden", timeout: 60000 });
        const open = async () => {
            await p.selectOption("#mode", { label: "3D reconstruction" });
            await p.waitForSelector("#trial[open]");
        };
        await open();
        await p.tap("#play");
        await p.waitForTimeout(800);
        await p.tap("#play");
        assert.ok(+(await p.inputValue("#timeSlider")) < 1);
        await p.screenshot({ path: "verification/replay.jpg", scale: "css" });
        await p.tap("#choices button:nth-child(2)");
        await p.tap("#check");
        assert.match(await p.innerText("#round"), /of 1 correct/i);
        await p.tap("#trial [data-close]");
        await open();
        assert.ok(await p.isDisabled("#check"));
        await p.tap("#trial [data-trial='6']");
        assert.match(await p.innerText("#mission"), /first/i);
        await p.setViewportSize({ width: 844, height: 390 });
        await p.tap("#trial [data-trial='13']");
        await p.screenshot({ path: "verification/replay-wide.jpg", scale: "css" });
        await p.reload({ timeout: 90000 });
        await p.waitForSelector("#loading", { state: "hidden", timeout: 60000 });
        await open();
        assert.match(await p.innerText("#round"), /exercise 2/i);
        await p.tap("#trial [data-close]");
        const client = await p.context().newCDPSession(p);
        for (const [type, x] of [
            ["touchStart", 680],
            ["touchMove", 175],
            ["touchEnd", null],
        ])
            await client.send("Input.dispatchTouchEvent", {
                type,
                touchPoints: x ? [{ x, y: 180 }] : [],
            });
        await p.waitForTimeout(900);
        await p.touchscreen.tap(580, 151);
        await p.waitForSelector("#dossier[open]");
        assert.match(await p.innerText("#caseLinks"), /S3 .*S4/);
        await p.tap("#paired");
        assert.equal(await p.inputValue("#choose"), "20");
        assert.equal(await p.inputValue("#compare"), "21");
        await p.screenshot({ path: "verification/paired.jpg", scale: "css" });
        assert.deepEqual(errors, []);
        console.log("Reconstruction, playback, score, reload and linked case comparison passed");
    } finally {
        await browser.close();
    }
})();
