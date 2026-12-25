export function crop(lab, image, kind, index, c = document.createElement("canvas").getContext("2d")) {
    const rect = lab.crop(kind, index, image.width, image.height);
    if (kind) c.canvas.width = c.canvas.height = rect[2];
    else {
        c.fillStyle = "#eeeae3";
        c.fillRect(0, 0, 600, 600);
    }
    c.drawImage(image, ...rect);
    return c.canvas;
}
export function credit(element, photo) {
    element.replaceChildren();
    element.hidden = !photo;
    if (!photo) return;
    if (photo.description) {
        element.textContent = "AI-generated training reconstruction";
        return;
    }
    const link = (text, href) =>
        Object.assign(document.createElement("a"), {
            textContent: text,
            href,
            target: "_blank",
            rel: "noopener noreferrer",
        });
    element.append(
        link(photo.work, photo.url),
        " · " + photo.author + " · ",
        link(photo.license, photo.terms),
    );
}
