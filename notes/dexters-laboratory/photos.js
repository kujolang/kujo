const commons = "https://commons.wikimedia.org/wiki/File:";
const by = "https://creativecommons.org/licenses/";
export const photos = [
    {
        file: "drops",
        author: "Nyki m",
        work: "Blood.jpg",
        url: commons + "Blood.jpg",
        license: "CC BY 1.0",
        terms: by + "by/1.0/",
    },
    {
        file: "glass",
        author: "M. J. Hertaeg, R. F. Tabor, A. F. Routh & G. Garnier",
        work: "Pattern formation in drying blood drops, Fig. 1",
        url: "https://pmc.ncbi.nlm.nih.gov/articles/PMC8405133/figure/RSTA20200391F1/",
        license: "CC BY 4.0",
        terms: by + "by/4.0/",
    },
    {
        file: "smear",
        author: "Keith Chambers",
        work: "Normal Adult Blood Smear.JPG",
        url: commons + "Normal_Adult_Blood_Smear.JPG",
        license: "CC BY-SA 3.0",
        terms: by + "by-sa/3.0/",
    },
    {
        file: "cells",
        author: "John Alan Elson",
        work: "Humanrbc1000x.jpg",
        url: commons + "Humanrbc1000x.jpg",
        license: "CC BY-SA 3.0",
        terms: by + "by-sa/3.0/",
    },
    {
        file: "dye",
        author: "MDougM",
        work: "Sedimented red blood cells.jpg",
        url: commons + "Sedimented_red_blood_cells.jpg",
        license: "Public domain",
        terms: commons + "Sedimented_red_blood_cells.jpg#Licensing",
    },
];
export function archive(studies) {
    return studies.slice(12).map(([title, prompt, description], index) => ({
        ...(photos[index] ?? { description, work: "Generated reconstruction", author: "Laboratory" }),
        title,
        prompt,
    }));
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
