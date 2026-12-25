// A second contact cancels the pending single-finger action. Neither release
// may then select a 3D object or leave a mark on the specimen.
export function gestures(surface, { start, move, end, cancel, pinch, hover }) {
    const pointers = new Map();
    let multi = false;
    function pair() {
        const [[x, y], [u, v]] = pointers.values();
        return { x: (x + u) / 2, y: (y + v) / 2, d: Math.max(1, Math.hypot(u - x, v - y)) };
    }
    surface.onpointerdown = (e) => {
        if (e.button > 1) return;
        surface.setPointerCapture(e.pointerId);
        pointers.set(e.pointerId, [e.clientX, e.clientY]);
        if (pointers.size === 1) start(e);
        else if (!multi) {
            multi = true;
            cancel();
        }
    };
    surface.onpointermove = (e) => {
        if (!pointers.has(e.pointerId)) {
            if (!pointers.size && e.pointerType === "mouse") hover?.(e);
            return;
        }
        const before = pointers.size === 2 ? pair() : null;
        pointers.set(e.pointerId, [e.clientX, e.clientY]);
        if (before) pinch(before, pair());
        else if (!multi) move(e);
    };
    function release(e) {
        if (!pointers.delete(e.pointerId)) return;
        const single = !multi;
        if (!pointers.size) multi = false;
        if (single) {
            if (e.type === "pointerup") end(e);
            else cancel();
        }
    }
    surface.onpointerup = surface.onpointercancel = surface.onlostpointercapture = release;
}
