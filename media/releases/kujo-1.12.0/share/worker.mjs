// Safari requests a short byte range before starting inline playback.
export default {
  async fetch(request, env) {
    const asset = await env.ASSETS.fetch(new Request(request.url));
    if (asset.status !== 200) return asset;
    const headers = new Headers(asset.headers);
    headers.set('Accept-Ranges', 'bytes');
    const size = Number(env.FILM_BYTES);
    if (request.method === 'HEAD') return new Response(null, { headers });
    const range = /^bytes=(\d*)-(\d*)$/i.exec(request.headers.get('Range') || '');
    const validator = request.headers.get('If-Range');
    if (!size || !range || (!range[1] && !range[2]) || (validator && validator !== headers.get('ETag'))) {
      return new Response(asset.body, { headers });
    }
    const start = range[1] ? Number(range[1]) : Math.max(0, size - Number(range[2]));
    const end = range[1] && range[2] ? Math.min(size - 1, Number(range[2])) : size - 1;
    if (start > end) {
      return new Response(null, { status: 416, headers: { 'Content-Range': 'bytes */' + size } });
    }
    // Only the fixed release film is routed here.
    const bytes = await asset.arrayBuffer();
    headers.set('Content-Range', `bytes ${start}-${end}/${size}`);
    headers.set('Content-Length', String(end - start + 1));
    return new Response(bytes.slice(start, end + 1), { status: 206, headers });
  }
};
