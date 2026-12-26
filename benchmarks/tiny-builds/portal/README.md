# Tiny Builds directory

The Kujo SSG renders the directory, individual tool pages, HTTP pong, methodology and film. The small Node preparation step reads the existing Tiny Builds dashboard HTML so its rounded percentages and displayed medians stay identical. It does not run benchmarks. Edit tools.json for the illustrative shell examples. The site never runs visitor input.

Use sibling checkouts of [SSG](https://github.com/kujolang/ssg) at 8f1d56c1 and [SiteKit](https://github.com/kujolang/site-kit) at a2fb49ef or set SSG_REPO and SITEKIT_REPO. Tested with Kujo 1.11.0, Node 26, Chrome and Playwright. From this folder run

```sh
bash build.sh
kujo serve output --port 8187
# In a second terminal with Playwright available
node verify.cjs http://localhost:8187
```

The SSG reads generated content and templates under .stage. SiteKit 1.3.1 is copied with its font and Tabler licenses. The K comes from the benchmark dashboard. The CPU illustration is the Kujo Dither Proof hero. The film and chart archive are hosted on the existing kujo-tiny-builds Worker. Preserve the media branch assets on dashboard redeployments.

The separate kujo-tiny-directory Worker config targets tiny.kujolang.ai. A production deployment creates a custom domain. Check domain ownership and route availability before deploying. Validate after publishing with node verify.cjs https://tiny.kujolang.ai.
