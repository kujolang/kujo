import fs from "node:fs";
import assert from "node:assert/strict";

const names = ["Qwik", "Hugo", "Astro", "Next", "Eleventy", "Kujo"];
const data = JSON.parse(fs.readFileSync("results.json"));
assert.equal(data.samples.length, names.length * 6);
for (const name of names)
    for (const n of [1000, 10000]) {
        const rows = data.samples.filter((s) => s.name === name && s.n === n);
        assert.deepEqual(
            rows.map((s) => s.round),
            [1, 2, 3],
        );
        assert(
            rows.every(
                (s) => Number.isInteger(s.ms) && s.ms > 0 && s.bytes > n * 1000,
            ),
        );
    }
const html = fs.readFileSync("report.html", "utf8");
const pattern =
    /<script id="results" type="application\/json">[\s\S]*?<\/script>/;
assert(pattern.test(html));
fs.writeFileSync(
    "report.html",
    html.replace(
        pattern,
        () =>
            '<script id="results" type="application/json">' +
            JSON.stringify(data).replaceAll("<", "\\u003c") +
            "</script>",
    ),
);
