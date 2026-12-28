"""Six-way trials use one common prompt template and a rotating launch order."""

from pathlib import Path
import agents
from run import digest

LANG = {
    "kujo": "Kujo",
    "python": "Python 3",
    "go": "Go",
    "javascript": "JavaScript",
    "ruby": "Ruby",
    "php": "PHP",
}
EXT = dict(zip(LANG, ("kujo", "py", "go", "cjs", "rb", "php")))
REFERENCE = Path(__file__).with_name("site") / "reference-six.txt"
MODEL = "gpt-5.6-sol"


def prompts():
    names = list(LANG)
    for i, base in enumerate(p for p in agents.prompts() if p["language"] == "kujo"):
        offset = i % len(names)
        for lang in names[offset:] + names[:offset]:
            prompt = base["prompt"].replace(
                "standalone Kujo ", f"standalone {LANG[lang]} ", 1
            )
            yield {
                **base,
                "language": lang,
                "prompt": prompt,
                "prompt_sha256": digest(prompt.encode()),
            }
