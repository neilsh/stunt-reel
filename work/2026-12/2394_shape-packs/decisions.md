# Shape packs + sand3d pack: grilling decisions (2026-12-11)

Context: today an id row in data/open/prop_assets.toml beats a prop's generator mesh; a class row does not
(prop_assets.rs `a_class_row_skips_a_generator_mesh_and_an_id_row_does_not`); `split` rows mix generator masses with Kenney models.

- Q1 Precedence: ordered list of packs, first pack covering an id wins, generators as the floor. (Neil, 2026-12-11)
- Q1b Floor: when nothing covers an id, draw a wireframe of its box (not a solid box), so gaps show. Collision/contact still use the box. (Neil, 2026-12-11)
- Q1c Packs can be narrow: Neil floated sand3d-articulated-planes as its own pack (planes with spinning props and folding gear). Needs the GLB loader to read s3d_joint nodes into MeshParts (0x14 props, 0x18/0x1A gear).
- Q1d Why separate: most sand3d planes (objaverse) have NO joints (1 of 12,245 sampled objects has any); articraft has props/rotors but no gear. The articulated pack = static planes edited to add joints (group the blade/leg parts, add s3d.joint), checked by posing.
- Q1e Articulation trial: sample turboprop (objaverse 10a39965) got prop + main-gear joints in 4 lines; mirrored wing copy kept its joints (4 joints); pose_check.py confirms each joint moves only its parts. Effort is the pivot coordinates; harder when blades are s3d.join-ed into the hull. Of 436 sampled "aircraft", 134 mention prop/rotor/blade (many sci-fi); 73 build them in a named group.
- Q1f Neil (2026-12-11): open models need not mimic SOD opcodes (gear bank words, spheres, lines, Gouraud); standard elements are fine (glTF node hierarchy, smooth normals, mesh spheres, thin geometry for lines).
- Q2 Generators: an orderable "generated" pack (e.g. generated, sand3d, kenney); wireframe box floor under all. (Neil, 2026-12-11)
- Q3 (pending card) drive tag in glTF node extras. Deep check (scripts/joint_world.py):
  - pivot = joint node world origin, axis = node rotation x extras axis: recovered for 13 joints in 6 GLBs, all axis-aligned.
  - GOTCHA: `part.face(dir)` frames put the pivot at the parent's origin projected on the face, not the hub: my cessna prop and helicopter rotors would ORBIT (0.48 m, 1.27 m, 6.09 m off axis). Articraft programs (s3d.local) are exact. Bake must run the spin check (part bbox centre on axis, < 2% of size).
  - Turns apply after the box stretch: bake at the exact box (stretch 1.0) or the disc leaves the box; axes must stay +-x/y/z (stretch) unless stretch is 1.
  - Turning parts need zero corner normals (crease_normals rule): moving parts light flat in modern look.
  - Gear: 0x18 = film var 12 gear angle, 0x1A its negation (generator uses 0x1A for nose/mirrored legs). With a per-leg axis, rule "positive angle retracts" lets the loader pick; follow generator sign convention, verify on a film.
  - Not representable by JointTurn: nested joints (windmill sails on turning cap), prismatic (sliding doors), joints with no game driver: bake static at rest; tagged nested joint = bake error.
  - Loader: stunt-scene gltf crate needs the "extras" feature (stunt-gltf already has it); DFS walk keeps a subtree's triangles contiguous (MeshPart range).
- Q4 Opcode census ([opcode-census.txt](opcode-census.txt); executed walk of 2,462 stock shapes at rest, so untaken branch arms are missed). Everything maps to standard glTF except:
  screen-sized primitives (SPHERE 245 shapes = screen disc, DOT 192, BLOCK 18, ZLINETO 1-px lines 1,219) -> world-size meshes or glTF LINES (loader reads triangles only today);
  conditional variants (BVGT on word 0x12 = spin-speed solid blade vs blur flecks, 32; on 0x18 = gear angle past ~0x3E80, 112) -> need a show_when tag beside the drive tag;
  ANIMATE sprite flipbooks (9) -> keep the sprite path; TAP anchors (14 hills) -> generators; painter order/coplanar decals (IFVIS/REJ/SORT) -> z-buffer + decal layer tag.
