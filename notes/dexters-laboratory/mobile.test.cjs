const { chromium } = require("playwright-core");
const { pathToFileURL } = require("node:url");
const assert = require("node:assert/strict");
const { mkdirSync } = require("node:fs");
mkdirSync("verification", { recursive: true });
(async () => {
    const browser = await chromium.launch({ channel: "chrome" });
    try {
        const p = await browser.newPage({
            viewport: { width: 390, height: 844 },
            hasTouch: true,
            isMobile: true,
            deviceScaleFactor: 2,
            reducedMotion: "reduce",
        });
        p.setDefaultTimeout(60000);
        const errors = [];
        p.on("pageerror", (e) => {
            errors.push(e.message);
            console.error(e.message);
        });
        p.on("console", (m) => {
            if (m.type() === "error") console.log(m.text().slice(0, 400));
        });
        const cdp = await p.context().newCDPSession(p);
        async function pinch(x, y) {
            const touch = (type, d) =>
                cdp.send("Input.dispatchTouchEvent", {
                    type,
                    touchPoints: d
                        ? [
                              { id: 1, x: x - d, y },
                              { id: 2, x: x + d, y },
                          ]
                        : [],
                });
            await touch("touchStart", 45);
            for (const d of [55, 68, 90]) await touch("touchMove", d);
            await touch("touchEnd");
        }
        const shot = async (name) => {
            await p.waitForTimeout(200);
            await p.screenshot({ path: "verification/" + name + ".jpg", scale: "css" });
            console.log(name);
        };
        await p.goto(process.argv[2] || pathToFileURL(process.cwd() + "/Laboratory.html").href);
        await p.waitForSelector("#loading", { state: "hidden" });
        assert.ok(await p.evaluate(() => !!document.querySelector("#room").getContext("webgl2")));
        await shot("touch");
        await pinch(195, 420);
        await shot("touchZoom");
        assert.equal(await p.getAttribute("body", "data-station"), "bench");
        await p.tap("#reset");
        await p.tap("#inspect");
        await p.tap('[data-tool="3"]');
        await pinch(195, 180);
        assert.ok(Number(await p.inputValue("#zoom")) > 1.9);
        assert.equal(await p.innerText("#readout"), "No marks yet");
        await shot("touchSlide");
        await p.tap("#fit");
        assert.equal(await p.inputValue("#zoom"), "1");
        await p.tap("aside [data-go=bench]");
        await p.tap("nav [data-go=drawer]");
        await shot("touchTray");
        await p.tap("#slides button:nth-child(12)");
        await p.tap("#inspect");
        await p.tap('[data-tool="3"]');
        await p.touchscreen.tap(95, 132);
        await p.tap("#reveal");
        assert.match(await p.innerText("#key"), /Within reference/);
        await p.setViewportSize({ width: 844, height: 390 });
        await shot("touchLandscape");
        await p.tap("aside [data-go=bench]");
        await shot("touchWide");
        for (const [x, y, station] of [
            [295, 225, "clasp"],
            [258, 278, "coffee"],
        ]) {
            await p.touchscreen.tap(x, y);
            assert.equal(await p.getAttribute("body", "data-station"), station);
            await shot("hidden-" + station);
            await p.tap("#reset");
        }
        await p.touchscreen.tap(471, 121);
        assert.match(await p.innerText("#alert"), /Night shift/);
        await shot("hidden-lamp");
        await p.touchscreen.tap(471, 121);
        assert.match(await p.innerText("#alert"), /Day shift/);
        assert.deepEqual(errors, []);
    } finally {
        await browser.close();
    }
})();
