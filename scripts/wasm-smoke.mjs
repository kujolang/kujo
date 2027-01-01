// Runs the kujo-wasm-smoke binary. The module must not need any imports.
import { readFileSync } from "node:fs";

const module = new WebAssembly.Module(readFileSync(process.argv[2]));
const imports = WebAssembly.Module.imports(module);
if (imports.length > 0) {
  console.error("the module needs imports:", imports);
  process.exit(1);
}

const { exports } = new WebAssembly.Instance(module, {});
try {
  process.exitCode = exports.main(0, 0);
} catch (error) {
  if (error.message === "unreachable") {
    // A Rust panic: show the reason that the panic hook left in memory.
    const memory = Buffer.from(exports.memory.buffer);
    const start = memory.lastIndexOf("kujo-smoke-failure: ");
    console.error(memory.toString("utf8", start, memory.indexOf(0, start)));
  }
  console.error(error);
  process.exitCode = 1;
}
if (process.exitCode === 0) {
  console.log("wasm32 smoke test passed");
}
