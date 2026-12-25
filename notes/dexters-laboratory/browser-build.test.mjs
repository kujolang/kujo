import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { emitModules, verifyInputs, verifyPackages } from "./tools/generate.mjs";

test("Blood emits deterministic modules with no external generator imports", () => {
    verifyPackages();
    const binary = new WebAssembly.Module(readFileSync("browser/browser.wasm"));
    assert.deepEqual(WebAssembly.Module.imports(binary), []);
    const modules = emitModules();
    assert.deepEqual(modules, emitModules());
    assert.ok(modules.has("app.js") && modules.has("core.js"));
    for (const [name, source] of modules) {
        assert.ok(source.trim(), name);
        assert.doesNotMatch(source, /\beval\s*\(|\bnew Function\s*\(/);
    }
});

test("The graph rejects a local JS fallback or a disconnected Blood module", () => {
    const modules = emitModules();
    const graph = Object.fromEntries(Array.from(modules.keys(), (key) => ["blood:" + key, {}]));
    verifyInputs(graph, modules);
    assert.throws(() => verifyInputs({ ...graph, "app.js": {} }, modules), /Unexpected browser input/);
    delete graph["blood:room.js"];
    assert.throws(() => verifyInputs(graph, modules), /Unused Blood module/);
});

test("Only Blood packages supply the application's executable source", () => {
    const result = JSON.parse(
        execFileSync(process.execPath, ["tools/bundle.mjs", "--measure"], { encoding: "utf8" }),
    );
    assert.deepEqual(result.sources.javascript, []);
    assert.ok(result.sources.blood.includes("main.blood"));
    assert.ok(result.sources.blood.includes("browser/app.blood"));
    assert.ok(result.dependencies.every((path) => path.startsWith("node_modules/three/")));
    assert.deepEqual(result.generated, [...emitModules().keys()]);
    assert.ok(result.generatedBytes > 0);
});
