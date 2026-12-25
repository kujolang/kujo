// Copy the shared Blood raster before reusing it for the next card.
export function specimens(fixture, cards, drop) {
    const base = document.createElement("canvas");
    base.width = base.height = 600;
    function plate(i, size) {
        const source = Uint8Array.from(atob(cards[i].split(",")[1]), (c) => c.charCodeAt(0));
        const { pixels, paths } = fixture(i, source);
        base.getContext("2d").putImageData(new ImageData(pixels, 600, 600), 0, 0);
        const canvas = document.createElement("canvas");
        canvas.width = canvas.height = size;
        const c = canvas.getContext("2d");
        c.scale(size / 600, size / 600);
        c.drawImage(base, 0, 0);
        for (let p = 0; p < paths.length; p += 209) {
            c.save();
            c.transform(...paths.subarray(p, p + 6));
            c.beginPath();
            for (let k = p + 6; k < p + 206; k += 2) c.lineTo(paths[k], paths[k + 1]);
            c.closePath();
            c.clip();
            c.fillStyle = "#55040a";
            c.fillRect(-1.15, -1.15, 2.3, 2.3);
            const [rotation, extent, alpha] = paths.subarray(p + 206, p + 209);
            c.rotate(rotation);
            c.globalAlpha = alpha;
            c.drawImage(drop, -extent, -extent, 2 * extent, 2 * extent);
            c.restore();
        }
        return canvas;
    }
    const previews = cards.map((_, i) => plate(i, 240)),
        cache = new Map();
    function image(i) {
        if (!cache.has(i)) {
            if (cache.size === 2) cache.delete(cache.keys().next().value);
            cache.set(i, plate(i, 1800));
        }
        return cache.get(i);
    }
    return { previews, image };
}
