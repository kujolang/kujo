import { gestures } from "./gestures.js";
import { credit } from "./photos.js";
export function microscope(touch, photos, images, place) {
    const $ = (id) => document.getElementById(id);
    const field = $("field"),
        photo = $("microImage"),
        dial = $("magnify"),
        dialog = $("microscope");
    let i = 15;
    const reset = bindZoom(touch, field, photo, dial);
    function change(next) {
        i = next;
        photo.src = images[i - 13].src;
        $("microName").textContent = photos[i - 13].title;
        credit($("microCredit"), photos[i - 13]);
        reset();
    }
    $("microPrev").onclick = () => change(touch.micro(i, -1));
    $("microNext").onclick = () => change(touch.micro(i, 1));
    $("loadPhoto").onclick = () => {
        dialog.close();
        place(i);
    };
    return (id) => {
        change(touch.micro(id, 0));
        dialog.showModal();
    };
}

export function bindZoom(touch, field, photo, dial) {
    const transform = touch.photo();
    function paint(op, x = 0, y = 0, u = 0, v = 0, r = 1) {
        const [left, top, scale] = transform(
            op,
            field.clientWidth,
            field.clientHeight,
            +dial.max,
            x,
            y,
            u,
            v,
            r,
        );
        dial.value = scale;
        photo.style.transform = "translate(" + left + "px," + top + "px) scale(" + scale + ")";
    }
    dial.oninput = () => paint(4, +dial.value);
    gestures(touch, field, {
        start: (e) => paint(1, e.clientX, e.clientY),
        move: (e) => paint(2, e.clientX, e.clientY),
        end() {},
        cancel() {},
        pinch(a, b) {
            const box = field.getBoundingClientRect(),
                x = box.left + box.width / 2,
                y = box.top + box.height / 2;
            paint(3, a.x - x, a.y - y, b.x - x, b.y - y, b.d / a.d);
        },
    });
    return () => paint(0);
}
