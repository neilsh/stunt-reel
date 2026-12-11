"""Writes the bench zip: data/open and assets/packs, plus packs/none.toml (empty) and
packs/sandtree.toml (sand3d.toml's rows for the parts pack's ids). Run from the repo root."""
import re, sys, zipfile
from pathlib import Path
out = Path(sys.argv[1])
parts = set(re.findall(r"^id = (0x[0-9A-F]+)", Path("data/open/packs/parts.toml").read_text(), re.M))
sand = Path("data/open/packs/sand3d.toml").read_text()
rows = [b for b in sand.split("\n\n") if b.startswith("[[asset]]") and re.search(r"id = (0x[0-9A-F]+)", b).group(1) in parts]
tree = "[pack]\nkeep_orientation = true\n\n" + "\n\n".join(rows) + "\n"
with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
    for root in ("data/open", "assets/packs"):
        for p in sorted(Path(root).rglob("*")):
            if p.is_file():
                z.write(p, p.as_posix())
    z.writestr("data/open/packs/none.toml", "")
    z.writestr("data/open/packs/sandtree.toml", tree)
print(len(rows), "tree rows in sandtree")
