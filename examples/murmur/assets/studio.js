const $ = (q) => document.querySelector(q);
const all = (q) => [...document.querySelectorAll(q)];
const motion = matchMedia("(prefers-reduced-motion: reduce)");
const toggle = $(".toggle");
function menu(open) {
    toggle.setAttribute("aria-expanded", open);
    toggle
        .querySelector("use")
        .setAttribute("href", "/assets/icons.svg#" + (open ? "x" : "menu-2"));
    toggle.firstChild.textContent = open ? "Close " : "Menu ";
}
toggle.onclick = () => menu(toggle.getAttribute("aria-expanded") !== "true");
document.addEventListener("click", (e) => {
    if (!toggle.contains(e.target)) menu(false);
});
document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && toggle.getAttribute("aria-expanded") === "true") {
        menu(false);
        toggle.focus();
    }
});
for (const link of all("#links a")) {
    if (location.pathname.startsWith(link.pathname))
        link.setAttribute(
            "aria-current",
            location.pathname === link.pathname ? "page" : "true",
        );
}
for (const link of all(".listing-card-image-link")) {
    link.setAttribute(
        "aria-label",
        link.nextElementSibling.querySelector("h2").textContent,
    );
}
for (const plan of all(".plans details")) plan.name = "scope";
for (const details of all("details")) {
    const sync = () =>
        details
            .querySelector("summary use")
            ?.setAttribute(
                "href",
                "/assets/icons.svg#" + (details.open ? "minus" : "plus"),
            );
    details.addEventListener("toggle", sync);
    sync();
}
const decision = $(".decision");
if (decision) {
    const result = $(".console p"),
        reset = $(".reset");
    all(".decision button").forEach(
        (button, i) =>
            (button.onclick = () => {
                result.textContent = i
                    ? "Evidence requested. The sample invoice stays pending until the buyer provides a signed change order."
                    : "Invoice 23 held. No payment is scheduled in this demo.";
                decision.hidden = true;
                reset.hidden = false;
                reset.focus({ preventScroll: true });
            }),
    );
    reset.onclick = () => {
        result.textContent = "";
        decision.hidden = false;
        reset.hidden = true;
        decision.firstElementChild.focus({ preventScroll: true });
    };
}
const form = $("form");
if (form) {
    const scope = form.elements.scope;
    const requested = new URLSearchParams(location.search).get("scope");
    if ([...scope.options].some((o) => o.value === requested))
        scope.value = requested;
    const status = form.querySelector(":scope > [role=status]");
    const brief = () => {
        const data = new FormData(form);
        return [
            data.get("scope"),
            data.get("person") + " <" + data.get("email") + ">",
            "",
            data.get("brief"),
        ].join("\n");
    };
    form.querySelector(".pill").disabled = false;
    form.onsubmit = (e) => {
        e.preventDefault();
        status.textContent =
            "Send the draft in your email app. If it didn’t open, copy your brief and email hello@robertdevore.com.";
        location.href =
            "mailto:hello@robertdevore.com?subject=" +
            encodeURIComponent("Murmur — " + scope.value) +
            "&body=" +
            encodeURIComponent(brief());
    };
    $(".copy").onclick = async () => {
        if (!form.reportValidity()) return;
        try {
            await navigator.clipboard.writeText(brief());
            status.textContent =
                "Brief copied. Paste it into an email to hello@robertdevore.com.";
        } catch {
            const box = document.createElement("textarea");
            box.readOnly = true;
            box.value = brief();
            box.setAttribute("aria-label", "Project brief");
            status.textContent = "Select and copy your brief below.";
            status.append(box);
            box.select();
        }
    };
}
const appear = new IntersectionObserver((entries) => {
    for (const entry of entries)
        if (entry.isIntersecting) {
            entry.target.classList.remove("waiting");
            appear.unobserve(entry.target);
        }
});
for (const el of all(
    ".pair,.listing-card,.prose>*,.plans details,.console,form,.next>*,.steps>div,.feature>div,.exercise",
)) {
    if (el.getBoundingClientRect().top > innerHeight)
        el.classList.add("waiting");
    appear.observe(el);
}
const plate = $(".plate");
if ($(".story"))
    plate.style.setProperty(
        "--crop",
        location.pathname.includes("replay")
            ? "100% 0%"
            : location.pathname.includes("approval")
              ? "0% 100%"
              : "0% 0%",
    );

