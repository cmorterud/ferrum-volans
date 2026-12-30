#!/usr/bin/env python3
"""Whether what the docs point at is still there: links between pages, headings, files, and names in the code.

    python3 scripts/check_docs.py

Run it after moving or renaming something that the docs may name. It prints each page and line to change, and nothing if
all is well. What a sentence says it can't check.
"""

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# In these every name in `code` has to be in the code as well. The others only have their links and files checked.
GUIDE = ("CLAUDE.md", "docs/code/")
CODE = (".rs", ".wesl", ".py", ".toml", ".yml", ".sh", ".mjs")
# Made while the game runs or by whoever reads, a stand-in for a name, or a file of another repository.
NOT_THERE = re.compile(r"NAME|FOLDER|TILE|^(out|target|logs|garage|crashes)\b|^(tuning|plan)\.toml$|^setup-azure\.sh$|\*|<|\.(png|wav|mp4|pcm|csv|log)$")

files = subprocess.run(["git", "ls-files", "-co", "--exclude-standard"], cwd=ROOT, capture_output=True, text=True, check=True)
files = [name for name in files.stdout.splitlines() if not name.startswith("vendor/bevy_render/") and (ROOT / name).exists()]
ends = {"/".join(name.split("/")[at:]) for name in files for at in range(name.count("/") + 1)}
folders = {end.rsplit("/", at)[0] for end in ends for at in range(1, end.count("/") + 1)}
words = set()
for name in files:
    if name.endswith(CODE) and name != "scripts/check_docs.py":
        words.update(re.findall(r"\w+", (ROOT / name).read_text(errors="replace")))


def anchors(page):
    """What GitHub makes of the headings of a page."""
    text = re.sub(r"```.*?```", "", page.read_text(), flags=re.S)
    titles = (re.sub(r"\[([^]]*)\]\([^)]*\)", r"\1", title) for title in re.findall(r"^#+ (.*)$", text, flags=re.M))
    return {re.sub(r"[^\w\- ]", "", title.lower()).strip().replace(" ", "-") for title in titles}


def wrong(page, line):
    """What this line of a page names that isn't there."""
    for link in re.findall(r"\]\(([^)\s]+)\)", line):
        if re.match(r"[a-z]+:", link):
            continue
        to, _, heading = link.partition("#")
        target = (page.parent / to).resolve() if to else page
        if not target.exists():
            yield f"no such file: {link}"
        elif heading and target.suffix == ".md" and heading not in anchors(target):
            yield f"no such heading: {link}"
    guide = str(page.relative_to(ROOT)).startswith(GUIDE)
    for code in re.findall(r"`([^`]+)`", line):
        if NOT_THERE.search(code) or " " in code:
            continue
        if re.fullmatch(r"[\w./-]+\.(rs|py|sh|md|wesl|toml|yml|txt|mjs|glb)", code) or re.fullmatch(r"[\w./-]+/[\w./-]*", code):
            here = (ROOT / code).exists() or (page.parent / code).exists()
            if not here and code.removeprefix("./").rstrip("/") not in ends | folders:
                yield f"no such file: {code}"
        elif guide and re.fullmatch(r"[\w:<>()-]+", code):
            for word in re.findall(r"[A-Za-z]\w+", code):
                if word not in words:
                    yield f"no such name in the code: {word}, in {code}"


found = 0
for name in files:
    # Vendored code and the notes on it are about files of Bevy's.
    if name.endswith(".md") and not name.startswith("vendor/"):
        page, fenced = ROOT / name, False
        for number, line in enumerate(page.read_text().splitlines(), 1):
            if line.startswith("```"):
                fenced = not fenced
            if not fenced:
                for what in wrong(page, line):
                    found += 1
                    print(f"{name}:{number}: {what}")
sys.exit(found > 0)
