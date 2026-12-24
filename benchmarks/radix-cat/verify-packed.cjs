// Independent, untimed check of both million-element passes. Run from this
// directory with the absolute path to kujo-run as the only argument.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const { execFileSync } = require("node:child_process");

const image = fs.readFileSync("cat.gray");
const records = Array.from(image, (gray, i) => gray * image.length + i);
let seed = 42;
for (let i = records.length - 1; i > 0; i--) {
  seed = (seed * 48271) % 2147483647;
  const j = seed % (i + 1);
  [records[i], records[j]] = [records[j], records[i]];
}

// Keep direct index access during the loops. Returning scratch at the end
// exercises materialization as well as the stability of the column pass.
const source = fs.readFileSync("radix.kujo", "utf8")
  .replace("<= 108", "<= 0")
  .replace("print(elapsed)", `i = 0
        while i < n {
            assert(pixels[i] == image[i] * n + i, "wrong output")
            i += 1
        }
        return scratch`)
  .replace("\nbenchmark()", "\nprint(benchmark())");
assert(source.includes("print(benchmark())") && source.includes("return scratch"));
const temp = fs.mkdtempSync(path.join(os.tmpdir(), "kujo-passes-"));
const probe = path.join(temp, "check.kujo");
try {
  fs.writeFileSync(probe, source);
  const output = execFileSync(process.argv[2], [probe], {
    encoding: "utf8",
    maxBuffer: 16 * 1024 * 1024,
  });
  records.sort((a, b) => (a % 1000) - (b % 1000));
  const actual = JSON.parse(output);
  assert.equal(actual.length, records.length);
  for (let i = 0; i < records.length; i++) {
    assert.equal(actual[i], records[i], "column pass mismatch at index " + i);
  }
} finally {
  fs.unlinkSync(probe);
  fs.rmdirSync(temp);
}