// Each depth plane is painted once per resize and moved independently.
const valley = $(".valley"),
    word = $(".word"),
    layers = all(".valley canvas");
const clamp = (n) => Math.max(0, Math.min(1, n));
const { sin, cos } = Math;
let width,
    height,
    mouseX = 0,
    mouseY = 0,
    panX = 0,
    panY = 0,
    frame;
function paint() {
    let seed = 271828;
    const random = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
    width = layers[0].clientWidth;
    height = layers[0].clientHeight;
    const ratio = Math.min(2, devicePixelRatio, 2400 / width);
    const dots = document.createElement("canvas");
    dots.width = dots.height = 6;
    const pattern = dots.getContext("2d");
    pattern.fillStyle = "#fff4";
    pattern.fillRect(0, 0, 1, 1);
    pattern.fillRect(1, 3, 1, 1);
    pattern.fillRect(3, 0, 1, 1);
    pattern.fillRect(4, 3, 1, 1);
    layers.forEach((canvas, index) => {
        canvas.width = width * ratio;
        canvas.height = height * ratio;
        const ctx = canvas.getContext("2d");
        ctx.scale(ratio, ratio);
        if (index === 3) return;
        const front = index === 4;
        const y0 = [0.32, 0.45, 0.6, 0, 0.91][index] * height;
        const rise = front ? 0.025 : 0.12 - index * 0.015;
        const step = front ? 2 : Math.max(2, width / 720);
        const colors = ["#b9d1ff", "#7fa7f3", "#3c70d9", "", "#123993"];
        const fog = ctx.createLinearGradient(
            0,
            y0 - height * 0.1,
            0,
            y0 + height * 0.33,
        );
        fog.addColorStop(0, colors[index]);
        fog.addColorStop(1, front ? "#082467" : "#f3f5ff");
        ctx.fillStyle = fog;
        ctx.beginPath();
        ctx.moveTo(0, height);
        let drift = 0;
        for (let x = 0; x <= width + step; x += step) {
            const u = x / width;
            drift = drift * 0.88 + random() - 0.5;
            const h =
                sin(u * 15 + index * 6.8) +
                0.38 * sin(u * 42 + index) +
                0.22 * cos(u * 74) +
                0.13 * drift;
            const y = y0 + height * rise * h;
            ctx.lineTo(x, y);
            if (front) {
                const tree =
                    height *
                    (0.025 + random() * 0.09) *
                    (0.45 + Math.abs(u - 0.5) * 1.8);
                for (let n = 0; n < 4; n++) {
                    const k = n / 4;
                    ctx.lineTo(x - tree * (0.23 - 0.15 * k), y - tree * k);
                    ctx.lineTo(x - tree * 0.07, y - tree * (k + 0.19));
                }
                ctx.lineTo(x, y - tree);
                for (let n = 3; n >= 0; n--) {
                    const k = n / 4;
                    ctx.lineTo(x + tree * 0.07, y - tree * (k + 0.19));
                    ctx.lineTo(x + tree * (0.23 - 0.15 * k), y - tree * k);
                }
                ctx.lineTo(x, y);
            }
        }
        ctx.lineTo(width, height);
        ctx.fill();
        ctx.globalCompositeOperation = "source-atop";
        ctx.fillStyle = ctx.createPattern(dots, "repeat");
        ctx.fillRect(0, 0, width, height);
    });
}
function birds(t) {
    const ctx = layers[3].getContext("2d");
    ctx.clearRect(0, 0, width, height);
    ctx.fillStyle = "#09225e";
    for (let i = 0; i < 23; i++) {
        const u = (t * 0.032 + 0.09 + i * 0.023) % 1;
        const x = u * width,
            y =
                height *
                (0.215 +
                    0.07 * sin(u * 8 + t * 0.55) +
                    0.05 * sin(i * 24) +
                    0.022 * cos(11 * i + t));
        const r = (0.65 + 0.45 * sin(i * 5)) * Math.min(width / 135, 10);
        const flap = sin(t * 5 + i) * 0.65 * r;
        ctx.beginPath();
        ctx.moveTo(x - r, y - flap);
        ctx.quadraticCurveTo(x - r * 0.6, y - flap - 2, x, y);
        ctx.quadraticCurveTo(x + r * 0.4, y - flap - 2, x + r, y - flap);
        ctx.lineTo(x, y + 1.5);
        ctx.fill();
    }
}
function render(ms) {
    frame = null;
    const still = motion.matches;
    if (plate) {
        const progress = still ? 0 : clamp(scrollY / $(".mast").offsetHeight);
        const compact = innerWidth <= 700;
        plate.style.translate = "0 " + progress * (compact ? 12 : 32) + "%";
        plate.style.rotate = progress * 32 + "deg";
        plate.style.scale = 1 + progress * (compact ? 0.18 : 0.4);
        plate.style.borderRadius = 50 - progress * 44 + "%";
        $(".mast>div:last-child").style.translate = compact
            ? "0 0"
            : -progress * 32 + "% 0";
    }
    const rect = valley.getBoundingClientRect();
    if (rect.top > innerHeight * 1.75 || rect.bottom < 0) return;
    if (width !== layers[0].clientWidth || height !== layers[0].clientHeight)
        paint();
    if (rect.top > innerHeight) return;
    const depth = still ? 0 : 1 - clamp((innerHeight - rect.top) / rect.height);
    panX += (mouseX - panX) * 0.07;
    panY += (mouseY - panY) * 0.07;
    layers.forEach((layer, i) => {
        const shift = still ? 0 : (i + 1) * 0.008;
        layer.style.setProperty("--x", panX * shift * width + "px");
        layer.style.setProperty(
            "--y",
            height * (depth * (i - 2) * 0.065 + panY * shift * 0.45) + "px",
        );
    });
    word.style.transform =
        "translate3d(" +
        -panX * width * 0.018 +
        "px," +
        -depth * height * 0.24 +
        "px," +
        -depth * 350 +
        "px) rotateX(" +
        (depth * 58 - panY * 5) +
        "deg) rotateY(" +
        panX * 8 +
        "deg)";
    birds(still ? 0 : ms * 0.001);
    if (!still) queue();
}
function queue() {
    if (!frame) frame = requestAnimationFrame(render);
}
valley.addEventListener("pointermove", (e) => {
    if (e.pointerType !== "mouse" || motion.matches) return;
    const r = valley.getBoundingClientRect();
    mouseX = (e.clientX / r.width - 0.5) * 2;
    mouseY = ((e.clientY - r.top) / r.height - 0.5) * 2;
});
valley.onpointerleave = () => {
    mouseX = mouseY = 0;
};
addEventListener("resize", queue);
addEventListener("scroll", queue, { passive: true });
motion.addEventListener("change", () => {
    mouseX = mouseY = panX = panY = 0;
    queue();
});
new IntersectionObserver(queue).observe(valley);
queue();

