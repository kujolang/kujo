'use strict';
const el = (id) => document.getElementById(id);
const phases = [
    [
        'original',
        'Original',
        'Published results',
        'C',
        'Kujo 1.11',
        'The original Language Index measured Kujo running the full suite from source. C provides the reference on the same machine.',
    ],
    [
        'release',
        'Phase 0',
        'Release control',
        'First arm',
        'Second arm',
        'Two copies of the same release establish how much times vary without changing the code. Both run with caching off.',
    ],
    [
        'direct',
        'Phase 1',
        'Bytecode cache',
        'Cache off',
        'Warm cache',
        'A directly linked VM reuses compiled instructions on repeat launches. Both arms use the same executable.',
    ],
    [
        'artifact',
        'Phase 2',
        'Precompiled bytecode',
        'Warm source',
        'Bytecode',
        'Build the program once and run the verified file without source. Startup improved, but the slowest batches took longer.',
    ],
    [
        'light-final',
        'Phase 3',
        'Lightweight runtime',
        'Bytecode',
        'Light VM',
        'A smaller launcher starts only the runtime features this workload needs. Both arms read the same bytecode.',
    ],
    [
        'vm-final',
        'Phase 4',
        'VM execution',
        'Light VM',
        'Optimized VM',
        'The VM avoids temporary values and repeated argument copies in loops. Look at the batch p95 to see the effect on slower programs.',
    ],
    [
        'native-final',
        'Phase 5',
        'Native compilation',
        'Optimized VM',
        'Native',
        'Kujo compiled all 96 programs into one standalone Linux executable. Each launch runs machine code directly.',
    ],
    [
        'edit-final',
        'Edit fix',
        'Edit distance',
        'Phase 5',
        'Optimized',
        'Faster indexed loops cut edit distance from 3.413 to 0.909 ms per batch. The summary covers the full suite. Search for edit to inspect the individual program.',
    ],
    [
        'main-check/final/source',
        'Source',
        'Main · source',
        'Old main',
        'New main',
        'The ordinary source launcher compared with main before the merge. This includes the follow-up fix for integer counter updates.',
    ],
    [
        'main-check/final/native',
        'Final',
        'Main · native',
        'Edit fix',
        'Main native',
        'The merged native build keeps the I/O permission checks and bounded write retries. The small differences here are within normal run variation.',
    ],
];
const metrics = ['Wall time', 'CPU time', 'Peak RSS', 'Batch p95', 'Startup'];
const tasks = Object.entries(snapshot.tasks).map(([id, family], i) => ({ id, family, i: i + 1 }));
const data = phases.map(([key]) => snapshot.rounds[key]);
const num = (n, m) => n.toLocaleString('en-US', { maximumFractionDigits: m === 2 ? 1 : 3 });
const unit = (m) => (m === 2 ? 'KiB' : 'ms');
const value = (n, m) => num(n, m) + ' ' + unit(m);
const change = (a, b) => {
    const pct = (b / a - 1) * 100;
    return Math.abs(pct) < 0.005 ? '≈ 0%' : (pct > 0 ? '+' : '−') + Math.abs(pct).toFixed(2) + '%';
};
const track = (n, max, old = false) =>
    '<div class="track ' + (old ? 'old' : '') + '"><i style="width:' + (100 * n) / max + '%"></i></div>';
const bar = (label, text, n, max, old) =>
    '<div class="measure"><span>' +
    label +
    '</span><span>' +
    text +
    '</span></div>' +
    track(n, max, old);
let round = 6,
    metric = 0,
    expanded,
    timer,
    csvURL;
const other = () => round !== 0 && el('compare').value === 'original';
const arms = () => [other() ? data[0][1] : data[round][0], data[round][1]];
const labels = () => [other() ? 'Original' : phases[round][3], phases[round][4]];
const pressed = (parent, current) =>
    [...el(parent).children].forEach((b, i) => b.setAttribute('aria-pressed', i === current));
