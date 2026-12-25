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
        const client = await p.context().newCDPSession(p);
        for (const [name, from, to] of [
            ["victims", 680, 175],
            ["scenes", 175, 680],
        ]) {
            for (const [type, x] of [
                ["touchStart", from],
                ["touchMove", to],
                ["touchEnd", null],
            ])
                await client.send("Input.dispatchTouchEvent", {
                    type,
                    touchPoints: x ? [{ x, y: 180 }] : [],
                });
            await p.waitForTimeout(500);
            await shot(name);
            await p.touchscreen.tap(name === "victims" ? 451 : 393, 150);
            await p.waitForSelector("#dossier[open]");
            assert.match(await p.innerText("#fileName"), /Peter Walsh/i);
            await shot("file-" + name);
            const frame = await p.locator("#caseFrame").boundingBox();
            const points = (d) =>
                [-d, d].map((dx) => ({
                    x: frame.x + frame.width / 2 + dx,
                    y: frame.y + frame.height / 2,
                }));
            await client.send("Input.dispatchTouchEvent", {
                type: "touchStart",
                touchPoints: points(30),
            });
            await client.send("Input.dispatchTouchEvent", {
                type: "touchMove",
                touchPoints: points(70),
            });
            await client.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
            assert.ok(Number(await p.inputValue("#caseZoom")) > 1.5);
            await p.tap("#prints button:nth-child(3)");
            assert.match(await p.innerText("#caption"), /Pool/i);
            assert.equal(await p.inputValue("#caseZoom"), "1");
            await p.tap("#studyCase");
            await p.tap("aside [data-go=bench]");
            await p.waitForTimeout(500);
            assert.match(await p.innerText("#benchLabel"), /Pool/i);
        }
        await p.waitForTimeout(1000);
        await p.touchscreen.tap(596, 297);
        await p.waitForSelector("#report.paper[open]");
        await p.waitForTimeout(520);
        await shot("printout");
        assert.match(await p.innerText("#heading"), /Blood report/i);
        assert.match(await p.innerText("#caseFields"), /06-04205/);
        assert.match(await p.innerText("#method"), /concrete/);
        await p.setViewportSize({ width: 390, height: 844 });
        await shot("form");
        assert.ok(
            await p.evaluate(
                () =>
                    document.querySelector("#report").scrollWidth <=
                    document.querySelector("#report").clientWidth,
            ),
        );
        await p.setViewportSize({ width: 844, height: 390 });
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
