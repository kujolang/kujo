const $ = (selector) => document.querySelector(selector);
const reduced = matchMedia("(prefers-reduced-motion: reduce)");
const examples = {
    research: [
        "Which supplier can meet our July deadline?",
        [
            "Scout",
            "Collect lead times and prices from vendor quotes.",
            "Found three bids. North quotes 20 days, Bay 35 and Elm 24.",
        ],
        [
            "Analyst",
            "Compare delivery windows with the 28-day limit.",
            "North and Elm fit. Elm costs $600 less.",
        ],
        [
            "Reviewer",
            "Check terms and prepare a recommendation.",
            "Elm excludes freight. Request a delivered price before choosing.",
        ],
    ],
    engineering: [
        "Why did checkout slow down after release?",
        [
            "Monitor",
            "Compare checkout latency across versions.",
            "The slowest 5% of checkouts now take at least 2.1s, up from 0.8s.",
        ],
        [
            "Debugger",
            "Trace the slow path and inspect the release diff.",
            "The new cart calls the tax service once per item.",
        ],
        [
            "Tester",
            "Replay the workload with a proposed patch.",
            "Batching tax calls brings p95 to 0.9s. Patch ready for code review.",
        ],
    ],
    operations: [
        "Which invoices need a second look?",
        [
            "Reader",
            "Extract totals and references from incoming invoices.",
            "Read 24 invoices across seven suppliers.",
        ],
        [
            "Matcher",
            "Reconcile invoice lines with purchase orders.",
            "22 match. Invoice 19 repeats a reference and 23 adds a fee.",
        ],
        [
            "Auditor",
            "Prepare exceptions for the finance team.",
            "Hold 19 for duplicate review. Ask the buyer to confirm the $85 fee on 23.",
        ],
    ],
};
const tabs = document.querySelectorAll(".choices button");
const run = $("#run");
let timer, selected;
function choose(key) {
    clearTimeout(timer);
    selected = examples[key];
    tabs.forEach((tab) => tab.setAttribute("aria-pressed", tab.id === key));
    $("h3").textContent = selected[0];
    $("ol").replaceChildren(
        ...selected.slice(1).map(([role, task]) => {
            const row = document.createElement("li");
            const title = document.createElement("b");
            title.textContent = role;
            row.append(title, task);
            return row;
        }),
    );
    run.textContent = "Run simulation ↗";
}
for (const tab of tabs)
    tab.onclick = () => {
        history.replaceState(null, "", "#" + tab.id);
        choose(tab.id);
    };
function route() {
    const key = location.hash.slice(1);
    if (Object.hasOwn(examples, key)) choose(key);
}
choose("research");
route();
addEventListener("hashchange", route);
run.onclick = () => {
    choose($("button[aria-pressed=true]").id);
    run.textContent = "Restart simulation ↻";
    let i = 0;
    function step() {
        const row = $("ol").children[i];
        row.lastChild.textContent = selected[++i][2];
        row.className = "done";
        if (i < 3) timer = setTimeout(step, reduced.matches ? 0 : 900);
        else run.textContent = "Replay simulation ↻";
    }
    step();
};

const hero = $(".sky canvas"),
    field = $(".stage canvas");
