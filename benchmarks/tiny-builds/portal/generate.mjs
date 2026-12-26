import { readFileSync as read, writeFileSync as write } from "node:fs";
import assert from "node:assert/strict";
const tools = JSON.parse(read("tools.json"));
const evidence = read("../site/public/showcase.html", "utf8");
const base = "https://github.com/kujolang/kujo",
    ref = base + "/tree/84200d19/benchmarks/tiny-builds";
const charts = [];
const plot = (values, unit) =>
    `<div class="dither" data-unit="${unit}" data-plot='${JSON.stringify(values)}' role="img" aria-label="${html(values.map(([label, value]) => label + " " + value + " " + unit).join(", "))}"></div>`;
const icon = (id) =>
    `<svg class="sk-glyph" aria-hidden="true" focusable="false"><use href="/assets/sitekit/icons/tabler.svg#${id}"></use></svg>`;
const arrow = icon("arrow-up-right");
const html = (x) =>
    x.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");
const template = (key, body) =>
    write(".stage/templates/" + key + ".html", body);
function page(name, title, description, body) {
    write(
        ".stage/content/pages/" + name + ".md",
        `---
title: ${title}
description: ${description}
template: ${name}
custom_url: ${name}
---
${description}
`,
    );
    template(
        "page-" + name,
        body +
            (body.includes("data-plot") ||
            name === "dashboard" ||
            body.includes('class="archive"')
                ? '<script defer src="/assets/charts.js"></script>'
                : ""),
    );
}
template(
    "layout",
    `<!doctype html><html lang="en" data-theme="kujo-light"><head><meta charset="UTF-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>{{page_title}}</title><meta name="description" content="{{meta_description}}">{{canonical_tag}}
<meta property="og:title" content="{{page_title}}"><meta property="og:description" content="{{meta_description}}"><meta property="og:image" content="https://tiny.kujolang.ai/share/showcase-size.png">
<link rel="icon" href="/assets/k.svg"><link rel="stylesheet" href="/assets/sitekit/sitekit.css"><link rel="stylesheet" href="/assets/charts.css"><link rel="stylesheet" href="/assets/style.css"><link rel="stylesheet" href="/assets/reports.css"><script defer src="/assets/ui.js"></script></head>
<body><a class="skip" href="#main">Skip to content</a>
<header><div class="wrap"><a class="brand" href="/"><img width="36" height="36" src="/assets/k.svg" alt="Kujo"> Tiny Builds</a>
<button class="menu" type="button" aria-expanded="false" aria-controls="primary">Menu ${icon("menu-2")}${icon("x")}</button><nav id="primary"><a href="/#tools">Tools</a><a href="/dashboard/">Dashboard</a><a href="/benchmarks/">Benchmarks</a><a href="/pong/">Pong</a><a href="/film/">Film</a></nav></div></header>
<main id="main" class="wrap">{{content}}</main>
<footer><div class="wrap"><a class="brand" href="https://kujolang.ai/"><img width="36" height="36" src="/assets/k.svg" alt="">Kujo</a><a class="github" href="${base}" aria-label="Kujo on GitHub">${icon("brand-github")}</a></div></footer></body></html>`,
);
const cards = [],
    rows = [],
    names = Object.keys(tools);
let total = 0;
const back = '<a class="back" href="/#tools">← All tools</a>';
const code = (cmd, output = "") =>
    `<div class="terminal"><div><span>Shell</span><button type="button" data-copy>${icon("code")} Copy</button></div><pre><code>${html(cmd)}</code></pre>${output ? "<small>Example output</small><pre>" + html(output) + "</pre>" : ""}</div>`;
