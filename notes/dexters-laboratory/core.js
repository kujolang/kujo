export function laboratory(bytes, instrument) {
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
    const panes = allocate(32 * 8);
    const dye = allocate(760 * 256 * 4),
        ink = allocate(164 * 8);
    const contacts = allocate(56 * 8 * 5);
    let surfaceId = 0;
    const views = allocate(80),
        pool = allocate(8192);
    let viewId = 0;
    const simulation = allocate(192 * 8),
        candidate = allocate(192 * 8),
        capacity = 1 + 8 * (4096 * 3 + 32),
        plot = allocate(capacity * 8),
        layout = allocate(256 * 8),
        utf8 = allocate(2048),
        graph = allocate(24576 * 8),
        materials = allocate(864 * 8),
        surface = allocate(1536 * 768 * 4),
        scratch = allocate(size * 8),
        offsets = allocate(4097 * 4),
        synopsis = allocate(14 * 8),
        brushPtr = allocate(4000 * 8),
        scope = allocate(32 * 8),
        roomPtr = allocate(432 * 8),
        p = allocate(size * 8),
        cacheSize = 6400 + 3 * 768 * 336,
        glass = allocate(cacheSize * 8),
        gridSize = 226 * 256 + 2,
        grid = allocate(gridSize * 8);
    const decoder = new TextDecoder("utf-8", { fatal: true });
    const decode = (n) => decoder.decode(new Uint8Array(e.memory.buffer, utf8, n));
    const text = (section, id, field = 0) => decode(e.lab_text(utf8, 2048, section, id, field));
    const trial = {
        state: new Float64Array(e.memory.buffer, simulation, 192),
        command: (action, x = 0, y = 0, now = 0) => e.lab_trial(simulation, 192, action, x, y, now),
        draw: (w, h, t) => {
            e.lab_projection(simulation, 192, plot, capacity, w, h, t);
            return new Float64Array(e.memory.buffer, plot, capacity);
        },
    };
    const studies = Array.from({ length: 21 }, (_, i) => [0, 1, 2].map((k) => text(0, i + 1, k)));
    const photos = studies.slice(12).map(([title, prompt], i) => {
        const fields = "file author work url license terms description".split(" ");
        const source = fields.map((k, j) => [k, text(8, i + 13, j)]).filter(([, v]) => v);
        return { title, prompt, ...Object.fromEntries(source) };
    });
    const files = Array.from({ length: 3 }, (_, i) =>
        Object.fromEntries(
            ["number", "name", "scene", "date", "time"].map((key, k) => [key, text(1, i + 1, k)]),
        ),
    );
    const state = new Float64Array(e.memory.buffer, scope, 32);
    const stations = ["bench", "clasp", "coffee", "wall", "drawer", "inspect"];
    const output = [layout, 256, pool, 8192, utf8, 2048];
    const controls = {
        panes(w, h, d, zoom) {
            e.lab_panes(scope, 32, p, size, panes, 32, w, h, d, zoom);
            return new Float64Array(e.memory.buffer, panes, 32);
        },
        focus: (...args) => e.lab_focus(scope, 32, ...args),
        display(mode, graphics, paper) {
            const args = [scope, 32, p, size, synopsis, 14, ...output];
            return this.assignments(e.lab_display(...args, mode, +graphics, +paper));
        },
        panel(file = 0, slot = 0, events = 0) {
            const args = [simulation, 192, p, size, ...output];
            return this.assignments(e.lab_panel(...args, file, slot, events));
        },
        *assignments(n) {
            const data = new Float64Array(e.memory.buffer, layout, 256);
            const part = (start, end) =>
                decoder.decode(new Uint8Array(e.memory.buffer, pool + start, end - start));
            for (let i = 2; i < 2 + 5 * n; i += 5) {
                const [property, number, start, middle, end] = data.subarray(i, i + 5);
                yield [part(start, middle), property, number, part(middle, end)];
            }
        },
        command: (action, value, graphics) =>
            e.lab_command(scope, 32, p, size, roomPtr, 432, action, value, +graphics),
        key(...args) {
            const op = e.lab_key(scope, 32, layout, 2, ...args);
            return [op, ...new Float64Array(e.memory.buffer, layout, 2)];
        },
        hint(...args) {
            if (e.lab_hover(scope, 32, roomPtr, 432, layout, 2, ...args))
                return new Float64Array(e.memory.buffer, layout, 2);
        },
        get station() {
            return stations[state[24]];
        },

        state,
        input: (op, x = 0, y = 0, width = 0) => e.lab_input(scope, 32, p, size, op, x, y, width),
        label: (field) => decode(e.lab_ui_text(scope, 32, p, size, utf8, 2048, field)),
        get drag() {
            return state[9] === 1 || state[9] === 4 ? state.subarray(10, 16) : null;
        },
        get alternate() {
            return !!state[22];
        },
        get flag() {
            return !!state[23];
        },
    };
    e.lab_materials(materials, 864);
    const room = {
        request: (ms) => e.lab_redraw(roomPtr, 432, performance.now(), ms),
        running: (focused, reduced) =>
            e.lab_running(roomPtr, 432, performance.now(), +focused, +reduced),
        density: e.lab_resolution_scale,
        ray(x, y, b) {
            if (e.lab_ray(layout, 2, x - b.left, y - b.top, b.width, b.height))
                return new Float64Array(e.memory.buffer, layout, 2);
        },
        wallHit({ x, y }) {
            e.lab_wall_hit(layout, 2, x, y);
            return new Float64Array(e.memory.buffer, layout, 2);
        },
        surfaces: new Float64Array(e.memory.buffer, materials, 864),
        pixels(id, w, h) {
            if (e.lab_texture(surface, 1536 * 768 * 4, id))
                return new Uint8ClampedArray(e.memory.buffer, surface, w * h * 4);
        },
        *inscription(id) {
            e.lab_inscription(plot, capacity, utf8, 2048, id);
            const commands = new Float64Array(e.memory.buffer, plot, 1600);
            for (let i = 10; i <= commands[0] * 10; i += 10) {
                const [start, end] = commands.subarray(i + 8, i + 10);
                yield [
                    ...commands.subarray(i, i + 8),
                    commands[i]
                        ? decoder.decode(new Uint8Array(e.memory.buffer, utf8 + start, end - start))
                        : "",
                ];
            }
        },
        navigate: (op, x = 0, y = 0, r = 1) => e.lab_navigation(roomPtr, 432, op, x, y, r),
        thread: (line) => {
            e.lab_thread(layout, 4, ...line);
            return new Float64Array(e.memory.buffer, layout, 4);
        },
        model() {
            const n = e.lab_scene(graph, 24576, layout, 256);
            if (!n || n >= 1536) throw Error("Invalid room model");
            e.lab_rig(roomPtr, 432, graph, 24576);
            return new Float64Array(e.memory.buffer, graph, (n + 1) * 16);
        },
        state: new Float64Array(e.memory.buffer, roomPtr, 432),
        onWall: () => stations[room.state[0]] === "wall",
        station: (name) => e.lab_station(roomPtr, 432, stations.indexOf(name)),
        light: () => !!e.lab_light(roomPtr, 432),
        print: (t) => e.lab_print(roomPtr, 432, t),
        frame: (t, aspect, id, reduced) => e.lab_frame(roomPtr, 432, t, aspect, id, +reduced),
    };
    room.station("bench");
    const a = new Float64Array(e.memory.buffer, p, size);
    const select = (id, compare = 0) => e.lab_select(p, size, id, compare);
    select(1);
    const session = [p, size, simulation, 192];
    function snapshot(notes) {
        if (!e.lab_snapshot(...session, layout, 5)) throw Error("Invalid journal");
        const [version, slide, compare, end, n] = new Float64Array(e.memory.buffer, layout, 5);
        const data = { version, slide, compare };
        let source = a;
        if (notes) {
            const args = [p, size, scratch, size, offsets, 4097, notes.length];
            const used = e.lab_notebook(...args);
            if (!used) throw Error("Invalid note reference");
            data.notes = Array.from(new Uint32Array(e.memory.buffer, offsets, used), (i) => notes[i]);
            source = new Float64Array(e.memory.buffer, scratch, size);
        }
        data.entries = Array.from(source.subarray(4, end));
        if (n) data.reconstruction = Array.from(trial.state.subarray(0, n));
        return data;
    }
    function stage(ptr, limit, array, error) {
        if (!Array.isArray(array) || array.length > limit || !array.every(Number.isFinite))
            throw Error(text(7, error));
        new Float64Array(e.memory.buffer, ptr, array.length).set(array);
    }
    function restore({ entries, slide, compare, version, notes, reconstruction }) {
        if (![slide, compare, version].every(Number.isFinite)) throw Error(text(7, 8));
        stage(scratch + 32, size - 4, entries, 8);
        if (reconstruction !== undefined) {
            if (!reconstruction?.length) throw Error(text(7, 10));
            stage(layout, 6, reconstruction, 10);
        }
        const record = [
            layout,
            reconstruction?.length ?? 0,
            version,
            entries.length,
            slide,
            compare,
            notes?.length ?? 4294967295,
        ];
        const args = [p, size, scratch, size, simulation, 192, candidate, 192];
        const code = e.lab_session(...args, ...record);
        if (code) throw Error(text(7, code));
    }
    const api = {
        storage: (event, amount = 0) => e.lab_storage(scope, 32, event, amount),
        a,
        readout(notes, preview = false) {
            const line = decode(e.lab_readout(p, size, scope, 32, utf8, 2048, synopsis, 1, +preview));
            const [note] = new Float64Array(e.memory.buffer, synopsis, 1);
            return note < 0 ? line : line + (notes[note] || "removed");
        },
        select,
        text,
        styles: Array.from({ length: 15 }, (_, i) => {
            const dash = text(12, i, 1);
            return { color: text(12, i), dash: dash ? dash.split(" ").map(Number) : [] };
        }),
        studies,
        photos,
        crop(kind, index, w, h) {
            if (!e.lab_crop(layout, 8, kind, index, w, h)) throw Error("Invalid image size");
            return new Float64Array(e.memory.buffer, layout, 8);
        },
        files,
        drawing(id, alternate, preview) {
            e.lab_draw(p, size, plot, capacity, id, +alternate, ...(preview ?? [0, 0, 0, 0, 0, 0]));
            return new Float64Array(e.memory.buffer, plot, capacity);
        },
        document(mode, notes, id = a[2]) {
            const count = e.lab_records(p, size, offsets, 4096, id, mode === 2 ? 2 : 1);
            const info = new Float64Array(e.memory.buffer, synopsis, 14);
            const args = [p, size, offsets, count, synopsis, 14, ...output, mode];
            function read(index) {
                const item = {};
                for (const [key, type, n, line] of controls.assignments(
                    e.lab_document(...args, index),
                )) {
                    switch (type) {
                        case 0:
                            item[key] = line;
                            break;
                        case 1:
                            item[key] = n;
                            break;
                        case 2:
                            item[key] = Array.from(info.subarray(n, n + 2));
                            break;
                        case 3:
                            item[key] = notes[n];
                            break;
                        case 4:
                            item[key] = photos[n];
                            break;
                        case 5:
                            item[key] = files[n] ?? null;
                            break;
                        case 6:
                            item[key] = null;
                            break;
                        case 7:
                            item[key] = line + (notes[n] || "removed");
                            break;
                        case 8:
                            if (notes[n]) item[key] = line + notes[n];
                            break;
                    }
                }
                return item;
            }
            const header = read(0);
            const rows = Array.from({ length: count }, (_, i) => read(i + 1));
            if (mode === 1) return { ...header, annotations: rows };
            const lines = rows.map((r) => (r.prefix ?? "") + r.observation);
            if (mode === 2) return lines;
            return [header.heading, ...lines, header.note, header.reference].filter(Boolean).join("\n");
        },
        companion: e.lab_companion,
        exhibit: e.lab_exhibit,
        snapshot,
        restore,
        fixture(index, source) {
            if (source.length > size * 8) throw Error("Oversized fixture");
            new Uint8Array(e.memory.buffer, scratch, source.length).set(source);
            const args = [
                scratch,
                source.length,
                surface,
                600 * 600 * 4,
                plot,
                capacity,
                brushPtr,
                4000,
            ];
            const count = e.lab_fixture(...args, index);
            if (!count) throw Error("Invalid slide " + (index + 1));
            return {
                pixels: new Uint8ClampedArray(e.memory.buffer, surface, 600 * 600 * 4),
                paths: new Float64Array(e.memory.buffer, plot, count * 209),
            };
        },
        touch: {
            contacts() {
                if (surfaceId >= 5) throw Error("Too many contact tables");
                const ptr = contacts + 56 * 8 * surfaceId++;
                const state = new Float64Array(e.memory.buffer, ptr, 56);
                return {
                    track: (op, id, x, y) => e.lab_contacts(ptr, 56, op, id, x, y),
                    pair: (i) => ({ x: state[i], y: state[i + 1], d: state[i + 2] }),
                };
            },
            micro: e.lab_micrograph,
            photo() {
                if (viewId >= 2) throw Error("Too many photo viewers");
                const ptr = views + 40 * viewId++;
                return (...args) => {
                    e.lab_photo_view(ptr, 5, ...args);
                    return new Float64Array(e.memory.buffer, ptr, 3);
                };
            },
        },
        title: {
            pixels: new Uint8ClampedArray(e.memory.buffer, dye, 760 * 256 * 4),
            init: () => e.lab_lettering(ink, 164, dye, 760 * 256 * 4),
            start: (x, reduced) => e.lab_bleed(ink, 164, performance.now(), x, +reduced),
            frame: (t) => e.lab_drips(ink, 164, dye, 760 * 256 * 4, t),
        },
        controls,
        room,
        trial,
        spill(aspect, seed = Math.floor(Math.random() * 2147483646)) {
            const args = [grid, gridSize, glass, cacheSize];
            const cols = e.lab_spill(...args, layout, 2, aspect, seed);
            if (!cols) throw Error("Invalid film dimensions");
            const [width, height] = new Float64Array(e.memory.buffer, layout, 2);
            const data = new Uint8ClampedArray(e.memory.buffer, surface, width * height * 4);
            return {
                width,
                height,
                data,
                frame: (t) => e.lab_spill_frame(...args, surface, data.length, cols, t),
            };
        },
    };
    instrument?.(api, {
        grid,
        gridSize,
        surface,
        e,
        p,
        size,
        scope,
        stations,
        roomPtr,
        layout,
        synopsis,
        offsets,
        simulation,
        utf8,
        decode,
    });
    return api;
}
