'use strict';

const { execFileSync } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');

const root = path.resolve(__dirname, '../native');
const debug = process.argv.includes('--debug');
const out = path.resolve(process.env.CARGO_TARGET_DIR || path.join(root, 'target'), debug ? 'debug' : 'release');
const library = { darwin: 'libkujo_node.dylib', win32: 'kujo_node.dll', linux: 'libkujo_node.so' }[process.platform];
execFileSync('cargo', ['build', '--locked', '--manifest-path', path.join(root, 'Cargo.toml'),
  ...(debug ? [] : ['--release'])], { stdio: 'inherit' });
const dest = path.join(out, 'kujo.node');
fs.copyFileSync(path.join(out, library), dest);
console.log(dest);
