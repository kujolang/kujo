import fs from "node:fs";
import os from "node:os";
import { execFileSync } from "node:child_process";
import { resolve } from "node:path";
import assert from "node:assert/strict";

const builds = {
    Qwik: ["dist", ["vite", "build"], ["vite", "build", "--ssr"]],
    Hugo: ["public", ["hugo", "--noBuildLock"]],
    Astro: ["dist", ["astro", "build"]],
    Next: ["out", ["next", "build", "--webpack"]],
    Eleventy: ["dist", ["eleventy", "--quiet"]],
};
const smoke = process.argv.includes("--smoke");
const record = {
    date: new Date(),
    node: process.version,
    platform: os.platform(),
    release: os.release(),
    cpu: os.cpus()[0].model,
    threads: os.cpus().length,
    ram: os.totalmem(),
    samples: [],
};
const slug = (i) => "article-" + String(i).padStart(5, "0");
function trial(name, n, round) {
    const cwd = resolve(".work", name);
    fs.rmSync(cwd, { recursive: true, force: true });
    fs.cpSync("fixtures/" + name, cwd, { recursive: true });
    fs.copyFileSync("package.json", cwd + "/package.json");
    fs.mkdirSync(cwd + "/content");
    for (let i = 1; i <= n; i++) {
        fs.writeFileSync(
            cwd + "/content/" + slug(i) + ".md",
            "# Field notes " +
                i +
                "\n\n" +
                "At the **north ridge**, we recorded the wind direction and checked the [map](/article-00001/). The trail continued past the lake.\n\n".repeat(
                    8,
                ) +
                "- Compass\n- Marker " +
                i +
                "\n",
        );
    }
    const [dir, ...commands] = builds[name];
    const start = performance.now();
    for (const [bin, ...args] of commands) {
        execFileSync(resolve("node_modules/.bin", bin), args, {
            cwd,
            env: {
                ...process.env,
                NEXT_TELEMETRY_DISABLED: "1",
                ASTRO_TELEMETRY_DISABLED: "1",
                CI: "1",
            },
            maxBuffer: 32e6,
            timeout: 600000,
        });
    }
    const ms = Math.round(performance.now() - start);
    const out = cwd + "/" + dir;
    assert.equal(
        fs.readdirSync(out).filter((s) => /^article-\d+$/.test(s)).length,
        n,
    );
    let bytes = 0;
    for (let i = 1; i <= n; i++) {
        const html = fs.readFileSync(
            out + "/" + slug(i) + "/index.html",
            "utf8",
        );
        for (const token of [
            "<main",
            "Field notes " + i + "</h1>",
            "<strong>north ridge</strong>",
            'href="/article-00001/"',
            "<li>Marker " + i + "</li>",
        ]) {
            assert.ok(
                html.includes(token),
                name + " " + slug(i) + " missing " + token,
            );
        }
        bytes += Buffer.byteLength(html);
    }
    const sample = { name, n, round, ms, bytes };
    console.log(sample);
    record.samples.push(sample);
    if (!smoke)
        fs.writeFileSync(
            ".work/results.json",
            JSON.stringify(record, null, 2) + "\n",
        );
}
fs.mkdirSync(".work", { recursive: true });
for (const n of smoke ? [10] : [1000, 10000]) {
    for (let round = 1; round <= (smoke ? 1 : 3); round++) {
        const names = Object.keys(builds);
        names.push(...names.splice(0, 2 * (round - 1)));
        for (const name of names) {
            if (smoke && process.argv[3] && process.argv[3] !== name) continue;
            try {
                trial(name, n, round);
            } catch (e) {
                console.error(name, e.message.slice(-1200));
                process.exitCode = 1;
                if (!smoke) process.exit(1);
            }
        }
    }
}
if (!smoke) fs.copyFileSync(".work/results.json", "results.json");