const inputs = all(".time input");
if (inputs.length) {
    const format = new Intl.NumberFormat("en-US", { maximumFractionDigits: 1 });
    function updateHours() {
        const output = $(".time output");
        if (inputs.some((i) => i.value === "" || !i.validity.valid)) {
            output.textContent =
                "Enter a positive whole case count and valid minutes for each case.";
            return;
        }
        const [volume, current, target] = inputs.map((i) => i.valueAsNumber);
        const change = ((current - target) * volume) / 60;
        const total = document.createElement("strong");
        total.textContent =
            format.format(Math.abs(change)) +
            (Math.abs(change) === 1 ? " hour" : " hours");
        const label =
            change === 0
                ? "No change in monthly review time"
                : change > 0
                  ? "less review time per month"
                  : "more review time per month";
        output.replaceChildren(total, label);
    }
    inputs.forEach((i) => i.addEventListener("input", updateHours));
    updateHours();
}
if (form) {
    const samples = {
        bids: "Our purchasing team compares three to six supplier quotes per order. We need a delivered price and lead time for each bid. Missing freight should go back to the buyer for confirmation before we choose a supplier.",
        code: "Our release engineers compare checkout traces with the last deployment. We want an agent to replay a test cart and attach request counts and totals to the review. Only an engineer can approve the patch.",
        bills: "We review 480 invoices a month against purchase orders exported as CSV. Flag duplicate references and fees that are missing from the order. Route exceptions to accounts payable and leave payment approval with our team.",
    };
    const area = form.elements.brief;
    for (const button of all("[data-sample]"))
        button.onclick = () => {
            const note = $("#sample-note");
            if (
                area.value.trim() &&
                !Object.values(samples).includes(area.value)
            ) {
                note.textContent =
                    "Your draft is still in place. Clear the workflow field to load an example.";
            } else {
                area.value = samples[button.dataset.sample];
                note.textContent =
                    "Example added. Edit the workflow to match your team.";
            }
            area.focus();
        };
}
