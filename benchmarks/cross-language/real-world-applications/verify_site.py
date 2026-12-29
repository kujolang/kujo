"""Compare staged or live Worker assets byte-for-byte without publishing."""

import argparse
from concurrent.futures import ThreadPoolExecutor
import subprocess
import zipfile
from html.parser import HTMLParser
from urllib.parse import urljoin, urlparse
from publish import WEB
from campaign import sha, digest

ROOT = WEB.parents[1]
BASE = "https://kujo-python-benchmarks-848b6113.devio-digital.workers.dev/"


class Links(HTMLParser):
    def __init__(self, page):
        super().__init__()
        self.page = page

    def handle_starttag(self, tag, attrs):
        for name, value in attrs:
            if name in ("href", "src") and value and not urlparse(value).scheme:
                target = ROOT / urlparse(urljoin("/" + self.page, value)).path.lstrip(
                    "/"
                )
                if not target.exists():
                    raise ValueError(target)


def remote(path):
    relative = str(path.relative_to(ROOT))
    url = urljoin(BASE, relative.removesuffix("index.html"))
    actual = subprocess.check_output(
        [
            "curl",
            "--silent",
            "--show-error",
            "--fail",
            "--location",
            "--max-time",
            "90",
            "--retry",
            "2",
            url,
        ]
    )
    if digest(actual) != sha(path):
        raise ValueError("remote mismatch " + url)
    return len(actual)


def check():
    parser = argparse.ArgumentParser()
    parser.add_argument("scope", choices=["history", "local", "live"])
    args = parser.parse_args()
    if args.scope == "history":
        files = [
            p
            for p in ROOT.rglob("*")
            if p.is_file()
            and WEB not in p.parents
            and (p.name == "index.html" or p.suffix in (".zip", ".json", ".csv"))
        ]
    else:
        files = [p for p in WEB.rglob("*") if p.is_file()] + [WEB.parent / "index.html"]
        for page in (WEB / "index.html", WEB.parent / "index.html"):
            Links(str(page.relative_to(ROOT))).feed(page.read_text())
        for line in (WEB / "SHA256SUMS").read_text().splitlines():
            h, name = line.split("  ", 1)
            if sha(WEB / name) != h:
                raise ValueError(name)
    for file in files:
        if file.stat().st_size > 25 * 1024**2:
            raise ValueError(file)
        if file.suffix == ".zip":
            with zipfile.ZipFile(file) as z:
                if z.testzip():
                    raise ValueError(file)
        if WEB in file.parents and file.suffix in (
            ".csv",
            ".json",
            ".md",
            ".js",
            ".html",
            ".svg",
        ):
            contents = file.read_text()
            for term in ("/Users/", "/home/", "Bearer ", "PRIVATE KEY", "api_token="):
                if term in contents:
                    raise ValueError((file, term))
    if args.scope != "local":
        with ThreadPoolExecutor(3) as pool:
            print(sum(pool.map(remote, files)), "matched bytes")
    print(len(files), "verified", args.scope)


if __name__ == "__main__":
    check()
