import { build } from "esbuild";
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
const data = (path) => readFileSync(path).toString("base64");
const assets = {
    wasm: data("lab.wasm"),
    bay: "data:image/png;base64," + data("bay.png"),
    cards: Array.from(
        { length: 12 },
        (_, i) =>
            "data:image/svg+xml;base64," + data("slides/" + String(i + 1).padStart(2, "0") + ".svg"),
    ),
};
const bundle = await build({
    entryPoints: ["app.js"],
    bundle: true,
    minify: true,
    write: false,
    format: "iife",
});
const source = readFileSync("index.html", "utf8");
writeFileSync(
    "Laboratory.html",
    source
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
        readFileSync("node_modules/three/LICENSE", "utf8") +
        " -->",
);

// Only the self-contained application is public. Keep local studies and test output private.
mkdirSync("worker-assets", { recursive: true });
copyFileSync("Laboratory.html", "worker-assets/index.html");
