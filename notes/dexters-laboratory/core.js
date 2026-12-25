export function laboratory(bytes) {
    const e = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports;
    e.__wasm_call_ctors();
    // Preallocate all host-visible memory before taking any typed views.
    // A later memory.grow would detach the active journal.
    const size = 4 + 4096 * 7;
    const allocate = (bytes) => {
        const pointer = e.blood_alloc(bytes, 16);
        if (!pointer) throw Error("Cannot allocate the Blood engine");
        return pointer;
    };
    const brushPtr = allocate(4000 * 8),
        scope = allocate(8 * 8),
        contact = allocate(24),
        roomPtr = allocate(64 * 8),
        p = allocate(size * 8),
        gridSize = 226 * 256 + 2,
        grid = allocate(gridSize * 8),
        pixels = allocate(256 * 112);
    const room = {
        state: new Float64Array(e.memory.buffer, roomPtr, 64),
        station: (name) =>
            e.lab_station(
                roomPtr,
                64,
                ["bench", "clasp", "coffee", "wall", "drawer", "inspect"].indexOf(name),
            ),
        orbit: (x, y, z) => e.lab_orbit(roomPtr, 64, x, y, z),
        light: () => !!e.lab_light(roomPtr, 64),
        print: (t) => e.lab_print(roomPtr, 64, t),
        frame: (t, aspect, id, reduced) => e.lab_frame(roomPtr, 64, t, aspect, id, +reduced),
    };
    room.station("bench");
    const a = new Float64Array(e.memory.buffer, p, size);
    function liquid(aspect, seed = Math.floor(Math.random() * 2147483646)) {
        const width = e.lab_film_start(grid, gridSize, aspect, seed),
            height = 112;
        const data = new Uint8Array(e.memory.buffer, pixels, width * height);
        return {
            width,
            height,
            advance(t) {
                e.lab_film_frame(grid, gridSize, pixels, data.length, width, t);
                return data;
            },
        };
    }
    const select = (id, compare = 0) => e.lab_select(p, size, id, compare);
    select(1);
    const last = (id, kind) => e.lab_last(p, size, id, kind);
    function edit(op, x = 0, y = 0, u = 0, v = 0, w = 0) {
        const code = e.lab_edit(p, size, op, x, y, u, v, w);
        if (code)
            throw Error(
                [
                    "",
                    "Keep both axes inside the slide.",
                    "Drag at least one pixel.",
                    "Width must be positive and cannot exceed length.",
                    "Journal full. Export your work before starting a new study.",
                ][code],
            );
    }
    function rows(id) {
        const list = [];
        for (let i = last(id, 5) + (last(id, 5) ? 7 : 4); i < 4 + a[0] * 7; i += 7) {
            if (a[i] === id) list.push(Array.from(a.slice(i + 1, i + 7)));
        }
        return list;
    }
    function snapshot() {
        return {
            version: 1,
            slide: a[2],
            compare: a[3],
            entries: Array.from(a.slice(4, 4 + a[0] * 7)),
        };
    }
    function restore(data) {
        const { entries, slide, compare } = data;
        const valid = (n, min, max) => Number.isInteger(n) && n >= min && n <= max;
        if (
            data.version !== 1 ||
            !valid(slide, 1, 21) ||
            !valid(compare, 0, 21) ||
            !Array.isArray(entries) ||
            entries.length % 7 ||
            entries.length > size - 4 ||
            !entries.every(Number.isFinite)
        )
            throw Error("Incompatible study");
        const old = a.slice();
        try {
            a.fill(0);
            for (let j = 0; j < entries.length; j += 7) {
                const [id, op, ...args] = entries.slice(j, j + 7);
                if (!valid(id, 1, 21) || !valid(op, 1, 8)) throw Error("Invalid journal entry");
                select(id);
                edit(op, ...args);
            }
            select(slide, compare);
        } catch (error) {
            a.set(old);
            throw error;
        }
    }
    const metrics = ([op, ...points]) => [0, 1, 2, 3].map((k) => e.lab_metric(k, ...points));
    const references = Array.from({ length: 12 }, (_, i) => [
        2,
        ...[0, 1, 2, 3].map((k) => e.lab_ref(i, k)),
        0,
    ]);
    return {
        a,
        select,
        edit,
        rows,
        snapshot,
        restore,
        metrics,
        references,
        brush: {
            data: new Float64Array(e.memory.buffer, brushPtr, 4000),
            grain: (i) => e.lab_grain(brushPtr, 4000, i),
            shape: (i, seed, deg) => e.lab_perimeter(brushPtr, 4000, i, seed, deg),
        },
        touch: {
            pair(x, y, u, v) {
                e.lab_pair(contact, 3, x, y, u, v);
                const [cx, cy, d] = new Float64Array(e.memory.buffer, contact, 3);
                return { x: cx, y: cy, d };
            },
            pan: e.lab_pan,
            preview: e.lab_preview,
            optics: (w, h, pair, zoom, pan) => {
                e.lab_optics(scope, 8, w, h, +pair, zoom, ...pan);
                return new Float64Array(e.memory.buffer, scope, 8);
            },
            point: (x, y, limit) => {
                e.lab_point(scope, 8, x, y, +limit);
                return Array.from(new Float64Array(e.memory.buffer, scope + 48, 2));
            },
            pinch: (h, x, y, dx, dy, ratio) => {
                e.lab_pinch(scope, 8, h, x, y, dx, dy, ratio);
                return Array.from(new Float64Array(e.memory.buffer, scope + 24, 2));
            },
        },
        room,
        pose: e.lab_pose,
        flow: e.lab_flow,
        liquid,
        next: e.lab_next,
        tool: e.lab_tool,
        extend: ([, x, y, u, v]) => [0, 1, 2, 3].map((k) => e.lab_clip(k, x, y, u, v)),
        revealed: (id) => a[last(id, 6) + 1] === 6 && last(id, 6) > 0,
        outcome: (id) => e.lab_outcome(p, size, id),
    };
}
