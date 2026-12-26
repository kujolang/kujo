import { createRoot } from "react-dom/client";
import { BarChart } from "./components/dither-kit/bar-chart";
import { Bar } from "./components/dither-kit/bar";
import { Grid } from "./components/dither-kit/grid";
import { XAxis } from "./components/dither-kit/x-axis";
import { YAxis } from "./components/dither-kit/y-axis";
import { Tooltip } from "./components/dither-kit/tooltip";

function show(root, rows, unit) {
    const data = rows.map(([label, value]) => ({ label, value }));
    const config = { value: { label: unit, color: "green" } };
    const format = (n) =>
        n.toLocaleString("en-US", { maximumFractionDigits: 4 });
    const compact = (n) => (n >= 1000 ? format(n / 1000) + "k" : format(n));
    root.render(
        <BarChart
            data={data}
            config={config}
            margins={{ left: 50, right: 20, top: 16, bottom: 32 }}
            animate={!matchMedia("(prefers-reduced-motion: reduce)").matches}
        >
            <Grid />
            <Bar dataKey="value" variant="gradient" />
            <XAxis dataKey="label" maxTicks={rows.length} />
            <YAxis tickFormatter={compact} />
            <Tooltip labelKey="label" valueFormatter={format} />
        </BarChart>,
    );
}
for (const el of document.querySelectorAll("[data-plot]")) {
    show(createRoot(el), JSON.parse(el.dataset.plot), el.dataset.unit);
}

const explorer = document.querySelector(".explorer");
if (explorer)
    fetch("/assets/results.json")
        .then((res) => res.json())
        .then((tools) => {
            const tool = document.querySelector("#tool"),
                metric = document.querySelector("#metric"),
                work = document.querySelector("#workload");
            const query = new URLSearchParams(location.search);
            if (tools.some((row) => row.name === query.get("tool"))) {
                tool.value = query.get("tool");
                metric.value = "hosted";
            }
            const current = () => tools.find((row) => row.name === tool.value);
            const container = document.querySelector("#plot");
            const root = createRoot(container);
            function render() {
                const { name, control, bytes, trials } = current();
                const size = metric.value === "size";
                work.disabled = size;
                const [, a, b, c, d] = trials[work.selectedIndex];
                const [k, g] = metric.value === "local" ? [c, d] : [a, b];
                const values = size
                    ? bytes
                    : [
                          ["Kujo", k],
                          [control, g],
                      ];
                const unit = size ? "bytes" : "ms";
                const fmt = (x) =>
                    size ? x.toLocaleString("en-US") : x.toFixed(3);
                show(root, values, unit);
                document.querySelector("#comparison").textContent =
                    name +
                    "  /  " +
                    values
                        .map(([key, val]) => key + " " + fmt(val) + " " + unit)
                        .join("   ·   ");
            }
            function switchTool() {
                work.replaceChildren(
                    ...current().trials.map(([label]) => new Option(label)),
                );
                render();
            }
            tool.onchange = switchTool;
            work.onchange = metric.onchange = render;
            explorer.hidden = false;
            switchTool();
        })
        .catch(() => {
            explorer.hidden = true;
        });

// The archived reports own their selectors and result tables. Follow their
// visible rows so switching datasets also updates the grouped chart.
const report = document.querySelector(".report");
if (report && report.querySelector("#chart,#results,[data-chart]")) {
    const wrapper = document.createElement("div");
    wrapper.className = "report-plot";
    const mount = document.createElement("div");
    mount.className = "dither";
    wrapper.append(mount);
    const root = createRoot(mount);
    function redraw() {
        const region = report.querySelector(
            "#chart,#results,[data-chart]:not([hidden])",
        );
        if (!region) return;
        const phase = region.id === "results";
        const rows = [
            ...region.querySelectorAll(phase ? "section" : ".row:has(.bar)"),
        ];
        if (!rows.length) {
            wrapper.hidden = true;
            return;
        }
        const first = rows[0];
        const keys = phase
            ? [...first.querySelectorAll(".measure span:first-child")].map(
                  (el) => el.textContent,
              )
            : ["Kujo", "GNU"];
        const config = Object.fromEntries(
            keys.map((label, i) => [
                label,
                { label, color: i ? "blue" : "green" },
            ]),
        );
        const data = rows.map((row) => {
            const title = row.querySelector(phase ? "h3" : ".command");
            const cells = [
                ...row.querySelectorAll(
                    phase ? ".measure span:last-child" : ".bar",
                ),
            ];
            const values = cells.map((el) =>
                parseFloat(el.textContent.replaceAll(",", "")),
            );
            return {
                label:
                    region.id === "chart"
                        ? [
                              title.firstChild.textContent,
                              title.querySelector("small")?.textContent,
                          ]
                              .filter(Boolean)
                              .join(" ")
                        : title.firstChild.textContent.trim(),
                ...Object.fromEntries(keys.map((key, i) => [key, values[i]])),
            };
        });
        if (data.some((row) => keys.some((k) => !Number.isFinite(row[k])))) {
            wrapper.hidden = true;
            return;
        }
        if (wrapper.nextElementSibling !== first) first.before(wrapper);
        wrapper.hidden = false;
        const column = Math.max(
            54,
            ...data.map((r) => r.label.length * 7 + 20),
        );
        mount.style.minWidth = 85 + column * data.length + "px";
        root.render(
            <BarChart
                data={data}
                config={config}
                margins={{ left: 65, bottom: 32, right: 16 }}
                animate={false}
            >
                <Grid />
                {keys.map((key) => (
                    <Bar key={key} dataKey={key} variant="gradient" />
                ))}
                <XAxis dataKey="label" maxTicks={data.length} />
                <YAxis tickFormatter={(x) => x.toLocaleString("en-US")} />
                <Tooltip labelKey="label" />
            </BarChart>,
        );
    }
    const observer = new MutationObserver((changes) => {
        if (
            changes.some(
                (change) =>
                    change.target !== wrapper &&
                    !wrapper.contains(change.target) &&
                    ![...change.addedNodes, ...change.removedNodes].includes(
                        wrapper,
                    ),
            )
        )
            redraw();
    });
    for (const region of report.querySelectorAll(
        "#chart,#results,[data-chart]",
    ))
        observer.observe(region, {
            childList: true,
            attributes: true,
            attributeFilter: ["hidden"],
        });
    redraw();
}
