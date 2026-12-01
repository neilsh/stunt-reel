"""Per category, sheets whose two grading passes fall on opposite sides of grade 2, and notes.

Usage: python flips.py LABEL=DIR_PATTERN ...  (DIR_PATTERN holds `{}` for the film, and each
directory holds grades.txt and grades-2.txt).
"""

import collections
import sys

FILMS = ["balloon", "bomb", "ctry", "intro", "land", "location", "traintnl"]
SHADING = ("shad", "palette", "colour", "color")


def load(path):
    out = {}
    for raw in open(path, encoding="utf-8"):
        line = raw.strip().replace("`", "")
        if not line or line.startswith("```"):
            continue
        cells, _, other = line.partition("| other:")
        tokens = cells.split()
        out[tokens[0]] = ({k: int(v) for k, v in (t.split("=") for t in tokens[1:])}, other.strip())
    return out


for argument in sys.argv[1:]:
    label, _, pattern = argument.partition("=")
    flips, clear = collections.Counter(), collections.Counter()
    notes = shading = sheets = 0
    for film in FILMS:
        first = load(pattern.format(film) + "/grades.txt")
        second = load(pattern.format(film) + "/grades-2.txt")
        for sheet, (grades, note) in first.items():
            sheets += 1
            for category, value in grades.items():
                other = second[sheet][0][category]
                flips[category] += (value >= 2) != (other >= 2)
                clear[category] += (value >= 2) + (other >= 2)
            for text in (note, second[sheet][1]):
                if text.lower() != "none":
                    notes += 1
                    shading += any(word in text.lower() for word in SHADING)
    print(f"{label}: {sheets} sheets, {sum(flips.values())} flips, {notes} notes, {shading} on shading")
    for category in sorted(set(flips) | set(clear)):
        if flips[category] or clear[category]:
            print(f"  {category}: flips {flips[category]}, grades of 2+ over both passes {clear[category]}")
