import { gestures } from "./gestures.js";
import { credit } from "./photos.js";
export function microscope(touch, photos, images, place) {
    const $ = (id) => document.getElementById(id);
    const field = $("field"),
        photo = $("microImage"),
        dial = $("magnify"),
        dialog = $("microscope");
    let i = 2;
    const reset = bindZoom(touch, field, photo, dial);
    function change(next) {
        i = next;
        photo.src = images[i].src;
        $("microName").textContent = photos[i].title;
        credit($("microCredit"), photos[i]);
        reset();
    }
    $("microPrev").onclick = () => change(i === 2 ? 4 : i - 1);
    $("microNext").onclick = () => change(i === 4 ? 2 : i + 1);
    $("loadPhoto").onclick = () => {
        dialog.close();
        place(i + 13);
    };
    return (id) => {
        change(id >= 15 && id <= 17 ? id - 13 : 2);
        dialog.showModal();
    };
}

export function bindZoom(touch, field, photo, dial) {
    let x = 0,
        y = 0,
        origin;
    function paint() {
        const w = field.clientWidth;
        x = touch.pan(x, w * Number(dial.value), w);
        y = touch.pan(y, w * Number(dial.value), w);
        photo.style.transform = "translate(" + x + "px," + y + "px) scale(" + dial.value + ")";
    }
    dial.oninput = paint;
    gestures(touch, field, {
        start(e) {
            origin = [e.clientX - x, e.clientY - y];
        },
        move(e) {
            x = e.clientX - origin[0];
            y = e.clientY - origin[1];
            paint();
        },
        end() {},
        cancel() {},
        pinch(a, b) {
            dial.value = (Number(dial.value) * b.d) / a.d;
            x += b.x - a.x;
            y += b.y - a.y;
            paint();
        },
    });
    return () => {
        x = y = 0;
        dial.value = 1;
        paint();
    };
}
