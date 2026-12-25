import { crop } from "./photos.js";
import { bindZoom } from "./microscope.js";
export function caseGallery(lab, atlas, plates) {
    return lab.files.map((file, index) => {
        const photos = [];
        for (let n = 0; n < 4; n++) {
            const slide = lab.exhibit(index + 1, n);
            if (!slide) break;
            const image = n < 2 ? crop(lab, atlas, 2, n * 3 + index) : plates[slide - 18];
            photos.push({ image, label: lab.text(11, index * 4 + n) });
        }
        return { ...file, photos };
    });
}

export function dossier(lab, gallery, historyLine, load) {
    const $ = (id) => document.getElementById(id),
        dialog = $("dossier");
    const reset = bindZoom(lab.touch, $("caseFrame"), $("casePhoto"), $("caseZoom"));
    return (index, initial) => {
        const file = gallery[index];
        $("fileNo").textContent = lab.text(10, index + 1, 0);
        $("fileName").textContent = file.name;
        $("fileScene").textContent = lab.text(10, index + 1, 1);
        $("fileNotes").textContent = lab.text(10, index + 1, 2);
        const events = lab.rows(lab.exhibit(index + 1, 0), 2);
        $("historyLabel").textContent = "Case activity (" + events.length + ")";
        $("history").textContent = events.map(historyLine).reverse().join("\n") || "No activity yet.";
        const prints = file.photos.map(({ image, label }, n) => {
            const b = document.createElement("button");
            const img = new Image();
            img.src = image.toDataURL();
            img.alt = label;
            b.append(img);
            b.onclick = () => choose(n);
            return b;
        });
        function choose(n) {
            const photo = file.photos[n],
                slide = lab.exhibit(index + 1, n);
            $("casePhoto").src = prints[n].firstChild.src;
            $("casePhoto").alt = $("caption").textContent = photo.label;
            prints.forEach((b, i) => b.setAttribute("aria-pressed", String(i === n)));
            reset();
            const other = lab.companion(slide);
            $("caseLinks").textContent = lab.review(slide);
            $("paired").hidden = !other;
            $("paired").onclick = () => {
                dialog.close();
                load(slide, false, other);
            };
            for (const action of ["studyCase", "fileReport"]) {
                const report = action === "fileReport";
                $(action).textContent = (report ? "Report " : "Inspect ") + "S" + (slide - 17);
                $(action).onclick = () => {
                    dialog.close();
                    load(slide, report);
                };
            }
        }
        $("prints").replaceChildren(...prints);
        dialog.showModal();
        choose(initial);
        dialog.scrollTop = 0;
    };
}
