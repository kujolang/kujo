import { chromium } from 'playwright-core';
import { strict as assert } from 'node:assert';
import fs from 'node:fs';
const url = 'https://kujo-1-12-motion.devio-digital.workers.dev/';
const b = await chromium.launch({ channel: 'chrome' });
try {
    const p = await b.newPage();
    p.setDefaultTimeout(60000);
    await p.goto(url, { waitUntil: 'domcontentloaded' });
    await p.evaluate(async () => {
        const v = document.querySelector('video');
        v.muted = true;
        v.textTracks[0].mode = 'showing';
        await v.play();
    });
    await p.waitForFunction(
        () => document.querySelector('video').currentTime > 0.45,
    );
    for (let [name, t] of [
        ['Promise ordering', 40],
        ['Platforms', 80],
        ['Selective imports', 10.4],
    ]) {
        await p.getByRole('button', { name }).click();
        await p.waitForFunction((x) => {
            const v = document.querySelector('video');
            return (
                v.currentTime > x + 0.2 &&
                v.currentTime < x + 3 &&
                v.readyState >= 2 &&
                v.textTracks[0].activeCues.length === 1
            );
        }, t);
        console.log('Playback verified', name);
    }
    await p.setViewportSize({ width: 390, height: 844 });
    const info = await p.evaluate(() => {
        let v = document.querySelector('video');
        return [
            v.videoWidth,
            v.videoHeight,
            v.duration,
            v.textTracks[0].cues.length,
            document.documentElement.scrollWidth,
            document.fonts.check('14px Departure'),
        ];
    });
    assert.deepEqual(info, [1920, 1080, 88, 23, 390, true]);
    console.log(info);
} finally {
    await b.close();
}
