// HTTP transport for media players that probe the first bytes before playback.
export default {
    async fetch(request, env) {
        const response = await env.ASSETS.fetch(request);
        if (response.status !== 200) return response;
        const headers = new Headers(response.headers);
        headers.set("Accept-Ranges", "bytes");
        const range = /^bytes=(\d*)-(\d*)$/.exec(request.headers.get("Range"));
        if (request.method !== "GET" || !range || (!range[1] && !range[2]))
            return new Response(response.body, { headers });
        const bytes = await response.arrayBuffer();
        const size = bytes.byteLength;
        const start = range[1] ? Number(range[1]) : Math.max(0, size - Number(range[2]));
        const end = range[1] && range[2] ? Math.min(size - 1, Number(range[2])) : size - 1;
        if (start > end) {
            return new Response(null, { status: 416, headers: { "Content-Range": "bytes */" + size } });
        }
        headers.set("Content-Range", `bytes ${start}-${end}/${size}`);
        headers.set("Content-Length", String(end - start + 1));
        return new Response(new Uint8Array(bytes, start, end - start + 1), { status: 206, headers });
    },
};
