import test from 'node:test';
import assert from 'node:assert/strict';
import worker from './motion-worker.mjs';

globalThis.FixedLengthStream = class extends TransformStream {
    constructor() {
        super();
    }
};
const content = 'abcdefghij';
const env = {
    FILM_BYTES: 10,
    PART_BYTES: 4,
    FILM_SHA: 'v1',
    ASSETS: {
        fetch(url) {
            const index = Number(/reel-(\d+)\.bin/.exec(url)[1]);
            return new Response(content.slice(index * 4, index * 4 + 4));
        },
    },
};
for (const [range, expected, status] of [
    [null, content, 200],
    ['bytes=0-1', 'ab', 206],
    ['bytes=3-8', 'defghi', 206],
    ['bytes=-4', 'ghij', 206],
    ['bytes=4-', 'efghij', 206],
    ['bytes=9-16', 'j', 206],
    ['bytes=10-', '', 416],
    ['bytes=5-3', '', 416],
    ['bytes=-0', '', 416],
])
    test(range || 'full response', async () => {
        const request = new Request(
            'https://example.org/Kujo-1.12-Motion.mp4',
            { headers: range ? { Range: range } : {} },
        );
        const response = await worker.fetch(request, env, { waitUntil() {} });
        assert.equal(response.status, status);
        assert.equal(await response.text(), expected);
    });
