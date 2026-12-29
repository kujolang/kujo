# Murmur

[Live site](https://murmur-swarm-studio.devio-digital.workers.dev/)

Build from this directory with Kujo 1.11.0 and a sibling checkout of
[Kujo SSG](https://github.com/kujolang/ssg) (tested at 589605e).

```sh
kujo run ../../../ssg/build.kujo -- --no-aliases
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
