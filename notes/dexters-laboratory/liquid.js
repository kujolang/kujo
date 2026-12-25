// A fixed-step thin film on vertical glass. Transfer thickness between cells
// before shading it, so runs can pool, split and merge independently of fps.
export function liquid(aspect, flow) {
    const height = 112,
        width = Math.max(32, Math.min(256, Math.round(height * aspect)));
    const depth = new Float32Array(width * height),
        drag = new Float32Array(depth.length),
        bytes = new Uint8Array(depth.length),
        feed = new Float32Array(width),
        wet = new Float32Array(width);
    let tick = 0;
    const rate = 184;
    const seed = Math.random() * 93;
    for (let x = 0; x < width; x++) {
        const phase = x + seed;
        feed[x] = 0.88 + 0.16 * Math.sin(0.21 * phase) + 0.13 * Math.cos(0.54 * phase);
        for (let y = 0; y < height; y++) {
            const bend = phase + 1.6 * Math.sin(y * 0.071 + phase * 0.13) + 0.52 * Math.cos(y * 0.22);
            drag[y * width + x] =
                0.57 +
                0.092 * Math.sin(0.35 * bend) +
                0.055 * Math.cos(0.92 * bend) +
                0.042 * Math.random();
        }
    }
    function step(t) {
        const draining = flow(t, 1);
        // Finite supply, then gravity drains the remaining film off the bottom.
        for (let x = 0; x < width; x++) {
            const wave = 0.5 + 0.5 * Math.cos(t * 7 + seed + x * 0.16);
            const inlet = feed[x] + 0.38 * wave + 0.16 * Math.sin(0.52 * x - 9 * t);
            const pulse = Math.sin(x * 0.43 + seed) > 0.78;
            depth[x] +=
                t < 0.14 + 0.13 * Math.sin(x * 0.15 + seed) && !pulse
                    ? 0
                    : draining < 0.049 * wave + 0.002
                      ? 0.62 * inlet
                      : 0;
        }
        const gravity = 0.69 + 0.31 * Math.min(1, flow(t, 0) * 4);
        // Bottom up prevents newly arrived liquid moving twice in one step.
        for (let y = height - 1; y >= 0; y--) {
            const offset = y * width;
            for (let x = 0; x < width; x++) {
                const i = offset + x,
                    m = depth[i];
                if (m < 0.00001) {
                    wet[x] = 0;
                    continue;
                }
                const speed = Math.min(
                    0.82,
                    gravity * drag[i] * (0.46 + 0.54 * Math.min(m, 1.36)) +
                        Math.min(0.23, draining * 1.25),
                );
                const falling = m * speed;
                wet[x] = m - falling;
                if (y < height - 1) depth[i + width] += falling;
            }
            for (let x = 0; x < width; x++) {
                const m = wet[x];
                depth[offset + x] = m + 0.082 * ((wet[x - 1] ?? m) + (wet[x + 1] ?? m) - 2 * m);
            }
        }
    }
    return {
        width,
        height,
        advance(t) {
            while (tick < t * rate) step(tick++ / rate);
            for (let i = 0; i < depth.length; i++) bytes[i] = Math.min(255, depth[i] * 136);
            return bytes;
        },
    };
}
