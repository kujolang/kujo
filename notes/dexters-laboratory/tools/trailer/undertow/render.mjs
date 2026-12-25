import { chromium } from "playwright-core";
import { writeFileSync, copyFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { spawn } from "node:child_process";
import { once } from "node:events";
const dir = process.env.FILM + "/Undertow/";
for (const name of ["index.html", "motion.js"]) copyFileSync(new URL(name, import.meta.url), dir + name);
const browser = await chromium.launch({ channel: "chrome", args: ["--allow-file-access-from-files"] });
try {
    async function makeFrame() {
        const p = await browser.newPage({ viewport: { width: 1920, height: 1080 } });
        p.on("pageerror", (e) => console.error(e.message));
        await p.goto(pathToFileURL(dir + "index.html").href);
        await p.evaluate(() => window.ready);
        return async (t) =>
            Buffer.from(
                await p.evaluate(async (t) => {
                    await window.paint(t);
                    return document.querySelector("canvas").toDataURL("image/jpeg", 0.953).split(",")[1];
                }, t),
                "base64",
            );
    }
    if (process.argv.includes("--proof")) {
        const frame = await makeFrame();
        for (const t of [
            0.8, 2.5, 4, 6.8, 7.7, 8.6, 10, 11.7, 12.3, 13.7, 14.8, 15.9, 16.7, 17.7, 18.5, 20.9, 22.7,
            24.8, 26.6, 27.35, 28.9, 29.9, 33, 34.6,
        ])
            (console.log(t, Date.now()), writeFileSync(dir + "assets/f" + t + ".jpg", await frame(t)));
    } else {
        const pages = await Promise.all(Array.from({ length: 4 }, makeFrame));
        const pipe = spawn(
            "ffmpeg",
            [
                "-v",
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
                "-c:v",
                "libx264",
                "-threads",
                "5",
                "-preset",
                "veryfast",
                "-crf",
                "15",
                "-pix_fmt",
                "yuv420p",
                dir + "picture.mp4",
            ],
            { stdio: ["pipe", "inherit", "inherit"] },
        );
        for (let i = 0; i < 1062; i += pages.length) {
            const batch = await Promise.all(
                pages.slice(0, 1062 - i).map((frame, j) => frame((i + j) / 30)),
            );
            for (const data of batch) if (!pipe.stdin.write(data)) await once(pipe.stdin, "drain");
            if (i % 60 === 0) console.log(i / 30, new Date().toISOString());
        }
        pipe.stdin.end();
        if ((await once(pipe, "exit"))[0]) throw Error("encode failed");
    }
} finally {
    await browser.close();
}
