"""Separate source comparison. Never feed the variant into the primary scores."""

import run
from center_pairs import RUNTIME, paired
from six_snapshot import verify_runtime

if __name__ == "__main__":
    _, manifest = verify_runtime(RUNTIME)
    exe = run.ROOT / "target/release/kujo"
    if run.digest(exe.read_bytes()) != manifest["sha256"]["kujo"]:
        raise ValueError("binary changed")
    paired(
        {
            k: [str(exe), "run", str(run.HERE / f)]
            for k, f in [
                ("before", "tasks/pairs.kujo"),
                ("after", "variants/pairs-local.kujo"),
            ]
        },
        "local-control.csv",
    )
