import sys

sys.path.insert(0, "python")
from stunt_reel.unlzexe import unpack

# The script VM's dispatch (es lodsw; mov bx,ax; jmp [bx+imm16]) and opcode 0x22's 23-word copy.
PATTERNS = ["26ad8bd8ffa7", "b91700f3a5"]
for p in sys.argv[1:]:
    img, _ = unpack(open(p, "rb").read())
    for pat in PATTERNS:
        i = img.find(bytes.fromhex(pat))
        print(p.split("/")[-1], pat, hex(i) if i >= 0 else None)