const gaps = {
    grep: "Some GNU regular expressions and locale cases still differ.",
    diff: "Directory comparisons and several output formats differ. Both timed workloads use identical files.",
    du: "Some GNU disk usage cases still fail. Check the suite before relying on directory totals.",
    find: "Several GNU predicates, traversal modes and actions remain unsupported.",
    xargs: "The measurements include the child process time. The executable size excludes the child.",
    hexdump:
        "The reference is util-linux hexdump. This command is outside GNU coreutils.",
    yes: "Always limit the stream in interactive examples. The command otherwise runs until stopped.",
};
for (const [i, name] of names.entries()) {
    const [group, summary, explain, cmd, out] = tools[name];
    const record = evidence
        .split("<summary><b>" + name + "</b>")[1]
        .split("</details>")[0];
    const [, size, time] = record.match(
        /<strong>([^<]+)<\/strong><span>([^<]+)<\/span>/,
    );
    const [, batch, k, g] = record.match(
        /Batch 0(\d) · ([\d,]+) \/ ([\d,]+) bytes/,
    );
    const trials = [
        ...record.matchAll(
            /<div class="line"><span>([^<]+)<\/span><span>([\d.]+) \/ ([\d.]+)<\/span><span>([\d.]+) \/ ([\d.]+)<\/span>/g,
        ),
    ];
    assert(
        trials.length >= 2 &&
            trials.every(([, l, a, b, c, d]) => +a < +b && +c < +d),
    );
    total += trials.length;
    const control = name === "hexdump" ? "util-linux" : "GNU";
    const bytes = [
        ["Kujo", Number(k.replaceAll(",", ""))],
        [control, Number(g.replaceAll(",", ""))],
    ];
    charts.push({
        name,
        size,
        time,
        batch,
        control,
        bytes,
        trials: trials.map(([, label, ...nums]) => [
            label,
            ...nums.map(Number),
        ]),
    });
    const dir = batch === "1" ? "compat" : "batch" + batch,
        src = dir + "/" + name + ".kujo";
    assert(read("../" + src).length > 0);
    const build = `cargo build --locked --target-dir target --manifest-path benchmarks/tiny-builds/compiler/Cargo.toml
bash benchmarks/tiny-builds/${dir}/build.sh${batch === "2" ? " " + name : ""}
cd target/${dir}`;
    cards.push(
        `<a class="card" data-group="${group}" href="/${name}/"><div><h3>${name}</h3>${arrow}</div><p>${summary}</p><div class="metrics"><span>${size}<small>smaller</small></span><span>${time.replaceAll(" ", "")}<small>less time</small></span></div></a>`,
    );
    rows.push(
        `<tr><td><a href="/${name}/">${name}</a></td><td>${k}</td><td>${g}</td><td>${size}</td><td>${time}</td></tr>`,
    );
    page(
        name,
        name,
        summary,
        `${back}<article><div class="eyebrow">${group} / Linux x86-64</div><h1>${name}</h1><p class="lead">${summary}</p>
 <div class="split"><section><h2>Example</h2><p>${explain}</p>${code(cmd, out)}</section>
 <section><h2>Kujo vs ${control}</h2><p>Executable size on GitHub Actions</p>
 ${plot(bytes, "bytes")}<div class="values"><span>Kujo · ${k} B</span><span>${control} · ${g} B</span></div>
 <p>${size} smaller · ${time} less median time across hosted tests.</p></section></div>
 <h2>Timing by workload</h2><a href="/dashboard/?tool=${name}">Compare workloads in the dashboard →</a><p>Median milliseconds including startup. Lower is faster.</p>
 <div class="scroll" tabindex="0"><table class="sk-table"><thead><tr><th>Workload</th><th>Hosted Kujo</th><th>Hosted ${control}</th><th>Local Kujo</th><th>Local ${control}</th></tr></thead><tbody>${trials.map(([, label, ...values]) => "<tr>" + [label, ...values].map((x) => "<td>" + html(x) + "</td>").join("") + "</tr>").join("")}</tbody></table></div>
 <h2>Compatibility</h2><p>These benchmark programs are built separately from the Kujo CLI and support selected options. Keep your system tools installed. ${gaps[name] || ""}</p>
 <a href="${ref}/${dir}">Batch ${batch} tests and limitations ${arrow}</a>
 <h2>Build from source</h2><p>From the Kujo repository at <a href="${ref}">84200d19</a>, use a Linux x86-64 environment with Rust and Cargo. Some tools require AVX2. Run the example above after building.</p>${code(build)}
 <div class="actions"><a class="sk-button" href="${base}/blob/84200d19/benchmarks/tiny-builds/${src}">Read ${name}.kujo ${arrow}</a><a href="/benchmarks/">Methodology</a><a href="/${names[(i + 1) % 17]}/">Next / ${names[(i + 1) % 17]} →</a></div></article>`,
    );
}
assert.equal(total, 38);
template(
    "page-home",
    `<section class="hero"><div class="eyebrow">Kujo / Linux x86-64</div><h1>Tiny Builds</h1><p>17 shell tools written in Kujo.<br>No libc or runtime required.</p><div class="actions"><a class="sk-button" href="#tools">Explore tools ↓</a><a href="/film/">Watch the film ↗</a></div></section>
<div class="stats"><div>17/17 <small>smaller binaries on GitHub Actions</small></div><div>38/38 <small>lower median times on each runner</small></div></div>
<section id="tools"><div class="line"><h2>Tool directory</h2><label class="search">${icon("search")}<input type="search" placeholder="Search tools" aria-label="Search tools"></label></div>
<div class="filters">${["All", "Files", "Text", "Streams", "Bytes"].map((x) => `<button aria-pressed="${x === "All"}">${x}</button>`).join("")}<span role="status">17 tools</span></div>
<p class="note">Hosted results vs GNU and util-linux hexdump. Time ranges cover selected workloads. Compatibility varies by tool. <a href="/benchmarks/">How we tested</a></p>
<div class="grid">${cards.join("")}</div><p hidden id="empty">No matches. <button>Clear filters</button></p></section>`,
);
page(
    "benchmarks",
    "Benchmarks",
    "Compare binary size and median time for 17 Kujo tools.",
    `${back}<article><h1>Benchmarks</h1><p class="lead">17 binaries. 38 workloads. Two Linux runners.</p><p>Sizes compare executable bytes on GitHub Actions, excluding shared libraries and child programs. Time saved is the reduction in median elapsed time relative to the installed command. Each range spans the tested inputs for one tool. Select a tool for both runners.</p>
<div class="scroll" tabindex="0"><table class="sk-table"><thead><tr><th>Tool</th><th>Kujo bytes</th><th>Original bytes</th><th>Smaller</th><th>Less time</th></tr></thead><tbody>${rows.join("")}</tbody></table></div>
<h2>How we tested</h2><p>Each command ran against its GNU counterpart, except hexdump from util-linux. Batch 1 pools 54 trials per workload. Batch 2 uses 30 short and 10 supplementary trials. Batch 3 uses 15 pairs. The campaigns ran separately on GitHub Actions and a local Linux VM. Small leads like the 0.36% sort result can reverse on another run.</p><p>These are benchmark programs with selected flags. GNU suites still show failures for grep, diff, du and find. Keep the installed tools for general use.</p><div class="actions"><a class="sk-button" href="/dashboard/">Full dashboard →</a><a href="${ref}/check-builds.sh">Reproduce the builds ${arrow}</a><a download href="/share/tiny-builds-17.zip">Get 24 charts ↓</a></div></article>`,
);
page(
    "film",
    "Film",
    "Watch the size and timing comparisons for all 17 tools.",
    `${back}<article><h1>Tiny Builds</h1><p>All 17 comparisons in 44 seconds. Instrumental soundtrack with on-screen results.</p><video controls playsinline preload="metadata" aria-label="Tiny Builds benchmark film" src="/share/tiny-builds-motion.mp4"></video><div class="actions"><a href="/benchmarks/">Read the results</a><a href="/share/tiny-builds-motion.mp4">Open MP4 ${arrow}</a><a href="/share/tiny-builds-motion.srt">Captions ↓</a></div></article>`,
);
template("404", "<h1>Page missing</h1>" + back);
const pong = read("../../http-pong/pong.kujo", "utf8").trim();
page(
    "pong",
    "HTTP pong",
    "Build a 783-byte localhost HTTP server in Kujo.",
    `${back}<article>
<div class="eyebrow">The original Tiny Build / Linux x86-64</div>
<h1>783 bytes</h1><p class="lead">A localhost HTTP server, including the ELF headers.</p>
<p>Request the root path and the server replies with four bytes. Other paths return a 404. This example is separate from the 17 command benchmarks.</p>
<div class="split"><section><h2>Server source</h2>${code(pong).replace(">Shell<", ">pong.kujo<")}</section>
<section><h2>On disk</h2>${plot(
        [
            ["Code", 610],
            ["Headers", 120],
            ["Data", 53],
        ],
        "bytes",
    )}<p>610 bytes of code, 120 bytes of ELF headers and 53 bytes of read-only data.</p></section></div>
<h2>Build and verify</h2><p>Use a fresh checkout on Linux x86-64 with Rust, Cargo, curl and port 8080 available. The test starts the server, checks both routes and shuts it down.</p>
${code("cargo build --locked --target-dir target --manifest-path benchmarks/tiny-builds/compiler/Cargo.toml\nPATH='' ./target/debug/kujo-tiny native benchmarks/http-pong/pong.kujo -o target/pong-native\nbash benchmarks/http-pong/verify-native.sh ./target/pong-native", "783")}
<a href="${base}/tree/84200d19/benchmarks/http-pong">Read the implementation notes ${arrow}</a></article>`,
);

