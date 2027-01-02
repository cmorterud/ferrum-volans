#!/usr/bin/env python3
"""Writes the two lists at the end of the design document, and checks the numbers in its chapters.

    python3 scripts/design_numbers.py            writes docs/design/numbers.md and docs/design/parts.md
    python3 scripts/design_numbers.py --check    only says what is out of date

The lists come from `tuning.rs` and `parts.rs` in crates/mech-sim/src. In a chapter, a number that is followed by its name in
brackets, like **78 m/s** (`boost_speed`), has to be that parameter's default.
"""

import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / "crates/mech-sim/src"
DESIGN = ROOT / "docs/design"

GROUP = re.compile(r"^    (\w+) \{$")
PARAM = re.compile(r'^        (\w+) = "([^"]*)", "([^"]*)" \.\.= "([^"]*)" by "([^"]*)" "([^"]*)", "((?:[^"\\]|\\.)*)";')
CITED = re.compile(r"([-+]?\d[\d,]*(?:\.\d+)?)([^\d`|]{0,40}?)\(`(\w+)`\)")
SLOTS = ["Head", "Torso", "Arms", "Legs", "Engines", "Hand", "BothHands", "Shoulders", "Fitting", "Core"]
TITLES = {
    "Hand": "Weapons for one hand",
    "BothHands": "Weapons for both hands",
    "Shoulders": "Shoulders",
    "Fitting": "Fittings",
    "Core": "Cores",
}


def tuning():
    """Every parameter in the order of the code: group, name, default, least, most, unit, help."""
    group, found = None, []
    for line in (SOURCE / "tuning.rs").read_text().splitlines():
        if start := GROUP.match(line):
            group = start[1]
        elif param := PARAM.match(line):
            name, default, least, most, _, unit, text = param.groups()
            found.append((group, name, default, least, most, unit, text.replace('\\"', '"')))
    return found


def numbers_page(params):
    page = [
        "# Every number",
        "",
        "This list is written by `python3 scripts/design_numbers.py` from the table in the code. Don't edit it by hand. It has each number",
        "that shapes play, with its default and how far it may go. Parts of a mech change some of them, as [the list of parts](parts.md) says.",
        "A switch is a number too: 1 is on and 0 is off.",
        "",
        f"There are {len(params)} of them. The groups are those of the code:",
        "",
    ]
    groups = list(dict.fromkeys(group for group, *_ in params))
    page += [", ".join(f"[{group}](#{group})" for group in groups) + "."]
    for group in groups:
        page += ["", f"## {group}", "", "| Name | Default | Range | What it is |", "| --- | --- | --- | --- |"]
        for of, name, default, least, most, unit, text in params:
            if of == group:
                value = f"{default} {unit}".strip()
                page.append(f"| `{name}` | {value} | {least} to {most} | {text.replace('|', '/')} |")
    return "\n".join(page) + "\n"


def blocks(text):
    """Each call of `part`, `weapon` or `great_weapon` in the list of items, with how it is wrapped."""
    text = text[text.index("pub static ITEMS") :]
    for start in re.finditer(r"(?<![\w_])(part|weapon|great_weapon)\(", text):
        depth, at, quoted = 1, start.end(), False
        while depth:
            letter = text[at]
            if letter == "\\":
                at += 1
            elif letter == '"':
                quoted = not quoted
            elif not quoted:
                depth += (letter == "(") - (letter == ")")
            at += 1
        before = text[max(0, start.start() - 12) : start.start()]
        yield start[1], text[start.end() : at - 1], before


def parts():
    """Every item: where it fits, its id, name, weight, text, changes, and what it fires."""
    source = (SOURCE / "parts.rs").read_text()
    source = source.split("#[cfg(test)]")[0]
    shoulders = ("Missile", "Rocket", "Mortar", "Drone", "Lure", "Bare")
    chest = re.search(r"chest: Some\(changes!\[(.*?)\]\)", source, re.S)
    for kind, body, before in blocks(source):
        body = re.sub(r"//[^\n]*", "", body)
        name = re.search(r'\(\s*(?:"(\w+)"|[\w:]+),\s*"([^"]+)"\)', body)
        if not name:
            continue
        fires = re.findall(r"Weapon::(\w+)", body[: name.start()])
        rest = body[name.end() :]
        weight = re.search(r",\s*(\d+),", rest)
        text = re.search(r'"((?:[^"\\]|\\.|\\\n)*)"', rest[weight.end() :], re.S)
        about = re.sub(r"\\\n\s*", "", text[1])
        changes = re.findall(r'(\w+)\s*([*+])\s*"([^"]+)"', rest[weight.end() + text.end() :])
        if kind == "part":
            slot = re.search(r"Fits::(\w+)", body)[1]
        elif kind == "great_weapon":
            slot = "BothHands"
        else:
            slot = "Shoulders" if fires[0] in shoulders else "Hand"
        extra = []
        if name[2] == "Portcullis" and chest:
            extra = re.findall(r'(\w+)\s*([*+])\s*"([^"]+)"', chest[1])
        yield {
            "id": name[1] or {"Empty": "empty", "Bare": "bare"}.get(name[2], name[2].lower().replace(" ", "_")),
            "slot": slot,
            "name": name[2],
            "weight": weight[1],
            "about": about,
            "changes": changes,
            "chest": extra,
            "fires": fires,
            "own": "own(" in before and "put_away" not in before,
            "away": "put_away(" in before,
        }


