import { bindZoom } from "./microscope.js";
export function caseGallery(lab, atlas, plates) {
    return lab.files.map((file, index) => {
        const photos = [file.name, file.scene].map((label, row) => {
            const image = document.createElement("canvas");
            image.width = image.height = 504;
            image
                .getContext("2d")
                .drawImage(atlas, index * 512 + 4, row * 512 + 4, 504, 504, 0, 0, 504, 504);
            return { label, image };
        });
        for (const [i, image] of plates.entries()) {
            if (lab.caseId(18 + i) === index + 1)
                photos.push({
                    image,
                    label: "S" + (i + 1) + " / " + lab.studies[17 + i][0],
                    id: 18 + i,
                });
        }
        return { ...file, log: [5, 6, 7].map((k) => lab.text(1, index + 1, k)), photos };
    });
}

export function dossier(lab, gallery, historyLine, load) {
    const $ = (id) => document.getElementById(id),
        dialog = $("dossier");
    const reset = bindZoom(lab.touch, $("caseFrame"), $("casePhoto"), $("caseZoom"));
    return (index, initial) => {
        const file = gallery[index];
        $("fileNo").textContent = "HC " + file.number;
        $("fileName").textContent = file.name;
        $("fileScene").textContent = file.scene + " · " + file.date + " / " + file.time;
        $("fileNotes").textContent = file.log[2];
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
