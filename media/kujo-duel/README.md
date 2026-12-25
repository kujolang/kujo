# Rush vs Guard • Four in a row

[Watch the film](Kujo-Duel.mp4) · [Captions](captions.srt) · [Kujo source](duel.kujo) · [Game log](matches.json) · [Reusable Kujo Duel skill](https://github.com/kujolang/kujo-skills/tree/08924c0dc3b89466f583a68ae514b8077a88296a/skills/kujo-duel)

Two bots share a board evaluator written in Kujo. Both take an immediate win or block an immediate threat. Otherwise Rush weights building its own lines three times as heavily as blocking. Guard reverses the weights. Both break ties in the same center-first column order.

The tournament uses 100 distinct four-drop sequences, played twice with the opening player reversed. The first four moves of each game are scripted. All later moves follow the policies in the source. Rush won 93 games and Guard won 88. There were 19 draws. This describes one deterministic tournament. The weights in the opening chart are strategy inputs. Playback is accelerated for presentation.

## Reproduce

With Kujo 1.11.0 run the following in this directory.

```sh
kujo run duel.kujo > fresh.json
cmp matches.json fresh.json
```

Copy the files into the linked skill’s assets directory in a fresh workspace and run node audit.mjs. It independently reconstructs each legal drop and checks terminal positions, pairing and final outcomes. See the skill for the renderer and voice settings.

## Edit and review

The [reference post](https://x.com/farilyaz/status/2135832865787326742) inspired the 21.5-second square format. The comparison cuts to paired games at 6 seconds. The camera pulls back at 9.2 seconds, the tally starts at 13 seconds and the score holds from 18 seconds. Kujo produced all 4,883 moves. The renderer uses the complete site K, Departure Mono and a monochrome dither. Brian on ElevenLabs v4 narrates over the original Grid Rush instrumental.

A repeat simulation matched byte for byte. Verified all 645 frames decoded in monochrome at 1080 × 1080 and 30 fps. Both streams last 21.5 seconds. Reviewed the mix, paired boards, mosaic and tally. The export measured −16.9 LUFS integrated and −1.4 dBTP.
