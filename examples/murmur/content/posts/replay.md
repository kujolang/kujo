---
title: Replay the slow checkout
custom_url: replay
date: 2026-12-11
description: A practical way to test whether a proposed patch fixes a performance regression.
---

A slow checkout report arrives the morning after a release. One agent spots repeated tax requests in a trace. Another finds a change to the cart loop. The two clues fit together, but the team still needs a test.

## Change one thing

Build a small fixture with one item, then five, then twenty. Keep the shipping address, discounts and tax rules fixed. Use synthetic orders and a recorded tax response so the test cannot create a real charge.

Run the same cases against the old and new versions. If requests grow with the number of line items only on the new version, the team has a reproducible starting point.

## Check the output too

A batch request might be faster while rounding tax differently. Have a separate reviewer compare each line, the total, and the failure behavior when a tax rate is missing.

Attach the fixture, the request counts and the totals to the proposed patch. The person reviewing the change can now check the explanation in minutes.
