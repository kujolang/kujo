import { createCanvas } from '@napi-rs/canvas';
import fs from 'node:fs';
import { logo } from './brand.mjs';
const sheet = createCanvas(1920, 1080),
    c = sheet.getContext('2d');
const copy = [
    [
        'MODULE  /  SELECTIVE IMPORT',
        'LOAD ONCE',
        'One evaluation per import statement',
        'Cached exports refresh on replacement',
    ],
    [
        'NETWORK  /  OPT IN',
        'HTTP/2',
        'HTTPS protocol negotiation',
        'Private VM stack for HTTP callbacks',
    ],
    [
        'PROCESS  /  PIPELINE',
        'pipe_bytes',
        'Concurrent commands. Bounded output.',
        'CLI helpers   /   Bash completion',
    ],
    [
        'TYPES  /  OPT IN',
        'true  false',
        'kujo run --typed-builtins',
        'Membership checks + exact min/max',
    ],
    [
        'SOURCE  /  RUST',
        'ZERO',
        'Executable unsafe matches',
        'Kujo source inventory',
    ],
    [
        'SHIP  /  NATIVE + NPM',
        '5 TARGETS',
        'Linux and macOS    x64 + arm64',
        'Windows            x64',
    ],
];
const E = (x) => 1 - (1 - Math.max(0, Math.min(1, x))) ** 4;
function box(x, y, w, h, f = '#0a0a0a') {
    c.fillStyle = f;
    c.fillRect(x, y, w, h);
}
function txt(s, x, y, n, w = 1280) {
    c.font = '400 ' + n + 'px "Departure Mono"';
    c.textBaseline = 'middle';
    c.fillStyle = 'black';
    c.fillText(s, x, y, w);
}
function paper(i) {
    const a = createCanvas(1640, 1130),
        d = a.getContext('2d');
    box(0, 0, 1640, 1130, '#f5f5f3');
    for (let j = 0; j < 17; j++) {
        for (let x of [24, 1572]) box(x, j * 67 + 10, 44, 34, '#151515');
    }
    for (let x of [92, 1546]) box(x, 0, 3, 1130);
    for (let x = 112; x < 1490; x += 30) box(x, 20, 17, 3);
    const [label, main, sub, other] = copy[i];
    logo(c, 142, 82, 107);
    txt('KUJO   /   1.12.0', 284, 137, 49);
    txt('ORDER   003', 1062, 137, 51);
    box(133, 228, 1368, 7);
    txt(label, 139, 304, 51);
    txt(main, 127, 515, 233, 1340);
    box(131, 679, 1364, 7);
    txt(sub, 138, 757, 63, 1310);
    txt(other, 138, 849, 49);
    let x = 138;
    for (let j = 0; x < 1200; j++) {
        let n = 4 + Math.floor(15 * Math.abs(Math.sin(j * 51)));
        box(x, 931, n, 109);
        x += n + (j % 7) + 4;
    }
    txt('0' + (i + 1), 1264, 979, 106);
    d.drawImage(sheet, 0, 0);
    return a;
}
const tape = copy.map((_, i) => paper(i));
const sample = createCanvas(960, 1080);
for (let i = 0; i < 6; i++) {
    for (let j = 0; j < 77; j++) {
        let t = j / 24,
            p = t / 3.2;
        box(0, 0, 1920, 1080);
        const k = [-0.13, 0.125, -0.07, 0.05, -0.12, 0.1][i],
            dir = i % 2 === 0 ? 1 : -1;
        let sc =
            1.34 -
            0.46 * E(p) +
            0.96 * (1 - E(t / 0.7)) +
            0.77 * (1 - E((3.2 - t) / 0.5));
        c.save();
        c.translate(960, 540);
        c.rotate(k * (1 - p * 0.96));
        c.scale(sc, sc);
        c.translate(
            -820 + dir * (p - 0.5) * 90,
            -420 -
                p * 320 +
                dir * (1 - E(t / 0.44)) * 972 -
                dir * (1 - E((3.2 - t) / 0.45)) * 1230,
        );
        for (let h = -2; h <= 2; h++)
            c.drawImage(tape[(i + h + 6) % 6], 0, h * 1112);
        let z = 1112 * ((t * 0.63) % 1);
        for (let h = -1; h <= 1; h++) {
            let g = c.createLinearGradient(
                0,
                z + h * 1112 - 244,
                0,
                z + h * 1112 + 155,
            );
            g.addColorStop(0, '#0000');
            g.addColorStop(0.6, '#0001');
            g.addColorStop(0.62, '#fff7');
            g.addColorStop(1, '#0000');
            box(0, z + h * 1112 - 244, 1640, 399, g);
        }
        c.restore();
        let v = c.createRadialGradient(920, 540, 330, 920, 540, 1240);
        v.addColorStop(0, '#0000');
        v.addColorStop(1, '#0009');
        box(0, 0, 1920, 1080, v);
        if (j === 14 || j === 49)
            sample
                .getContext('2d')
                .drawImage(sheet, j === 14 ? 0 : 480, i * 180, 480, 180);
        fs.writeFileSync(
            'rush/l' + i + '-' + j + '.jpg',
            sheet.toBuffer('image/jpeg', 92),
        );
    }
}
fs.writeFileSync('labels.jpg', sample.toBuffer('image/jpeg', 95));
