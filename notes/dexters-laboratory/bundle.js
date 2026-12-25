import { laboratory } from "./core.js";
import { build } from "esbuild";
import { copyFileSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
const bundle = await build({
    entryPoints: ["app.js"],
    metafile: true,
    bundle: true,
    minify: true,
    write: false,
    format: "iife",
});
// Count original source files, including all browser bindings, before
// minification. Use the bundler's input graph to avoid excluding new JS.
if (process.argv.includes("--measure")) {
    const sources = {
        blood: readdirSync(".").filter((f) => f.endsWith(".blood") && f !== "package.blood"),
        javascript: Object.keys(bundle.metafile.inputs).filter(
            (f) => !f.includes("node_modules/") && /\.[cm]?js$/.test(f),
        ),
    };
    function lines(files) {
        const all = files.flatMap((f) => readFileSync(f, "utf8").replace(/\n$/, "").split("\n"));
        return { physical: all.length, code: all.filter((line) => !/^\s*(?:\/\/|$)/.test(line)).length };
    }
    const blood = lines(sources.blood),
        javascript = lines(sources.javascript);
    const share = (key) => Number(((100 * blood[key]) / (blood[key] + javascript[key])).toFixed(1));
    console.log(
        JSON.stringify(
            {
                blood,
                javascript,
                bloodPercent: { physical: share("physical"), code: share("code") },
                sources,
            },
            null,
            2,
        ),
    );
} else writeApplication();

function writeApplication() {
    const data = (path) => readFileSync(path).toString("base64");
    const { photos } = laboratory(readFileSync("lab.wasm"));
    const assets = {
        cases: "data:image/webp;base64," + data("slides/cases.webp"),
        stains: "data:image/webp;base64," + data("slides/stains.webp"),
        wasm: data("lab.wasm"),
        photos: photos
            .filter((p) => p.file)
            .map((p) => "data:image/jpeg;base64," + data("slides/photos/" + p.file + ".jpg")),
        bay: "data:image/webp;base64," + data("bay.webp"),
        drop: "data:image/webp;base64," + data("slides/drop.webp"),
        cards: Array.from(
            { length: 12 },
            (_, i) =>
                "data:image/svg+xml;base64," + data("slides/" + String(i + 1).padStart(2, "0") + ".svg"),
        ),
    };
    const fonts = ["oswald", "barlow-condensed", "caveat"];
    const source = fonts.reduce(
        (html, font) =>
            html.replace(
                "FONT_" + font,
                data("node_modules/@fontsource/" + font + "/files/" + font + "-latin-600-normal.woff2"),
            ),
        readFileSync("index.html", "utf8"),
    );
    writeFileSync(
        "Laboratory.html",
        source
            .replace("FONT_departure", data("fonts/DepartureMono-Regular.woff2"))
            .replace("Open Laboratory.html after running npm run build.", "Preparing the optical bench…")
            .replace(
                "<!-- BUNDLE -->",
                () =>
                    "<script>window.media=" +
                    JSON.stringify(assets) +
                    ";" +
                    bundle.outputFiles[0].text.replace(/<\/script/gi, "<\\/script") +
                    "</script>",
            ) +
            "<!-- " +
            readFileSync("fonts/LICENSE", "utf8") +
            "\n" +
            readFileSync("node_modules/three/LICENSE", "utf8") +
            fonts
                .map((f) => readFileSync("node_modules/@fontsource/" + f + "/LICENSE", "utf8"))
                .join("\n") +
            " -->",
    );

    // Only the self-contained application is public. Keep local studies and test output private.
    mkdirSync("worker-assets", { recursive: true });
    copyFileSync("Laboratory.html", "worker-assets/index.html");
}
