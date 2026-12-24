"""Graded faces of a vfit.py output: is a face with a vertex beyond 1.5 levels smaller or worse-fitted?"""
import re, sys, statistics as st
rows=[]; film=None
for line in open(sys.argv[1]):
    m=re.match(r'== (\w+) (\d+)',line)
    if m: film=m.group(1)+' '+m.group(2); continue
    m=re.match(r'\s+(\d+) n=(\d+) px=\s*(\d+) \|(.*)\|(.*)\|(.*)\|\s*([\d.]+)\s+([\d.]+)\s*\|\s*(\d+) (\S+)',line)
    if not m or not m.group(10).startswith('graded'): continue
    d=[float(x) for x in m.group(6).strip(' []').split()]
    rows.append((film,int(m.group(1)),int(m.group(3)),float(m.group(7)),float(m.group(8)),d))
bad=[r for r in rows if max(abs(x) for x in r[5])>1.5]; good=[r for r in rows if r not in bad]
print("graded faces with a vertex beyond 1.5:",len(bad),"others:",len(good))
print("median px  beyond/others", st.median(r[2] for r in bad), st.median(r[2] for r in good))
print("median capture-fit rms beyond/others", st.median(r[4] for r in bad), st.median(r[4] for r in good))
print("median (capture rms - ours rms) beyond/others", round(st.median(r[4]-r[3] for r in bad),2), round(st.median(r[4]-r[3] for r in good),2))
for r in bad: print(' ',r[0],'ordinal',r[1],'px',r[2],'rms ours/cap',r[3],r[4],'beyond',[x for x in r[5] if abs(x)>1.5])
print("vertices beyond 1.5:",sum(sum(abs(x)>1.5 for x in r[5]) for r in rows),"of",sum(len(r[5]) for r in rows))
print("vertices beyond 1.0:",sum(sum(abs(x)>1.0 for x in r[5]) for r in rows))
