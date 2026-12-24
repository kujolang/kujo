// Build the same report from a new pair of raw stdout logs or check the archive.
const fs = require("node:fs");
const assert = require("node:assert/strict");
const { createHash } = require("node:crypto");
const image = fs.readFileSync("cat.gray");
assert.equal(image.length, 1_000_000);
assert.deepEqual(new Set(image), new Set([0, 255]));

function summarize(samples) {
  assert.equal(samples.length, 109);
  assert(samples.every((ms) => Number.isFinite(ms) && ms > 0));
  const [warmup, ...runs] = samples;
  const sorted = runs.toSorted((a, b) => a - b);
  return {
    mean: runs.reduce((a, b) => a + b, 0) / runs.length,
    median: (sorted[53] + sorted[54]) / 2,
    min: sorted[0],
    p95: sorted[102],
    max: sorted[107],
    warmup,
    runs,
  };
}
const [kujo, rust] = process.argv.slice(2);
const archive = kujo ? null : JSON.parse(fs.readFileSync("results.json"));
function read(name, path) {
  if (archive) {
    const { warmup, runs } = archive[name];
    return summarize([warmup, ...runs]);
  }
  return summarize(
    fs.readFileSync(path, "utf8").trim().split(/\s+/).map(Number),
  );
}
const report = {
  unit: "ms",
  image_sha256: createHash("sha256").update(image).digest("hex"),
  kujo: read("kujo", kujo),
  rust: read("rust", rust),
};
if (archive) assert.deepEqual(report, archive);
else console.log(JSON.stringify(report, null, 2));
