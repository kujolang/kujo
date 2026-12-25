// The browser owns pointer capture. Blood interprets contact transitions.
export function gestures(touch, surface, handlers) {
    const { track, pair } = touch.contacts();
    const callbacks = [null, handlers.start, handlers.move, handlers.end, handlers.cancel];
    function dispatch(op, event) {
        const code = track(op, event.pointerId, event.clientX, event.clientY);
        if (code === 5) handlers.pinch(pair(2), pair(5));
        else if (code === 6 && event.pointerType === "mouse") handlers.hover?.(event);
        else callbacks[code]?.(event);
    }
    surface.onpointerdown = (e) => {
        if (e.button > 1) return;
        surface.setPointerCapture(e.pointerId);
        dispatch(0, e);
    };
    surface.onpointermove = (e) => dispatch(1, e);
    surface.onpointerup = (e) => dispatch(2, e);
    surface.onpointercancel = surface.onlostpointercapture = (e) => dispatch(3, e);
}
