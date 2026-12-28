# Static build trials

Open [report.html](report.html) in a browser. Everything needed for grading is inline.
The checked-in run used a local Rig build slot on an Intel Mac. The Rig Launch
server rejected SSH authentication. No server measurements are included.

The comparison covers Qwik City, Hugo, Astro, Next.js and Eleventy. The latter
two are established projects listed in the [Runa Capital SSG index](https://runacap.com/data/ssg-index/).
The selection covers React static export and a template-oriented generator.
It does not imply an absolute popularity ranking.

## Local results · December 27, 2026 (Detroit)

| Place | Generator | Median 1k | Median 10k | Checks | Score | Grade |
|---|---|---:|---:|---:|---:|:---:|
| Gold | Hugo | 1.882 s | 6.593 s | 19/24 | 89.6 | B |
| Silver | Astro | 6.092 s | 27.639 s | 18/24 | 73.4 | C |
| Bronze | Eleventy | 2.385 s | 26.426 s | 15/24 | 72.5 | C |
| 4 | Qwik | 9.837 s | 34.032 s | 12/24 | 57.2 | F |
| 5 | Next.js | 18.643 s | 32.658 s | 10/24 | 49.8 | F |

Qwik's median time increased 3.46× for a tenfold increase in articles.
At 10k, its 33.754–36.533 s range overlaps Next.js at 31.870–47.913 s.
Eleventy beats Astro on median time at both sizes. Astro's three additional
checks give it silver under the default weighting. Click any matrix cell
to override an individual assessment.

The second 10k round was slower across all five generators. The Mac also
handled background work including a formatting check during the suite.
Treat narrow margins as provisional. All 165,000 article checks passed.

## Reproduce

Use Node 24.22.1, npm and a clean checkout. Run from this directory.

```sh
npm ci
node_modules/.bin/hugo version
rig slot run --kind build -- node run.mjs --smoke
rig slot run --kind build -- node run.mjs
node report.mjs
```

On a dedicated machine without the Rig desktop CLI, omit the
`rig slot run --kind build --` prefix. Keep the host idle. The pinned hugo-bin
installer downloads Hugo 0.173.2. Verify that version before comparing runs.
No server, credentials or network requests are needed for article content.
Use a separate checkout to retain the previous results and avoid concurrent
runs in one directory. The runner replaces its own generator directories in
`.work/`. A successful full run replaces [results.json](results.json).
The report command validates the new samples and embeds them into the HTML.
Check the host and Qwik optimizer notes when moving to another architecture.

## Protocol

- For each size run three rounds of all five generators serially. Rotate the
  starting position by two each round. The ten-page smoke check is separate.
- Generate the same zero-padded Markdown filenames and UTF-8 contents in
  fresh projects. All routes have the form `/article-00001/index.html`.
  Each article contains about 1 KiB of source. There are no media downloads,
  code blocks, custom CSS, index listings or large content queries.
- Time each full CLI invocation using Node's monotonic clock, including
  startup, page rendering, output writes and shutdown. Qwik's two invocations
  share one timer. Each invocation has a ten-minute timeout. Source preparation,
  dependency installation and output validation are outside the clock.
- Every round starts without the previous project directory or build output.
  Dependencies and system file caches are shared. These are clean builds on
  a shared workstation. Three runs expose variability but cannot establish
  statistical significance. Compare close results using the raw timings.
- Verify the exact count of numbered article directories and read every
  expected file. Require a main element, the numbered heading, rendered bold
  text and link, and the correct final list item. Abort on any failure.
  Auxiliary files are allowed. HTML volumes exclude all non-article assets.
- The fixtures reflect different production pipelines. Hugo uses Goldmark
  with non-article kinds disabled. Eleventy uses its bundled Markdown engine
  with template preprocessing disabled. The other three use Marked 18.4.4
  from a parameterized route. Qwik performs client compilation and static
  generation, including its sitemap. The default macOS x64 optimizer fell
  back to WASM. Next.js uses the Pages Router and Webpack static export.
  Astro uses its static output. No framework receives a manual worker limit.
- The clock includes framework-specific JavaScript, data files and incidental
  outputs. It measures the cost to ship these routes with these fixtures.
  It does not isolate Markdown parsing, measure runtime interactivity or
  price the cost of matching the feature matrix.

## Rubric

The interactive report weights speed and features equally by default.
For each size compute `max(0, 100 - 15 × log2(median / fastest median))`.
Average both sizes, then blend with the share of selected features supported.
The 15-point penalty per doubling is an editorial choice. Set speed to 100%
to remove the feature rubric. Uncheck rows that overlap for your use case.
Grades use unrounded scores. Exact ties favor the faster 10k median, then 1k.

The first three rows are output checks. Other rows assess documented
first-party capabilities and official integrations, with links in the report.
The review covers products beyond the timed implementations. For example,
Next's sitemap and robots conventions belong to the App Router. The export
limits exclude server-side image processing and built-in internationalized
routing. A generic template, a manual grouping loop, or a third-party package
does not count as a dedicated publishing feature.

- Taxonomy grouping means automatic grouping by a tag or term. Archive
  routing additionally requires generating the term pages automatically.
  Eleventy collections support grouping. Hugo supplies both. Astro documents
  [a custom implementation](https://docs.astro.build/en/tutorial/5-astro-api/2/).
- A sitemap API may require supplying URLs. An RSS helper may require an
  explicit feed route. Plain static file copying earns neither check.
- Schema validation includes a dedicated hook such as Eleventy's
  [data validation](https://www.11ty.dev/docs/data-validate/).
  Draft filtering by application code does not count as a draft flag.
- Managed interactive components means integrated component hydration or
  resumption. Optional server rendering describes a separate deployment mode.
  Exclude these rows when evaluating only a plain publishing site.
