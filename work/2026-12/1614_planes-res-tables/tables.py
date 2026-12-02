import struct,sys
d=open(sys.argv[1],'rb').read(); n=d[3]
ofs=[struct.unpack_from('<I',d,4+4*i)[0] for i in range(n)]
ends=ofs[1:]+[len(d)]; regs=[d[a:b] for a,b in zip(ofs,ends)]
names=regs[0].split(b'\0')
for k in range(55):
    t=regs[0x38+k]; m=regs[1+k]
    w=struct.unpack_from('<17H',t,0)
    print(hex(0x7F02+k), names[k+1].decode('latin1')[:20].ljust(20), len(t), ' '.join('%04x'%x for x in w))
for i in sys.argv[2:]:
    t=regs[int(i,16)-0x7F01]
    print(i, len(t))
    for o in range(0,len(t),16): print('  %03x '%o + ' '.join('%04x'%x for x in struct.unpack_from('<%dH'%(min(16,len(t)-o)//2),t,o)))