const reports = [
    ["batch-1", "index", "Batch 1", "app.js"],
    ["batch-2", "batch-2", "Batch 2"],
    ["batch-3", "batch-3", "Batch 3", "batch3.js"],
    ["phase-5", "phase-5", "Phase 5 · Native vs VM", "phase5.js"],
];
const links = reports
    .map(([slug, , label]) => `<a href="/${slug}/">${label} →</a>`)
    .join("");
const drill = charts
    .map(
        ({ name, size, time, batch, control, bytes, trials }) => `<details>
<summary><span>${name}</span><span>${size}</span><span>${time}</span>${icon("chevron-down")}</summary>
<div><p>Kujo ${bytes[0][1].toLocaleString("en-US")} bytes · ${control} ${bytes[1][1].toLocaleString("en-US")} bytes</p>
<div class="scroll" tabindex="0"><table class="sk-table"><thead><tr><th>Workload</th><th>Hosted Kujo</th><th>Hosted ${control}</th><th>Local Kujo</th><th>Local ${control}</th></tr></thead><tbody>
${trials.map(([label, ...ns]) => `<tr><td>${html(label)}</td>${ns.map((n) => `<td>${n.toFixed(3)} ms</td>`).join("")}</tr>`).join("")}
</tbody></table></div><div class="actions"><a href="/${name}/">Explore ${name} →</a><a href="/batch-${batch}/">Batch ${batch} report →</a></div></div></details>`,
    )
    .join("");
