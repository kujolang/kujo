import { build } from "esbuild";
import { copyFileSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import {
    bloodPlugin,
    emitModules,
    generatedModule,
    sources,
    verifyInputs,
    verifyPackages,
} from "./generate.mjs";

verifyPackages();
const modules = emitModules();
const { laboratory } = await generatedModule(modules, "core.js");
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

const template = readFileSync("index.html", "utf8");
if (/<script\b|\son\w+\s*=|javascript:/i.test(template))
    throw Error("HTML must not contain executable scripts");
const bundle = await build({
    entryPoints: ["./app.js"],
    plugins: [bloodPlugin(modules)],
    preserveSymlinks: true,
    define: { "window.media": JSON.stringify(assets) },
    metafile: true,
    bundle: true,
    minify: true,
    write: false,
    format: "iife",
});
verifyInputs(bundle.metafile.inputs, modules);
if (process.argv.includes("--measure")) {
    const bloodFiles = [...sources("."), ...sources("browser")].filter(
        (path) => !path.endsWith("package.blood"),
    );
    const javascriptFiles = [];
    function scan(dir) {
        for (const entry of readdirSync(dir, { withFileTypes: true })) {
            const path = dir === "." ? entry.name : dir + "/" + entry.name;
            if (entry.isDirectory()) {
                if (
                    ![
                        "tools",
                        "node_modules",
                        "worker-assets",
                        "verification",
                        ".wrangler",
                        ".git",
                    ].includes(path)
                )
                    scan(path);
            } else if (/\.[cm]?[jt]sx?$/.test(path) && !path.includes(".test.")) {
                javascriptFiles.push(path);
            }
        }
    }
    scan(".");
    function count(files) {
        const lines = files.flatMap((f) => readFileSync(f, "utf8").replace(/\n$/, "").split("\n"));
        return { physical: lines.length, code: lines.filter((s) => !/^\s*(?:\/\/|$)/.test(s)).length };
    }
    const blood = count(bloodFiles),
        javascript = count(javascriptFiles);
    const share = (key) => (100 * blood[key]) / (blood[key] + javascript[key]);
    const generated = Array.from(modules.keys());
    console.log(
        JSON.stringify(
            {
                blood,
                javascript,
                bloodPercent: { physical: share("physical"), code: share("code") },
                sources: { blood: bloodFiles, javascript: javascriptFiles },
                generated,
                generatedBytes: [...modules.values()].reduce((n, s) => n + Buffer.byteLength(s), 0),
                dependencies: Object.keys(bundle.metafile.inputs).filter((p) =>
                    p.startsWith("node_modules/"),
                ),
            },
            null,
            2,
        ),
    );
} else {
    const fonts = ["oswald", "barlow-condensed", "caveat"];
    const source = fonts.reduce(
        (html, font) =>
            html.replace(
                "FONT_" + font,
                data("node_modules/@fontsource/" + font + "/files/" + font + "-latin-600-normal.woff2"),
            ),
        template,
    );
    writeFileSync(
        "Laboratory.html",
        source
            .replace("FONT_departure", data("fonts/DepartureMono-Regular.woff2"))
            .replace("Open Laboratory.html after running npm run build.", "Preparing the optical bench…")
            .replace(
                "<!-- BUNDLE -->",
                () =>
                    "<script>" +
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
