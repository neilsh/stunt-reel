"""Adds #3759's scratch timers to a checkout. Never merged.

usage: python3 probe.py CHECKOUT before|after|assert
"before" and "after" time impact_draws, impact_solids and impact_colour and skip rendering when
SCENE_ONLY is set; "assert" also runs the old linear paths beside the indexed ones and stops on
a difference. It was run on b7c999b and the branch over it.
"""
import pathlib, sys
root=pathlib.Path(sys.argv[1]); mode=sys.argv[2]  # "before" | "after" | "assert"
def sub(path, old, new, count=1):
    p=root/path; s=p.read_text()
    assert s.count(old)==count, (path, old, s.count(old))
    p.write_text(s.replace(old,new))
f='crates/stunt-core/src/scene/frame.rs'
sub(f,"        let mut impacts = self.impact_draws(\n","        let t_imp = std::time::Instant::now();\n        let mut impacts = self.impact_draws(\n")
sub(f,"        let mut palette = record.palette;\n","""        if !impacts.is_empty() {
            eprintln!("ROW,{tick},impact_draws,{}", t_imp.elapsed().as_nanos());
        }
        let mut palette = record.palette;
""")
w='crates/stunt-core/src/scene/frame.rs'
s=(root/f).read_text()
i=s.index("    fn impact_draws("); j=s.index("    fn ground_colour(", i)
body=s[i:j]
a=body.index("                    solids: blast_solids(")
b=body.index("                    ),\n", body.index("facing,", a))+len("                    ),\n")
solids=body[a+len("                    solids: "):b].rstrip().rstrip(",")
body=body[:a]+"""                    solids: {
                        let t = std::time::Instant::now();
                        let v = """+solids+""";
                        eprintln!("ROW,{tick},impact_solids,{}", t.elapsed().as_nanos());
                        v
                    },
"""+body[b:]
old="colour: self.ground_colour([x, y, z], ranks),"
assert old in body
body=body.replace(old,"""colour: {
                        let t = std::time::Instant::now();
                        let v = self.ground_colour([x, y, z], ranks);
                        eprintln!("ROW,{tick},impact_colour,{}", t.elapsed().as_nanos());
                        v
                    },""")
(root/f).write_text(s[:i]+body+s[j:])
h='crates/stunt-cli/src/headless.rs'
sub(h,"        renderer\n            .submit(&frame, None)","        if std::env::var_os(\"SCENE_ONLY\").is_some() {\n            continue;\n        }\n        renderer\n            .submit(&frame, None)")
if mode=="assert":
    t='crates/stunt-core/src/world/terrain.rs'
    sub(t,"        found.map(|&(_, colour)| colour)\n","""        let scanned = self.cover.iter().rev().find(lies);
        assert_eq!(found, scanned, "cover at {x} {y} {z}");
        found.map(|&(_, colour)| colour)
""")
    b_='crates/stunt-core/src/scene/blast/mod.rs'
    # Run the old every-record path beside the bounds one.
    s=(root/b_).read_text()
    k=s.index("        // Gathered before any is read"); l=s.index("        for record in within {", k)
    s=s[:l]+"""        {
            let old: Vec<*const _> = (records.records.iter())
                .filter(|r| !r.stand_in)
                .filter(|r| {
                    let bound = extent(r.shape).map(|e| 2.0f32.mul_add(e.radius, 1.0));
                    !bound.is_some_and(|b| length(sub(r.position, site.centre)) > reach + b)
                })
                .map(std::ptr::from_ref)
                .collect();
            let new: Vec<*const _> = within.iter().map(|&r| std::ptr::from_ref(r)).collect();
            assert_eq!(old, new, "records differ at {:?}", site.centre);
            eprintln!("ASSERTED,solids,{}", new.len());
        }
"""+s[l:]
    (root/b_).write_text(s)
