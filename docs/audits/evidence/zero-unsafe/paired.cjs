// Release comparison harness. Node observes wall time outside both Kujo builds.
// Usage: node paired.cjs BASELINE_DIR CANDIDATE_DIR OUTPUT.json [pairs] [--launcher-only|--runtime-cli|--startup-cli|--safe-backend|--safe-default|--safe-startup]
'use strict';
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const crypto = require('node:crypto');
const { spawnSync } = require('node:child_process');
const [base, candidate, output, count = '20'] = process.argv.slice(2);
const pairs = Number(count);
const safeStartup = process.argv[6] === '--safe-startup';
const safeDefault = safeStartup || process.argv[6] === '--safe-default';
const compareSafe = safeDefault || process.argv[6] === '--safe-backend';
const launcherOnly = compareSafe || process.argv[6] === '--launcher-only';
const runtimeCli = process.argv[6] === '--runtime-cli';
const startupCli = process.argv[6] === '--startup-cli';
const binaries = runtimeCli || startupCli ? ['kujo'] : launcherOnly ? ['kujo-run'] : ['kujo-run', 'kujo', 'codec'];
if (!output || !Number.isSafeInteger(pairs) || pairs < 1) throw Error('missing output or invalid count');
if (fs.existsSync(output)) throw Error('choose a fresh output file');
const env = { ...process.env, RAYON_NUM_THREADS: '4' };
delete env.DISABLE_JIT;
delete env.DEBUG_JIT;
delete env.KUJO_TRACE_SAFE_BACKEND;
const builds = [base, candidate].map(dir => Object.fromEntries(binaries.map(name =>
    [name, path.resolve(dir, name)])));
const hashes = builds.map(build => Object.fromEntries(Object.entries(build).map(([name, file]) =>
    [name, crypto.createHash('sha256').update(fs.readFileSync(file)).digest('hex')])));
const report = { hashes, pairs, os: [os.platform(), os.arch(), os.release()], cpu: os.cpus()[0].model,
    load: [os.loadavg()], workloads: {}, failures: [] };
if (compareSafe) report.backends = ['--jit', safeDefault ? 'default' : '--safe-backend'];
const cases = [['cli', 'version'], ['cli', 'calls_sustained'], ['cli', 'startup'], ['vm', 'startup'], ['jit', 'startup']];
for (const input of ['scalar', 'owned', 'callback', 'integer_keys', 'checked']) {
    for (const mode of ['vm', 'jit']) cases.push([mode, input]);
}
cases.push(['codec', 'roundtrip']);
function measure(build, mode, input) {
    const program = runtimeCli ? 'kujo' : mode === 'codec' ? 'codec' : mode === 'cli' ? 'kujo' : 'kujo-run';
    const args = input === 'version' ? ['--version'] : mode === 'codec' ? [] : [...(runtimeCli || mode === 'cli' ? ['run'] : []), ...(mode === 'jit' ? (compareSafe && build === builds[1] ? (safeDefault ? [] : ['--safe-backend']) : ['--jit']) : []),
        path.join(__dirname, input + '.kujo')];
    const begin = process.hrtime.bigint();
    const r = spawnSync(build[program], args, { encoding: 'utf8', env, timeout: 60000 });
    const wall_ns = Number(process.hrtime.bigint() - begin);
    if (r.error || r.status !== 0) throw Error(String(r.error || r.signal || r.status) + ' ' + r.stderr.slice(0, 350));
    const text = r.stdout.trim();
    if (mode === 'codec') {
        const rows = text.split(/\r?\n/);
        if (rows.length !== 3) throw Error(text);
        const data = { wall_ns };
        for (const row of rows) {
            if (!/^(OpenExr|Png|Jpeg) \d+ \d+ \d+$/.test(row)) throw Error(row);
            const [format, enc, dec, bytes] = row.split(' ');
            data[format + '_encode_us'] = Number(enc);
            data[format + '_decode_us'] = Number(dec);
            data[format + '_bytes'] = Number(bytes);
        }
        return data;
    }
    if (input === 'version') {
        if (!/1\.(10|11)\.0/.test(text)) throw Error(text.slice(0, 350));
        return { wall_ns };
    }
    if (input === 'calls_sustained') {
        if (text !== '200000') throw Error(text.slice(0, 350));
        return { wall_ns };
    }
    if (!/^[1-9]\d*$/.test(text) || (input === 'startup' && text !== '42')) throw Error(text.slice(0, 350));
    return input === 'startup' ? { wall_ns } : { wall_ns, kernel_ns: Number(text) };
}
for (const [mode, input] of cases) {
    if (safeStartup && input !== 'startup') continue;
    if (startupCli && (mode !== 'cli' || input === 'calls_sustained')) continue;
    if (runtimeCli && (mode === 'codec' || mode === 'cli' || input === 'startup')) continue;
    if (launcherOnly && mode !== 'vm' && mode !== 'jit') continue;
    if (compareSafe && mode !== 'jit') continue;
    const name = (compareSafe ? 'safe_vs_jit' : mode) + '/' + input;
    const results = [];
    for (let i = -2; i < pairs; i++) {
        const row = [];
        for (const index of (i % 2 ? [1, 0] : [0, 1])) {
            try { row[index] = measure(builds[index], mode, input); }
            catch (error) { report.failures.push({ name, index, i, error: error.message }); }
        }
        if (!row[0] || !row[1]) break;
        if (i >= 0) results.push(row);
    }
    report.workloads[name] = results;
    report.load.push(os.loadavg());
    console.log(name, results.length);
    fs.writeFileSync(output, JSON.stringify(report) + '\n');
}
if (report.failures.length) {
    console.error(report.failures);
    process.exitCode = 1;
}