function show() {
    const [key, tab, title, , , intro] = phases[round];
    const [before, after] = arms().map((rows) => rows[0]);
    const [a, b] = labels();
    pressed('rounds', round);
    el('stage').textContent =
        tab +
        ' / ' +
        (round === 0 ? 'Published run' : '3 paired trials') +
        (!other() && before[0] / after[0] >= 1.05
            ? ' / ' + (before[0] / after[0]).toFixed(2) + '× wall speedup'
            : '');
    el('heading').textContent = title;
    el('intro').textContent = intro;
    el('back').disabled = round === 0;
    el('next').disabled = round === phases.length - 1;
    el('compare').hidden = !round;
    for (const o of el('sort').options) o.disabled = other() && ['gain', 'loss'].includes(o.value);
    el('metrics').innerHTML = metrics
        .map(
            (name, i) =>
                '<button>' +
                name +
                '<strong>' +
                value(after[i], i) +
                '</strong><em class="' +
                (other() ? '' : after[i] > before[i] ? 'bad' : 'good') +
                '">' +
                (other() ? 'vs ' + num(before[i], i) : change(before[i], after[i])) +
                '</em></button>',
        )
        .join('');
    pressed('metrics', metric);
    el('chartTitle').textContent = metrics[metric] + (metric === 4 ? ' · one input' : ' · 160 answers');
    el('notice').textContent = other()
        ? 'Different hosts and builds. These historical values cannot establish a speedup.'
        : 'Lower is better. Both bars start at zero and share one scale.';
    const x = before[metric],
        y = after[metric],
        max = Math.max(x, y);
    el('bars').innerHTML =
        bar(a, value(x, metric), x, max, true) + bar(b, value(y, metric), y, max, false);
    el('outcome').textContent = other()
        ? 'Historical comparison'
        : metric === 2
          ? change(x, y) + ' peak memory'
          : change(x, y) + ' time' + (x / y >= 1.01 ? ' · ' + (x / y).toFixed(2) + '× speedup' : '');
    el('receipt').href =
        round === 0
            ? 'https://github.com/ParkerrDev/language-index/tree/b17ba1b1cd7c8157bf80695a66cea4156b93a5c3/data'
            : 'https://github.com/kujolang/kujo/tree/2794aa02f482e71d0fa08eddfc8b541e3a6512ad/benchmarks/language-index/evidence/linux/' +
              key;
    tests();
}
function tests() {
    const m = metric === 4 ? 0 : metric;
    const [before, after] = arms();
    const [a, b] = labels();
    const query = el('search').value.trim().toLowerCase().replaceAll(' ', '_');
    const rows = tasks
        .filter((t) => (!el('family').value || t.family === el('family').value) && t.id.includes(query))
        .map((t) => ({ ...t, x: before[t.i][m], y: after[t.i][m] }));
    const order = el('sort').value;
    if (order !== 'order')
        rows.sort((u, v) =>
            order === 'slow' ? v.y - u.y : (u.y / u.x - v.y / v.x) * (order === 'gain' ? 1 : -1),
        );
    el('left').textContent = a;
    el('right').textContent = b;
    el('delta').textContent = other() ? 'Bars' : 'Change';
    el('wins').textContent =
        metrics[m] +
        ' (' +
        unit(m) +
        ') · ' +
        rows.length +
        ' of 96 shown' +
        (other()
            ? ' · Different hosts'
            : ' · ' + rows.filter((r) => r.y < r.x).length + ' lower in ' + b) +
        '. Select a program for its history.' +
        (metric === 4 ? ' Startup uses a separate probe, so rows show wall time.' : '');
    el('list').innerHTML =
        rows
            .map(({ id, family, i, x, y }) => {
                const open = expanded === id;
                const max = Math.max(x, y);
                let html =
                    '<button class="grid" data-id="' +
                    id +
                    '" aria-expanded="' +
                    open +
                    '"><span>' +
                    (open ? '−' : '+') +
                    ' ' +
                    id +
                    '<b>' +
                    family +
                    '</b></span><span>' +
                    num(x, m) +
                    '</span><span>' +
                    num(y, m) +
                    '</span><span>' +
                    (other() ? '' : change(x, y)) +
                    '<div class="mini"><i style="width:' +
                    (x / max) * 100 +
                    '%"></i><i style="width:' +
                    (y / max) * 100 +
                    '%"></i></div></span></button>';
                if (open) {
                    const history = data.map((pair) => pair[1][i][m]);
                    html +=
                        '<div class="history"><small>Across hosts · ' +
                        metrics[m] +
                        '</small>' +
                        history
                            .map(
                                (n, j) =>
                                    '<div><span>' +
                                    phases[j][1] +
                                    '</span>' +
                                    track(n, Math.max(...history), j !== round) +
                                    '<span>' +
                                    value(n, m) +
                                    '</span></div>',
                            )
                            .join('') +
                        '</div>';
                }
                return html;
            })
            .join('') || '<p class="inside">No matching tests. Try a different name or family.</p>';
    const csv = [
        [
            'round',
            'comparison',
            'task',
            'family',
            'arm',
            'wall_ms',
            'cpu_ms',
            'peak_kib',
            'batch_p95_ms',
        ],
    ];
    for (const t of rows)
        for (const [label, vals] of [
            [a, before],
            [b, after],
        ])
            csv.push([
                phases[round][0],
                other() ? 'historical' : 'same host',
                t.id,
                t.family,
                label,
                ...vals[t.i],
            ]);
    if (csvURL) URL.revokeObjectURL(csvURL);
    csvURL = URL.createObjectURL(
        new Blob([csv.map((r) => r.join(',')).join('\r\n')], { type: 'text/csv' }),
    );
    el('csv').href = csvURL;
    el('csv').download = 'kujo-round-' + round + '.csv';
}
function stop() {
    clearInterval(timer);
    timer = null;
    el('play').textContent = '▶ Play';
}
function jump(to) {
    stop();
    round = to;
    show();
}
el('play').onclick = () => {
    if (timer) return stop();
    round = 0;
    show();
    el('play').textContent = 'Ⅱ Pause';
    timer = setInterval(() => {
        round++;
        show();
        if (round === phases.length - 1) stop();
    }, 4000);
};
el('next').onclick = () => jump(round + 1);
el('back').onclick = () => jump(round - 1);
el('rounds').innerHTML = phases.map((p) => '<button>' + p[1] + '</button>').join('');
[...el('rounds').children].forEach((b, i) => (b.onclick = () => jump(i)));
el('metrics').onclick = (e) => {
    const btn = e.target.closest('button');
    if (btn) {
        metric = [...el('metrics').children].indexOf(btn);
        show();
        el('metrics').children[metric].focus({ preventScroll: true });
    }
};
el('list').onclick = (e) => {
    const button = e.target.closest('button');
    if (!button) return;
    stop();
    expanded = expanded === button.dataset.id ? null : button.dataset.id;
    tests();
    el('list')
        .querySelector('[data-id="' + button.dataset.id + '"]')
        .focus({ preventScroll: true });
};
for (const f of new Set(tasks.map((t) => t.family))) el('family').add(new Option(f, f));
for (const id of ['family', 'search', 'sort'])
    el(id).oninput = () => {
        el('list').scrollTop = 0;
        tests();
    };