const articles = [...document.querySelectorAll("article")];
const simple = matchMedia(
    "(prefers-reduced-motion: reduce), (max-height:589px)",
);
const tau = Math.PI * 2;
const { sin, cos } = Math;
const clamp = (x) => Math.min(1, Math.max(0, x));
const flock = Array.from({ length: 1500 }, (_, i) => ({
    a: i * 2.39996,
    z: 1 - (2 * i) / 1500,
    size: Math.random() ** 2,
    phase: Math.random() * tau,
}));
function resize() {
    for (const canvas of [hero, field]) {
        const scale = Math.min(devicePixelRatio, 2);
        canvas.width = canvas.clientWidth * scale;
        canvas.height = canvas.clientHeight * scale;
        canvas.getContext("2d").scale(scale, scale);
    }
}
function fly(t) {
    const ctx = hero.getContext("2d"),
        w = hero.clientWidth,
        h = $(".sky img").clientHeight;
    ctx.clearRect(0, 0, w, hero.clientHeight);
    ctx.fillStyle = "#040e38";
    for (let i = 0; i < 125; i++) {
        const { a, phase, size } = flock[i * 11];
        const u = (phase / tau + t * (0.055 + 0.04 * size)) % 1;
        const x =
            w * (0.13 + 0.54 * u + 0.105 * sin(a)) -
            (h * 1.6 > w ? (h * 1.6 - w) * 0.37 : 0);
        const y = h * (1.07 - 0.52 * u + 0.1 * cos(a) + 0.04 * sin(t + a));
        const r = (2 + 7 * size) * Math.min(1, w / 730),
            flap = sin(t * 9 + a) * r * 0.7;
        ctx.globalAlpha = clamp((1 - u) * 5) * 0.85;
        ctx.beginPath();
        ctx.moveTo(x - r, y - flap);
        ctx.lineTo(x, y);
        ctx.lineTo(x + r * 0.68, y - r * 0.82 - flap);
        ctx.lineTo(x + r * 0.16, y + r * 0.23);
        ctx.fill();
    }
}
function story(t) {
    const progress =
        clamp(
            (scrollY - $("#method").offsetTop) /
                ($("#method").offsetHeight - field.clientHeight),
        ) * 3;
    articles.forEach((article, i) => {
        const distance = Math.min(2.5, Math.max(0.5, progress)) - i - 0.5;
        const opacity = clamp((0.6 - Math.abs(distance)) * 5);
        article.style.opacity = opacity;
        article.style.transform = "translateY(" + -distance * 85 + "px)";
        article.inert = opacity < 0.4;
    });
    const ctx = field.getContext("2d"),
        w = field.clientWidth,
        h = field.clientHeight,
        mobile = w <= 700;
    const radius = Math.min(
        w * (mobile ? 0.32 : 0.177),
        h * (mobile ? 0.17 : 0.32),
    );
    const split = clamp(1.6 - Math.abs(progress - 1.5) * 2);
    const ring = clamp((progress - 1.6) * 1.6);
    ctx.clearRect(0, 0, w, h);
    for (let i = 0; i < flock.length; i++) {
        const { a, z, size, phase } = flock[i];
        const theta = a + t * 0.32 + progress * 3;
        const r = Math.sqrt(1 - z * z);
        const orbit = ((i % 3) * tau) / 3 + t * 0.15;
        const depth = r * sin(theta);
        const scale = 1 - 0.64 * split;
        const x =
            (r * cos(theta) * (1 - ring) +
                (0.8 + 0.16 * cos(phase + t)) * cos(theta) * ring) *
                scale +
            0.82 * split * cos(orbit);
        const y =
            (z * (1 - ring) +
                (0.8 + 0.16 * cos(phase + t)) * sin(theta) * ring) *
                scale +
            0.82 * split * sin(orbit);
        ctx.globalAlpha = 0.62 + 0.37 * depth;
        ctx.fillStyle = i % 4 ? "#b9dfff" : "#517eff";
        const dot = (1.3 + size * 2.1 + depth) * Math.min(1, w / 500);
        ctx.fillRect(
            w * (mobile ? 0.5 : 0.746) + radius * x,
            h * (mobile ? 0.27 : 0.5) + radius * y,
            dot,
            dot,
        );
    }
}
let frame;
function draw(ms) {
    const t = ms * 0.001;
    if (scrollY < hero.clientHeight) {
        hero.parentElement.style.transform =
            "translateY(" + scrollY * 0.36 + "px)";
        fly(t);
    }
    if (
        $("#method").getBoundingClientRect().top < innerHeight &&
        $("#method").getBoundingClientRect().bottom > 0
    )
        story(t);
    if (!simple.matches) frame = requestAnimationFrame(draw);
}
function reset() {
    cancelAnimationFrame(frame);
    resize();
    articles.forEach((a) => {
        a.inert = false;
        a.removeAttribute("style");
    });
    hero.parentElement.removeAttribute("style");
    if (!simple.matches) draw(performance.now());
}
addEventListener("resize", reset);
simple.addEventListener("change", reset);
reset();