- Q5 (Neil, 2026-12-11): spheres -> real 3D sphere geometry with vertex normals (not screen discs); explosions -> our 3D explosion particles (#1741) + impact dust (#2255), renderer effects not pack content; rotor/propeller blur -> renderer effect (#2254, ready-for-agent, blur disc in modern look). So packs ship solid blades + spin joint; the 0x12 "spinning" variant needs no pack tag. Remaining show_when need: gear hidden when retracted (BVGT 0x18 past ~0x3E80), or just let the fold tuck it in.
- Sizing (2026-12-11): data/open/props rows ~2,300; discrete-object groups ~1,500 (vehicles 232, planes 52, buildings ~320, structures 233, trees/nature 175, mixed actors/scenery ~430); left to generated: flats 169, plates 113, letters 179, markers 97, ground 156, hills 88.
- Q6 Full set = every discrete object (~1,500 rows); later maybe terrain as Nature objects on flat terrain (sand3d terrain guide https://sand3d.sandflow.ai/guides/terrain.html) and sand3d roads. (Neil, 2026-12-11)
- Cost (Neil asked 2026-12-11): today's generator names give template keys for free: excluding flat/plate/letter/hill/marker, 126 families with 3+ rows cover 1,362 rows; 137 families with 1-2 rows cover 183. Plan: Claude writes ~5 pattern templates; dsh writes the rest from a brief (render, reference program, box contract); deterministic gates (exact box, zmin 0, tri budget, spin/pose, palette) cost no tokens; Opus grades only gate-passing family sheets (~20 ids/call; Sonnet failed calibration); bake cached by program hash; order by screen time (#2252) and stop at diminishing returns.
- Q7 Programs: family templates (box-driven, per-id params) plus one-offs; dataset programs as style references. (Neil, 2026-12-11)
- Q8 Acceptance: scripted gates + Opus-graded family sheet + film frames where on screen, AND Neil reviews every family sheet and one-off before merge. (Neil, 2026-12-11)
- Q9 Compression (2026-12-11): gltf crate 1.4 reads f32 accessors only (no KHR_mesh_quantization / EXT_meshopt / Draco decode); Draco has no pure-Rust decoder (C++ in wasm). Measured gzip: box-fitted 16-30 KB -> 3-5 KB; dataset 250-470 KB -> 65-245 KB; gltfpack meshopt (-cc) -> 17-32 KB gz on big ones, no gain on small ones (cessna 3.9 KB). gltfpack drops extras/nodes unless -ke -kn (joints!). Recommend: triangle budget + zip deflate; meshopt later only if pack exceeds a size target.
- Q9 agreed by Neil (2026-12-11): no Draco; triangle budget + pack size target; meshopt only if over target.
- Q10 Composable (Neil asked 2026-12-11): yes; shared parts library (wheel, propeller, gear leg, rotor, roof, window, door) sized from the box given, templates assemble parts; bake cache keys on program + imported modules. The pattern-template step builds the library first.
- References (Neil, 2026-12-11): sand3d guidelines https://github.com/Sandflow-ai/sand3d/blob/main/docs/guidelines.md ; API https://github.com/Sandflow-ai/sand3d/blob/main/docs/api.md ; guides https://github.com/Sandflow-ai/sand3d/tree/main/docs/guides . Template briefs (Claude and dsh) must cite them.
- Q11 Default order: sand3d, generated, kenney as soon as each family lands (mixed styles accepted meanwhile). (Neil, 2026-12-11)
- Q12 Pack choice: --packs flag on stuntreel AND a reorderable list in the web player settings (saved in browser), same default, shared via the Rust player API. (Neil, 2026-12-11)
- Q13 Licences: templates we write = repo licence; any program adapted from a dataset row keeps CC-BY-4.0 with attribution in PACK.toml, NOTICE.md and the player credits; a check fails adapted rows without credit. (Neil, 2026-12-11)
- Q14 AGREED (Neil 2026-12-11; he floated min(10x orig, 200)): originals median 31 tris, p90 385, p99 2,676, max 8,495 (export-gltf of 2,436 shapes, /tmp counts). Proposed budget = clamp(10 x original, 200, 2000), never below the original (78 shapes exceed 2,000), halved for shapes placed hundreds of times (island census); sharing cuts memory (unique models <= 1.6M tris budget) but not draw cost.
- Q15 First pattern templates: car, house, tower, tree + (planes dropped) a boat. Planes stay on generated planes for now; articulated-planes pack deferred; #2349 back to p2, off #2394. (Neil, 2026-12-11)
- Q16 Order: pattern templates (car, house, tower, tree, boat), then the families with the most wrong-kind rows in the #2272 audit, then screen time. (Neil, 2026-12-11)
- Q17 Storage: programs + baked GLBs committed under assets/packs/sand3d/ with PACK.toml and credits; a check flags GLBs stale against their program hash; CI never needs bpy. Plan next: Opus planner + Fable review in a fresh thread from #2394 (Neil agreed 2026-12-11).

## Plan review (Neil, 2026-12-11)

- Q-A `picks` shrinks to 37 ids: the 23 posed people, 9 towers (`tower:control` x7, `tower:water`, `tower:castle`), 2 tanks and 3 `hangar:truss`; the other 218 picked ids (37 whole building, lot and wall rows and all 181 split rows) go back to their generators, their rows in `kenney` behind `generated` (visible with `--packs sand3d,picks,kenney,generated`).
  Reason, from the picks comparison sheets: the people beat the generator's blocky figures and the tower composites read as the right kind where the generator is a grey T, but the building picks are the wrong kind and colour (white glass offices on brown brick blocks, blue glass skyscrapers on grey towers, white houses with green roofs) while the generator keeps the game's outline and some of its colours; sand3d's house and tower templates are first in P4.
  Default order `sand3d, picks, generated, kenney`. (Neil, 2026-12-11)
- Q-B Web budgets: 3 MB base zip plus 4 MB deflated sand3d zip at full coverage; load bench caps 3 s fit and 256 MB encoded.
  Agreed as recommended (Neil, 2026-12-11)
- Q-C Heavy-placement threshold: 500 near placements.
  Agreed as recommended (Neil, 2026-12-11)
- Q-D Wireframe floor draws in every look.
  Agreed as recommended (Neil, 2026-12-11)
- Q-E `tris` and `near` columns committed in `data/open/shapes.csv`, one `NOTICE.md` line.
  Agreed as recommended (Neil, 2026-12-11)
- Q-F The 18 out-of-scope coverage rows move to a new issue without `pack:sand3d`.
  Agreed as recommended (Neil, 2026-12-11)
