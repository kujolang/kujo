# Workcell • What’s still running?

[Watch Grid Rush](Kujo-Workcell.mp4) · [Captions](captions.srt) · [Script](transcript.txt) · [Evidence](runs.json)

A job can fail without leaving a workspace behind. [Workcell](https://github.com/kujolang/workcell/blob/bc3f47afe54977fe4b4f8a00fd499c138f20779b/README.md) runs commands in disposable workspaces, applies resource and network limits, and records the outcome. To try the command in the film, configure Docker or Podman and a workcell.json in a clean repository.

## What the tiles count

Each folder in the measured grid represents one local Tribunal release check that reached the running stage. Twenty saved receipts matched tribunal-launch-gate. Three stopped before execution and remain in runs.json with started set to false. The 17 jobs that started ran from July 28 through October 7, 2026, with Docker, a Git worktree and network mode none.

Eleven jobs completed with exit zero. Five workloads failed. One timed out. All 17 receipts recorded successful cleanup. None of their recorded worktree paths remained on the host at review. The run with prefix 588311eb had a 120-second timeout, 121.307 seconds of total elapsed time and exit code 6. The receipt ends in cleaned.

On December 24, Workcell 1.3.0 checked the saved receipts and integrity manifests offline using workcell verify --run RUN_DIRECTORY --json. All 20 verified. Verification checks recorded evidence, including evidence of failures. The footage visualizes historical data. No new containers were run. The sample describes this set of jobs only.

## Production

[Kujo Grid Rush](https://github.com/kujolang/kujo-skills/tree/f7a4bbe46f9b39d52f025bedf2bed2516b177883/skills/kujo-grid-rush) supplies the 30-second Sound instrumental, dither field, Kujo site mark and Departure Mono. The opening folder motif becomes the measured population at 3.75 seconds. The drop at 7.5 reveals the grid, which sorts at 11.25. The timed-out job fills the frame at 15 seconds. Cleanup and verification appear at 18.75. The command lands at 23.4375 and the repository at 26.25.

Use Node 26 and FFmpeg in a fresh copy. Run npm ci, node verify.mjs and node film.mjs --preview. The verifier checks the reduced snapshot against the story. Raw local receipts and voice takes stay private. For the narrated cut, restore the seven Brian v4 takes, copy script.json to voice.json and use bash render.sh. The music ducks 12 dB during speech. Without voice.json the renderer makes the instrumental edit. Preserve the edited sidecar when rerendering.
