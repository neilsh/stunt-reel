"""Compare the unpatched image's scene tree with the Patch #3 image's, word for word (#1602).

Usage, from the repository root: mise exec -- uv run python -I <this file> <unpatched PLAYONE.EXE> <Patch #3 PLAYONE.EXE>
"""
import sys
sys.path.insert(0, "python")
from stunt_reel import scene_tree as st, xref

u = xref.load(open(sys.argv[1], "rb").read()).data
p = xref.load(open(sys.argv[2], "rb").read()).data
seg = st.tree_segment(u)
n = 29558 * 2  # the tree's words (scenery.md: SCENERY.scn's 29,559 less its leading 0)
at = p.find(seg[:64])
diff = sum(1 for k in range(0, n, 2) if seg[k : k + 2] != p[at + k : at + k + 2])
print(f"Patch #3 tree at image 0x{at:X}; {diff} of {n // 2} words differ")
