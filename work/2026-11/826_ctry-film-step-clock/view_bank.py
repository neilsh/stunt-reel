"""Does the view setup (0x1151, 0x11F8, 0x11FC) or the slot pass 0x13EA reach a bank read?

A descent over direct near calls and jumps that follows far calls but not the VM's dispatch
(`descent.py`); the bank reads are the seven `[reg - 0x7EF2]` instructions of `bank-xref.txt`,
given as VM-segment offsets.
"""
import sys

sys.path.insert(0, "python/scripts")
sys.path.insert(0, "work/2026-11/826_ctry-film-step-clock")
from descent import descend

BANK = [0x19CF, 0x19E9, 0x25CB, 0x26B7, 0x26CB, 0x2701, 0x27D3]
for root in (0x1151, 0x11F8, 0x11FC, 0x13EA):
    seen, sites = descend([(0, root)], follow_far=True)
    hit = [f"{b:04X}" for b in BANK if 0x8240 + b in seen]
    far = sorted({f"{i.far_branch_selector:04X}:{i.far_branch16:04X}" for k, _, _, i in sites if k == "far"})
    vmjmp = sum(1 for k, b, _, _ in sites if k == "reg" and b == 0x8240)
    print(f"root {root:04X}: {len(seen)} insns, bank reads reached: {hit or 'none'}; far: {far}; VM jmp/call reg: {vmjmp}")
