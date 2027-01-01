'use strict';

const { execFileSync, spawnSync } = require('node:child_process');
const { createHash } = require('node:crypto');
const fs = require('node:fs');
const path = require('node:path');
const { setTimeout: delay } = require('node:timers/promises');
const { TARGETS } = require('../runtime');
const { assertNoLifecycleScripts, npmInvocation } = require('./package-utils');

const nativeNames = Object.values(TARGETS).map(({ packageName }) => packageName);
const resolverName = '@kujolang/kujo-runtime';
const names = [...nativeNames, resolverName];

function readEntry(file, entry) {
  return JSON.parse(execFileSync('tar', ['-xOf', file, `package/${entry}`], { encoding: 'utf8' }));
}

async function readCohort(root, version, expectedCommit) {
  if (!/^\d+\.\d+\.\d+$/.test(version)) throw new Error('Expected an exact stable npm version');
  if (!/^[0-9a-f]{40}$/.test(expectedCommit)) throw new Error('Expected a full release commit SHA');
  const archives = fs.readdirSync(root, { recursive: true })
    .filter((file) => /^kujolang-kujo-.*\.tgz$/.test(path.basename(file)));
  const packages = new Map();
  for (const archive of archives) {
    const file = path.resolve(root, archive);
    const manifest = readEntry(file, 'package.json');
    const { name } = manifest;
    if (!names.includes(name) || manifest.version !== version || packages.has(name)) {
      throw new Error(`Unexpected or duplicate package in ${archive}: ${name}@${manifest.version}`);
    }
    assertNoLifecycleScripts(manifest, archive);
    if (name === resolverName) {
      const dependencies = manifest.optionalDependencies || {};
      if (Object.keys(dependencies).length !== nativeNames.length ||
          nativeNames.some((nativeName) => dependencies[nativeName] !== version)) {
        throw new Error(`${name} must depend on the complete native cohort at ${version}`);
      }
    } else {
      const metadata = readEntry(file, 'metadata.json');
      const target = name.slice('@kujolang/kujo-'.length);
      const checksum = entry => createHash('sha256').update(execFileSync('tar',
        ['-xOf', file, 'package/bin/' + entry], { maxBuffer: 256 * 1024 * 1024 })).digest('hex');
      if (metadata.addonSha256 !== checksum('kujo.node') ||
          metadata.sha256 !== checksum(target.startsWith('win32') ? 'kujo.exe' : 'kujo') ||
          metadata.target !== target || metadata.runtimeVersion !== version ||
          metadata.gitCommit !== expectedCommit) {
        throw new Error(`Native package provenance differs from the cohort: ${archive}`);
      }
    }
    const hash = createHash('sha512');
    for await (const bytes of fs.createReadStream(file)) hash.update(bytes);
    packages.set(name, { file, spec: `${name}@${version}`, integrity: `sha512-${hash.digest('base64')}` });
  }
  const missing = names.filter((name) => !packages.has(name));
  if (missing.length) throw new Error(`Missing npm packages: ${missing.join(', ')}`);
  return names.map((name) => packages.get(name));
}

function npm(args, options) {
  const invocation = npmInvocation(args);
  const result = spawnSync(invocation.command, invocation.args, { encoding: 'utf8', ...options });
  if (result.error) throw result.error;
  return result;
}

function isPublished({ spec, integrity }) {
  const result = npm([
    'view', spec, 'dist.integrity', '--json', '--prefer-online',
    '--fetch-retries=0', '--fetch-timeout=15000'
  ]);
  const detail = result.stdout.trim();
  if (result.status !== 0) {
    const code = detail && JSON.parse(detail)?.error?.code;
    if (code === 'E404' || code === 'ETARGET') return false;
    throw new Error(`Could not verify ${spec}: ${result.stderr.trim() || code || result.status}`);
  }
  if (!detail || JSON.parse(detail) !== integrity) {
    throw new Error(`${spec} exists with different or missing artifact integrity`);
  }
  return true;
}

async function publishCohort(root, version, expectedCommit, wait = delay) {
  const packages = await readCohort(root, version, expectedCommit);
  // Check every package, including the resolver, before the first mutation.
  const present = packages.map(isPublished);
  for (const [index, pkg] of packages.entries()) {
    if (!present[index]) {
      const result = npm(['publish', pkg.file, '--access', 'public', '--provenance', '--ignore-scripts'], {
        stdio: 'inherit'
      });
      if (result.status !== 0) throw new Error(`Could not publish ${pkg.spec}`);
      let visible = isPublished(pkg);
      for (let attempt = 0; !visible && attempt < 20; attempt++) {
        await wait(15000);
        visible = isPublished(pkg);
      }
      if (!visible) throw new Error(`${pkg.spec} did not become visible in the registry`);
    }
    process.stdout.write(`${pkg.spec} is publicly visible with exact reviewed integrity\n`);
  }
}

if (require.main === module) {
  const [root, version, expectedCommit] = process.argv.slice(2);
  publishCohort(root, version, expectedCommit).catch((error) => {
    process.stderr.write(`npm release: ${error.message}\n`);
    process.exitCode = 1;
  });
}

module.exports = { publishCohort };
