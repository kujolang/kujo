// Like Tiny Builds, render real chart labels and the bundled typeface in Chromium.
const { chromium } = require('playwright');
const { execFileSync } = require('node:child_process');
const fs = require('node:fs');
const { pathToFileURL } = require('node:url');
const assert = require('node:assert/strict');
process.chdir(__dirname + '/public');
(async () => {
    const browser = await chromium.launch(
        process.env.CHROME ? { executablePath: process.env.CHROME } : {},
    );
    try {
        const page = await browser.newPage({ viewport: { width: 1200, height: 630 } });
        await page.goto(pathToFileURL(process.cwd() + '/index.html').href);
        const specs = await page.evaluate(() => {
            const chart = (r, m, i = 0) => [
                ...data[r].map((v) => v[i][m]),
                unit(m),
                ...phases[r].slice(3, 5),
            ];
            return {
                native: [
                    'Native compilation',
                    'Phase 5',
                    'Wall time · 96 programs · 160 answers per batch',
                    ...chart(6, 0),
                ],
                cache: [
                    'Warm startup',
                    'Phase 1',
                    'Launch time · one checked input · direct VM',
                    ...chart(2, 4),
                ],
                light: ['Peak memory', 'Phase 3', 'Peak resident memory · 96 programs', ...chart(4, 2)],
                vm: [
                    'Faster long batches',
                    'Phase 4',
                    '95th percentile · 768 batches per trial',
                    ...chart(5, 3),
                ],
                edit: [
                    'Edit distance',
                    'Native loops',
                    'Wall time · 160 answers per batch',
                    ...chart(7, 0, tasks.find((t) => t.id === 'edit').i),
                ],
                size: [
                    'Smaller runners',
                    'Phase 3',
                    'Stripped executables · excludes shared bytecode',
                    ...fileGroups[0].slice(1).map((v) => v[1]),
                    'bytes',
                    'Bytecode VM',
                    'Static light VM',
                ],
            };
        });
        for (const [name, [title, phase, desc, x, y, u, a, b]] of Object.entries(specs)) {
            assert(x > y && y > 0);
            await page.evaluate(
                async ({ title, phase, desc, x, y, u, a, b }) => {
                    const display = (n) =>
                        n.toLocaleString('en-US', { maximumFractionDigits: u === 'ms' ? 3 : 1 }) +
                        ' ' +
                        u;
                    const gain =
                        u === 'ms'
                            ? (x / y).toFixed(2) + '× faster'
                            : (100 - (100 * y) / x).toFixed(1) + '% less';
                    document.body.innerHTML =
                        '<div class="top"><div class="brand"><img width="58" height="58" src="k.svg" alt="">Kujo / Speed Lab</div><small>' +
                        phase +
                        '</small></div><h1>' +
                        title +
                        '<span>.</span></h1><p>' +
                        desc +
                        '</p>' +
                        bar(a, display(x), x, x, true) +
                        bar(b, display(y), y, x, false) +
                        '<footer><strong>' +
                        gain +
                        '</strong><span>Linux x64 · ' +
                        (u === 'bytes' ? 'file size' : '3 paired trials') +
                        ' · kujolang.ai</span></footer>';
                    const style = document.createElement('style');
                    style.textContent =
                        'body{padding:44px 62px;font:24px var(--mono)}.brand{font:36px var(--mono);gap:20px}small{font-size:23px}h1{font-size:76px;margin:35px 0 8px}p{font-size:24px;margin-bottom:36px}.measure{font-size:27px;margin:22px 0 10px}.track{height:22px}footer{font-size:21px;margin-top:37px;padding-top:20px}strong{font:42px var(--mono);color:var(--mint)}';
                    document.head.append(style);
                    await document.fonts.ready;
                    await document.querySelector('img').decode();
                },
                { title, phase, desc, x, y, u, a, b },
            );
            assert(
                await page.evaluate(
                    () => document.body.scrollHeight <= 630 && document.body.scrollWidth <= 1200,
                ),
            );
            await page.screenshot({ path: 'share/' + name + '.png' });
        }
        process.chdir('share');
        execFileSync('zip', [
            '-q',
            '-X',
            'kujo-speed-lab.zip',
            ...Object.keys(specs).map((n) => n + '.png'),
        ]);
    } finally {
        await browser.close();
    }
})();
