# Murmur

[Live site](https://murmur.robertdevore.com/)

Build from this directory with Kujo 1.11.0 and a sibling checkout of
[Kujo SSG](https://github.com/kujolang/ssg) (tested at 589605e).

```sh
bash build.sh
kujo serve output --port 8826
```

Restart the preview server after rebuilding if the output directory changed.
After verification, publish with `npx wrangler deploy` from this directory.

The shared layout provides navigation and a layered canvas landscape. Pages
select their templates through frontmatter in `content/pages`. The blog index
uses SSG listing cards for the Markdown articles under `content/posts`.

The homepage simulator and Product invoice review use local examples. Pricing
passes a scope to Contact. Contact prepares a mail draft or copies the brief.
No form server or AI credentials are needed. The email destination appears in
`templates/layout.html`, `templates/page-contact.html` and `assets/studio.js`.

## Browser checks

- At phone, tablet and desktop widths, open all five sections and the three
  articles. Check the menu, its Escape shortcut, links and return to top.
- Scroll both ways through the opening, role wheel, particles, portrait cards
  and sunset. Replay each workflow and try both invoice decisions.
- Check that 480 cases at 12 minutes today and 5 minutes after the pilot
  give 56 fewer review hours per month. Swap the times to test an increase.
- Try all three contact examples and confirm they preserve a custom draft.
  Download the five-case pilot scorecard from the blog.
- Confirm each pricing scope arrives in Contact. Check required fields and
  copy a synthetic brief. Leave email drafts unsent.
- Check the mountain layers, forest, lettering and bird flight. With reduced
  motion the chapters stack, the landscape stays still and all links work.

Anton and DM Sans are self-hosted with their OFL licenses. The SVG sprite
contains [Tabler Icons](https://tabler.io/icons) 3.64.0 under the
[MIT license](assets/tabler-license.txt). Portraits illustrate sample workflows.

## Search metadata and previews

The build runs Kujo SSG followed by publish.kujo. Keep the configured site URL
and howl.json project URL identical. Use the article slug as its Markdown
filename and keep the date in YYYY-MM-DD format. Check sitemap.xml, robots.txt,
feed/index.xml and the dated BlogPosting entries before publishing.

Run `howl validate`, `howl list` and `howl render --out /tmp/murmur-gallery`
with Kujo Howl 1.2.1. Run each examples/*.kujo file with Kujo and compare
stdout with expected_output. Inspect the gallery, then open each SVG in
Chromium at 1200 × 630 with device scale 1. After document.fonts.ready,
capture the viewport as JPEG at quality 88 in assets under the card ID.
Rebuild after replacing previews. Only the four JPEGs ship with the site.
