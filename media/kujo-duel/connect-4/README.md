# Connect 4

[Watch the 2,000-game film](Connect-4.mp4) · [Captions](captions.srt) · [Kujo simulator](duel.kujo) · [Game log](matches.json) · [Kujo Duel skill](https://github.com/kujolang/kujo-skills/tree/9920bb24e31940141b4ed72925b63626f6b2d087/skills/kujo-duel)

Blitz and Ghost are two deterministic bots written in Kujo for this four-in-a-row simulation. Blitz favors building its own lines. Ghost favors blocking. Both take immediate wins first and block immediate threats second.

The same generator produced 1,000 distinct four-move openings. Each was played twice with the starting player reversed. The first 200 games match the earlier edition. Only the names and size of the sample changed. The 50 × 40 board wall shows all 2,000 games, compressed in time. The 80 × 25 tally uses solid squares for Blitz, hollow squares for Ghost and dashes for draws.

| Blitz | Draws | Ghost | Moves |
|---:|---:|---:|---:|
| 957 | 141 | 902 | 47,708 |

Kujo 1.11.0 reproduced the log byte for byte with `kujo run duel.kujo > fresh.json` and `cmp fresh.json matches.json`. The skill's independent audit reconstructed the board positions, checked legal moves and terminal states and confirmed each pairing. The outcome is specific to this tournament.

The film uses Departure Mono, the Kujo site mark and the original Grid Rush score. The six Brian v4 cues are in script.json. See the linked skill to rerender.
