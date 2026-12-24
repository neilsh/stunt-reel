"""Extended descent: per-frame roots + resolved table targets + far calls + VM handlers."""
import sys

sys.path.insert(0, "python/scripts")
sys.path.insert(0, "work/2026-11/826_ctry-film-step-clock")
import re_tool
from descent import data, descend, clock_hits, show

MAIN = [0x3A72, 0x4FCD, 0x13EA, 0x1151, 0x11F8, 0x0EE9]
EXTRA = [0x62E7, 0x33C3, 0x31C0]
TABLES = {
    "2240": [0x738C, 0x7511, 0x79C3, 0x7AE1, 0x7B70, 0x7B8F, 0x7BED, 0x741D],
    "552": [0x588F],
    "554": [0x1E89, 0x20A7, 0x1EC0, 0x1EF2, 0x1EF6, 0x220B, 0x2360, 0x23BF, 0x200B, 0x2059, 0x1FD0, 0x1EA8, 0x2121],
    "584": [0x2481, 0x2547, 0x24D0, 0x24B8, 0x24C2, 0x257A, 0x25F5, 0x2631, 0x250D, 0x252A, 0x2579, 0x24A0],
    "9FC": [0x28DB, 0x2979, 0x2A96, 0x2C2D, 0x2B2A, 0x2CF6, 0x2DFE, 0x2CFE, 0x2EC8, 0x2CFA],
    "BFE": [0x4F0D, 0x4F2D, 0x4F1D, 0x4F51, 0x4FA8, 0x5027, 0x502D, 0x504F, 0x50C0, 0x50C8, 0x511A],
    "ems": [0x02B4, 0x0305, 0x00DB, 0x00E0],
    "D7A": [0x31B9, 0x49F9, 0x62E3],
}

mode = sys.argv[1]
layout = re_tool.Layout()
vm = []
for k in range(re_tool.SLOTS):
    try:
        vm.append((layout.vm_base, re_tool.slot_target(data, layout, k * 9)[1] - layout.vm_base))
    except ValueError:
        pass

if mode == "main":
    roots = [(0, r) for r in MAIN]
elif mode == "extra":
    roots = [(0, r) for r in EXTRA]
elif mode == "all":
    roots = [(0, r) for r in MAIN] + [(0, r) for t in TABLES.values() for r in t]
elif mode == "allvm":
    roots = [(0, r) for r in MAIN] + [(0, r) for t in TABLES.values() for r in t] + vm
elif mode == "vmonly":
    roots = vm
elif mode == "iter2":
    sub = [(layout.vm_base, t - layout.vm_base) for _, t in re_tool.subtype_entries(data, layout, 0x1954)]
    print("subtypes 0x1954:", " ".join(f"{t - layout.vm_base:04X}" for _, t in re_tool.subtype_entries(data, layout, 0x1954)))
    vmptr = [(layout.vm_base, o) for o in (0x3994, 0x4794, 0x1AB1, 0x3943, 0x42CE, 0x1AFA)]
    roots = [(0, r) for r in MAIN] + [(0, r) for t in TABLES.values() for r in t] + vm + sub + vmptr
    roots += [(0, r) for r in (0x7571, 0x7561, 0x7DE6, 0x7330, 0x78B6, 0x7B0D, 0x7973, 0x7C2E, 0x7DB2)]
follow = mode != "main" and mode != "extra" or (len(sys.argv) > 2)
seen, sites = descend(roots, follow_far=True)
segs = {}
for img, (b, _) in seen.items():
    segs[b >> 4] = segs.get(b >> 4, 0) + 1
print("instructions", len(seen), "by segment", {f"{k:04X}": v for k, v in segs.items()}, "vm handlers", len(vm))
seen_far = set()
for kind, b, ip, ins in sites:
    if kind == "far":
        t = (ins.far_branch_selector, ins.far_branch16)
        if t in seen_far:
            continue
        seen_far.add(t)
        print("far", show(b, ins), f"-> image {t[0] * 16 + t[1]:05X}")
    elif kind != "far":
        print(kind, show(b, ins) if ins else f"{b + ip:05X}")
for t, s in clock_hits(seen):
    print("HIT", t, s)
from iced_x86 import OpKind, Register, Mnemonic

for img, (b, ins) in sorted(seen.items()):
    if b == 0:
        continue
    segdst = ins.op_count and ins.op0_kind == OpKind.REGISTER and ins.op0_register in (Register.DS, Register.SS)
    ldsx = ins.mnemonic in (Mnemonic.LDS, Mnemonic.LSS)
    imm = any(ins.op_kind(i) == OpKind.IMMEDIATE16 and ins.immediate16 == 0x0D51 for i in range(ins.op_count))
    if segdst or ldsx or imm:
        print("SEG", show(b, ins))
