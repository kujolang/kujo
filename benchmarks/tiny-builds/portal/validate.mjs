// Catch broken archive links and accidental preview URLs before deployment.
import { readFileSync, readdirSync, statSync, existsSync } from "node:fs";
import { join } from "node:path";
import assert from "node:assert/strict";
const origin = "https://tiny.kujolang.ai";
let links = 0;
for (const file of readdirSync("output", { recursive: true })) {
    if (!/\.(html|js|css|jsonl?|txt|xml|svg|srt|vtt|tsv)$/.test(file)) continue;
    const body = readFileSync(join("output", file), "utf8");
    assert.doesNotMatch(
        body,
        /devio[-.]?digital|\.(pages|workers)\.dev/i,
        file,
    );
    if (!file.endsWith(".html") || file.startsWith("assets/")) continue;
    for (const [, url] of body.matchAll(/(?:href|src)="([^"]+)"/g)) {
        const target = new URL(url, new URL(file, origin));
        if (target.origin !== origin) continue;
        const path = join("output", target.pathname);
        assert(existsSync(path), file + " references missing " + url);
        if (statSync(path).isDirectory())
            assert(existsSync(join(path, "index.html")), url);
        links++;
    }
}
console.log(links + " local links verified");
