export function spill(canvas, lab, reduced, resume) {
    if (!canvas.hidden) return;
    const finish = () => {
        if (canvas.onpointerdown !== finish) return;
        canvas.hidden = true;
        canvas.style.background = "";
        canvas.onpointerdown = null;
        resume();
    };
    canvas.onpointerdown = finish;
    canvas.hidden = false;
    const c = canvas.getContext("2d");
    if (reduced || !c) {
        canvas.width = 1;
        canvas.style.background = "radial-gradient(#780010cc,#350004ee)";
        return setTimeout(finish, 900);
    }
    const film = lab.spill(innerWidth / innerHeight);
    canvas.width = film.width;
    canvas.height = film.height;
    const image = new ImageData(film.data, film.width, film.height);
    const start = performance.now();
    function frame(now) {
        if (canvas.onpointerdown !== finish) return;
        const t = Math.max(0, (now - start) / 1000);
        if (!film.frame(t)) return finish();
        c.putImageData(image, 0, 0);
        requestAnimationFrame(frame);
    }
    requestAnimationFrame(frame);
}
