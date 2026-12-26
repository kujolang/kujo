const { chromium } = require("playwright");
const assert = require("node:assert/strict");
const tools = require("./tools.json");
(async () => {
    const browser = await chromium.launch({
        channel: "chrome",
        headless: true,
    });
    try {
        const p = await browser.newPage({
            viewport: { width: 1366, height: 920 },
        });
        const errors = [];
        p.on("pageerror", (e) => errors.push(e.message));
        const base = process.argv[2] || "http://localhost:8187";
        for (const width of [1366, 390]) {
            await p.setViewportSize({ width, height: 920 });
            for (const path of [
                "",
                "benchmarks/",
                "film/",
                "pong/",
                ...Object.keys(tools).map((n) => n + "/"),
            ]) {
                const res = await p.goto(base + "/" + path, {
                    waitUntil: "domcontentloaded",
                });
                assert.equal(res.status(), 200, path);
                await p.evaluate(() => document.fonts.ready);
                if (process.env.SHOTS && ["", "wc/"].includes(path))
                    await p.screenshot({
                        path:
                            ".stage/" +
                            (path.slice(0, -1) || "home") +
                            width +
                            ".png",
                    });
                assert(
                    await p.evaluate(
                        () =>
                            document.documentElement.scrollWidth <=
                            innerWidth + 1,
                    ),
                    "overflow " + path + width,
                );
                assert(
                    await p.evaluate(() =>
                        [...document.fonts].some(
                            (f) =>
                                f.family.includes("Departure Mono") &&
                                f.status === "loaded",
                        ),
                    ),
                    "font",
                );
                if (!path) {
                    assert.equal(await p.locator(".card").count(), 17);
                    await p.fill("input", "grep");
                    assert.equal(await p.locator(".card:visible").count(), 1);
                    await p.getByText("Bytes", { exact: true }).first().click();
                    await p.locator("#empty button").click({ timeout: 2000 });
                    assert.equal(await p.locator(".card:visible").count(), 17);
                } else if (tools[path.slice(0, -1)]) {
                    assert.equal(
                        await p.locator("h1").innerText(),
                        path.slice(0, -1),
                    );
                    assert.equal(
                        await p.locator("code").first().textContent(),
                        tools[path.slice(0, -1)][3],
                    );
                    assert((await p.locator("tbody tr").count()) >= 2);
                }
            }
            console.log("21 pages passed at " + width);
        }
        assert.deepEqual(errors, []);
    } finally {
        await browser.close();
    }
})().catch((e) => {
    console.error(e);
    process.exitCode = 1;
});
