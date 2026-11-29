"""Recursive descent over direct near calls/jumps; lists far/indirect sites and clock reads."""
import sys

sys.path.insert(0, "python/scripts")
import re_tool
from iced_x86 import Decoder, FlowControl, OpKind, Register, Formatter, FormatterSyntax, Code

data = re_tool._load(None)
fmt = Formatter(FormatterSyntax.NASM)

STOP_FLOWS = (FlowControl.UNCONDITIONAL_BRANCH, FlowControl.RETURN, FlowControl.INDIRECT_BRANCH)


def descend(roots, follow_far=False):
    """roots: list of (base_image, seg_offset). Returns seen{image: (base, insn)}, sites."""
    seen = {}
    sites = []
    work = list(roots)
    while work:
        b, ip = work.pop()
        while True:
            img = b + ip
            if img in seen or img >= len(data):
                break
            ins = Decoder(16, data[img : img + 16], ip=ip).decode()
            if ins.is_invalid:
                sites.append(("invalid", b, ip, None))
                break
            seen[img] = (b, ins)
            fc = ins.flow_control
            if fc in (FlowControl.CALL, FlowControl.UNCONDITIONAL_BRANCH, FlowControl.CONDITIONAL_BRANCH) and ins.op0_kind == OpKind.NEAR_BRANCH16:
                work.append((b, ins.near_branch16))
            if fc in (FlowControl.CALL, FlowControl.UNCONDITIONAL_BRANCH) and ins.op0_kind == OpKind.FAR_BRANCH16:
                sites.append(("far", b, ip, ins))
                if follow_far:
                    work.append((ins.far_branch_selector * 16, ins.far_branch16))
            elif fc in (FlowControl.INDIRECT_CALL, FlowControl.INDIRECT_BRANCH):
                sites.append(("mem" if ins.op0_kind == OpKind.MEMORY else "reg", b, ip, ins))
            if fc in STOP_FLOWS or (fc == FlowControl.INTERRUPT and ins.code in (Code.IRETW, Code.IRETD)):
                break
            ip = (ip + ins.len) & 0xFFFF
    return seen, sites


def show(b, ins):
    return f"{b + ins.ip:05X} ({b >> 4:04X}:{ins.ip:04X}) {fmt.format(ins)}"


WATCH = (0x4896, 0x489A, 0x22DC, 0x22E0, 0x4888)


def clock_hits(seen):
    out = []
    for img, (b, ins) in sorted(seen.items()):
        tags = []
        for i in range(ins.op_count):
            if ins.op_kind(i) == OpKind.MEMORY:
                disp = ins.memory_displacement & 0xFFFF
                hasbase = ins.memory_base != Register.NONE or ins.memory_index != Register.NONE
                if not hasbase and disp in WATCH:
                    tags.append(f"direct{disp:04X}")
                if hasbase and disp == 0x0E:
                    tags.append("+0E")
                if hasbase and disp in (0x810E, 0x811E):
                    tags.append(f"bank{disp:04X}")
            if ins.op_kind(i) == OpKind.IMMEDIATE16 and ins.immediate16 in WATCH:
                tags.append(f"imm{ins.immediate16:04X}")
        if tags:
            out.append((",".join(tags), show(b, ins)))
    return out


def parse_roots(text):
    roots = []
    for item in text.split(","):
        if ":" in item:
            seg, off = item.split(":")
            roots.append((int(seg, 16) * 16, int(off, 16)))
        else:
            roots.append((0, int(item, 0)))
    return roots


if __name__ == "__main__":
    roots = parse_roots(sys.argv[1])
    follow = len(sys.argv) > 2 and sys.argv[2] == "far"
    seen, sites = descend(roots, follow)
    print("instructions", len(seen))
    for kind, b, ip, ins in sites:
        print(kind, show(b, ins) if ins else f"{b + ip:05X}")
    for t, s in clock_hits(seen):
        print("HIT", t, s)
