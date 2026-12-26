const { chromium } = require("playwright");
const assert = require("node:assert/strict");
const tools = require("./tools.json");
(async () => {
    const browser = await chromium.launch({
        channel: "chrome",
        args: process.env.TINY_EDGE
            ? [
                  "--host-resolver-rules=MAP tiny.kujolang.ai " +
                      process.env.TINY_EDGE,
              ]
            : [],
        headless: true,
    });
    try {
        const p = await browser.newPage({
            viewport: { width: 1366, height: 920 },
        });
        p.setDefaultTimeout(10000);
        const errors = [];
        p.on("response", (r) => {
            if (r.status() >= 400) errors.push(r.status() + " " + r.url());
        });
        p.on("pageerror", (e) => errors.push(e.message));
        const base = process.argv[2] || "http://localhost:8187";
        for (const width of [1366, 390]) {
            await p.setViewportSize({ width, height: 920 });
            for (const path of [
                "",
                "benchmarks/",
                "film/",
                "pong/",
                "dashboard/",
                "batch-1/",
                "batch-2/",
                "batch-3/",
                "phase-5/",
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

                assert.equal(await p.locator("footer a").count(), 2);
                assert.equal(
                    await p.locator("footer .brand").getAttribute("href"),
                    "https://kujolang.ai/",
                );
                assert.equal(await p.locator("footer .github svg").count(), 1);
                assert.doesNotMatch(
                    await p.content(),
                    /devio[-.]?digital|\.(?:workers|pages)\.dev/i,
                );
                if (path === "dashboard/") {
                    await p.waitForSelector("#plot canvas");
                    assert.equal(
                        await p.locator(".results details").count(),
                        17,
                    );
                    assert.equal(
                        await p.locator(".results tbody tr").count(),
                        38,
                    );
                    await p.selectOption("#tool", "wc");
                    await p.selectOption("#metric", "local");
                    await p.selectOption("#workload", { index: 2 });
                    assert.match(
                        await p.innerText("#comparison"),
                        /23.841 ms.*398.948 ms/,
                    );
                    await p.selectOption("#metric", "hosted");
                    assert.match(
                        await p.innerText("#comparison"),
                        /6.369 ms.*79.859 ms/,
                    );
                    await p.locator("details summary").first().click();
                    assert.equal(
                        await p.locator("details[open] table").count(),
                        1,
                    );
                }
                if (["phase-5/", "batch-1/", "batch-3/"].includes(path)) {
                    await p.waitForSelector(".report-plot canvas");
                    if (path === "batch-3/") {
                        await p.click("[data-host=local]");
                        await p.click("[data-view=large]");
                        await p.waitForSelector(
                            "[data-chart=local-large] canvas",
                        );
                        assert.equal(
                            await p.locator("#download").getAttribute("href"),
                            "/share/batch3-local-large.png",
                        );
                    } else if (path === "batch-1/") {
                        await p.click("[data-view=suites]");
                        await p.waitForSelector("#chart table");
                        await p.click("[data-view=size]");
                        await p.waitForSelector("#chart canvas");
                    } else {
                        await p.locator("#metrics button").nth(1).click();
                        await p.waitForSelector("#results .measure");
                    }
                }
                if (path === "film/")
                    assert.equal(
                        await p.locator("video").getAttribute("src"),
                        "/share/tiny-builds-motion.mp4",
                    );
                if (tools[path.slice(0, -1)] || path === "pong/")
                    await p.waitForSelector(".dither canvas");
                if (!path) {
                    assert.equal(
                        await p.locator(".menu").isVisible(),
                        width < 761,
                    );
                    if (width < 761) {
                        assert.equal(await p.locator("nav").isVisible(), false);
                        await p.click(".menu");
                        assert(await p.locator("nav").isVisible());
                        await p.keyboard.press("Escape");
                        assert.equal(await p.locator("nav").isVisible(), false);
                        await p.click(".menu");
                        await p.click('nav a[href="/#tools"]');
                        assert.equal(await p.locator("nav").isVisible(), false);
                    }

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
            console.log("26 pages passed at " + width);
        }
        assert.deepEqual(errors, []);
    } finally {
        await browser.close();
    }
})().catch((e) => {
    console.error(e);
    process.exitCode = 1;
});