write(".stage/assets/results.json", JSON.stringify(charts));
page(
    "dashboard",
    "Dashboard",
    "Explore all 17 executable sizes and 38 timing comparisons on both runners.",
    `
<article class="dashboard"><div class="eyebrow">Linux x86-64 / Recorded results</div>
<h1>Dashboard</h1>
<p class="lead">All 17 binaries were smaller on GitHub Actions. Kujo recorded lower median times on 38 of 38 workloads on each runner.</p>
<div class="actions"><a class="sk-button" href="/share/tiny-builds-17.zip" download>Download 24 charts ↓</a><a href="/benchmarks/">Methodology</a></div>
<section class="explorer" hidden>
<div class="controls"><label>Command<select id="tool">${names.map((n) => `<option>${n}</option>`).join("")}</select></label>
<label>Metric<select id="metric"><option value="size">Executable size</option><option value="hosted">Time · GitHub Actions</option><option value="local">Time · Local VM</option></select></label>
<label>Workload<select id="workload"></select></label></div>
<div id="plot"></div><div id="comparison" role="status"></div></section>
<h2>All 17 commands</h2><p>Expand a row for both runners. Percentages show reductions on GitHub Actions against GNU, or util-linux for hexdump. These builds support selected options. GNU compatibility remains incomplete.</p>
<div class="results"><div><span>Tool</span><span>Smaller</span><span>Less time</span></div>${drill}</div>
<h2>Detailed reports</h2><div class="actions">${links}</div>
<h2>Share the results</h2><div class="downloads">${["size", "time"].map((x) => `<a download href="/share/showcase-${x}.png"><img loading="lazy" alt="17 tools by ${x} saved" src="/share/showcase-${x}.png">Download ${x} chart ↓</a>`).join("")}</div>
</article>`,
);
for (const [slug, source, title, script] of reports) {
    const doc = read("../site/public/" + source + ".html", "utf8");
    const body = doc
        .split('<main class="wrap">')[1]
        .split("</main>")[0]
        .replace(/<footer>[\s\S]*?<\/footer>/g, "")
        .replaceAll('href="/showcase"', 'href="/dashboard/"')
        .replaceAll('href="/"', 'href="/batch-1/"')
        .replace(/href="\/(batch-2|batch-3|phase-5)(#?)/g, 'href="/$1/$2')
        .replaceAll('"share/', '"/share/');
    const css = doc.match(/<style>([\s\S]+?)<\/style>/)?.[1] ?? "";
    page(
        slug,
        title,
        doc.match(/<meta name="description" content="([^"]+)"/)?.[1] ??
            "Kujo benchmark report and compatibility results.",
        `<div class="archive"><style>@scope (.archive){${css.replace(/\bmain\b/g, ".report")}}</style><div class="report">${body}</div></div>${script ? '<script defer src="/assets/' + script + '"></script>' : ""}`,
    );
}