def said(changes):
    def one(name, by, amount):
        if by == "+":
            return f"`{name}` {'' if amount.startswith('-') else '+'}{amount}"
        return f"`{name}` ×{amount}"

    return ", ".join(one(*change) for change in changes)


def designs(items):
    """A table of the finished mechs, and one of the mechs that rivals bring."""
    names = {item["id"]: item["name"] for item in items}
    page = ["", "## The finished mechs", "", "What nobody chose is the default of its slot, which is the first of each list above."]
    for folder, title in (("designs", None), ("designs/aces", "### What rivals fly")):
        page += ["", title] if title else []
        page += ["", "| Name | In words | Made of |", "| --- | --- | --- |"]
        for path in sorted((ROOT / folder).glob("*.toml")):
            text = path.read_text()
            design = tomllib.loads(text)
            words = " ".join(re.sub(r"^#\s*", "", line) for line in text.split("name =")[0].splitlines() if line.startswith("#"))
            worn = [names.get(value, value) for value in design.get("parts", {}).values() if value not in ("empty", "bare")]
            made = "its own parts" if design.get("name") and worn and len(set(worn)) == 1 else ", ".join(dict.fromkeys(worn))
            page.append(f"| {design.get('name', path.stem)} | {words.replace('|', '/')} | {made or 'the defaults'} |")
    return page


def parts_page(items):
    page = [
        "# Every part and weapon",
        "",
        "This list is written by `python3 scripts/design_numbers.py` from the catalog in the code. Don't edit it by hand.",
        "[Chapter 6](06-mechs.md) says how parts work together. An item without changes has the numbers in [the list of numbers](numbers.md).",
        "The others multiply some of those (×) or add to them (+). A weapon's changes are for that weapon only.",
        "",
        "Items marked *put away* are so much like another that the hangar no longer offers them, but old designs and some rivals wear them.",
    ]

    def table(chosen, fires):
        rows = ["", "| Name | Tons | In words | " + ("Fires | " if fires else "") + "Changes |"]
        rows.append("| --- | --- | --- | " + ("--- | " if fires else "") + "--- |")
        for item in chosen:
            name = item["name"] + (" *(put away)*" if item["away"] else "")
            changes = said(item["changes"]) or "none"
            if item["chest"]:
                changes += "; the guns in its chest: " + said(item["chest"])
            kind = " and ".join(item["fires"]).lower() + " | " if fires else ""
            rows.append(f"| {name} | {item['weight']} | {item['about']} | {kind}{changes} |")
        return rows

    for slot in SLOTS:
        chosen = [item for item in items if item["slot"] == slot and not item["own"]]
        page += ["", f"## {TITLES.get(slot, slot)}", *table(chosen, slot in ("Hand", "BothHands", "Shoulders"))]
    page += ["", "## The ready-made mechs", "", "Each of these mechs is made of parts of its own, which nobody else can wear."]
    own = [item for item in items if item["own"] and item["name"] != "Bare"]
    for name in dict.fromkeys(item["name"] for item in own):
        page += ["", f"### {name}", "", "| Part | Tons | In words | Changes |", "| --- | --- | --- | --- |"]
        for item in own:
            if item["name"] == name:
                part = " and ".join(item["fires"]).lower() or item["slot"].lower()
                page.append(f"| {part} | {item['weight']} | {item['about']} | {said(item['changes']) or 'none'} |")
    page += designs(items)
    return "\n".join(page) + "\n"


def wrong_numbers(params):
    defaults = {name: default for _, name, default, *_ in params}
    for chapter in sorted(DESIGN.glob("*.md")):
        if chapter.name in ("numbers.md", "parts.md"):
            continue
        text = re.sub(r"\s*\n\s*", " ", chapter.read_text())
        for number, _, name in CITED.findall(text):
            if name not in defaults:
                yield f"{chapter.name}: there is no parameter `{name}`"
            elif abs(float(number.replace(",", "")) - float(defaults[name])) > 1e-6:
                yield f"{chapter.name}: `{name}` is {defaults[name]} in the code, and {number} here"
        for name in re.findall(r"\(`([a-z]+_[a-z_]+)`\)", text):
            if name not in defaults:
                yield f"{chapter.name}: there is no parameter `{name}`"


def main():
    params = tuning()
    pages = {"numbers.md": numbers_page(params), "parts.md": parts_page(list(parts()))}
    wrong = list(dict.fromkeys(wrong_numbers(params)))
    for name, page in pages.items():
        path = DESIGN / name
        if "--check" in sys.argv:
            if not path.exists() or path.read_text() != page:
                wrong.append(f"{name}: out of date, run scripts/design_numbers.py")
        else:
            path.write_text(page)
    print("\n".join(wrong) or "All numbers in the design document are those of the code.")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
