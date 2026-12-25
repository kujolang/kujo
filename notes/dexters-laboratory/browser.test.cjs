const { chromium } = require("playwright-core");
const { mkdirSync } = require("node:fs");
mkdirSync("verification", { recursive: true });
const assert = require("node:assert/strict");
(async () => {
    const b = await chromium.launch({ channel: "chrome", args: ["--enable-unsafe-swiftshader"] });
    try {
        const p = await b.newPage({ viewport: { width: 1340, height: 800 }, reducedMotion: "reduce" });
        p.setDefaultTimeout(60000);
        const errors = [];
        p.on("pageerror", (e) => {
            errors.push(e.message);
            console.log(e.message.slice(0, 500));
        });
        p.on("console", (m) => console.log(m.text().slice(0, 300)));
        p.on("dialog", (d) => d.accept(d.defaultValue()));
        const t = Date.now();
        await p.goto(require("node:url").pathToFileURL(process.cwd() + "/Laboratory.html").href);
        await p.waitForSelector("#loading", { state: "hidden" });
        const click = (sel) => p.locator(sel).first().click();
        const shot = async (name) => {
            await p.waitForTimeout(300);
            await p.screenshot({ path: "verification/" + name + ".jpg" });
            console.log(name, Date.now() - t);
        };
        await shot("main");
        const profile = await p.evaluate(async () => {
            const canvas = document.querySelector("#room");
            const gl = canvas.getContext("webgl2");
            const ext = gl.getExtension("WEBGL_debug_renderer_info");
            const frame = () => new Promise((resolve) => requestAnimationFrame(resolve));
            const times = [];
            for (let i = 0; i < 6; i++) {
                const start = performance.now();
                canvas.dispatchEvent(new WheelEvent("wheel", { deltaY: i % 2 ? 10 : -10 }));
                await frame();
                const pixel = new Uint8Array(4);
                gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, pixel);
                times.push(Math.round(performance.now() - start));
            }
            return [ext ? gl.getParameter(ext.UNMASKED_RENDERER_WEBGL) : "WebGL 2", times];
        });
        console.log("Renderer and six synchronized zoom frames in ms", profile);
        await p.selectOption("#mode", { label: "Guided shift" });
        await p.mouse.click(654, 544);
        await p.waitForSelector("#study");
        const box = await p.locator("#view").boundingBox();
        const pt = (x, y) => [
            box.width / 2 + (x * 0.91 * box.height) / 600,
            box.height / 2 + (y * 0.91 * box.height) / 600,
        ];
        await p.mouse.move(...pt(-98, 46));
        await p.mouse.down();
        await p.mouse.move(...pt(98, -46));
        await p.mouse.up();
        await click("#reveal");
        await shot("measure");
        assert.match(await p.innerText("#key"), /Within reference/);
        await click("#advance");
        await p.mouse.click(...pt(0, 0));
        await click("#reveal");
        assert.match(await p.innerText("#key"), /Excluded/);
        await click("#advance");
        await click('[data-tool="3"]');
        await p.mouse.click(...pt(-170, -98));
        await click("#reveal");
        assert.match(await p.innerText("#key"), /Within reference/);
        await p.fill("#notes", "Upper left mark misses the guide.");
        await click("aside [data-go=wall]");
        await shot("wall");
        await click("#wallFlag");
        await p.mouse.click(532, 276);
        await click("#alternate");
        await click("#alternate");
        await click("#inspect");
        assert.match(await p.innerText("#readout"), /Flag at 1(29|30|31)/);
        await click("aside [data-go=report]");
        await shot("report");
        const downloaded = p.waitForEvent("download");
        await click("#export");
        await (await downloaded).saveAs("verification/result.json");
        await click("#archive");
        await click('[data-go="drawer"]');
        await shot("box");
        await click("#slides button:nth-child(4)");
        await click("#inspect");
        for (let i = 1; i <= 12; i++) {
            await p.selectOption("#choose", String(i));
            await click("#reveal");
        }
        await p.selectOption("#compare", "1");
        await shot("compare");
        await click("#swap");
        await click("#overlay");
        await p.focus("#view");
        await p.keyboard.press("Enter");
        await p.keyboard.press("Shift+ArrowRight");
        await p.keyboard.press("Enter");
        await click("#undo");
        await click("#redo");
        await click("aside [data-go=bench]");
        await click("#settings");
        await p.setInputFiles("#file", "verification/result.json");
        await p.waitForSelector("#options", { state: "hidden" });
        await click("#inspect");
        assert.equal(await p.inputValue("#notes"), "Upper left mark misses the guide.");
        await p.setViewportSize({ width: 390, height: 844 });
        await shot("mobile");
        await click("aside [data-go=bench]");
        await shot("phone");
        assert.deepEqual(errors, []);
    } finally {
        await b.close();
    }
})();
