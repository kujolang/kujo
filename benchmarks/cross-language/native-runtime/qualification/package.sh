#!/usr/bin/env bash
# Build and install only local tarballs. Never run install scripts or publish.
set -euo pipefail
bin=$1
out=$2
target=$(node -p 'process.platform+"-"+process.arch')
version=$(node -p 'require("./npm/runtime/package.json").version')
mkdir -p "$out/install"
node npm/scripts/pack-runtime.js --version "$version" --output "$out"
node npm/scripts/pack-platform.js --target "$target" --binary "$bin" --version "$version" --git-commit "$(git rev-parse HEAD)" --output "$out"
(
  cd "$out/install"
  echo '{"private":true}' >package.json
  npm install --offline --ignore-scripts --no-fund --no-audit ../*.tgz
)
node - "$bin" "$out" <<'JS'
const fs=require("node:fs"), path=require("node:path"), assert=require("node:assert/strict");
const {execFileSync}=require("node:child_process");
const [bin,out]=process.argv.slice(2);
const root=path.resolve(out,"install/node_modules/@kujolang/kujo-runtime");
const info=require(root).getKujoRuntimeInfo();
const sha=file=>require("node:crypto").createHash("sha256").update(fs.readFileSync(file)).digest("hex");
assert.equal(info.source,"bundled");
assert.equal(sha(info.binaryPath),sha(bin));
const launcher=path.join(root,"bin/kujo.js");
for(const flags of [[],["--vm"],["--auto-jit"],["--jit"],["--interpreter"]]){
  const args=["run",...flags,"benchmarks/cross-language/native-runtime/qualification/weighted.kujo"];
  assert.equal(execFileSync(process.execPath,[launcher,...args],{encoding:"utf8"}).trim(),"21819");
}
fs.writeFileSync(path.join(out,"package.json"), JSON.stringify({sha256:sha(bin),target:info.packageName,version:info.packageVersion,verified:true}));
JS
