// Reuse the authored source-pixel ellipses, including the deliberately clipped ones.
// Cache small previews separately from the two active inspection surfaces.
export function specimens(brush, cards, drop) {
    const shapes = cards.map((src) => {
        const doc = new DOMParser().parseFromString(atob(src.split(",")[1]), "image/svg+xml");
        return Array.from(doc.querySelectorAll("ellipse"), (node) => {
            const [x, y, angle] = node
                .getAttribute("transform")
                .match(/-?[\d.]+/g)
                .map(Number);
            return [x, y, angle, Number(node.getAttribute("rx")), Number(node.getAttribute("ry"))];
        });
    });
    function plate(i, size) {
        const canvas = document.createElement("canvas");
        canvas.width = canvas.height = size;
        const c = canvas.getContext("2d");
        c.scale(size / 600, size / 600);
        let seed = brush.grain(i);
        const data = brush.data;
        const light = c.createRadialGradient(315, 278, 40, 300, 300, 420);
        light.addColorStop(0, "#fffef9");
        light.addColorStop(0.83, "#f4f1ea");
        light.addColorStop(1, "#c7c8c4");
        c.fillStyle = light;
        c.fillRect(0, 0, 600, 600);
        // Fine etched edges of the cover glass.
        for (const [inset, col] of [
            [2, "#81908e"],
            [4, "#fff"],
            [6, "#bac5bf"],
        ]) {
            c.strokeStyle = col;
            c.strokeRect(inset, inset, 600 - inset * 2, 600 - inset * 2);
        }
        for (let n = 0; n < 1000; n++) {
            c.fillStyle = "rgba(72,51,33," + data[4 * n] + ")";
            c.fillRect(data[4 * n + 1], data[4 * n + 2], data[4 * n + 3], 0.5);
        }
        for (const [x, y, deg, rx, ry] of shapes[i]) {
            c.save();
            c.translate(x, y);
            c.rotate((deg * Math.PI) / 180);
            c.scale(rx, ry);
            c.beginPath();
            // Keep the measurement standards exact. Vary the perimeter of irregular stains.
            seed = brush.shape(i, seed, deg);
            for (let k = 0; k < 200; k += 2) c.lineTo(data[k], data[k + 1]);
            c.closePath();
            c.clip();
            c.fillStyle = "#55040a";
            c.fillRect(-1.15, -1.15, 2.3, 2.3);
            c.globalCompositeOperation = "source-over";
            c.rotate(data[200]);
            const extent = data[201];
            c.globalAlpha = data[202];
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
