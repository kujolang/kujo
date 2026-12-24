import { readFileSync, readdirSync, writeFileSync } from 'node:fs';
const read = (name) => readFileSync(new URL('public/' + name, import.meta.url));
const embed = (name, mime) => 'data:' + mime + ';base64,' + read(name).toString('base64');
const cards = Object.fromEntries(
    readdirSync(new URL('public/share/', import.meta.url))
        .filter((file) => file.endsWith('.png'))
        .map((file) => [file.slice(0, -4), embed('share/' + file, 'image/png')]),
);
const html = read('index.html')
    .toString()
    .replace(
        '<link rel="stylesheet" href="style.css">',
        () => '<style>' + read('style.css') + '</style>',
    )
    .replaceAll('k.svg', embed('k.svg', 'image/svg+xml'))
    .replace('chip.svg', embed('chip.svg', 'image/svg+xml'))
    .replace('DepartureMono-Regular.woff2', embed('DepartureMono-Regular.woff2', 'font/woff2'))
    .replace('share/kujo-speed-lab.zip', embed('share/kujo-speed-lab.zip', 'application/zip'))
    .replace(/<meta property="og:image".*\n/, '')
    .replace(/<script defer .*\n/g, '')
    .replace(
        '</body>',
        () =>
            '<script>window.kujoCards=' +
            JSON.stringify(cards) +
            ';\n' +
            read('data.js') +
            read('app.js') +
            '</script></body>',
    );
writeFileSync(process.argv[2], html + '\n<!--\n' + read('DepartureMono-LICENSE.txt') + '\n-->\n', {
    flag: 'wx',
});
