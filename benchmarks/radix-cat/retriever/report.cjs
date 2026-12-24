const fs = require("node:fs");
const assert = require("node:assert/strict");
const path = require("node:path");
const four = process.argv.includes("--four");
const names = ["kujo", "rust", "blood"];
if (four) names.push("rattle");
const digest = require("node:crypto")
  .createHash("sha256")
  .update(fs.readFileSync(path.join(__dirname, "dog.gray")))
  .digest("hex");
const avg = (a) => a.reduce((s, x) => s + x, 0) / a.length;
function summarize(data) {
  assert.equal(data.image_sha256, digest);
  assert.equal(data.unit, "ms");
  assert.equal(data.rounds.length, names.length);
  return Object.fromEntries(
    names.map((name) => {
      const times = data.rounds.flatMap((round, r) => {
        assert.deepEqual(
          Object.keys(round),
          names.slice(r).concat(names.slice(0, r)),
        );
        const values = round[name];
        assert.equal(values.length, 109);
        assert(values.every((x) => Number.isFinite(x) && x > 0));
        return values.slice(1);
      });
      return [name, avg(times)];
    }),
  );
}
if (require.main === module) {
  const rounds = names.map((_, r) =>
    Object.fromEntries(
      names
        .slice(r)
        .concat(names.slice(0, r))
        .map((name) => [
          name,
          fs
            .readFileSync(
              path.join(process.argv[2], r + "-" + name + ".txt"),
              "utf8",
            )
            .trim()
            .split("\n")
            .map(Number),
        ]),
    ),
  );
  const data = { unit: "ms", image_sha256: digest, rounds };
  console.error(summarize(data));
  console.log(JSON.stringify(data, null, 2));
} else
  module.exports = summarize(
    require(four ? "./four/samples.json" : "./samples.json"),
  );
