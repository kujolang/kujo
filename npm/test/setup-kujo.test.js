'use strict';

const assert = require('node:assert/strict');
const { spawnSync } = require('node:child_process');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const test = require('node:test');

const installer = path.resolve(__dirname, '../../.github/actions/setup-kujo/install.sh');

test('setup-kujo verifies the exact cached runtime before exporting outputs', {
  skip: !['darwin', 'linux'].includes(process.platform)
}, () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'setup-kujo-test-'));
  try {
    const checksum = 'a'.repeat(64);
    const output = path.join(root, 'output');
    const githubPath = path.join(root, 'path');
    const install = (revision, status, metadataChecksum = checksum) => {
      fs.writeFileSync(path.join(root, 'kujo'), `#!/bin/sh\nprintf '%s\\n' 'kujo ${revision}'\nexit ${status}\n`, {
        mode: 0o755
      });
      const asset = `kujo-v1.2.3-${process.platform === 'darwin' ? 'macos' : 'linux'}-${process.arch}.tar.gz`;
      fs.writeFileSync(path.join(root, 'setup-kujo.env'), [
        'version=v1.2.3',
        `checksum=${metadataChecksum}`,
        `asset=${asset}`,
        'provenance_url=https://github.com/kujolang/kujo/releases/tag/v1.2.3',
        ''
      ].join('\n'));
      return spawnSync('bash', [installer, 'v1.2.3', root], {
        encoding: 'utf8',
        env: { ...process.env, GITHUB_OUTPUT: output, GITHUB_PATH: githubPath }
      });
    };

    for (const [version, status] of [['1.2.30', 0], ['1.2.3', 4]]) {
      const result = install(version, status);
      assert.equal(result.status, 1, result.stderr);
      assert.match(result.stderr, /installed binary version mismatch/);
      assert.equal(fs.existsSync(output), false);
      assert.equal(fs.existsSync(githubPath), false);
    }
    assert.match(install('1.2.3', 0, 'invalid').stderr, /cached release checksum is malformed/);
    const result = install('1.2.3', 0);
    assert.equal(result.status, 0, result.stderr);
    assert.ok(fs.readFileSync(output, 'utf8').includes(`checksum=${checksum}\n`));
    assert.equal(fs.readFileSync(githubPath, 'utf8'), `${root}\n`);
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});