el('reset').onclick = () => {
    el('family').value = el('search').value = '';
    el('sort').value = 'order';
    expanded = null;
    tests();
};
el('compare').onchange = () => {
    el('sort').value = 'order';
    show();
};
const fileGroups = [
    ['Stripped runners · Phase 3', ['Bytecode VM', 23414328], ['Static light VM', 2573400]],
    ['Standalone native · complete suite', ['Phase 5', 28576], ['Edit fix', 27485], ['Main', 27707]],
];
el('files').innerHTML = fileGroups
    .map(
        ([title, ...files]) =>
            '<h3>' +
            title +
            '</h3>' +
            files.map(([name, n], i) => bar(name, num(n, 2) + ' bytes', n, files[0][1], !i)).join(''),
    )
    .join('');
const assets = window.kujoCards || {};
const cards = {
    native: 'VM to native',
    cache: 'Warm startup',
    light: 'Peak memory',
    vm: 'VM batch p95',
    edit: 'Edit distance',
    size: 'Runner sizes',
};
el('gallery').innerHTML = Object.entries(cards)
    .map(
        ([key, name]) =>
            '<a href="' +
            (assets[key] || 'share/' + key + '.png') +
            '" download="kujo-' +
            key +
            '.png"><img width="1200" height="630" loading="lazy" src="' +
            (assets[key] || 'share/' + key + '.png') +
            '" alt="' +
            name +
            ' benchmark">↓ ' +
            name +
            '</a>',
    )
    .join('');
show();
