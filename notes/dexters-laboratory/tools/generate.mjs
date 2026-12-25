// Node build tooling only. This module never enters the browser bundle.
import { createHash } from "node:crypto";
import { readFileSync, readdirSync, writeFileSync } from "node:fs";

export function sources(dir) {
    return readdirSync(dir)
        .filter((f) => f.endsWith(".blood"))
        .sort()
        .map((f) => (dir === "." ? f : dir + "/" + f));
}

// A checkout can build offline with the two checked-in compiler products.
// Refuse stale binaries when either package has changed.
function fingerprint(paths) {
    const digest = createHash("sha256");
    for (const file of paths)
        digest
            .update(file + "\0")
            .update(readFileSync(file))
            .update("\0");
    return digest.digest("hex");
}
export function verifyPackages(refresh = false) {
    const packages = {
        engine: fingerprint([...sources("."), "lab.wasm"]),
        browser: fingerprint([...sources("browser"), "browser/browser.wasm"]),
    };
    const lock = "blood-build.json";
    if (refresh) writeFileSync(lock, JSON.stringify(packages, null, 2) + "\n");
    const expected = JSON.parse(readFileSync(lock));
    for (const key of Object.keys(packages)) {
        if (expected[key] !== packages[key])
            throw Error("Stale " + key + " build. Run npm run compile with the Blood toolchain.");
    }
}

export function emitModules() {
    const binary = readFileSync("browser/browser.wasm");
    const { exports: e } = new WebAssembly.Instance(new WebAssembly.Module(binary));
    e.__wasm_call_ctors();
    const capacity = 256 * 1024;
    const pointer = e.blood_alloc(capacity, 16);
    if (!pointer) throw Error("Cannot allocate browser compiler output");
    const decoder = new TextDecoder("utf8", { fatal: true });
    function read(index, names) {
        const n = e.browser_source(pointer, capacity, index, names);
        return decoder.decode(new Uint8Array(e.memory.buffer, pointer, n));
    }
    const modules = new Map();
    for (let index = 0; index < 256; index++) {
        const name = read(index, 1);
        if (!name) return modules;
        const code = read(index, 0);
        if (!/^[a-zA-Z0-9_-]+\.js$/.test(name) || modules.has(name) || !code)
            throw Error("Invalid Blood module at index " + index);
        modules.set(name, code);
    }
    throw Error("Browser module table is missing its terminator");
}

export function generatedModule(modules, name) {
    if (!modules.has(name)) throw Error("Missing Blood module " + name);
    return import("data:text/javascript;base64," + Buffer.from(modules.get(name)).toString("base64"));
}

export function bloodPlugin(modules) {
    return {
        name: "blood",
        setup(build) {
            build.onResolve({ filter: /^\.\// }, (args) => {
                if (args.kind !== "entry-point" && args.namespace !== "blood") return;
                const name = args.path.slice(2);
                if (!modules.has(name)) throw Error("Missing Blood module " + name);
                return { path: name, namespace: "blood" };
            });
            build.onLoad({ filter: /.*/, namespace: "blood" }, (args) => ({
                contents: modules.get(args.path),
                loader: "js",
                resolveDir: process.cwd(),
            }));
        },
    };
}

export function verifyInputs(inputs, modules) {
    for (const path of Object.keys(inputs)) {
        if (path === "<define:window.media>" || path.startsWith("node_modules/")) continue;
        if (path.startsWith("blood:") && modules.has(path.slice(6))) continue;
        throw Error("Unexpected browser input " + path);
    }
    for (const name of modules.keys()) {
        if (!Object.hasOwn(inputs, "blood:" + name)) throw Error("Unused Blood module " + name);
    }
}
