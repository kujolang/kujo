# Technical comparison · 29 December 2026

See [baseline](baseline-summary.json), [after](after-summary.json), [issues](issues.csv) and [redirects](redirects.csv). The inventory stayed fixed. One missing sitemap affected nine URLs. Eight failed agent requests represented that same P1. No P0 occurred.

| Check | Before | After |
| --- | ---: | ---: |
| Canonical, technically indexable pages | 9 | 9 |
| Missing title, missing description, duplicate title, H1 count errors | 0 each | 0 each |
| Pages sharing a description | 2 | 0 |
| Sitemap URLs / canonical pages | 0/9 | 9/9 |
| Pages with parseable JSON-LD / complete image previews | 0 / 0 | 9 / 9 |
| Invalid JSON-LD | 0 | 0 |
| Internal links / distinct targets including fragments | 169 / 32 | 169 / 32 |
| External HTTP links / broken links / orphans / depth over 3 | 0 each | 0 each |
| Missing image dimensions / missing alt / broken images | 10 / 0 / 0 | 0 / 0 / 0 |
| Redirect chains over one hop / unconfigured host variants | 0 / 1 | 0 / 1 |
| Crawler requests served | 24/32 | 32/32 |

[Local Lighthouse mobile](performance.csv), one run per page per revision. Timing varies even with unchanged code. No statistical or field inference.

| Page | LCP before → after, ms | Image resource bytes before → after |
| --- | ---: | ---: |
| Home | 5,182 → 2,179 | 986,771 → 620,509 |
| Pricing | 4,436 → 2,932 | 719,899 → 411,979 |
| Replay | 3,771 → 1,138 | 470,253 → 162,333 |

## Internal heuristics

Ten binary tests per list, ten points each, awarded only when met across the sample. These measure implementation coverage. Neither predicts rankings.

* SEO 50 → 100. Both phases passed HTTP/indexability, self-canonicals, unique titles, single H1 and linked reachability without breakage. After also passed unique descriptions, sitemap coverage, parsed schema, image dimensions and share images.
* AI readiness 50 → 80. Both passed search-agent page fetches, user-agent retrieval of HTML, canonical identity, linked articles and worked examples. After also passed search-agent sitemap access, structured page relationships and visible machine-readable publication dates. Neither earned points for confirmed article credits or measured citations.
