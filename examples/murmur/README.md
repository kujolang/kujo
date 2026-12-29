# Murmur

[Live site](https://murmur-swarm-studio.devio-digital.workers.dev/)

Build from this directory with Kujo 1.11.0 and a sibling checkout of
[Kujo SSG](https://github.com/kujolang/ssg) (tested at 589605e).

```sh
kujo run ../../../ssg/build.kujo -- --no-aliases
kujo serve output --port 8826
```

The homepage comes from the SSG home listing template with zero posts.
Edit the project email in `templates/page-home.html`. The three sample runs
use scripted data in `assets/site.js` and send no requests to AI providers.
Anton and DM Sans are self-hosted with their OFL licenses.

Check the three workflow links, replay each simulation, and test the
scroll sequence with and without reduced motion. The project link should
open a pre-addressed email draft.

After rebuilding, publish the generated assets from this directory with
`npx wrangler deploy` using the intended Cloudflare account.

The opening zoom, illuminated circle, rotating role names, particle
formations, portrait cards and sunset reveal follow scroll position in
both directions. Check the sequence on a phone and a desktop. With reduced
motion or a viewport under 590px tall, the chapters stack and the
scroll-driven effects switch off. Restart the preview server after
rebuilding if the output directory was replaced.

The three portraits share one WebP and illustrate the sample workflows.
The SVG sprite contains outline icons from [Tabler Icons](https://tabler.io/icons)
3.64.0 under the [MIT license](assets/tabler-license.txt).
