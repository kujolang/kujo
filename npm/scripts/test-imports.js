'use strict';

// Real offline consumer. No symlinks back to the repository or global launcher.
const { execFileSync, spawnSync } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');
const assert = require('node:assert/strict');
const { createTemporaryDirectory, npmInvocation, copyDirectory, readJson } = require('./package-utils');
const { targetFor } = require('../runtime');

const root = createTemporaryDirectory('kujo-installed-');
const cwd = path.join(root, 'app');
const version = require('../runtime/package.json').version;
const target = targetFor();
const key = process.platform + '-' + process.arch;
const commit = execFileSync('git', ['rev-parse', 'HEAD'], { encoding: 'utf8' }).trim();
const binary = path.resolve(process.argv[2]);
const addon = path.resolve(process.argv[3]);
function pack(name, args) {
  return execFileSync(process.execPath, [path.join(__dirname, name), ...args, '--version', version,
    '--output', root], { encoding: 'utf8' }).trim();
}
try {
  const platform = pack('pack-platform.js', ['--target', key, '--binary', binary, '--addon', addon, '--git-commit', commit]);
  const neutral = pack('pack-runtime.js', []);
  copyDirectory(path.join(__dirname, '../examples/imports'), cwd);
  copyDirectory(path.join(__dirname, '../test/consumer'), cwd);
  fs.writeFileSync(path.join(cwd, 'package.json'), '{"private":true}');
  const install = npmInvocation(['install', '--offline', '--ignore-scripts', '--no-audit', '--no-fund',
    '--package-lock=false', platform, neutral]);
  execFileSync(install.command, install.args, { cwd, stdio: 'inherit' });
  const dir = path.join(cwd, 'node_modules', target.packageName);
  const cli = path.join(dir, 'bin', target.binaryName);
  const native = path.join(dir, 'bin', 'kujo.node');
  const env = { ...process.env, PATH: '', NODE_PATH: '', NODE_OPTIONS: '' };
  const options = { cwd, env, timeout: 120000, encoding: 'utf8' };
  const run = (...args) => execFileSync(process.execPath, args, options);
  const preload = ['--import', '@kujolang/kujo-runtime/register'];
  assert.equal(run('node_modules/@kujolang/kujo-runtime/bin/kujo.js', '--version').trim(), 'kujo ' + version);
  assert.equal(run('-p', 'require("@kujolang/kujo-runtime").getKujoRuntimeInfo().runtimeVersion').trim(), version);
  const oracle = path.join(cwd, 'oracle.kujo');
  fs.writeFileSync(oracle, 'from math import calculate print(calculate(21))');
  for (const flags of [[], ['--interpreter']]) {
    assert.equal(execFileSync(cli, ['run', ...flags, oracle], options).trim(), '42');
  }
  // Pack the same CLI without the addon to isolate its actual tarball cost.
  const baseline = path.join(root, 'baseline');
  fs.mkdirSync(baseline);
  const parked = path.join(root, 'parked.node');
  fs.renameSync(native, parked);
  const launcher = 'node_modules/@kujolang/kujo-runtime/bin/kujo.js';
  assert.equal(run(launcher, '--version').trim(), 'kujo ' + version);
  const report = require('./package-utils').pack(dir, baseline);
  assert.ok(!report.files.some(file => file.path.endsWith('.node')));
  fs.renameSync(parked, native);
  fs.rmSync(cli);
  assert.equal(run(...preload, 'app.mjs'), '42\n');
  const check = run(...preload, 'check.mjs');
  assert.match(check, /survived/);
  console.log(check, { version, key, node: process.version, addonBytes: fs.statSync(native).size,
    packedIncreaseBytes: fs.statSync(platform).size - report.size,
    packedBytes: fs.statSync(platform).size });
  function fails(pattern) {
    const result = spawnSync(process.execPath, [...preload, 'app.mjs'], options);
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, pattern);
  }
  const manifest = path.join(dir, 'package.json');
  const original = readJson(manifest);
  fs.writeFileSync(manifest, JSON.stringify({ ...original, version: '0.0.0' }));
  fails(/KUJO_VERSION/);
  fs.writeFileSync(manifest, JSON.stringify(original));
  fs.writeFileSync(native, 'corrupt');
  fails(/KUJO_VERSION/);
  fs.rmSync(native);
  fails(/KUJO_PLATFORM/);
  fs.rmSync(dir, { recursive: true });
  fails(/KUJO_PLATFORM_PACKAGE_MISSING/);
} finally {
  fs.rmSync(root, { recursive: true, force: true });
}
