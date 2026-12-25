const commons = "https://commons.wikimedia.org/wiki/File:";
const by = "https://creativecommons.org/licenses/";
export const photos = [
    {
        file: "drops",
        title: "Blood drops",
        author: "Nyki m",
        work: "Blood.jpg",
        url: commons + "Blood.jpg",
        license: "CC BY 1.0",
        terms: by + "by/1.0/",
        prompt: "Compare the isolated drops with the larger joined stain. Flag a boundary you can trace.",
    },
    {
        file: "glass",
        title: "Dried drops",
        author: "M. J. Hertaeg, R. F. Tabor, A. F. Routh & G. Garnier",
        work: "Pattern formation in drying blood drops, Fig. 1",
        url: "https://pmc.ncbi.nlm.nih.gov/articles/PMC8405133/figure/RSTA20200391F1/",
        license: "CC BY 4.0",
        terms: by + "by/4.0/",
        prompt: "Four dried plasma samples on glass. Compare the rims and cracks as the red cell fraction changes from 0 to 15, 30 and 45 percent.",
    },
    {
        file: "smear",
        title: "Blood smear",
        author: "Keith Chambers",
        work: "Normal Adult Blood Smear.JPG",
        url: commons + "Normal_Adult_Blood_Smear.JPG",
        license: "CC BY-SA 3.0",
        terms: by + "by-sa/3.0/",
        prompt: "Giemsa-stained adult blood smear. Compare the large purple cells with the smaller, pale-centered discs.",
    },
    {
        file: "cells",
        title: "Red cells",
        author: "John Alan Elson",
        work: "Humanrbc1000x.jpg",
        url: commons + "Humanrbc1000x.jpg",
        license: "CC BY-SA 3.0",
        terms: by + "by-sa/3.0/",
        prompt: "Human red cells photographed at 1,000×. Find an isolated cell and compare its outline with a cluster.",
    },
    {
        file: "dye",
        title: "Fluorescence",
        author: "MDougM",
        work: "Sedimented red blood cells.jpg",
        url: commons + "Sedimented_red_blood_cells.jpg",
        license: "Public domain",
        terms: commons + "Sedimented_red_blood_cells.jpg#Licensing",
        prompt: "Red cell membranes stained with a fluorescent dye on glass. Inspect the bright rims and the original 20 µm scale bar.",
    },
];
export const patterns = [
    ["Droplets", "A cluster of round deposits and fine satellite spots on glazed tile."],
    ["Pool", "A continuous dark deposit with an irregular margin on concrete."],
    ["Drip trail", "A diagonal sequence of separate drops on a pale floor."],
    ["Tread transfer", "A partial tread pattern with gaps and a smeared edge."],
].map(([title, description]) => ({
    title,
    description,
    work: "Generated reconstruction",
    author: "Laboratory",
    prompt: description + " Flag a detail for the report.",
}));
export const photoFor = (id) => photos[id - 13] ?? patterns[id - 18];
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
