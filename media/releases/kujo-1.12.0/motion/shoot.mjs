import { chromium } from 'playwright-core';
import { createServer } from 'node:http';
import fs from 'node:fs';
import path from 'node:path';
const sample = !process.argv.includes('--film');
const server = createServer((req, res) => {
    let file = path.resolve('.' + req.url);
    const relative = path.relative(process.cwd(), file);
    const allowed =
        [
            'motion.html',
            'motion.js',
            'K.svg',
            'DepartureMono-Regular.woff2',
        ].includes(relative) ||
        (relative.startsWith('node_modules/three/') &&
            relative.endsWith('.js'));
    if (
        !allowed ||
        !file.startsWith(process.cwd() + '/') ||
        !fs.existsSync(file)
    ) {
        res.writeHead(404);
        res.end();
        return;
    }
    res.setHeader(
        'Content-Type',
        {
            js: 'text/javascript',
            html: 'text/html',
            svg: 'image/svg+xml',
            woff2: 'font/woff2',
        }[file.split('.').pop()] || 'application/octet-stream',
    );
    fs.createReadStream(file).pipe(res);
}).listen(0, '127.0.0.1');
let b;
try {
    b = await chromium.launch({
        channel: 'chrome',
        args: ['--enable-gpu', '--disable-background-timer-throttling'],
    });
    let p = await b.newPage();
    p.on('pageerror', (e) => console.error(e));
    p.on('console', (e) => {
        if (e.type() === 'error') console.error(e.text());
    });
    await p.goto('http://127.0.0.1:' + server.address().port + '/motion.html');
    await p.waitForFunction(() => window.draw);
    let times = [
        0.45, 2.9, 5.3, 8.5, 11, 13.8, 16.8, 19.7, 23, 26.5, 30.6, 32.8, 36, 39,
        44.5, 48, 51, 55, 58.7, 62, 64.6, 67,
    ];
    fs.mkdirSync('rush', { recursive: true });
    const end = sample ? times.length : 1652;
    for (let j = 0; j < end; j++) {
        let file = sample
            ? 'rush/p' + String(j).padStart(2, '0') + '.jpg'
            : 'rush/' + String(j).padStart(5, '0') + '.jpg';
        if (!sample && fs.existsSync(file)) continue;
        let frame = await p.evaluate(
            ([t, small]) => window.draw(t, small),
            [sample ? times[j] : j / 24, sample],
        );
        fs.writeFileSync(file, Buffer.from(frame.split(',')[1], 'base64'));
        if (j % 120 === 0) console.log(j, new Date().toISOString());
    }
} finally {
    if (b) await b.close();
    server.close();
}
