import { bindZoom } from "./microscope.js";
import { patterns } from "./photos.js";
// Fictional records shared by the two evidence boards and the laboratory form.
export const files = [
    {
        number: "06-04182",
        name: "Elena Ríos",
        scene: "Coral Inn · Room 312",
        date: "06 OCT 2006",
        time: "08:42",
    },
    {
        number: "06-04205",
        name: "Peter Walsh",
        scene: "South Basin · Pier 4",
        date: "08 OCT 2006",
        time: "19:15",
    },
    {
        number: "06-04316",
        name: "Ruth Bell",
        scene: "Palm Diner · Rear lot",
        date: "14 OCT 2006",
        time: "23:09",
    },
];

// These are fictional desk notes, distinct from the user's saved observations.
const logs = [
    [
        "Check key log",
        "Room 312",
        "The front desk log shows a second key issued at 07:10. Compare the key register with the entry camera. The scene overview shows marker 3 beside the bed.",
    ],
    [
        "Who had keys?",
        "Pier four",
        "The dockmaster reported a gate left open at dusk. Match the south gate log to the marina photographs. The pool study is indexed to the concrete approach.",
    ],
    [
        "Pull CCTV!",
        "Rear exit",
        "A handbag was logged at marker 7. Review the diner’s rear camera and compare the trail and partial tread exhibits against the scene log.",
    ],
];
export function caseGallery(lab, atlas, plates) {
    return files.map((file, index) => {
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
                    label: "S" + (i + 1) + " / " + patterns[i].title,
                    id: 18 + i,
                });
        }
        return { ...file, log: logs[index], photos };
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
