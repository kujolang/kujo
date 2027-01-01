// Keep one seekable MP4 URL across the static asset size boundary.
export default {
    async fetch(request, env, ctx) {
        const size = Number(env.FILM_BYTES),
            chunk = Number(env.PART_BYTES);
        const headers = new Headers({
            'Content-Type': 'video/mp4',
            'Accept-Ranges': 'bytes',
            ETag: '"' + env.FILM_SHA + '"',
            'Cache-Control': 'public, max-age=3600',
        });
        if (request.method === 'HEAD') {
            headers.set('Content-Length', String(size));
            return new Response(null, { headers });
        }
        if (request.method !== 'GET')
            return new Response(null, { status: 405 });
        const validator = request.headers.get('If-Range');
        const range =
            (!validator || validator === headers.get('ETag')) &&
            /^bytes=(\d*)-(\d*)$/i.exec(request.headers.get('Range') || '');
        let start = 0,
            end = size - 1,
            status = 200;
        if (range && (range[1] || range[2])) {
            status = 206;
            start = range[1]
                ? Number(range[1])
                : Math.max(size - Number(range[2]), 0);
            if (range[1] && range[2]) end = Math.min(end, Number(range[2]));
            if (start > end)
                return new Response(null, {
                    status: 416,
                    headers: { 'Content-Range': 'bytes */' + size },
                });
            headers.set(
                'Content-Range',
                'bytes ' + start + '-' + end + '/' + size,
            );
        }
        const { readable, writable } = new FixedLengthStream(end - start + 1);
        const writer = writable.getWriter();
        async function pump() {
            try {
                for (
                    let part = Math.floor(start / chunk);
                    part <= Math.floor(end / chunk);
                    part++
                ) {
                    const offset = part * chunk;
                    const res = await env.ASSETS.fetch(
                        new URL('/reel-' + part + '.bin', request.url).href,
                    );
                    if (res.status !== 200) throw Error('Missing film part');
                    const buffer = await res.arrayBuffer();
                    const first = Math.max(0, start - offset),
                        last = Math.min(buffer.byteLength, end - offset + 1);
                    await writer.write(
                        new Uint8Array(buffer, first, last - first),
                    );
                }
                await writer.close();
            } catch (e) {
                await writer.abort(e);
            }
        }
        ctx.waitUntil(pump());
        return new Response(readable, { status, headers });
    },
};
