const search = document.querySelector("input[type=search]");
if (search) {
    const tabs = [...document.querySelectorAll(".filters button")];
    const cards = [...document.querySelectorAll(".card")];
    function filter(
        group = tabs.find((t) => t.ariaPressed === "true").textContent,
    ) {
        const term = search.value.trim().toLowerCase();
        tabs.forEach((t) => (t.ariaPressed = String(t.textContent === group)));
        let count = 0;
        for (const card of cards) {
            card.hidden =
                (group !== "All" && card.dataset.group !== group) ||
                !card.textContent.toLowerCase().includes(term);
            if (!card.hidden) count++;
        }
        document.querySelector("[role=status]").textContent =
            count + (count === 1 ? " tool" : " tools");
        document.querySelector("#empty").hidden = count > 0;
    }
    tabs.forEach((tab) => (tab.onclick = () => filter(tab.textContent)));
    search.oninput = () => filter();
    document.querySelector("#empty button").onclick = () => {
        search.value = "";
        filter("All");
        search.focus();
    };
}
for (const button of document.querySelectorAll("[data-copy]")) {
    const label = button.innerHTML;
    button.onclick = async () => {
        const code = button.closest(".terminal").querySelector("code");
        try {
            await navigator.clipboard.writeText(code.textContent);
            button.textContent = "Copied";
        } catch {
            const range = document.createRange();
            range.selectNodeContents(code);
            window.getSelection().removeAllRanges();
            window.getSelection().addRange(range);
            button.textContent = "Selected";
        }
        setTimeout(() => (button.innerHTML = label), 1600);
    };
}
