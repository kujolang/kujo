import { readFileSync, writeFileSync } from "node:fs";
const read = (file) => readFileSync("../site/public/" + file, "utf8");
const assets = ".stage/assets/";
const css = read("style.css")
    .replace(/^@font-face.*\n/, "")
    .replace(":root{", ".archive{")
    .replace(/^body\{.*\n/m, "")
    .replace("url(chip.svg)", "url(/assets/chip.svg)")
    .replaceAll("Departure,monospace", '"Departure Mono",monospace');
writeFileSync(assets + "reports.css", "@scope (.archive) {\n" + css + "\n}");
for (const file of ["chip.svg", "app.js", "phase5.js", "batch3.js"]) {
    const body = read(file).replace("'share/batch3-", "'/share/batch3-");
    writeFileSync(assets + file, body);
}
