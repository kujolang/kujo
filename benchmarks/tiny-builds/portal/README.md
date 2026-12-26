# Tiny Builds directory

The Kujo SSG renders the directory, individual tool pages, HTTP pong, methodology and film. The small Node preparation step reads the existing Tiny Builds dashboard HTML so its rounded percentages and displayed medians stay identical. It does not run benchmarks. Edit tools.json for the illustrative shell examples. The site never runs visitor input.

Use sibling checkouts of [SSG](https://github.com/kujolang/ssg) at 8f1d56c1 and [SiteKit](https://github.com/kujolang/site-kit) at a2fb49ef or set SSG_REPO and SITEKIT_REPO. Tested with Kujo 1.11.0, Node 26, Chrome and Playwright. From this folder run

```sh
bash build.sh
kujo serve output --port 8187
# In a second terminal with Playwright available
node verify.cjs http://localhost:8187
```

The SSG reads generated content and templates under .stage. SiteKit 1.3.1 is copied with its font and Tabler licenses. The K comes from the benchmark dashboard. The CPU illustration is the Kujo Dither Proof hero. The Worker serves the dashboard, all four reports, downloadable data, film and chart ZIP from its own origin. Run the build with the sibling kujolang/watchdog checkout available at revision bbc822ab7f084bc8a9562089d348982d045d3cc4 or set WATCHDOG_REPO. charts.sh reads the pinned Dither Kit source and dependency lockfile into .stage, then builds the browser bundle with npm and esbuild. validate.mjs checks the generated files and internal links.

Deploy output with wrangler deploy from this folder to update kujo-tiny-directory on tiny.kujolang.ai. Validate after publishing with node verify.cjs https://tiny.kujolang.ai.
