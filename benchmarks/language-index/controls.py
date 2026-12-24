import subprocess
from evaluation.matched import build


def controls(root):
    # Fetch the pinned Rust dependency before invoking the upstream offline build.
    deps = root / "deps"
    deps.mkdir()
    for path, content in build.files("Rust").items():
        (deps / path).write_text(content)
    subprocess.run(["cargo", "fetch", "--locked"], cwd=deps, check=True)
    names = ("C", "C++", "Rust", "Go", "Python")
    entries = {name: build.build(root, name) for name in names}
    commands = {name: command for name, (_, command) in entries.items()}
    commands["Python"][1] = str(root / "py" / "Suite.py")
    return names, entries, commands
