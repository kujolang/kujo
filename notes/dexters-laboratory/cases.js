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
export const fileFor = (id) => (id >= 18 ? files[Math.min(id - 18, 2)] : null);
