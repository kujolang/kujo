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
function runLabel(label, icon) {
    run.querySelector("b").textContent = label;
    run.querySelector("use").setAttribute("href", "/assets/icons.svg#" + icon);
}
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
    runLabel("Run simulation", "player-play");
}
for (const tab of tabs)
    tab.onclick = () => {
        history.replaceState(null, "", "#" + tab.id);
        choose(tab.id);
        $(".demo").scrollIntoView({ block: "center" });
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
    runLabel("Restart simulation", "repeat");
    let i = 0;
    function step() {
        const row = $("ol").children[i];
        row.lastChild.textContent = selected[++i][2];
        row.querySelector("b").insertAdjacentHTML(
            "beforeend",
            '<svg aria-hidden="true"><use href="/assets/icons.svg#check"/></svg>',
        );
        row.className = "done";
        if (i < 3) timer = setTimeout(step, reduced.matches ? 0 : 900);
        else runLabel("Replay simulation", "repeat");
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
        const scale = Math.min(devicePixelRatio, 1.5);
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
const home = $("#home"),
    method = $("#method"),
    portal = $(".portal"),
    wheel = $(".wheel");
const stage = $(".stage"),
    contact = $("#contact"),
    sunset = $(".sunset");
const cards = [...tabs],
    roles = [...wheel.children];
const ease = (x) => clamp(x) ** 2 * (3 - 2 * clamp(x));
const mix = (a, b, u) => a + (b - a) * u;
for (const heading of document.querySelectorAll("article h2")) {
    const lines = heading.innerHTML.split(/<br\s*\/?>/);
    heading.replaceChildren(
        ...lines.map((line) => {
            const strong = document.createElement("strong");
            strong.textContent = line.trim() + " ";
            return strong;
        }),
    );
}
function opening(p) {
    const hole = ease((p - 0.025) / 0.42);
    const distance = Math.hypot(hero.clientWidth, hero.clientHeight);
    portal.style.setProperty("--hole", distance * 0.53 * hole + "px");
    hero.parentElement.style.transform = "scale(" + (1 + hole * 0.85) + ")";
    $(".cover").inert = hole > 0.65;
    $(".intro").style.translate = -hole * 55 + "% 0";
    $("nav").style.opacity = 1 - hole;
    const step = 4 * clamp((p - 0.36) / 0.6);
    const index = Math.floor(step) + ease(((step % 1) - 0.15) / 0.7);
    wheel.style.transform = "translateY(" + (2 - index) * 20 + "%)";
    roles.forEach((role, i) => {
        const d = Math.abs(index - i);
        role.style.opacity = Math.max(0.12, 1 - d * 0.73);
        role.style.transform = "scale(" + (1 - 0.08 * Math.min(d, 3)) + ")";
    });
    $(".roles").style.opacity = ease((p - 0.12) * 6);
    $(".roles").style.transform = "scale(" + (0.46 + 0.54 * hole) + ")";
}
function chapters(p) {
    $(".track div").style.transform = "scaleX(" + (0.06 + (0.94 * p) / 3) + ")";
    const first = ease((p - 0.44) / 0.76),
        last = ease((p - 1.44) / 0.76);
    stage.style.setProperty(
        "--glow",
        "hsl(" + (222 + 48 * first - 88 * last) + " 67% 22%)",
    );
    articles.forEach((article, i) => {
        const d = Math.min(2.5, Math.max(0.5, p + 0.18)) - i - 0.5;
        const opacity = 1 - ease((Math.abs(d) - 0.26) / 0.24);
        article.style.opacity = opacity;
        article.inert = opacity < 0.3;
        const travel = Math.sign(d) * ease((Math.abs(d) - 0.15) / 0.5);
        article.style.transform = "translateY(" + -travel * 130 + "px)";
        article.querySelectorAll("strong").forEach((line, j) => {
            const turn = travel * (j ? 78 : 55);
            line.style.transform =
                "rotateX(" + turn + "deg) translateX(" + -turn * 0.7 + "px)";
        });
    });
}
// One continuous set of particles passes through a twisted loop, three
// orbiting teams and a radial iris. Depth also controls light and size.
function swarm(t, p) {
    const ctx = field.getContext("2d"),
        w = field.clientWidth,
        h = field.clientHeight,
        mobile = w <= 700;
    const radius = Math.min(
        w * (mobile ? 0.32 : 0.167),
        h * (mobile ? 0.164 : 0.3),
    );
    const first = ease((p - 0.44) / 0.76),
        last = ease((p - 1.44) / 0.76);
    const burst = sin(first * Math.PI) + sin(last * Math.PI);
    const exit = ease((p - 2.65) / 0.55);
    ctx.clearRect(0, 0, w, h);
    ctx.globalCompositeOperation = "lighter";
    const colors = ["#719bff", "#cc87ff", "#67ffee"];
    for (let i = 0; i < flock.length; i++) {
        const { a, z, size, phase } = flock[i],
            group = i % 3;
        const angle = a + t * 0.35 + p * 2.4;
        const tube = 0.83 + 0.27 * cos(3 * angle + t) + 0.14 * sin(phase);
        const orbit = (group * tau) / 3 + t * 0.26 + p * 1.4;
        const ring = 0.4 + size * 0.65 + 0.04 * sin(8 * a + t * 2);
        const depth = Math.sqrt(1 - z * z);
        const x = mix(
            mix(
                tube * cos(2 * angle),
                0.8 * cos(orbit) + 0.37 * depth * cos(angle),
                first,
            ),
            ring * cos(angle),
            last,
        );
        const y = mix(
            mix(
                tube * sin(2 * angle) * 0.74 + 0.31 * sin(3 * angle + t),
                0.8 * sin(orbit) + 0.37 * z,
                first,
            ),
            ring * sin(angle),
            last,
        );
        const light = 0.55 + 0.35 * sin(angle * 3 + phase);
        const scale = radius * (1 + burst * 2.55 * size + exit * 6);
        ctx.globalAlpha = light;
        ctx.fillStyle =
            i % 7 === 0
                ? "#fafaff"
                : colors[p < 0.86 ? 0 : p > 2.14 ? 2 : group];
        const dot = (1.6 + size * 2.6 + light) * Math.min(1, w / 500);
        const px = w * (mobile ? 0.5 : 0.746 - 0.24 * burst ** 5) + scale * x,
            py = h * (mobile ? 0.27 : 0.5) + scale * y;
        ctx.fillRect(px, py, dot, dot);
        if (i % 2 === 0 && (burst > 0.05 || last > 0.8)) {
            ctx.globalAlpha = 0.26;
            ctx.strokeStyle = ctx.fillStyle;
            ctx.beginPath();
            ctx.moveTo(px, py);
            const streak = radius * (burst * 0.31 + last * 0.085) * size;
            ctx.lineTo(px + x * streak, py + y * streak);
            ctx.stroke();
        }
    }
}
function reveal(view) {
    const y = $("#examples").getBoundingClientRect().top;
    if (y < view) {
        const title = $("#examples h2");
        const rise = ease((view - y) / (0.43 * view));
        title.style.clipPath = "inset(0 0 " + (100 - rise * 100) + "% 0)";
        title.style.translate = "0 " + (1 - rise) * 65 + "px";
        const top = $(".choices").getBoundingClientRect().top;
        cards.forEach((card, i) => {
            const offset = card.offsetTop - cards[0].offsetTop;
            const u =
                1 -
                ease((view - top - offset - i * view * 0.035) / (0.38 * view));
            card.style.transform =
                "translate3d(" +
                (1 - i) * u * 23 +
                "vw," +
                u * 130 +
                "px," +
                -u * 330 +
                "px) rotateZ(" +
                (i - 1) * u * 22 +
                "deg) rotateX(" +
                u * 39 +
                "deg)";
            card.style.opacity = 1 - u;
        });
    }
    const end = contact.getBoundingClientRect().top;
    const u = clamp(1 - end / view);
    sunset.style.clipPath = "circle(" + (8 + ease(u) * 105) + "% at 72% 47%)";
    sunset.style.transform = "scale(" + (1.5 - u * 0.5) + ")";
    contact.querySelector("h2").style.translate = (u - 1) * 40 + "% 0";
}
let frame,
    dirty = true;
function draw(ms) {
    const t = ms * 0.001,
        view = innerHeight;
    const top = method.getBoundingClientRect().top;
    let moving = false;
    const p = clamp(-top / (method.offsetHeight - field.clientHeight)) * 3;
    if (top > 0) {
        const u = clamp(scrollY / (home.offsetHeight - hero.clientHeight));
        if (dirty) opening(u);
        if (u < 0.45) {
            moving = true;
            fly(t);
        }
    }
    if (top < view && top + method.offsetHeight > 0) {
        if (dirty) chapters(p);
        moving = true;
        swarm(t, p);
    }
    if (dirty) reveal(view);
    dirty = false;
    frame = moving ? requestAnimationFrame(draw) : null;
}
function reset() {
    cancelAnimationFrame(frame);
    document.documentElement.classList.toggle("motion", !simple.matches);
    resize();
    for (const a of [...articles, $(".cover")]) a.inert = false;
    for (const el of document.querySelectorAll("main [style]"))
        el.removeAttribute("style");
    dirty = true;
    if (!simple.matches) draw(performance.now());
}
function invalidate() {
    dirty = true;
    if (!frame && !simple.matches) frame = requestAnimationFrame(draw);
}
addEventListener("scroll", invalidate, { passive: true });
addEventListener("resize", reset);
simple.addEventListener("change", reset);
document.fonts.ready.then(invalidate);
reset();
