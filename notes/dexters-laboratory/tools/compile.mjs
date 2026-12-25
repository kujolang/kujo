import { execFileSync } from "node:child_process";
import { verifyPackages } from "./generate.mjs";
for (const [cwd, name] of [
    [".", "lab"],
    ["browser", "browser"],
]) {
    execFileSync(
        "blood",
        [
            "build",
            name + ".main",
            "--target",
            "wasm32-unknown-unknown",
            "--emit",
            "cdylib",
            "-o",
            name + ".wasm",
        ],
        { cwd, stdio: "inherit" },
    );
}
verifyPackages(true);
