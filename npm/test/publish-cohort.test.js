'use strict';

const assert = require('node:assert/strict');
const { execFileSync, spawnSync } = require('node:child_process');
const { createHash } = require('node:crypto');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const test = require('node:test');
const { TARGETS } = require('../runtime');

const publisher = path.resolve(__dirname, '../scripts/publish-cohort.js');
const native = Object.values(TARGETS).map(({ packageName }) => packageName);
const resolver = '@kujolang/kujo-runtime';
const version = '1.2.3';
const commit = 'a'.repeat(40);

test('npm publishing preflights the cohort and resumes only exact reviewed artifacts', {
  skip: process.platform === 'win32'
}, async (t) => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'kujo-npm-cohort-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const artifacts = path.join(root, 'artifacts');
  const stage = path.join(root, 'package');
  const stateFile = path.join(root, 'registry.json');
  fs.mkdirSync(artifacts);
  fs.mkdirSync(stage);
  fs.writeFileSync(path.join(root, 'npm'), `#!/usr/bin/env node
const fs = require('node:fs');
const state = JSON.parse(fs.readFileSync(process.env.REGISTRY_STATE));
const [command, subject] = process.argv.slice(2);
if (command === 'view') {
  if (state.visible[subject]) console.log(JSON.stringify(state.visible[subject]));
  else if (state.pending[subject]) {
    state.visible[subject] = state.pending[subject];
    delete state.pending[subject];
    fs.writeFileSync(process.env.REGISTRY_STATE, JSON.stringify(state));
    console.log(JSON.stringify({ error: { code: 'ETARGET' } }));
    process.exitCode = 1;
  } else {
    console.log(JSON.stringify({ error: { code: state.error || 'E404' } }));
    process.exitCode = 1;
  }
} else if (command === 'publish') {
  const artifact = state.artifacts[subject];
  if (artifact.spec === state.failure) process.exit(1);
  if (Object.hasOwn(state.visible, artifact.spec)) process.exit(2);
  if (artifact.spec.startsWith('@kujolang/kujo-runtime@') &&
      Object.keys(state.visible).length !== 5) process.exit(3);
  state.published.push(artifact.spec);
  state.pending[artifact.spec] = artifact.integrity;
  fs.writeFileSync(process.env.REGISTRY_STATE, JSON.stringify(state));
} else {
  process.exit(4);
}
`, { mode: 0o755 });

  const packages = {};
  const files = {};
  for (const name of [...native, resolver]) {
    const manifest = { name, version };
    if (name === resolver) {
      manifest.optionalDependencies = Object.fromEntries(native.map((packageName) => [packageName, version]));
    } else {
      const target = name.slice('@kujolang/kujo-'.length);
      fs.mkdirSync(path.join(stage, 'bin'), { recursive: true });
      for (const file of ['kujo.node', 'kujo.exe', 'kujo']) fs.writeFileSync(path.join(stage, 'bin', file), file);
      const hash = file => createHash('sha256').update(file).digest('hex');
      fs.writeFileSync(path.join(stage, 'metadata.json'), JSON.stringify({
        target, runtimeVersion: version, gitCommit: commit, addonSha256: hash('kujo.node'),
        sha256: hash(target.startsWith('win32') ? 'kujo.exe' : 'kujo')
      }));
    }
    fs.writeFileSync(path.join(stage, 'package.json'), JSON.stringify(manifest));
    const file = path.join(artifacts, `kujolang-${name.split('/')[1]}-${version}.tgz`);
    const entries = ['package/package.json'];
    if (name !== resolver) entries.push('package/metadata.json', 'package/bin');
    execFileSync('tar', ['-czf', file, '-C', root, ...entries]);
    const spec = `${name}@${version}`;
    const integrity = `sha512-${createHash('sha512').update(fs.readFileSync(file)).digest('base64')}`;
    packages[file] = { spec, integrity };
    files[name] = file;
  }

  const initial = { artifacts: packages, visible: {}, pending: {}, published: [] };
  const writeState = (state) => fs.writeFileSync(stateFile, JSON.stringify(state));
  const readState = () => JSON.parse(fs.readFileSync(stateFile));
  const run = (expectedCommit = commit) => spawnSync(process.execPath, [
    '-e', `require(process.argv[1]).publishCohort(process.argv[2], process.argv[3], process.argv[4], async () => {})
      .catch(error => { console.error(error.message); process.exitCode = 1; });`,
    publisher, artifacts, version, expectedCommit
  ], {
    encoding: 'utf8',
    env: { ...process.env, PATH: `${root}:${process.env.PATH}`, REGISTRY_STATE: stateFile }
  });

  await t.test('missing platform and wrong commit prevent publication', () => {
    writeState(initial);
    fs.renameSync(files[native[0]], `${files[native[0]]}.hold`);
    try {
      const missing = run();
      assert.equal(missing.status, 1);
      assert.match(missing.stderr, /Missing npm packages/);
    } finally {
      fs.renameSync(`${files[native[0]]}.hold`, files[native[0]]);
    }
    const wrongCommit = run('b'.repeat(40));
    assert.equal(wrongCommit.status, 1);
    assert.match(wrongCommit.stderr, /Native package provenance/);
    assert.deepEqual(readState().published, []);
  });

  await t.test('preflights resolver conflicts and distinguishes registry errors from missing versions', () => {
    writeState({ ...initial, visible: { [packages[files[resolver]].spec]: 'sha512-conflict' } });
    assert.match(run().stderr, /exists with different or missing artifact integrity/);
    assert.deepEqual(readState().published, []);
    writeState({ ...initial, error: 'E503' });
    assert.match(run().stderr, /Could not verify/);
    assert.deepEqual(readState().published, []);
  });

  await t.test('retries visibility and resumes an interrupted native-first publication', () => {
    writeState({ ...initial, failure: packages[files[native[1]]].spec });
    assert.match(run().stderr, /Could not publish/);
    const interrupted = readState();
    assert.deepEqual(interrupted.published, [packages[files[native[0]]].spec]);
    delete interrupted.failure;
    writeState(interrupted);
    const result = run();
    assert.equal(result.status, 0, result.stderr);
    assert.deepEqual(readState().published, [...native, resolver].map((name) => `${name}@${version}`));
    assert.equal(run().status, 0);
    assert.equal(readState().published.length, 6);
  });
});
