import { chromium } from "playwright-core";
import { readFileSync, writeFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { spawn } from "node:child_process";
import { once } from "node:events";
if (!process.env.FILM) throw Error("Set FILM to the local trailer workspace");
const dir = process.env.FILM,
    file = (n) => dir + "/assets/" + n;
// Add camera and time controls to a private build only.
const bundle =
    readFileSync("tools/bundle.mjs", "utf8")
        .replace("./generate.mjs", pathToFileURL(process.cwd() + "/tools/generate.mjs").href)
        .replace('from "esbuild"', 'from "' + import.meta.resolve("esbuild") + '"')
        .replace(
            "const modules = emitModules();",
            `const modules = emitModules();
modules.set("app.js",modules.get("app.js").replace('lookup("#loading").hidden = true;', 'window.take={lab,room,run,paint,photoImages,plate,openCase,report,stage,update,view,optics,raster};lookup("#loading").hidden = true;').replace('function render(t) {','function render(t) {if(window.frozen)return;'))
modules.set("room.js",modules.get("room.js").replace('renderer.render(scene, camera);','if(window.shot){camera.position.set(...shot.eye);camera.lookAt(...shot.at);camera.fov=shot.fov;camera.clearViewOffset();camera.updateProjectionMatrix()}renderer.render(scene,camera);'))
`,
        )
        .replace('"Laboratory.html",', JSON.stringify(file("private.html")) + ",")
        .split("// Only the self-contained")[0] + "}";
await import("data:text/javascript;base64," + Buffer.from(bundle).toString("base64"));
const browser = await chromium.launch({ channel: "chrome" });
try {
    const p = await browser.newPage({ viewport: { width: 1920, height: 1080 } });
    p.on("pageerror", (e) => console.error(e.message.slice(0, 160)));
    await p.goto(pathToFileURL(file("private.html")).href, { timeout: 90000 });
    await p.waitForFunction(() => window.take?.room, null, { timeout: 90000 });
    await p.evaluate(() => {
        window.frozen = true;
        take.run(74);
    });
    const snap = async (name) => {
        await p.waitForTimeout(380);
        await p.screenshot({ path: file(name + ".jpg"), quality: 97 });
        console.log(name);
    };
    await snap("file");
    await p.click("#paired");
    await snap("pair");
    await p.evaluate(() => {
        take.run(29, 1);
        take.run(27, 1);
        take.run(1);
        take.run(12);
    });
    await p.waitForTimeout(400);
    const box = await p.locator("#view").boundingBox();
    const pt = (x, y) => [
        box.x + box.width / 2 + (x * 0.91 * box.height) / 600,
        box.y + box.height / 2 + (y * 0.91 * box.height) / 600,
    ];
    await snap("clean");
    await p.mouse.move(...pt(-98, 46));
    await p.mouse.down();
    await p.mouse.move(...pt(98, -46));
    await p.mouse.up();
    await snap("marks");
    await p.evaluate(() => {
        take.report(true);
    });
    await snap("paper");
    await p.evaluate(() => {
        document.querySelector("#report").close();
        take.run(11);
        take.lab.select(20);
        take.update();
    });
    await p.addScriptTag({ path: file("gsap.min.js") });
    const source = readFileSync("liquid.blood", "utf8")
        .split("while tick < target {")[1]
        .split("}")[0]
        .trim()
        .split("\n")
        .map((x) => x.trim());
    await p.evaluate((lines) => (window.sample = lines), source);
    await p.addScriptTag({ path: "tools/trailer/sequence.mjs" });
    await p.evaluate(
        (data) => window.prepare(data),
        Object.fromEntries(
            ["file", "pair", "marks", "clean", "paper"].map((n) => [
                n,
                readFileSync(file(n + ".jpg"), "base64"),
            ]),
        ),
    );
    const frame = async (i) => Buffer.from(await p.evaluate((n) => window.direct(n), i), "base64");
    if (process.argv.includes("--proof")) {
        for (const t of [
            1, 3.8, 6.7, 9, 10.5, 13, 16, 18, 20, 22, 25, 26.8, 29, 32, 34, 35.7, 38, 40.5, 42, 45,
        ]) {
            writeFileSync(file("proof" + t + ".jpg"), await frame(Math.round(t * 30)));
        }
    } else {
        const pipe = spawn(
            "ffmpeg",
            [
                "-hide_banner",
                "-loglevel",
                "error",
                "-y",
                "-f",
                "image2pipe",
                "-framerate",
                "30",
                "-vcodec",
                "mjpeg",
                "-i",
                "-",
                "-an",
                "-c:v",
                "libx264",
                "-preset",
                "veryfast",
                "-crf",
                "16",
                "-threads",
                "4",
                "-pix_fmt",
                "yuv420p",
                file("picture.mp4"),
            ],
            { stdio: ["pipe", "inherit", "inherit"] },
        );
        for (let i = 0; i < 1440; i++) {
            if (!pipe.stdin.write(await frame(i))) await once(pipe.stdin, "drain");
            if (!(i % 90)) console.log(i / 30, new Date().toISOString());
        }
        pipe.stdin.end();
        if ((await once(pipe, "exit"))[0]) throw Error("ffmpeg failed");
    }
} finally {
    await browser.close();
}
