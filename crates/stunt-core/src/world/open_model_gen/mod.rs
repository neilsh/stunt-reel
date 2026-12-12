//! Clean-room procedural open-model meshes by generator name (issue #1863), authored in a unit box; no game geometry.

mod animal;
mod billboards;
mod buildings;
mod dock;
mod flags;
mod flat_plan;
mod hills;
mod infrastructure;
mod landmark;
mod letters;
mod lowpoly_tree;
mod marker;
mod nature;
mod plants;
mod props;
mod scenery;
mod scenery_ground;
mod scenery_misc;
mod scenery_ship;
mod signs;
mod stadium;
mod stonehenge;
mod towers;
mod tunnels;

use super::open_model::{MeshPart, OpenModelMesh, crease_normals};
use super::open_model_plane::PROPELLER_OPERAND;
use super::open_model_plane::{BODY, DARK, GLASS, Paint, TAIL, shade};
pub use animal::{ANIMAL_COLOURS, ANIMAL_KINDS};
pub use letters::LETTER_NAMES;
pub(super) use nature::hexahedron;

/// Generator names [`generator_mesh`] knows, besides the `vehicle:<kind>:<colour>`, `animal:<kind>:<colour>` and `person:<pose>:<colour>` families and [`LETTER_NAMES`] (`VEHICLE_KINDS`, `VEHICLE_COLOURS`, `PERSON_POSES`, `PERSON_COLOURS`).
pub const GENERATORS: &[&str] = &[
    "balloon",
    "paraglider",
    "boat",
    "bird",
    "camera_rig",
    "egg",
    "fried_egg",
    "plate",
    "plate:outline",
    "sphere",
    "post",
    "wireframe",
    "helicopter",
    "helicopter:tandem",
    "building:flat:grey",
    "building:flat:tan",
    "building:flat:brick",
    "building:gable:grey",
    "building:gable:tan",
    "building:gable:brick",
    "hangar:truss:olive",
    "hangar:truss:grey",
    "hangar:truss:blue",
    "hangar:open:grey",
    "tower:control",
    "tower:chimney",
    "church",
    "lot:church",
    "lot:fire_hall",
    "lot:house",
    "lot:house:2",
    "landmark:alcatraz",
    "building:tower:grey",
    "building:tower:tan",
    "town_block:0",
    "town_block:1",
    "town_block:2",
    "town_block:3",
    "town_block:4",
    "town_block:5",
    "town_block:6",
    "town_block:7",
    "flat:footprint:l",
    "flat:footprint:l:wide",
    "flat:footprint:step",
    "flat:footprint:slant",
    "flat:footprint:notch",
    "flat:footprint:step:pool",
    "flat:footprint:step:down",
    "town_block:sparse:0",
    "town_block:sparse:1",
    "town_block:sparse:2",
    "town_block:sparse:3",
    "town_block:sparse:4",
    "town_block:sparse:5",
    "town_block:sparse:6",
    "lot:small:gable",
    "lot:small:pair",
    "lot:small:corner:tl",
    "lot:small:corner:br",
    "lot:small:trapezoid",
    "building:compound:three",
    "building:diamond",
    "building:tower:pyramid",
    "building:tower:wings:diamond",
    "building:tower:wings:oval",
    "building:compound:mast:dark",
    "building:compound:mast:pale",
    "building:compound:low",
    "building:slab:a",
    "building:slab:b",
    "building:slab:c",
    "building:slab:d",
    "building:slab:e",
    "building:slab:f",
    "building:gable:board",
    "pylon",
    "pylon:lattice",
    "crane:tower",
    "mast:radio",
    "tower:eiffel",
    "swing:set",
    "seesaw",
    "transformer",
    "wires",
    "tower:castle",
    "tower:water",
    "lighthouse",
    "tower:bridge",
    "tower:bridge:road",
    "billboard",
    "landmark:pyramid",
    "landmark:pyramid:stepped",
    "landmark:arch",
    "landmark:arch:curve",
    "landmark:skyscraper",
    "landmark:skyscraper:spire",
    "landmark:skyscraper:twin",
    "landmark:tower:clock",
    "landmark:tower:round",
    "landmark:tower:mound",
    "landmark:tower:dome",
    "landmark:observatory",
    "landmark:hall:dome",
    "landmark:hall:columns",
    "landmark:hall:tower",
    "landmark:hall:pool",
    "landmark:temple",
    "landmark:pagoda",
    "landmark:stadium",
    "landmark:ring:5",
    "landmark:drum",
    "landmark:fountain",
    "landmark:butte",
    "landmark:stones",
    "landmark:head",
    "landmark:statue",
    "landmark:figure:dog",
    "landmark:figure:sphinx",
    "landmark:cafe",
    "landmark:platform:oil",
    "landmark:shells",
    "landmark:ruin:0",
    "landmark:ruin:1",
    "landmark:ruin:2",
    "landmark:ruin:3",
    "landmark:ruin:4",
    "landmark:ruin:5",
    "landmark:ruin:6",
    "stadium:hall",
    "stadium:hall:plain",
    "stadium:bowl:blue:brown",
    "stadium:bowl:blue:green",
    "stadium:bowl:blue:green:rim",
    "stadium:bowl:brown:pitch",
    "stadium:seats",
    "stadium:stand",
    "stadium:terrace",
    "stadium:terrace:end",
    "stadium:field",
    "stonehenge:trilithon",
    "stonehenge:row",
    "scenery:tower:suspension",
    "scenery:canopy:octagon",
    "scenery:canopy:square",
    "scenery:plaza:figures",
    "scenery:plant:flat:0",
    "scenery:plant:flat:1",
    "scenery:plant:basin",
    "scenery:statue:plinth",
    "scenery:statue:gold",
    "scenery:blocks:scattered",
    "scenery:fountain:tiers",
    "scenery:complex:0",
    "scenery:complex:1",
    "scenery:complex:2",
    "scenery:complex:3",
    "scenery:yard:lines",
    "scenery:pad:cables",
    "scenery:rail:yard",
    "scenery:rail:outline",
    "scenery:lawn:triangle",
    "scenery:wall:stepped",
    "scenery:strip:maroon",
    "scenery:plank",
    "prop:boombox",
    "prop:callbox",
    "prop:bin:lid",
    "prop:bench:plank",
    "prop:bench:plank:z",
    "prop:bench:slats",
    "prop:booth",
    "prop:toilet",
    "prop:post:basin",
    "prop:post:basin:z:t",
    "prop:coffin:z:t",
    "prop:grave:z:t",
    "prop:haystack",
    "prop:beams:1:z",
    "prop:beams:2:z",
    "prop:gun:bipod:z",
    "prop:pool",
    "prop:lean-to:z:t",
    "scenery:rail:posts",
    "scenery:deck:stripe",
    "scenery:bridge:ramps",
    "scenery:wires:span",
    "scenery:tank:stack",
    "scenery:legs:four",
    "scenery:board:tan",
    "scenery:mailbox:dark",
    "scenery:mailbox:light",
    "scenery:truss:twin",
    "scenery:ramp:legs",
    "scenery:blocks:scatter",
    "scenery:ramp:diag",
    "scenery:ramp:dogleg",
    "scenery:ramp:slant",
    "scenery:rubble:olive",
    "scenery:blocks:pair",
    "scenery:pennant:orange",
    "scenery:pennant:float",
    "scenery:block:brown",
    "scenery:posts:wires",
    "scenery:rocket:cone",
    "scenery:sign:board:sage",
    "scenery:sign:board:green",
    "scenery:trailer:flat",
    "scenery:trailer:legs",
    "scenery:crate:red",
    "scenery:post:crossbar",
    "scenery:lamp:street",
    "scenery:posts:wire",
    "scenery:posts:pair",
    "scenery:tank:round",
    "scenery:wire:diag",
    "scenery:fence:broken",
    "scenery:rubble:grey:0",
    "scenery:rubble:grey:1",
    "scenery:rubble:grey:2",
    "scenery:rubble:grey:3",
    "scenery:sign:frame",
    "scenery:blocks:scatter:z",
    "scenery:fence:broken:z",
    "scenery:lamp:street:z",
    "scenery:lamp:street:z:t",
    "scenery:mailbox:dark:z",
    "scenery:mailbox:light:z",
    "scenery:pennant:orange:z",
    "scenery:plank:z",
    "scenery:posts:pair:z",
    "scenery:posts:wires:t",
    "scenery:rail:posts:z",
    "scenery:ramp:diag:z",
    "scenery:ramp:dogleg:z",
    "scenery:ramp:legs:z",
    "scenery:ramp:slant:z",
    "scenery:rubble:grey:0:t",
    "scenery:rubble:grey:1:t",
    "scenery:rubble:grey:2:z",
    "scenery:rubble:grey:3:z",
    "scenery:rubble:olive:t",
    "scenery:sign:board:green:z",
    "scenery:sign:board:sage:z",
    "scenery:sign:frame:z",
    "scenery:trailer:flat:z",
    "scenery:trailer:legs:z",
    "scenery:truss:twin:z",
    "ship:bow:0",
    "ship:stern:0",
    "ship:deck:narrow",
    "ship:deck:taper",
    "ship:bow:thin",
    "ship:stern:thin",
    "ship:bow:1",
    "ship:deck:flare",
    "ship:deck:wide",
    "ship:deck:end",
    "ship:island:0",
    "ship:island:wedge",
    "ship:island:tall",
    "ship:island:block",
    "ship:hull:boat",
    "ship:bow:thin:z",
    "ship:deck:end:t",
    "ship:deck:taper:z",
    "ship:island:block:t",
    "ship:island:tall:t",
    "ship:island:wedge:t",
    "ship:stern:thin:z",
    "ship:deck:narrow:z",
    "ship:hull:boat:z",
    "ship:island:0:z",
    "ship:stern:0:z",
    "scenery:wedge:slate",
    "scenery:camo:sand",
    "scenery:camo:khaki",
    "scenery:hedge:tree:0",
    "scenery:hedge:tree:1",
    "scenery:hedge:line",
    "scenery:plate:striped",
    "scenery:spikes:0",
    "scenery:spikes:1",
    "scenery:spikes:2",
    "scenery:park:pond",
    "scenery:lot:lights",
    "scenery:slab:slant",
    "scenery:slab:rhomb",
    "scenery:slab:railed",
    "scenery:hills:crossroads",
    "scenery:hills:crossroads:2",
    "scenery:roads:sparse",
    "scenery:roads:sparse:2",
    "scenery:slab:ell",
    "scenery:patches:scrub",
    "scenery:roundabout",
    "scenery:roundabout:wide",
    "scenery:roads:diamond",
    "scenery:roads:pair",
    "scenery:roads:bend",
    "scenery:roads:bend:thin",
    "scenery:road:kink",
    "scenery:road:diagonal",
    "scenery:lawn:road",
    "scenery:lawn:lake",
    "scenery:block:brick",
    "scenery:block:olive",
    "scenery:strip:water:0",
    "scenery:strip:water:1",
    "scenery:strip:water:2",
    "scenery:strip:water:3",
    "scenery:strip:water:4",
    "scenery:strip:water:5",
    "scenery:line:water:0",
    "scenery:line:water:1",
    "scenery:line:water:2",
    "scenery:lines:grid",
    "scenery:lines:grid:2",
    "scenery:rail:bands",
    "scenery:rocks:0",
    "scenery:rocks:1",
    "scenery:rocks:2",
    "scenery:rocks:3",
    "scenery:rocks:4",
    "flat:road",
    "flat:road:4m",
    "flat:highway",
    "flat:road:diag",
    "flat:road:diag2",
    "flat:road:bend",
    "flat:road:bend2",
    "flat:runways",
    "flat:coast",
    "flat:lake",
    "flat:fields",
    "flat:farm",
    "flat:patch:olive",
    "flat:patch:grass",
    "flat:triangle:grey",
    "flat:triangle:olive",
    "flat:triangle:grass",
    "tree:lowpoly:broadleaf",
    "tree:lowpoly:round",
    "tree:lowpoly:oak",
    "tree:lowpoly:birch",
    "tree:lowpoly:willow",
    "tree:lowpoly:pine",
    "tree:lowpoly:pine:dark",
    "tree:lowpoly:poplar:mid",
    "tree:lowpoly:clump:mid",
    "tree:lowpoly:scatter:8:1:1.00:0.20:1.00",
    "tree:lowpoly:edge:mid:1.00:0.53:0.58",
    "tree:lowpoly:edge:mid:diag:1.00:0.45:0.98",
    "tree:lowpoly:edge:mid:anti:thin:1.00:0.31:1.00",
    "tree:lowpoly:edge:mid:thin:1.00:0.31:0.18",
    "strip:palms",
    "tree:lowpoly:palm:olive",
    "tree:lowpoly:palm:green",
    "plant:agave",
    "plant:agave:flower",
    "plant:sapling",
    "bush:clump",
    "rock:grey",
    "rock:stone",
    "cactus:green",
    "tent:camo",
    "fence:rail",
    "wall:brick",
    "wall:stone",
    "hedge",
    "hedge:ell",
    "arch",
    "arch:tan",
    "tunnel:mountain",
    "tunnel:mountain2",
    "tunnel:portal",
    "tunnel:hill",
    "tunnel:wall:slate:1",
    "tunnel:wall:slate:3:bent",
    "tunnel:block",
    "tunnel:wing",
    "tunnel:portal:arched",
    "billboard:red:red:3",
    "billboard:maroon:red:3",
    "billboard:maroon:maroon:3",
    "billboard:brown:grey:2:lines-gold",
    "billboard:green:brown:2:plane-white",
    "blade:green:blue",
    "blade:dark:orange",
    "blade:red:tan",
    "blade:red:tan:wedge",
    "prop:pavilion",
    "prop:satellite:upright",
    "prop:callbox:post",
    "prop:signpost:round",
    "prop:bar-sign",
    "prop:hung-sign:board",
    "prop:hung-sign:banner",
    "prop:rx",
    "prop:board:toxic",
    "prop:drive-in",
    "barn:open",
    "bridge:deck",
    "bridge:arch",
    "bridge:cable",
    "bridge:cable:fall",
    "bridge:hangers",
    "bridge:hangers:up",
    "bridge:truss",
    "bridge:piers",
    "bridge:pier",
    "bridge:overpass",
    "ramp",
    "ramp:road",
    "hill:peak:sand",
    "hill:peak:grass",
    "hill:peak:olive",
    "hill:corner:sand",
    "hill:corner:olive",
    "hill:notch:sand",
    "hill:crag:stone:0",
    "hill:tunnel:stone:0",
    "hill:tunnel:stone:1",
    "hill:tunnel:stone:2",
    "hill:crag:stone:slope",
    "hill:crag:stone:wedge",
    "hill:crag:stone:water",
    "hill:crag:stone:vee",
    "hill:crag:stone:shards",
    "hill:crag:stone:spikes",
    "hill:crag:stone:spikes:z",
    "hill:crag:stone:jagged",
    "hill:crag:stone:cluster",
    "hill:crag:brown:capped",
    "hill:crag:brown:capped:z",
    "hill:crag:brown:tall",
    "hill:crag:brown:flat",
    "hill:crag:brown:flat:z",
    "hill:crag:brown:blade",
    "hill:crag:brown:steep",
    "hill:crag:brown:low",
    "hill:crag:brown:low:pad",
    "hill:mesa:lighthouse",
    "hill:mesa:lighthouse:z",
    "hill:wedge:olive:road",
    "hill:wedge:olive:road:2",
    "hill:wedge:stone:corner",
    "hill:wedge:stone:strip",
    "hill:wedge:stone:strip:z",
    "hill:wedge:stone:turf",
    "hill:wedge:stone:turf:z",
    "hill:wedge:stone:turf:2",
    "hill:wedge:stone:ridge",
    "hill:wedge:stone:spur",
    "hill:wedge:stone:spur:z",
    "hill:wedge:stone:pair",
    "hill:ridge:brown",
    "hill:ramps:brown",
    "hill:ramp:brown",
    "hill:patch:olive:0",
    "hill:patch:olive:0:z",
    "hill:patch:olive:1",
    "hill:patch:olive:1:z",
    "hill:patch:olive:2",
    "hill:patch:olive:2:z",
    "hill:patch:olive:3",
    "hill:patch:olive:4",
    "hill:canyon:0",
    "hill:canyon:1",
    "hill:canyon:1:z",
    "hill:canyon:2",
    "hill:canyon:2:z",
    "hill:canyon:3",
    "hill:canyon:3:z",
    "hill:canyon:4",
    "hill:canyon:water",
    "hill:canyon:bridge",
    "hill:canyon:bridge:z",
    "hill:canyon:5",
    "prop:slide:water",
    "prop:slide:water:z",
    "crater",
    "crater:edge",
    "crater:pool",
    "crater:dam",
    "flat:fill:grey",
    "flat:fill:sand",
    "flat:fill:lawn",
    "flat:fill:field",
    "flat:fill:water",
    "flat:fill:olive",
    "flat:fill:dark",
    "flat:fill:beige",
    "flat:fill:sage",
    "flat:fill:dirt",
    "flat:fill:moss",
    "flat:apron:stands:48x80:2",
    "flat:apron:tiedown:64x44:5",
    "flat:link:taxiway:132-168:24-60",
    "flat:link:taxiway:180-216:72-108",
    "flat:link:taxiway:120-156:36-72",
    "flat:link:taxiway:84-120:168-204",
    "flat:spur:24x128:35-:none:grey@160-320",
    "flat:spur:24x128:20+:none:grey@118-272",
    "flat:windsock:12x16",
    "flat:cut:field:0:50x50:0:100",
    "flat:cut:dark:0:100x50:50:0",
    "flat:cut:earth:0:50x100:0:50x100",
    "flat:cut:earth:50x100:0:50x100:0",
    "flat:cut:khaki:0:0:0:50x100",
    "flat:cut:khaki:0:0:0:100",
    "flat:disc:moss",
    "flat:tile:field:water@96-156:sand@84-96+156-180:j61",
    "flat:tile:water:field@180-216+24-60:sand@60-84+168-180:j62",
    "flat:tile:field:water@84-156:sand@72-84+156-180:j63",
    "flat:tile:field:water@96-168:sand@72-96+168-180:j64",
    "flat:tile:field:water@72-156:sand@60-72+156-168:j65",
    "flat:tile:field:water@96-168:sand@84-96+168-180:j66",
    "flat:tile:water:field@0-72:sand@72-84+180-192:j67",
    "flat:tile:water:field@180-252:sand@60-72+168-180:j68",
    "flat:tile:water:field@180-252:sand@60-72+168-180:j69",
    "flat:tile:field:water@84-180:j70",
    "flat:tile:field:water@84-174:j71",
    "flat:tile:field:water@78-174:j72",
    "flat:tile:field:water@90-168:j73",
    "flat:tile:water:field@48-144:j5",
    "flat:tile:water:field@24-96:j6",
    "flat:tile:water:field@48-144:j7",
    "flat:tile:field:water@145-234:j9",
    "flat:tile:water:field@24-96:olive@12-24:j10",
    "flat:tile:water:field@24-72:j11",
    "flat:tile:none:water@16-80+144-144",
    "flat:tile:khaki:sand@84-120:beige@72-84:j52",
    "flat:tile:none:dark@18-42+60-72+120-132+168-180:j88",
    "flat:tile:none:dark@0-36+84-114+168-180:j89",
    "flat:tile:water:field@24-48+126-132:j27",
    "flat:tile:field:water@180-198+108-180:j31",
    "flat:tile:none:grey@9-9+80-80+100-100+152-168",
    "flat:tile:none:grey@36-48+124-124+156-168",
    "flat:tile:none:grey@24-48~4:grey@96-120~4:grey@165-171~21:none@167-169~21",
    "flat:tile:none:grey@160-320",
    "flat:tile:none:grey@118-272",
    "flat:tile:none:grey@63-81+148-166+170-188:moss@144-148:moss@188-192:olive@166-170~42",
    "flat:tile:none:moss@190-196+138-140:grey@4-22+122-138/three:olive@22-26+118-122:grey@26-44+102-118/three:moss@44-50+100-102",
    "flat:tile:none:grey@3-21+123-139/three:olive@21-27+117-123:grey@27-45+101-117/three:moss@192-195:moss@45-48",
    "flat:tile:none:grey@57-70+170-188/three:olive@70-74+166-170:grey@74-87+148-166/three:moss@188-192:moss@144-148",
    "flat:tile:none:grey@171-192+53-70+74-91+144-165:olive@70-74+165-171",
    "flat:tile:none:grey@53-70+171-192/three:olive@70-74+165-171:grey@74-91+144-165/three",
    "flat:tile:none:grey@170-192+54-90+144-166:olive@166-170",
    "flat:tile:none:grey@54-90+144-192/three:olive@166-170~24",
    "flat:tile:none:grey@171-192+58-86+144-165:olive@165-171",
    "flat:tile:none:grey@171-193+61-83+143-165:olive@165-171~44",
    "flat:tile:none:grey@143-193+60-84",
    "flat:tile:none:grey@52-70+74-92+155-164+172-181:moss@48-52:moss@92-96:olive@70-74~42:none@164-172",
    "flat:tile:none:moss@4-6+140-146:grey@6-22+122-140/three:olive@22-26+118-122:grey@26-42+100-118/three:moss@42-44+94-100",
    "flat:tile:none:grey@5-21+123-141/three:olive@21-27+117-123:grey@27-43+99-117/three:moss@96-99:moss@141-144",
    "flat:tile:none:grey@52-70+74-92+153-166+170-183:moss@47-52:moss@92-97:olive@70-74+166-170",
    "flat:tile:none:grey@75-163:grey@43-69+173-190/three",
    "flat:tile:none:grey@43-66+176-190/three:grey@76-99+148-162/three",
    "flat:tile:none:grey@45-69+75-121+147-161+175-189:none@69-75+161-175",
    "flat:tile:none:grey@47-69+75-97+152-163+173-184:olive@69-75~24:none@163-173",
    "flat:tile:none:grey@47-97+156-180",
    "flat:tile:none:navy@48-72+112-144",
    "flat:tile:none:dark@96-131+168-183:grey@93-96+183-189:grey@131-168:field@90-93+189-192",
    "flat:tile:none:dark@93-132+165-189:grey@132-165:field@90-93+189-192:j47",
    "flat:tile:lawn:cyan@18-30+80-87+114-120+168-169:grey@186-196:j49",
    "flat:tile:lawn:cyan@114-126+153-159:grey@140-153:j51",
    "flat:tile:none:khaki@12-24+96-156:j95",
    "flat:tile:none:khaki@80-80+108-108+144-204:j96",
    "flat:tile:none:khaki@36-108+132-180:j0",
    "flat:tile:none:khaki@36-192:j1",
    "flat:tile:none:khaki@186-306",
    "flat:tile:grey:olive@69-75+165-171",
    "flat:tile:moss:grey@52-92+148-188",
    "flat:tile:none:grey@52-70+170-188/three:olive@70-74+166-170:grey@74-92+148-166/three:moss@188-244:moss@92-148",
    "flat:tile:none:grey@52-68+172-188/three:olive@68-72+168-172:grey@72-88+152-168/three:moss@188-244:moss@88-152",
    "flat:tile:none:grey@56-72+168-184/three:olive@72-76+164-168:grey@76-92+148-164/three:moss@92-148:moss@184-248",
    "flat:link:centre:132-168:24-60",
    "flat:link:edges:132-168:24-60",
    "flat:link:plain:132-168:24-60",
    "flat:link:lanes:132-168:24-60",
    "flat:link:centre:180-216:72-108",
    "flat:link:edges:180-216:72-108",
    "flat:link:dashed:180-216:72-108",
    "flat:link:centre:36-72:120-156",
    "flat:link:edges:120-156:36-72",
    "flat:link:lanes:120-156:36-72",
    "flat:link:centre:84-120:168-204",
    "flat:link:plain:84-120:168-204",
    "flat:link:lanes:84-120:168-204",
    "flat:link:dashed:80-108:168-192~0",
    "flat:air:apron@0-24,0-13:roof@12-16,3-12:grey@0-48,13-16:grey@0-48,33-36:grey@0-48,40-41:grey@41-43,13-41:apron@6-23,41-48:red@6-15,42-48:red@16-20,45-48:runway@0-48,19-26",
    "flat:air:apron@0-24,0-15:roof@3-8,2-11:roof@13-18,2-11:grey@0-48,15-19:grey@0-48,38-42:grey@0-48,46-48:runway@0-48,22-31",
    "flat:air:apron@0-48,0-15:roof@3-15,0-11:roof@40-45,3-12:grey@0-48,15-19:grey@19-48,38-42:grey@23-25,42-46:grey@0-48,46-48:runway@0-48,22-31",
    "flat:air:apron@0-48,0-15:roof@6-18,0-11:roof@21-33,0-11:roof@36-48,0-11:grey@0-48,15-19:grey@0-48,46-48:runway@0-48,22-31",
    "flat:air:apron@0-48,0-22:grey@0-48,22-48:none@0-48,26-32:none@0-48,38-44:grey@6,32-12,26~2:grey@36,26-42,32~2:grey@14,38-20,44~2:grey@28,44-34,38~2:runway@0-48,32-38:none@5-43,19-21:pale@o7-17,0-10:pale@o31-41,0-10",
    "flat:air:apron@0-48,0-48:brown@0-48,3-6:brown@0-48,42-45:brown@10-14,0-6:brown@34-38,0-6:brown@10-14,42-48:brown@34-38,42-48:pale@0-12,10-22:pale@0-12,26-38:pale@36-48,10-22:pale@36-48,26-38:field@18-30,10-17:field@18-30,31-38:slate@v24,24,6,6",
    "flat:air:apron@0-48,0-48:brown@0-48,3-7:brown@10-14,0-7:brown@34-38,0-7:none@18-30,10-45:none@30-45,28-45:pale@30-42,14-27:none@v48,10,6,3:none@v48,48,6,7",
    "flat:air:apron@0-48,0-48:none@0-31,4-44:pale@34-45,6-22:pale@34-45,26-42",
    "flat:air:apron@0-48,32-48:grey@0-48,0-4:grey@0-48,28-32:grey@13,10-33,22~6:runway@0-48,5-13:runway@0-48,19-26:pale@o7-17,38-48:pale@o31-41,38-48",
    "flat:air:apron@41-48,0-48:apron@39-41,0-8:grey@33-39,0-48:grey@0-6,0-48:grey@3,46-17,28~5:grey@22,20-36,4~6:runway@15-24,0-48",
    "flat:air:apron@41-48,0-48:apron@39-48,40-48:grey@33-39,0-48:grey@0-6,0-48:grey@3,2-17,20~5:grey@23,25-35,46~6:runway@15-24,0-48",
    "flat:air:grey@0-1,0-48:grey@3-5,0-48:grey@7-8,0-48:grey@0-8,0-2:grey@37-38,0-48:grey@39-42,0-48:grey@44-46,0-48:grey@47-48,0-48:grey@39-46,0-2:apron@24,0-24,19~1:apron@21-27,18-21:apron@21,21-18,25~1:apron@27,21-30,25~1:apron@18-19,25-48:apron@29-30,25-48:mark@41,3-44,15:mark@44,3-41,15",
    "flat:air:grey@0-1,0-48:grey@3-5,0-48:grey@7-8,0-48:grey@0-8,46-48:grey@37-38,0-48:grey@39-42,0-48:grey@44-46,0-48:grey@47-48,0-48",
    "flat:air:grey@0-1,0-48:grey@3-5,0-48:grey@7-8,0-48:grey@37-38,0-48:grey@39-42,0-48:grey@44-46,0-48:grey@47-48,0-48:apron@18-30,0-48:none@19-29,0-25",
    "flat:air:grey@0-1,0-48:grey@3-5,0-48:grey@7-8,0-48:grey@37-38,0-48:grey@39-42,0-48:grey@44-46,0-48:grey@47-48,0-48:apron@18-37,0-48:none@19-28,18-44:none@18-20,44-48:none@28-30,40-48:roof@22-28,30-42:pale@v34,13,3,5:pale@v34,35,3,5",
    "flat:air:grey@0-1,0-48:grey@3-5,0-48:grey@7-8,0-48:grey@37-38,0-48:grey@39-42,0-48:grey@44-46,0-48:grey@47-48,0-48:apron@8-37,0-48:pale@20-28,0-12:pale@20-28,36-48:pale@v14,13,3,5:pale@v14,35,3,5:pale@v34,13,3,5:pale@v34,35,3,5:field@16-19,19-30:field@29-32,19-30:slate@v24,24,3,6",
    "flat:air:grey@0-3,0-48:grey@43-48,0-48:grey@25-39,0-48:keys@25-39,18-22",
    "flat:air:grey@0-3,0-48:grey@43-48,0-48:grey@3-15,45-48:grey@8-15,36-48:runway@25-39,0-48",
    "flat:air:grey@0-3,0-48:grey@43-48,0-48:runway@25-39,0-16:grey@25-39,16-48",
    "flat:air:grey@0-3,0-48:runway@8-15,0-18:grey@8-15,18-42:keys@8-15,25-30:grey@43-48,0-48:runway@25-39,0-16:grey@25-39,16-48:keys@25-39,25-30",
    "flat:air:grey@0-3,0-48:runway@8-15,0-18:grey@8-15,18-48:grey@43-48,0-48:runway@25-39,0-16:grey@25-39,16-48",
    "flat:air:grey@0-3,0-48:runway@8-15,0-48:grey@43-48,0-48:grey@0-48,34-39:runway@25-39,0-48",
    "flat:air:grey@0-48,0-11:grey@0-7,0-48:grey@18-30,0-48:grey@41-48,0-48:keys@18-30,18-22",
    "flat:air:grey@0-48,0-3:grey@0-48,5-8:apron@0-10,9-31:pale@v3,13,2,2:pale@v7,13,2,2:roof@10-15,9-19:pale@11-14,18-26:grey@0-24,46-48",
    "flat:air:grey@0-48,0-6:grey@0-48,42-48:grey@0-3,19-29:grey@9,20-17,28~2:grey@17,20-9,28~2:runway@0-48,8-19:runway@0-48,29-40",
    "flat:air:grey@0-48,0-6:grey@0-48,42-48:grey@46-48,0-48:runway@0-48,8-19:runway@0-48,29-40",
    "flat:air:grey@0-48,0-6:grey@0-48,42-48:runway@0-48,8-19:runway@0-48,29-40",
    "flat:air:grey@0-48,0-7:grey@0-48,41-48:grey@0-4,0-48:runway@0-48,18-30",
    "flat:air:grey@0-48,0-7:grey@0-48,41-48:grey@45-48,0-48:runway@0-48,18-30",
    "flat:air:grey@0-48,0-7:grey@0-48,41-48:runway@0-48,18-30",
    "flat:air:grey@0-48,2-7:grey@0-33,0-2:grey@18-27,0-48",
    "flat:air:grey@0-48,44-48:grey@0-7,0-48:grey@41-48,0-48:runway@18-30,0-16:grey@18-30,16-48:keys@18-30,25-30",
    "flat:air:grey@0-48,45-48:grey@0-6,0-48:grey@42-48,0-48:runway@8-19,0-16:grey@8-19,16-48:keys@8-19,25-30:runway@29-40,0-16:grey@29-40,16-48:keys@29-40,25-30",
    "flat:air:grey@0-6,0-48:grey@42-48,0-48:apron@6-8,0-5:runway@8-19,0-48:runway@29-40,0-48",
    "flat:air:grey@0-6,0-48:grey@42-48,0-48:apron@6-8,44-48:grey@14,38-34,20~7:runway@8-19,0-48:runway@29-40,0-48",
    "flat:air:grey@0-6,0-48:grey@42-48,0-48:grey@8-40,0-4:grey@19,10-29,30~4:grey@29,10-19,30~4:grey@8-19,0-48:keys@8-19,18-22:grey@29-40,0-48:keys@29-40,18-22",
    "flat:air:grey@0-6,0-48:grey@42-48,0-48:runway@8-19,0-48:runway@29-40,0-48",
    "flat:air:grey@0-7,0-48:grey@41-48,0-48:runway@18-30,0-48",
    "flat:air:grey@2-4,0-5:grey@2-48,1-4:grey@2-48,6-8:grey@2-4,41-48:grey@2-48,43-46:apron@34-48,10-41:roof@45-48,20-29:roof@28-36,19-30:pale@v37,16,2,2:pale@v44,16,2,2:pale@v37,35,2,2:pale@v44,35,2,2:field@40-43,20-22:field@40-43,28-30:slate@v41,25,2,2:olive@v2,24,2,8",
    "flat:air:grey@20-23,1-8:grey@20-48,8-12:grey@25-28,8-46:grey@28-48,38-40:roof@15-20,0-7:roof@20-25,41-48:roof@28-33,41-48:runway@0-48,14-23",
    "flat:air:grey@23-26,4-48:grey@0-22,15-19:grey@0-19,38-42:grey@0-25,46-48:grey@17-19,38-48:roof@25-31,0-14:runway@0-48,22-31",
    "flat:air:grey@25-34,0-48:grey@0-41,44-48:grey@37-48,35-39:grey@37-41,39-48",
    "flat:air:khaki@v42,10,6,12:khaki@v42,38,6,12:grey@39-45,0-48:apron@0-48,22-23:apron@0-48,25-26",
    "flat:air:paint@t26/2/0-48,0-48",
    "flat:plan:grey@0-48,0-48:edge@0,6-48,6:edge@0,42-48,42",
    "flat:plan:grey@0-48,0-48:mark@44,0-44,48",
    "flat:air:paint@t8.L/3/0-48,0-48",
    "flat:air:paint@t8.R/3/0-48,0-48",
    "flat:air:white@0-21,0-48:white@27-48,0-48",
    "flat:air:white@0-48,0-7:white@0-48,14-21:white@0-48,27-34:white@0-48,41-48",
    "flat:plan:apron@0-24,0-48:tar@24-48,0-48:apron@o24-46,4-20:tar@o8-20,1-13:tar@14,13-14,24~1:tar@2-6,10-30:tar@22-26,10-22:grass@23-25,12-20:tar@2-22,32-46",
    "flat:plan:concrete@0-48,0-48:mark@4,16-44,16:mark@4,32-44,32:mark@4,8-4,16:mark@4,32-4,40:mark@8,8-8,16:mark@8,32-8,40:mark@12,8-12,16:mark@12,32-12,40:mark@16,8-16,16:mark@16,32-16,40:mark@20,8-20,16:mark@20,32-20,40:mark@24,8-24,16:mark@24,32-24,40:mark@28,8-28,16:mark@28,32-28,40:mark@32,8-32,16:mark@32,32-32,40:mark@36,8-36,16:mark@36,32-36,40:mark@40,8-40,16:mark@40,32-40,40:mark@44,8-44,16:mark@44,32-44,40",
    "flat:plan:concrete@0-48,0-48:pale@6-18,6-42:pale@30-42,6-42",
    "flat:plan:dirt@0-48,0-48:dash@1,1-47,47:dash@47,1-1,47",
    "flat:plan:field@0-48,0-48:none@p0,0/3,0/0,3:clay@2-26,2-26:field@6-20,6-20:clay@v13,13,2,2:white@4-6,4-6:white@19-21,3-5:white@19-21,19-21:white@3-5,19-21",
    "flat:plan:field@0-48,0-48:pale@0-48,0-22:grey@21-27,0-4:red@2-6,4-15:red@10-38,17-25:red@17-31,15-17:clay@o4-44,26-44:field@o8-40,30-40",
    "flat:plan:field@0-48,0-48:pale@6-42,6-42:roof@p6,42/12,36/36,36/42,42:red@9-10,19-24:earth@12-36,12-36:khaki@p12,16/16,12/36,32/32,36:water@p22,13/28,14/30,22/30,30/26,33/22,28/21,20",
    "flat:plan:field@0-48,0-48:pale@6-42,6-42:roof@p6,42/12,36/36,36/42,42:red@9-10,19-24:sand@12-18,12-36:cyan@18-36,12-36",
    "flat:plan:field@0-48,0-48:pale@6-42,6-42:roof@p6,42/12,36/36,36/42,42:red@9-10,19-24:sand@12-18,12-36:cyan@18-36,12-36:water@12-16,22-25",
    "flat:plan:field@p0,0/29,7/34,17/40,25/42,43/38,48/33,48/24,42/12,19:water@p25,25/27,19/29,21/33,16/36,15/40,25/42,36/42,42/38,42/32,39/30,30:grey@p41,25/48,30/46,31/42,31",
    "flat:plan:grass@0-48,0-48:path@24-25,0-24:path@0-48,23-26:path@p24,24/27,24/3,48/0,48:path@33-39,21-27",
    "flat:plan:grey@0,48-4,40-12,34-24,32-48,32~1:grey@48,0-27,0-12,3-0,8~1",
    "flat:plan:grey@0-48,0-48:concrete@18-48,0-48:grey@33-48,0-24:pale@6-12,18-24:pale@6-12,30-42",
    "flat:plan:grey@0-48,0-48:none@p0,16/48,24/0,32:edge@0,2-48,2:edge@0,46-48,46:mark@0,8-36,14-48,18:mark@0,40-36,34-48,30:edge@0,14-44,23:edge@0,34-44,25",
    "flat:plan:grey@48,0-40,8-30,14-16,16-0,16~1:grey@0,48-21,48-34,46-48,40~1",
    "flat:plan:grey@p0,0/10,0/10,18/0,24:grey@p0,24/10,18/14,34/4,38:grey@p4,38/14,34/24,48/9,48:grey@p19,0/29,0/29,12/19,12:grey@p19,12/29,12/36,28/24,30:grey@p24,30/36,28/48,48/34,48",
    "flat:plan:grey@p0,0/10,0/10,18/0,24:grey@p0,24/10,18/14,34/4,38:grey@p4,38/14,34/24,48/9,48:grey@p19,0/29,0/29,12/19,12:grey@p19,12/29,12/36,28/24,30:grey@p24,30/36,28/48,48/34,48:dash@5,0-5,21-9,36-16,48:edge@2,0-2,23-6,37-12,48:edge@8,0-8,19-12,35-21,48:dash@24,0-24,12-30,29-41,48:edge@21,0-21,12-26,30-37,48:edge@27,0-27,12-34,28-45,48",
    "flat:plan:grey@p0,0/14,0/20,12/5,8:grey@p5,8/20,12/24,24/14,24:grey@p14,24/24,24/29,40/19,40:grey@p19,40/29,40/29,48/19,48:grey@p24,0/38,0/44,8/32,12:grey@p32,12/44,8/48,24/38,28:grey@p38,28/48,24/48,48/38,48",
    "flat:plan:grey@p0,0/14,0/20,12/5,8:grey@p5,8/20,12/24,24/14,24:grey@p14,24/24,24/29,40/19,40:grey@p19,40/29,40/29,48/19,48:grey@p24,0/38,0/44,8/32,12:grey@p32,12/44,8/48,24/38,28:grey@p38,28/48,24/48,48/38,48:dash@7,0-12,10-19,24-24,40-24,48:edge@3,0-8,9-16,24-21,40-21,48:edge@11,0-17,11-22,24-27,40-27,48:dash@31,0-38,10-43,26-43,48:edge@27,0-34,11-40,27-40,48:edge@35,0-42,9-46,25-46,48",
    "flat:plan:grey@p0,0/21,12/16,21/0,12:grey@p21,12/32,24/28,32/16,21:grey@p32,24/48,48/40,48/28,32:grey@p0,12/16,21/12,30/0,24:grey@p16,21/26,34/18,40/12,30:grey@p26,34/35,48/27,48/18,40",
    "flat:plan:grey@p0,0/21,12/16,21/0,12:grey@p21,12/32,24/28,32/16,21:grey@p32,24/48,48/40,48/28,32:grey@p0,12/16,21/12,30/0,24:grey@p16,21/26,34/18,40/12,30:grey@p26,34/35,48/27,48/18,40:dash@0,6-18,16-30,28-44,48:edge@0,2-20,14-31,26-46,48:edge@0,10-17,19-29,30-42,48:dash@0,18-14,26-22,37-31,48:edge@0,14-15,23-24,35-33,48:edge@0,22-13,28-20,39-29,48",
    "flat:plan:grey@p0,0/29,0/48,48/19,48:edge@3,0-22,48:edge@25,0-44,48:dash@14,0-33,48",
    "flat:plan:grey@p0,0/4,0/14,48/9,48:grey@p44,0/48,0/26,48/20,48",
    "flat:plan:grey@p0,0/48,0/48,12/43,24/39,30/29,36/19,36/10,30/5,24/0,12:grey@10-19,30-48:field@p10,0/38,0/39,8/36,16/30,22/24,25/18,22/12,16/9,8:edge@11,30-11,48:edge@18,30-18,48:dash@14,31-14,48",
    "flat:plan:grey@p0,0/48,0/48,48/30,30/36,24/42,6/24,12/18,18:none@p24,3/42,3/24,9:none@p45,6/45,24/39,24",
    "flat:plan:grey@p0,12/15,12/12,6/20,0/48,48/36,48/8,24/0,24",
    "flat:plan:grey@p0,32/48,0/12,48/0,48",
    "flat:plan:grey@p0,48/14,48/20,36/5,40:grey@p5,40/20,36/24,24/14,24:grey@p14,24/24,24/29,8/19,8:grey@p19,8/29,8/29,0/19,0:grey@p24,48/38,48/44,40/32,36:grey@p32,36/44,40/48,24/38,20:grey@p38,20/48,24/48,0/38,0:dash@7,48-12,38-19,24-24,8-24,0:edge@3,48-8,39-16,24-21,8-21,0:edge@11,48-17,37-22,24-27,8-27,0:dash@31,48-38,38-43,22-43,0:edge@27,48-34,37-40,21-40,0:edge@35,48-42,39-46,23-46,0",
    "flat:plan:grey@p0,8/29,8/43,0/48,16/10,48/5,32/10,24/0,24",
    "flat:plan:grey@p29,24/48,0/48,30:none@p48,18/48,30/40,26:grey@p0,48/48,48/48,30/40,24/19,24/10,30/5,36:grey@10-19,0-30:field@p10,48/38,48/39,40/36,32/30,26/24,23/18,26/12,32/9,40:edge@11,0-11,24:edge@18,0-18,24:dash@14,0-14,24:dash@48,9-34,27:edge@48,2-30,25:edge@48,17-38,29",
    "flat:plan:paint@t8/3/0-48,0-48",
    "flat:plan:pale@0-48,0-48:field@p8,8/48,8/48,48/1,48/8,40:dark@p38,8/48,0/48,48:grass@p24,24/36,40/12,40:dirt@8-16,8-16:paint@9-10,9-10:paint@14-15,9-10:paint@9-10,14-15:paint@14-15,14-15",
    "flat:plan:sand@0-48,0-48:dune@p24,0/48,0/36,48/24,48:sand@p36,48/48,48/42,36",
    "flat:plan:tar@0-48,0-48:rust@0-1,9-39*16+3",
    "flat:plan:tar@0-48,0-48:rust@0-1,9-39*16+3:rail@0-48,12-13:rail@0-48,35-36",
    "ground:ridge:olive",
    "ground:slab:olive",
    "ground:slab:stone",
    "tile:towel:stripes",
    "tile:towel:blocks",
    "tile:towel:diag",
    "tile:towel:panel",
    "tile:towel:quarters",
    "tile:green",
    "tile:fairway",
    "tile:path:diag",
    "mound:fairway",
    "hedge:maze",
    "blocks:stone",
    "cloud:bank",
    "fence:edge",
    "bridge:arch:half",
    "ferris_wheel",
    "windmill",
    "bridge:draw",
    "blank",
    "sign",
    "sign:diamond:navy-white:block-white",
    "sign:diamond:gold-black:wiggle-black",
    "sign:bare-diamond:gold-black:wiggle-black",
    "sign:diamond:gold-black:merge-black",
    "sign:octagon:red-white:bar-white",
    "sign:round:green",
    "sign:round:green-white:block-white",
    "sign:shield:navy-red:block-white",
    "sign:round:white-green:block-black",
    "sign:square:white-red-red:bar-white",
    "sign:square:white-black-red:uturn-black",
    "sign:square:white-black:turn-black",
    "sign:street",
    "barricade:stop",
    "marker:bullseye",
    "marker:target",
    "marker:hand:point",
    "marker:hand:point-left",
    "marker:hand:thumb",
    "marker:totem",
    "marker:panel",
    "marker:race-flag:white-black",
    "marker:race-flag:red-black",
    "marker:race-flag:hex",
    "marker:billboard:logo",
    "marker:triangle:orange",
    "flag:bands-h:black-red-yellow",
    "flag:bands-h:green-yellow-red",
    "flag:bands-h:red-white",
    "flag:bands-h:red-white-black",
    "flag:bands-h:yellow-blue-red",
    "flag:bands-v:black-yellow-red",
    "flag:bands-v:blue-white-red",
    "flag:bands-v:blue-yellow",
    "flag:bands-v:green-white-red",
    "flag:bands-v:red-white",
    "flag:bands-v:yellow-white-green",
    "flag:canton:blue-blue-white",
    "flag:canton:blue-red-white",
    "flag:canton:red-blue-blue",
    "flag:chevron:black-blue-yellow",
    "flag:cross:blue-red",
    "flag:cross:blue-yellow",
    "flag:cross:red-white",
    "flag:cross:red-white-navy",
    "flag:diamond:green-yellow-navy",
    "flag:disc:white-blue",
    "flag:disc:white-red",
    "flag:ensign:navy-red-white",
    "flag:hoist:black-blue-yellow",
    "flag:hoist:blue-white-red",
    "flag:hoist:red-green-black",
    "flag:hoist:white-red",
    "flag:plain:blue",
    "flag:plain:green",
    "flag:plain:navy",
    "flag:plain:red",
    "flag:plain:white",
    "flag:plain:yellow",
    "flag:pennant:olive",
    "flag:pennant:red",
    "flag:pennant:gold",
    "flag:stripes:white-navy",
    "flag:triangle:green-red-white-black",
    "flag:triangle:white-navy-red",
    "flag:union:navy-white-red",
    "dock:basin",
    "dock:pier",
    "dock:harbour",
    "dock:harbour:blocks",
    "dock:basin:flat",
    "dock:pier:flat",
];

/// Gores around the balloon's envelope.
const GORES: usize = 12;

/// The envelope's profile rings from top to bottom, as `(y, radius)` about the vertical axis.
const RINGS: [(f32, f32); 8] = [
    (1.00, 0.00),
    (0.97, 0.22),
    (0.90, 0.38),
    (0.78, 0.48),
    (0.62, 0.50),
    (0.46, 0.44),
    (0.34, 0.30),
    (0.27, 0.12),
];

/// Canopy cells across the paraglider's span.
const CELLS: usize = 8;

/// The boat hull's cross-sections along `z`, as `(z, bottom half-width, top half-width)`.
const HULL_SECTIONS: [(f32, f32, f32); 4] = [
    (0.00, 0.30, 0.45),
    (0.60, 0.30, 0.48),
    (0.85, 0.15, 0.35),
    (1.00, 0.00, 0.02),
];

/// The bird's rings along `z`, as `(z, centre y, half-width, half-height)`.
const BIRD_RINGS: [(f32, f32, f32, f32); 5] = [
    (0.00, 0.50, 0.01, 0.01),
    (0.25, 0.50, 0.05, 0.06),
    (0.55, 0.50, 0.07, 0.09),
    (0.85, 0.52, 0.05, 0.06),
    (1.00, 0.53, 0.01, 0.01),
];

/// The bank operand whose word is a bird's wing phase, which the game bird shape's `ROTX` reads
/// (`stuntreel sod-census --rot`).
const WING_OPERAND: u16 = 0x1A;

/// The helicopter cabin's rings along `z`, tail end to nose, as `(z, centre y, half-width,
/// half-height)`.
const CABIN_RINGS: [(f32, f32, f32, f32); 4] = [
    (0.45, 0.42, 0.12, 0.20),
    (0.70, 0.40, 0.13, 0.24),
    (0.88, 0.37, 0.10, 0.18),
    (0.97, 0.34, 0.04, 0.08),
];

/// The helicopter's tail boom rings, tail end to cabin.
const BOOM_RINGS: [(f32, f32, f32, f32); 2] = [(0.0, 0.58, 0.02, 0.03), (0.46, 0.50, 0.05, 0.08)];

/// The main rotor's hub in the unit box.
const MAIN_HUB: [f32; 3] = [0.5, 0.94, 0.6];

/// The tail rotor's hub, on the boom's right side.
const TAIL_HUB: [f32; 3] = [0.56, 0.58, 0.05];

/// The light stripe: the grey ramp's bright end.
const CREAM: Paint = Paint {
    base: 32,
    dim: 20,
    bright: 31,
};

/// The basket: a small dark wicker box under the envelope.
const BASKET: Paint = Paint {
    base: 0,
    dim: 9,
    bright: 13,
};

/// The boat's hull: the upper shadow ramp.
const HULL: Paint = Paint {
    base: 0,
    dim: 7,
    bright: 12,
};

/// The fried egg's yolk: the light end of the 32-level sand ramp.
const YOLK: Paint = Paint {
    base: 64,
    dim: 20,
    bright: 30,
};

/// A plain building's walls: the grey ramp.
const WALL_GREY: Paint = Paint {
    base: 32,
    dim: 6,
    bright: 24,
};

/// A church's walls: the light end of the grey ramp.
const WALL_WHITE: Paint = Paint {
    base: 48,
    dim: 4,
    bright: 15,
};

/// A house's walls: the tan ramp.
const WALL_TAN: Paint = Paint {
    base: 64,
    dim: 12,
    bright: 26,
};

/// A brick building's walls: the brick ramp.
const WALL_BRICK: Paint = Paint {
    base: 144,
    dim: 0,
    bright: 6,
};

/// A chimney's white tiers: the grey ramp's near-whites (59-63), outside the palette range 36-58 the modern look cuts
/// building windows into (#2216).
const CHIMNEY_CONCRETE: Paint = Paint {
    base: 59,
    dim: 0,
    bright: 4,
};

/// A red roof: the red ramp's dark levels.
const ROOF_RED: Paint = Paint {
    base: 16,
    dim: 2,
    bright: 9,
};

/// A dark roof: the shadow ramp.
const ROOF_DARK: Paint = Paint {
    base: 0,
    dim: 5,
    bright: 11,
};

/// Bridge and sign steel: the red ramp's middle levels.
const STEEL_RED: Paint = Paint {
    base: 16,
    dim: 4,
    bright: 12,
};

/// A truss hangar's olive roof, seam strips and header beam: the olive ramp.
const HANGAR_OLIVE: Paint = Paint {
    base: 96,
    dim: 6,
    bright: 16,
};

/// An island's bare rock: the olive ramp's darker levels.
const ISLAND_ROCK: Paint = Paint {
    base: 96,
    dim: 2,
    bright: 10,
};

/// A house lot's lawn: the green ramp.
const GRASS: Paint = Paint {
    base: 192,
    dim: 1,
    bright: 7,
};

/// A pylon leg's square cross-section side.
const PYLON_LEG: f32 = 0.04;

/// The pylon's four legs, each from its foot at a box corner to its head.
const PYLON_LEGS: [([f32; 3], [f32; 3]); 4] = [
    ([0.0, 0.0, 0.0], [0.44, 0.9, 0.44]),
    ([1.0, 0.0, 0.0], [0.56, 0.9, 0.44]),
    ([0.0, 0.0, 1.0], [0.44, 0.9, 0.56]),
    ([1.0, 0.0, 1.0], [0.56, 0.9, 0.56]),
];

/// A camera tripod leg's width and depth in plan.
const LEG_WIDTH: f32 = 0.04;

/// Bands of latitude from the egg's top pole to its bottom pole.
const EGG_BANDS: usize = 6;

/// Segments around the egg's vertical axis.
const EGG_SEGMENTS: usize = 8;

/// Sides of the fried egg's white.
const WHITE_SIDES: usize = 16;

/// Sides of the fried egg's yolk.
const YOLK_SIDES: usize = 12;

/// The `name` generator's mesh in a unit box, or `None` when no generator has that name.
#[must_use]
pub fn generator_mesh(name: &str) -> Option<OpenModelMesh> {
    let mut mesh = generated_mesh(name)?;
    if name.starts_with("vehicle:")
        || name.starts_with("tree:lowpoly:")
        || name.starts_with("animal:")
        || name.starts_with("person:")
        || name == "tower:chimney"
        || matches!(
            name,
            "boat" | "balloon" | "paraglider" | "helicopter" | "helicopter:tandem" | "bird"
        )
    {
        mesh.corner_normals = crease_normals(&mesh, VEHICLE_CREASE_DEG);
    }
    Some(mesh)
}

/// The crease angle a generated vehicle's corners round within, in degrees (#1994).
const VEHICLE_CREASE_DEG: f32 = 40.0;

fn generated_mesh(name: &str) -> Option<OpenModelMesh> {
    if name.starts_with("letter:") {
        return letters::mesh(name);
    }
    match name {
        // A shape the terrain or the ground already draws (#2028): nothing, not its box.
        "blank" => Some(OpenModelMesh::default()),
        "balloon" => Some(balloon()),
        "paraglider" => Some(paraglider()),
        "boat" => Some(boat()),
        "bird" => Some(bird()),
        "camera_rig" => Some(camera_rig()),
        "egg" => Some(egg()),
        "plate" => Some(plate()),
        "plate:outline" => Some(plate_outline()),
        "sphere" => Some(lat_long_sphere(WALL_GREY)),
        "fried_egg" => Some(fried_egg()),
        "post" => Some(post()),
        "wireframe" => Some(wireframe()),
        "bench:wood" => Some(bench_wood()),
        "bin:trash" => Some(bin_trash()),
        "trough" => Some(trough()),
        "helicopter" => Some(helicopter()),
        "helicopter:tandem" => Some(tandem_helicopter()),
        "building:flat:grey" => Some(flat_building(WALL_GREY)),
        "building:flat:tan" => Some(flat_building(WALL_TAN)),
        "building:flat:brick" => Some(flat_building(WALL_BRICK)),
        "building:gable:grey" => Some(gable_building(WALL_GREY, ROOF_DARK)),
        "building:gable:tan" => Some(gable_building(WALL_TAN, ROOF_RED)),
        "building:gable:brick" => Some(gable_building(WALL_BRICK, ROOF_DARK)),
        "hangar:truss:olive" => Some(hangar(HANGAR_OLIVE)),
        "hangar:truss:grey" => Some(hangar(WALL_GREY)),
        "hangar:truss:blue" => Some(hangar(scenery::BLUE)),
        "hangar:open:grey" => Some(open_hangar(WALL_GREY, ROOF_DARK)),
        "tower:control" => Some(tower_control()),
        "tower:chimney" => Some(tower_chimney()),
        "church" => Some(church()),
        "lot:church" => Some(lot_church()),
        "lot:fire_hall" => Some(lot_fire_hall()),
        "lot:house" => Some(lot_house()),
        "lot:house:2" => Some(lot_house_2()),
        "landmark:alcatraz" => Some(landmark_alcatraz()),
        "building:tower:grey" => Some(tower_building(WALL_GREY)),
        "building:tower:tan" => Some(tower_building(WALL_TAN)),
        "town_block:0" => Some(town_block(0)),
        "town_block:1" => Some(town_block(1)),
        "town_block:2" => Some(town_block(2)),
        "town_block:3" => Some(town_block(3)),
        "town_block:4" => Some(town_block(4)),
        "town_block:5" => Some(town_block(5)),
        "town_block:6" => Some(town_block(6)),
        "town_block:7" => Some(town_block(7)),
        "pylon" => Some(pylon()),
        "pylon:lattice" => Some(pylon_lattice()),
        "transformer" => Some(transformer()),
        "wires" => Some(wires()),
        "tower:castle" => Some(tower_castle()),
        "tower:water" => Some(tower_water()),
        "lighthouse" => Some(lighthouse()),
        "tower:bridge" => Some(tower_bridge()),
        "tower:bridge:road" => Some(tower_bridge_road()),
        "billboard" => Some(billboard()),
        "rock:grey" => Some(nature::rock()),
        "cactus:green" => Some(nature::cactus()),
        "tent:camo" => Some(nature::tent()),
        _ => nature::mesh(name)
            .or_else(|| lowpoly_tree::mesh(name))
            .or_else(|| plants::mesh(name))
            .or_else(|| infrastructure::mesh(name))
            .or_else(|| landmark::mesh(name))
            .or_else(|| scenery::mesh(name))
            .or_else(|| scenery_ground::mesh(name))
            .or_else(|| flat_plan::mesh(name))
            .or_else(|| scenery_ship::mesh(name))
            .or_else(|| scenery_misc::mesh(name))
            .or_else(|| hills::mesh(name))
            .or_else(|| props::mesh(name))
            .or_else(|| buildings::mesh(name))
            .or_else(|| animal::mesh(name))
            .or_else(|| billboards::mesh(name))
            .or_else(|| signs::mesh(name))
            .or_else(|| marker::mesh(name))
            .or_else(|| dock::mesh(name))
            .or_else(|| stadium::mesh(name))
            .or_else(|| stonehenge::mesh(name))
            .or_else(|| towers::mesh(name))
            .or_else(|| tunnels::mesh(name))
            .or_else(|| super::open_model_vehicle::vehicle_mesh(name))
            .or_else(|| super::open_model_person::person_mesh(name)),
    }
}

/// The balloon as an envelope, basket and four ropes, in a unit box.
fn balloon() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    push_envelope(&mut mesh);
    cuboid(&mut mesh, [0.44, 0.00, 0.44], [0.56, 0.08, 0.56], BASKET);
    for x in [0.445, 0.545] {
        for z in [0.445, 0.545] {
            cuboid(&mut mesh, [x, 0.08, z], [x + 0.01, 0.27, z + 0.01], DARK);
        }
    }
    mesh
}

/// The paraglider as a two-tone canopy over a pilot, in a unit box.
fn paraglider() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    for (i, next) in (0..CELLS).zip(1..=CELLS) {
        let x0 = i as f32 / CELLS as f32;
        let x1 = next as f32 / CELLS as f32;
        let paint = if i.is_multiple_of(2) { TAIL } else { CREAM };
        let centre = canopy_height(i);
        cuboid(
            &mut mesh,
            [x0, centre - 0.025, 0.30],
            [x1, centre + 0.025, 0.70],
            paint,
        );
    }
    for (x, cell) in [(0.20, 1), (0.40, 3), (0.60, 4), (0.80, 6)] {
        let bottom = canopy_height(cell) - 0.025;
        cuboid(
            &mut mesh,
            [x - 0.005, 0.12, 0.495],
            [x + 0.005, bottom, 0.505],
            DARK,
        );
    }
    cuboid(&mut mesh, [0.47, 0.0, 0.47], [0.53, 0.12, 0.53], BODY);
    mesh
}

/// The paraglider canopy's centre height over cell `i`.
fn canopy_height(i: usize) -> f32 {
    0.80 + 0.15 * (core::f32::consts::PI * (i as f32 + 0.5) / CELLS as f32).sin()
}

/// The boat as a cream-decked hull, a cabin and a roof, in a unit box.
fn boat() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let rings = HULL_SECTIONS.map(hull_ring);
    loft(&mut mesh, &rings, HULL, CREAM, HULL);
    cuboid(&mut mesh, [0.25, 0.35, 0.15], [0.75, 0.75, 0.50], CREAM);
    cuboid(&mut mesh, [0.24, 0.58, 0.20], [0.76, 0.66, 0.45], GLASS);
    cuboid(&mut mesh, [0.22, 0.75, 0.12], [0.78, 0.80, 0.53], TAIL);
    mesh
}

/// The four corners of a hull cross-section, counter-clockwise about `+z`.
fn hull_ring((z, bottom, top): (f32, f32, f32)) -> [[f32; 3]; 4] {
    [
        [0.5 - bottom, 0.0, z],
        [0.5 + bottom, 0.0, z],
        [0.5 + top, 0.35, z],
        [0.5 - top, 0.35, z],
    ]
}

/// The bird as a lofted body with spread wings, a tail and a beak, in a unit box; both wings flap
/// on [`WING_OPERAND`], the left about `+z` and the right about `-z`, as the game's bird shape's
/// `ROTX` turns its own (`stuntreel sod-census --rot`).
fn bird() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let rings = BIRD_RINGS.map(bird_ring);
    loft(&mut mesh, &rings, BODY, BODY, BODY);
    let start = mesh.triangles.len();
    cuboid(&mut mesh, [0.0, 0.50, 0.40], [0.45, 0.53, 0.65], BODY);
    mesh.parts.push(MeshPart {
        triangles: start..mesh.triangles.len(),
        pivot: [0.45, 0.515, 0.525],
        axis: [0.0, 0.0, 1.0],
        operand: WING_OPERAND,
    });
    let start = mesh.triangles.len();
    cuboid(&mut mesh, [0.55, 0.50, 0.40], [1.0, 0.53, 0.65], BODY);
    mesh.parts.push(MeshPart {
        triangles: start..mesh.triangles.len(),
        pivot: [0.55, 0.515, 0.525],
        axis: [0.0, 0.0, -1.0],
        operand: WING_OPERAND,
    });
    cuboid(&mut mesh, [0.40, 0.49, 0.0], [0.60, 0.51, 0.15], BODY);
    cuboid(&mut mesh, [0.49, 0.51, 0.95], [0.51, 0.53, 1.0], BASKET);
    mesh
}

/// The helicopter as a cabin, tail boom, fin and skids under a four-blade main rotor and a
/// two-blade tail rotor, nose toward `+z`, in a unit box; the rotor spans less than its length,
/// so the fit keeps the nose along a box's longer axis. Both rotors turn on the propeller
/// word, the main rotor about `y` and the tail rotor about `x`, as the game's rotor shape's
/// `ROTY` and `ROTX` on word `0x14` turn its own (`stuntreel sod-census --rot`).
fn helicopter() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    loft(&mut mesh, &CABIN_RINGS.map(bird_ring), BODY, BODY, BODY);
    loft(&mut mesh, &BOOM_RINGS.map(bird_ring), BODY, BODY, BODY);
    cuboid(&mut mesh, [0.40, 0.42, 0.80], [0.60, 0.60, 0.90], GLASS);
    cuboid(&mut mesh, [0.49, 0.56, 0.0], [0.51, 0.82, 0.08], TAIL);
    for x in [0.36, 0.62] {
        cuboid(&mut mesh, [x, 0.0, 0.35], [x + 0.02, 0.03, 0.95], DARK);
        for z in [0.50, 0.78] {
            cuboid(&mut mesh, [x, 0.03, z], [x + 0.02, 0.22, z + 0.02], DARK);
        }
    }
    cuboid(&mut mesh, [0.48, 0.62, 0.58], [0.52, 0.92, 0.62], DARK);
    let start = mesh.triangles.len();
    cuboid(&mut mesh, [0.46, 0.92, 0.56], [0.54, 0.96, 0.64], DARK);
    for (min, max) in [
        ([0.54, 0.93, 0.585], [0.95, 0.95, 0.615]),
        ([0.05, 0.93, 0.585], [0.46, 0.95, 0.615]),
        ([0.485, 0.93, 0.64], [0.515, 0.95, 0.95]),
        ([0.485, 0.93, 0.25], [0.515, 0.95, 0.56]),
    ] {
        cuboid(&mut mesh, min, max, DARK);
    }
    mesh.parts.push(MeshPart {
        triangles: start..mesh.triangles.len(),
        pivot: MAIN_HUB,
        axis: [0.0, -1.0, 0.0],
        operand: PROPELLER_OPERAND,
    });
    let start = mesh.triangles.len();
    cuboid(&mut mesh, [0.55, 0.43, 0.04], [0.57, 0.73, 0.06], DARK);
    cuboid(&mut mesh, [0.55, 0.57, 0.0], [0.57, 0.59, 0.10], DARK);
    mesh.parts.push(MeshPart {
        triangles: start..mesh.triangles.len(),
        pivot: TAIL_HUB,
        axis: [1.0, 0.0, 0.0],
        operand: PROPELLER_OPERAND,
    });
    mesh
}

/// The tandem helicopter's fuselage rings along `z`, tail end to nose.
const TANDEM_RINGS: [(f32, f32, f32, f32); 5] = [
    (0.02, 0.50, 0.08, 0.14),
    (0.12, 0.42, 0.14, 0.24),
    (0.80, 0.40, 0.14, 0.24),
    (0.93, 0.36, 0.11, 0.18),
    (0.99, 0.32, 0.05, 0.08),
];

/// The tandem helicopter's rotor hubs: aft on its raised pylon, then forward.
const TANDEM_HUBS: [[f32; 3]; 2] = [[0.5, 0.96, 0.22], [0.5, 0.86, 0.80]];

/// A twin-rotor (tandem) helicopter (#2004): a long fuselage on wheels under a rotor at each
/// end, the aft one on a raised pylon, and no tail rotor; each rotor a part that turns with the
/// propeller operand.
fn tandem_helicopter() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    loft(&mut mesh, &TANDEM_RINGS.map(bird_ring), BODY, BODY, BODY);
    cuboid(&mut mesh, [0.38, 0.40, 0.86], [0.62, 0.56, 0.95], GLASS);
    // The aft pylon, rising from the fuselage's top to the aft hub.
    cuboid(&mut mesh, [0.45, 0.60, 0.05], [0.55, 0.94, 0.30], BODY);
    // The forward hub's mast.
    cuboid(&mut mesh, [0.48, 0.62, 0.78], [0.52, 0.84, 0.82], DARK);
    for x in [0.34, 0.64] {
        for z in [0.25, 0.75] {
            cuboid(&mut mesh, [x, 0.0, z], [x + 0.02, 0.18, z + 0.06], DARK);
        }
    }
    for [x, y, z] in TANDEM_HUBS {
        let start = mesh.triangles.len();
        cuboid(
            &mut mesh,
            [x - 0.04, y - 0.02, z - 0.04],
            [x + 0.04, y + 0.02, z + 0.04],
            DARK,
        );
        for (min, max) in [
            ([x + 0.04, y - 0.01, z - 0.015], [0.98, y + 0.01, z + 0.015]),
            ([0.02, y - 0.01, z - 0.015], [x - 0.04, y + 0.01, z + 0.015]),
            (
                [x - 0.015, y - 0.01, z + 0.04],
                [x + 0.015, y + 0.01, (z + 0.24).min(1.0)],
            ),
            (
                [x - 0.015, y - 0.01, (z - 0.24).max(0.0)],
                [x + 0.015, y + 0.01, z - 0.04],
            ),
        ] {
            cuboid(&mut mesh, min, max, DARK);
        }
        mesh.parts.push(MeshPart {
            triangles: start..mesh.triangles.len(),
            pivot: [x, y, z],
            axis: [0.0, -1.0, 0.0],
            operand: PROPELLER_OPERAND,
        });
    }
    mesh
}

/// The four corners of a bird cross-section, counter-clockwise about `+z`.
fn bird_ring((z, y, half_width, half_height): (f32, f32, f32, f32)) -> [[f32; 3]; 4] {
    [
        [0.5 - half_width, y - half_height, z],
        [0.5 + half_width, y - half_height, z],
        [0.5 + half_width, y + half_height, z],
        [0.5 - half_width, y + half_height, z],
    ]
}

/// The camera rig as a tripod, head, body, lens and film reel, in a unit box.
fn camera_rig() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    for (x, z) in [(0.18, 0.18), (0.78, 0.18), (0.48, 0.78)] {
        cuboid(
            &mut mesh,
            [x, 0.0, z],
            [x + LEG_WIDTH, 0.55, z + LEG_WIDTH],
            DARK,
        );
    }
    cuboid(&mut mesh, [0.18, 0.55, 0.18], [0.82, 0.60, 0.82], DARK);
    cuboid(&mut mesh, [0.30, 0.60, 0.30], [0.70, 0.90, 0.75], BODY);
    cuboid(&mut mesh, [0.42, 0.68, 0.75], [0.58, 0.84, 1.0], GLASS);
    cuboid(&mut mesh, [0.35, 0.90, 0.35], [0.65, 1.0, 0.65], DARK);
    mesh
}

/// The egg as a closed latitude-longitude sphere in a unit box, which the fit stretches into an ellipsoid.
fn egg() -> OpenModelMesh {
    lat_long_sphere(CREAM)
}

/// A production plate or panel: a closed slab filling the unit box, which its thin axis sets.
fn plate() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.0; 3], [1.0; 3], WALL_GREY);
    mesh
}

/// Thickness of a [`plate_outline`] edge bar, as a fraction of the unit box.
const OUTLINE_BAR: f32 = 0.02;

/// A collision window drawn as a white wire rectangle: the 12 edges of the unit box as thin bars.
fn plate_outline() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let w = OUTLINE_BAR;
    let far = 1.0 - w;
    // Bars along x, then y, then z: one at each of the four corners of the other two axes.
    for (min, max) in [
        ([0.0, 0.0, 0.0], [1.0, w, w]),
        ([0.0, far, 0.0], [1.0, 1.0, w]),
        ([0.0, 0.0, far], [1.0, w, 1.0]),
        ([0.0, far, far], [1.0, 1.0, 1.0]),
        ([0.0, 0.0, 0.0], [w, 1.0, w]),
        ([far, 0.0, 0.0], [1.0, 1.0, w]),
        ([0.0, 0.0, far], [w, 1.0, 1.0]),
        ([far, 0.0, far], [1.0, 1.0, 1.0]),
        ([0.0, 0.0, 0.0], [w, w, 1.0]),
        ([far, 0.0, 0.0], [1.0, w, 1.0]),
        ([0.0, far, 0.0], [w, 1.0, 1.0]),
        ([far, far, 0.0], [1.0, 1.0, 1.0]),
    ] {
        cuboid(&mut mesh, min, max, WALL_WHITE);
    }
    mesh
}

/// A closed latitude-longitude sphere filling the unit box in one paint.
fn lat_long_sphere(paint: Paint) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let ring = |band: usize, segment: usize| -> [f32; 3] {
        let latitude =
            core::f32::consts::FRAC_PI_2 - core::f32::consts::PI * band as f32 / EGG_BANDS as f32;
        let (sin_latitude, cos_latitude) = latitude.sin_cos();
        let angle = core::f32::consts::TAU * segment as f32 / EGG_SEGMENTS as f32;
        let (sin, cos) = angle.sin_cos();
        let radius = if band == 0 || band == EGG_BANDS {
            0.0
        } else {
            0.5 * cos_latitude
        };
        [
            0.5 + radius * cos,
            0.5 + 0.5 * sin_latitude,
            0.5 + radius * sin,
        ]
    };
    let around = || (0..EGG_SEGMENTS).zip((1..EGG_SEGMENTS).chain(core::iter::once(0)));
    for band in 0..EGG_BANDS {
        let below = band.saturating_add(1);
        for (segment, next) in around() {
            let b0 = ring(band, segment);
            let b1 = ring(band, next);
            let f0 = ring(below, segment);
            let f1 = ring(below, next);
            if band == 0 {
                tri(&mut mesh, b0, f1, f0, paint);
            } else if below == EGG_BANDS {
                tri(&mut mesh, b0, b1, f0, paint);
            } else {
                tri(&mut mesh, b0, b1, f1, paint);
                tri(&mut mesh, b0, f1, f0, paint);
            }
        }
    }
    mesh
}

/// The fried egg as a cream white under a yolk, in a unit box.
fn fried_egg() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    prism(&mut mesh, (0.5, 0.5), 0.5, 0.0, 0.3, WHITE_SIDES, CREAM);
    prism(&mut mesh, (0.62, 0.42), 0.18, 0.3, 1.0, YOLK_SIDES, YOLK);
    mesh
}

/// The post as a pole flying a flag, in a unit box.
fn post() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.45, 0.0, 0.45], [0.55, 0.85, 0.55], HULL);
    cuboid(&mut mesh, [0.55, 0.65, 0.48], [1.0, 1.0, 0.52], TAIL);
    mesh
}

/// Half the thickness of a [`wireframe`] edge, as a share of the unit box.
const WIRE_HALF: f32 = 0.015;

/// The unit box's 12 edges as thin bars: what a shape with no data draws as, so it marks the
/// place without standing in for a form nobody knows.
fn wireframe() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let (lo, hi) = (WIRE_HALF * 2.0, 1.0 - WIRE_HALF * 2.0);
    for a in [0.0, hi] {
        for b in [0.0, hi] {
            let (a1, b1) = (a + lo, b + lo);
            cuboid(&mut mesh, [0.0, a, b], [1.0, a1, b1], WALL_WHITE);
            cuboid(&mut mesh, [a, 0.0, b], [a1, 1.0, b1], WALL_WHITE);
            cuboid(&mut mesh, [a, b, 0.0], [a1, b1, 1.0], WALL_WHITE);
        }
    }
    mesh
}

/// The flat-roofed building with `wall` paint, in a unit box.
fn flat_building(wall: Paint) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.0, 0.0, 0.0], [1.0, 0.95, 1.0], wall);
    cuboid(&mut mesh, [0.04, 0.95, 0.04], [0.96, 1.0, 0.96], ROOF_DARK);
    mesh
}

/// The tall slab on a low podium that fills its footprint, with `wall` paint, in a unit box.
fn tower_building(wall: Paint) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.0, 0.0, 0.0], [1.0, 0.15, 1.0], wall);
    cuboid(&mut mesh, [0.3, 0.15, 0.3], [0.7, 0.97, 0.7], wall);
    cuboid(&mut mesh, [0.33, 0.97, 0.33], [0.67, 1.0, 0.67], ROOF_DARK);
    mesh
}

/// The gable-roofed building with `wall` and `roof` paint, in a unit box.
fn gable_building(wall: Paint, roof: Paint) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.0, 0.0, 0.0], [1.0, 0.6, 1.0], wall);
    gable_roof(&mut mesh, [0.0, 0.6, 0.0], [1.0, 1.0, 1.0], roof);
    mesh
}

/// Appends a closed gable roof over `min..max`, its ridge at `max`'s height and mid-depth.
pub(super) fn gable_roof(mesh: &mut OpenModelMesh, min: [f32; 3], max: [f32; 3], paint: Paint) {
    let [x0, base, z0] = min;
    let [x1, ridge, z1] = max;
    let ridge_z = z0.midpoint(z1);
    let a0 = [x0, base, z0];
    let a1 = [x1, base, z0];
    let b0 = [x0, base, z1];
    let b1 = [x1, base, z1];
    let c0 = [x0, ridge, ridge_z];
    let c1 = [x1, ridge, ridge_z];
    quad(mesh, [a0, c0, c1, a1], paint);
    quad(mesh, [c0, b0, b1, c1], paint);
    quad(mesh, [a0, a1, b1, b0], paint);
    tri(mesh, a0, b0, c0, paint);
    tri(mesh, a1, c1, b1, paint);
}

/// A gabled hangar in a unit box with no wall at `z = 0`, so actors parked inside show from
/// that side (issue #1954); its walls face both ways, so its inside shows too.
fn open_hangar(wall: Paint, roof: Paint) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let walls = [
        [
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 1.0],
            [1.0, 0.6, 1.0],
            [0.0, 0.6, 1.0],
        ],
        [
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, 0.6, 1.0],
            [0.0, 0.6, 0.0],
        ],
        [
            [1.0, 0.0, 1.0],
            [1.0, 0.0, 0.0],
            [1.0, 0.6, 0.0],
            [1.0, 0.6, 1.0],
        ],
    ];
    for [a, b, c, d] in walls {
        quad(&mut mesh, [a, b, c, d], wall);
        quad(&mut mesh, [d, c, b, a], wall);
    }
    gable_roof(&mut mesh, [0.0, 0.6, 0.0], [1.0, 1.0, 1.0], roof);
    mesh
}

/// A truss hangar in a unit box (#2207): a gabled `roof` on cream walls with `roof` seam strips, the end
/// at `x = 0` open with its two doors swung in against the side walls, steel trusses under the roof and
/// a concrete floor, so its inside shows through the doorway.
fn hangar(roof: Paint) -> OpenModelMesh {
    const EAVE: f32 = 0.62;
    const WALL: f32 = 0.02;
    const STEEL: f32 = 0.018;
    let mut mesh = OpenModelMesh::default();
    let under = |z: f32| EAVE + (1.0 - EAVE) * (1.0 - (z - 0.5).abs() * 2.0) - 0.03;
    cuboid(&mut mesh, [0.0, 0.0, 0.0], [1.0, 0.01, 1.0], WALL_GREY);
    for (z0, z1, strip) in [(0.006, 0.006 + WALL, 0.0), (0.994 - WALL, 0.994, 0.994)] {
        cuboid(&mut mesh, [0.0, 0.0, z0], [1.0, EAVE, z1], CHIMNEY_CONCRETE);
        for x in [0.2, 0.4, 0.6, 0.8] {
            cuboid(
                &mut mesh,
                [x - 0.005, 0.0, strip],
                [x + 0.005, EAVE, strip + 0.006],
                roof,
            );
        }
    }
    cuboid(
        &mut mesh,
        [1.0 - WALL, 0.0, 0.006],
        [1.0, EAVE, 0.994],
        CHIMNEY_CONCRETE,
    );
    let back = 1.0 - WALL;
    for x in [back, 1.0] {
        let (a, b, c) = ([x, EAVE, 0.006], [x, EAVE, 0.994], [x, 0.985, 0.5]);
        tri(&mut mesh, a, b, c, CHIMNEY_CONCRETE);
        tri(&mut mesh, c, b, a, CHIMNEY_CONCRETE);
    }
    for z in [0.006, 0.994 - 0.03] {
        cuboid(&mut mesh, [0.0, 0.0, z], [0.03, EAVE, z + 0.03], WALL_GREY);
    }
    cuboid(&mut mesh, [0.0, EAVE - 0.05, 0.0], [0.03, EAVE, 1.0], roof);
    for (z0, z1) in [(0.026, 0.04), (0.96, 0.974)] {
        cuboid(
            &mut mesh,
            [0.03, 0.0, z0],
            [0.32, EAVE - 0.06, z1],
            WALL_GREY,
        );
    }
    let thick = 0.015;
    for (low_z, high_z, low_y, high_y) in [(0.0, 0.5, EAVE, 1.0), (0.5, 1.0, 1.0, EAVE)] {
        hexahedron(
            &mut mesh,
            |x_high, y_high, z_high| {
                let ridge = if z_high { high_y } else { low_y };
                [
                    if x_high { 1.0 } else { 0.0 },
                    ridge - if y_high { 0.0 } else { thick },
                    if z_high { high_z } else { low_z },
                ]
            },
            roof,
        );
    }
    for x in [0.04, 0.5, 0.96] {
        let (x0, x1) = (x - STEEL / 2.0, x + STEEL / 2.0);
        cuboid(
            &mut mesh,
            [x0, EAVE - 0.03, 0.03],
            [x1, EAVE - 0.03 + STEEL, 0.97],
            WALL_GREY,
        );
        cuboid(
            &mut mesh,
            [x0, EAVE - 0.03, 0.5 - STEEL / 2.0],
            [x1, under(0.5), 0.5 + STEEL / 2.0],
            WALL_GREY,
        );
        let chord = EAVE - 0.03;
        for (foot, head) in [(0.03, 0.5), (0.97, 0.5), (0.25, 0.4), (0.75, 0.6)] {
            bar(
                &mut mesh,
                [x, chord, foot],
                [x, under(head), head],
                STEEL,
                WALL_GREY,
            );
        }
    }
    for (min, max) in [
        ([0.82, 0.01, 0.1], [0.94, 0.09, 0.22]),
        ([0.84, 0.09, 0.12], [0.92, 0.15, 0.2]),
        ([0.86, 0.01, 0.78], [0.94, 0.07, 0.86]),
    ] {
        cuboid(&mut mesh, min, max, WALL_TAN);
    }
    mesh
}

/// A power-station chimney: a red base band, two white tiers and a red crown, in a unit box (#2216).
fn tower_chimney() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    for (low, high, radius, paint) in [
        (0.0, 0.18, 0.5, STEEL_RED),
        (0.18, 0.5, 0.44, CHIMNEY_CONCRETE),
        (0.5, 0.82, 0.4, CHIMNEY_CONCRETE),
        (0.82, 1.0, 0.36, STEEL_RED),
    ] {
        prism(
            &mut mesh,
            (0.5, 0.5),
            radius,
            low,
            high,
            CHIMNEY_SIDES,
            paint,
        );
    }
    mesh
}

/// Sides of a chimney's bands.
const CHIMNEY_SIDES: usize = 12;

/// A lattice tower leg: its foot and its head as `(x, z)`; the head sits at `LATTICE_HEAD_Y`.
type LatticeLeg = ((f32, f32), (f32, f32));

const LEG_A: LatticeLeg = ((0.3, 0.2), (0.46, 0.46));
const LEG_B: LatticeLeg = ((0.7, 0.2), (0.54, 0.46));
const LEG_C: LatticeLeg = ((0.3, 0.8), (0.46, 0.54));
const LEG_D: LatticeLeg = ((0.7, 0.8), (0.54, 0.54));

/// The four faces of a lattice tower, each a pair of neighbouring legs.
const LATTICE_FACES: [(LatticeLeg, LatticeLeg); 4] = [
    (LEG_A, LEG_B),
    (LEG_C, LEG_D),
    (LEG_A, LEG_C),
    (LEG_B, LEG_D),
];

/// The height of a lattice tower's leg heads.
const LATTICE_HEAD_Y: f32 = 0.92;

/// The point of `leg` at height `y`.
fn lattice_leg_at(&((fx, fz), (hx, hz)): &LatticeLeg, y: f32) -> [f32; 3] {
    let t = y / LATTICE_HEAD_Y;
    [fx + (hx - fx) * t, y, fz + (hz - fz) * t]
}

/// The light-grey lattice transmission tower: four tapering legs, X-bracing and two cross-arms
/// along x, in a unit box (#2216).
fn pylon_lattice() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    for leg in [LEG_A, LEG_B, LEG_C, LEG_D] {
        let (foot, head) = (
            lattice_leg_at(&leg, 0.0),
            lattice_leg_at(&leg, LATTICE_HEAD_Y),
        );
        bar(&mut mesh, foot, head, PYLON_LEG, WALL_WHITE);
    }
    cuboid(
        &mut mesh,
        [0.46, LATTICE_HEAD_Y, 0.46],
        [0.54, 1.0, 0.54],
        WALL_WHITE,
    );
    for (a, b) in &LATTICE_FACES {
        for (low, high) in [(0.0, 0.3), (0.3, 0.55), (0.55, 0.75)] {
            let (a_low, a_high) = (lattice_leg_at(a, low), lattice_leg_at(a, high));
            let (b_low, b_high) = (lattice_leg_at(b, low), lattice_leg_at(b, high));
            bar(&mut mesh, a_low, b_high, PYLON_LEG / 2.0, WALL_WHITE);
            bar(&mut mesh, b_low, a_high, PYLON_LEG / 2.0, WALL_WHITE);
        }
    }
    cuboid(&mut mesh, [0.0, 0.62, 0.47], [1.0, 0.66, 0.53], WALL_WHITE);
    cuboid(&mut mesh, [0.1, 0.78, 0.47], [0.9, 0.82, 0.53], WALL_WHITE);
    mesh
}

/// A substation transformer on its pad, in a unit box: a grey tank with radiator fins and three
/// porcelain bushings, with four conductors rising to the box top (#2229).
///
/// The game's shape is a low pad with two small frames and stays rising to the box top.
fn transformer() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.25, 0.0, 0.0], [0.75, 0.07, 0.26], WALL_WHITE);
    cuboid(&mut mesh, [0.75, 0.0, 0.0], [1.0, 0.04, 0.26], HANGAR_OLIVE);
    cuboid(&mut mesh, [0.3, 0.07, 0.04], [0.7, 0.32, 0.2], WALL_GREY);
    for x in [0.325, 0.4, 0.475, 0.525, 0.6, 0.675] {
        cuboid(
            &mut mesh,
            [x - 0.01, 0.09, 0.2],
            [x + 0.01, 0.3, 0.235],
            WALL_GREY,
        );
    }
    for x in [0.35, 0.5, 0.65] {
        cuboid(
            &mut mesh,
            [x - 0.02, 0.32, 0.09],
            [x + 0.02, 0.4, 0.15],
            WALL_TAN,
        );
    }
    for (x, to_x) in [(0.35, 0.01), (0.65, 0.99)] {
        for to_z in [0.55, 0.99] {
            bar(
                &mut mesh,
                [x, 0.4, 0.12],
                [to_x, 0.99, to_z],
                0.012,
                WALL_GREY,
            );
        }
    }
    mesh
}

/// Appends a closed square tube of `side` between `a` and `b`, which differ in height.
pub(super) fn bar(mesh: &mut OpenModelMesh, a: [f32; 3], b: [f32; 3], side: f32, paint: Paint) {
    let (low, high) = if a[1] <= b[1] { (a, b) } else { (b, a) };
    let half = side / 2.0;
    let ring = |[x, y, z]: [f32; 3]| -> [[f32; 3]; 4] {
        [
            [x - half, y, z + half],
            [x + half, y, z + half],
            [x + half, y, z - half],
            [x - half, y, z - half],
        ]
    };
    loft(mesh, &[ring(low), ring(high)], paint, paint, paint);
}

/// The control tower as a drum, a glazed cab and a roof, in a unit box.
fn tower_control() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    prism(&mut mesh, (0.5, 0.5), 0.2, 0.0, 0.72, 8, WALL_GREY);
    cuboid(&mut mesh, [0.0, 0.72, 0.0], [1.0, 0.92, 1.0], GLASS);
    cuboid(&mut mesh, [0.1, 0.92, 0.1], [0.9, 1.0, 0.9], ROOF_DARK);
    mesh
}

/// The church as a nave, a tower and a spire, in a unit box.
fn church() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.0, 0.0, 0.0], [0.72, 0.4, 1.0], WALL_WHITE);
    gable_roof(&mut mesh, [0.0, 0.4, 0.0], [0.72, 0.6, 1.0], ROOF_RED);
    cuboid(&mut mesh, [0.72, 0.0, 0.3], [1.0, 0.62, 0.7], WALL_WHITE);
    let [a, b, c, d] = [
        [0.72, 0.62, 0.3],
        [1.0, 0.62, 0.3],
        [1.0, 0.62, 0.7],
        [0.72, 0.62, 0.7],
    ];
    let apex = [0.86, 1.0, 0.5];
    quad(&mut mesh, [a, b, c, d], ROOF_DARK);
    tri(&mut mesh, a, apex, b, ROOF_DARK);
    tri(&mut mesh, b, apex, c, ROOF_DARK);
    tri(&mut mesh, c, apex, d, ROOF_DARK);
    tri(&mut mesh, d, apex, a, ROOF_DARK);
    mesh
}

/// The lot as a lawn under a gabled house, in a unit box.
fn lot_house() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.0, 0.0, 0.0], [1.0, 0.04, 1.0], GRASS);
    cuboid(&mut mesh, [0.3, 0.04, 0.3], [0.7, 0.6, 0.7], WALL_TAN);
    gable_roof(&mut mesh, [0.3, 0.6, 0.3], [0.7, 1.0, 0.7], ROOF_RED);
    mesh
}

/// A lot with two small houses and a shed on its grass, in a unit box.
fn lot_house_2() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.0, 0.0, 0.0], [1.0, 0.04, 1.0], GRASS);
    cuboid(&mut mesh, [0.08, 0.04, 0.1], [0.42, 0.5, 0.45], WALL_TAN);
    gable_roof(&mut mesh, [0.08, 0.5, 0.1], [0.42, 0.85, 0.45], ROOF_RED);
    cuboid(&mut mesh, [0.55, 0.04, 0.5], [0.92, 0.55, 0.9], WALL_WHITE);
    gable_roof(&mut mesh, [0.55, 0.55, 0.5], [0.92, 1.0, 0.9], ROOF_DARK);
    cuboid(&mut mesh, [0.12, 0.04, 0.65], [0.3, 0.3, 0.85], WALL_GREY);
    mesh
}

/// A church on its lawn lot, as the game's 0x0670 lays it out, in a unit box.
///
/// The nave runs along `z` with its ridge along `z`, and the tower and spire stand at its `-z`
/// end; a pale path crosses the lawn along `z`, on the `-x` side of the nave. The x coordinates
/// are mirrored from the game's top view, which the sheet draws mirrored in `x`.
fn lot_church() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.0, 0.0, 0.0], [1.0, 0.04, 1.0], GRASS);
    cuboid(&mut mesh, [0.31, 0.04, 0.0], [0.38, 0.045, 1.0], WALL_GREY);
    cuboid(
        &mut mesh,
        [0.38, 0.04, 0.25],
        [0.63, 0.25, 0.63],
        WALL_WHITE,
    );
    // The roof: two slopes meeting on a ridge along z, with a gable end at each z face and a
    // closing base, as `gable_roof` draws its own.
    let ridge = [0.505, 0.38];
    quad(
        &mut mesh,
        [
            [0.38, 0.25, 0.25],
            [0.63, 0.25, 0.25],
            [0.63, 0.25, 0.63],
            [0.38, 0.25, 0.63],
        ],
        ROOF_RED,
    );
    quad(
        &mut mesh,
        [
            [0.38, 0.25, 0.25],
            [0.38, 0.25, 0.63],
            [ridge[0], ridge[1], 0.63],
            [ridge[0], ridge[1], 0.25],
        ],
        ROOF_RED,
    );
    quad(
        &mut mesh,
        [
            [0.63, 0.25, 0.25],
            [ridge[0], ridge[1], 0.25],
            [ridge[0], ridge[1], 0.63],
            [0.63, 0.25, 0.63],
        ],
        ROOF_RED,
    );
    tri(
        &mut mesh,
        [0.38, 0.25, 0.25],
        [ridge[0], ridge[1], 0.25],
        [0.63, 0.25, 0.25],
        WALL_WHITE,
    );
    tri(
        &mut mesh,
        [0.38, 0.25, 0.63],
        [0.63, 0.25, 0.63],
        [ridge[0], ridge[1], 0.63],
        WALL_WHITE,
    );
    // The tower, then a four-sided spire to the top of the box.
    cuboid(
        &mut mesh,
        [0.44, 0.04, 0.12],
        [0.56, 0.63, 0.25],
        WALL_WHITE,
    );
    let apex = [0.5, 1.0, 0.185];
    let [a, b, c, d] = [
        [0.44, 0.63, 0.12],
        [0.56, 0.63, 0.12],
        [0.56, 0.63, 0.25],
        [0.44, 0.63, 0.25],
    ];
    quad(&mut mesh, [a, b, c, d], ROOF_RED);
    tri(&mut mesh, a, apex, b, ROOF_RED);
    tri(&mut mesh, b, apex, c, ROOF_RED);
    tri(&mut mesh, c, apex, d, ROOF_RED);
    tri(&mut mesh, d, apex, a, ROOF_RED);
    mesh
}

/// A fire hall on its lot, as the game's 0x0672 lays it out, in a unit box.
///
/// The hall stands on the `-x` half of the lot, across the middle along `z`: maroon sides under
/// a flat dark roof, a white front on the lot's `-x` edge whose three maroon doors face out,
/// and a hose tower with a white spire just behind the front. The `+x` half is paved, a pale
/// path runs along the hall's `+z` side, and lawn fills the rest. The x coordinates are mirrored
/// from the game's top view, which the sheet draws mirrored in `x`.
fn lot_fire_hall() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.0, 0.0, 0.0], [1.0, 0.04, 1.0], GRASS);
    cuboid(&mut mesh, [0.5, 0.04, 0.0], [1.0, 0.045, 1.0], WALL_GREY);
    cuboid(&mut mesh, [0.06, 0.04, 0.76], [0.5, 0.045, 0.92], WALL_GREY);
    cuboid(&mut mesh, [0.06, 0.04, 0.25], [0.5, 0.42, 0.75], ROOF_RED);
    cuboid(&mut mesh, [0.06, 0.42, 0.24], [0.5, 0.47, 0.76], ROOF_DARK);
    // The white front and its three doors.
    cuboid(
        &mut mesh,
        [0.005, 0.04, 0.24],
        [0.06, 0.5, 0.76],
        WALL_WHITE,
    );
    // The front's gable: a closed prism on its top.
    tri(
        &mut mesh,
        [0.005, 0.5, 0.76],
        [0.005, 0.57, 0.5],
        [0.005, 0.5, 0.24],
        WALL_WHITE,
    );
    tri(
        &mut mesh,
        [0.06, 0.5, 0.24],
        [0.06, 0.57, 0.5],
        [0.06, 0.5, 0.76],
        WALL_WHITE,
    );
    quad(
        &mut mesh,
        [
            [0.005, 0.57, 0.5],
            [0.06, 0.57, 0.5],
            [0.06, 0.5, 0.24],
            [0.005, 0.5, 0.24],
        ],
        WALL_WHITE,
    );
    quad(
        &mut mesh,
        [
            [0.005, 0.5, 0.76],
            [0.06, 0.5, 0.76],
            [0.06, 0.57, 0.5],
            [0.005, 0.57, 0.5],
        ],
        WALL_WHITE,
    );
    quad(
        &mut mesh,
        [
            [0.06, 0.5, 0.24],
            [0.06, 0.5, 0.76],
            [0.005, 0.5, 0.76],
            [0.005, 0.5, 0.24],
        ],
        WALL_WHITE,
    );
    for (z0, z1) in [(0.27, 0.37), (0.41, 0.59), (0.63, 0.73)] {
        cuboid(&mut mesh, [0.0, 0.04, z0], [0.005, 0.42, z1], ROOF_RED);
    }
    // The hose tower and its four-sided white spire to the top of the box.
    cuboid(&mut mesh, [0.06, 0.47, 0.44], [0.18, 0.75, 0.56], ROOF_RED);
    let apex = [0.12, 1.0, 0.5];
    let [a, b, c, d] = [
        [0.06, 0.75, 0.44],
        [0.18, 0.75, 0.44],
        [0.18, 0.75, 0.56],
        [0.06, 0.75, 0.56],
    ];
    quad(&mut mesh, [a, b, c, d], WALL_WHITE);
    tri(&mut mesh, a, apex, b, WALL_WHITE);
    tri(&mut mesh, b, apex, c, WALL_WHITE);
    tri(&mut mesh, c, apex, d, WALL_WHITE);
    tri(&mut mesh, d, apex, a, WALL_WHITE);
    mesh
}

/// The prison island: a rock plateau over a low quay, a cell block, outbuildings and a
/// lighthouse whose lamp is the highest point, in a unit box.
///
/// The parts are laid out as the game's top view shows them, `s` across the page and `t` up
/// it; the box is long in `t`, so the mesh stores `t` along `-x` and `s` along `-z` for the
/// fitter's quarter turn to stand it the right way.
fn landmark_alcatraz() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    // The low quay along the -z end, then the plateau tapering from its foot to its top.
    cuboid(&mut mesh, [0.08, 0.0, 0.0], [0.72, 0.06, 0.32], ISLAND_ROCK);
    hexahedron(
        &mut mesh,
        |x, y, z| {
            if y {
                [if x { 0.8 } else { 0.15 }, 0.44, if z { 0.9 } else { 0.42 }]
            } else {
                [f32::from(u8::from(x)), 0.0, if z { 1.0 } else { 0.28 }]
            }
        },
        ISLAND_ROCK,
    );
    // The cell block on the plateau, a darker roof band on top.
    cuboid(&mut mesh, [0.46, 0.44, 0.5], [0.74, 0.53, 0.73], WALL_GREY);
    cuboid(&mut mesh, [0.48, 0.53, 0.52], [0.72, 0.56, 0.71], ROOF_DARK);
    cuboid(&mut mesh, [0.24, 0.44, 0.46], [0.38, 0.5, 0.56], WALL_WHITE);
    // Warehouses and barracks on the quay.
    cuboid(&mut mesh, [0.2, 0.06, 0.06], [0.5, 0.13, 0.18], WALL_GREY);
    cuboid(&mut mesh, [0.36, 0.06, 0.2], [0.6, 0.12, 0.27], ROOF_DARK);
    // The lighthouse: a tapered white shaft, a dark gallery and a red lamp cap.
    let tower = |low: f32, high: f32, half_low: f32, half_high: f32| {
        move |x: bool, y: bool, z: bool| {
            let half = if y { half_high } else { half_low };
            [
                0.53 + if x { half } else { -half },
                if y { high } else { low },
                0.8 + if z { half } else { -half },
            ]
        }
    };
    hexahedron(&mut mesh, tower(0.44, 0.9, 0.04, 0.025), WALL_WHITE);
    hexahedron(&mut mesh, tower(0.9, 0.93, 0.035, 0.035), ROOF_DARK);
    hexahedron(&mut mesh, tower(0.93, 1.0, 0.03, 0.008), ROOF_RED);
    // Map `(s, t)` to `(1 - t, 1 - s)`, a mirror, so each triangle's winding is swapped back.
    for (corners, _) in &mut mesh.triangles {
        for corner in corners.iter_mut() {
            *corner = [1.0 - corner[2], corner[1], 1.0 - corner[0]];
        }
        corners.swap(1, 2);
    }
    mesh
}

/// The block of nine town buildings seeded by `seed`, in a unit box.
fn town_block(seed: u32) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let mut state: u32 = seed.wrapping_mul(2_654_435_761).wrapping_add(1);
    let mut next = || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 8) as f32 / 16_777_216.0
    };
    let tall = seed.wrapping_rem(9);
    for i in 0..3u32 {
        for j in 0..3u32 {
            let index = i.wrapping_mul(3).wrapping_add(j);
            let mut x0 = i as f32 / 3.0;
            let mut x1 = (i as f32 + 1.0) / 3.0;
            let mut z0 = j as f32 / 3.0;
            let mut z1 = (j as f32 + 1.0) / 3.0;
            if i > 0 {
                x0 += 0.03;
            }
            if i < 2 {
                x1 -= 0.03;
            }
            if j > 0 {
                z0 += 0.03;
            }
            if j < 2 {
                z1 -= 0.03;
            }
            if index == tall {
                let wall = wall_paint(next());
                cuboid(&mut mesh, [x0, 0.0, z0], [x1, 1.0, z1], wall);
                continue;
            }
            let roll = next();
            if i == 1 && j == 1 && roll < 0.25 {
                continue;
            }
            let height = 0.12 + 0.33 * next();
            if next() < 0.4 {
                let mid = x0.midpoint(x1);
                let left_height = 0.12 + 0.33 * next();
                let left_wall = wall_paint(next());
                cuboid(
                    &mut mesh,
                    [x0, 0.0, z0],
                    [mid - 0.01, left_height, z1],
                    left_wall,
                );
                let right_height = 0.12 + 0.33 * next();
                let right_wall = wall_paint(next());
                cuboid(
                    &mut mesh,
                    [mid + 0.01, 0.0, z0],
                    [x1, right_height, z1],
                    right_wall,
                );
            } else {
                let wall = wall_paint(next());
                cuboid(&mut mesh, [x0, 0.0, z0], [x1, height, z1], wall);
            }
        }
    }
    mesh
}

/// The wall paint for a paint roll `roll` in `0..1`.
fn wall_paint(roll: f32) -> Paint {
    if roll < 0.5 {
        WALL_GREY
    } else if roll < 0.8 {
        WALL_TAN
    } else {
        WALL_BRICK
    }
}

/// The pylon as four leaning legs, a mast and two cross-arms, in a unit box.
fn pylon() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    for (foot, head) in PYLON_LEGS {
        let rings = [pylon_ring(foot, true), pylon_ring(head, false)];
        loft(&mut mesh, &rings, ROOF_DARK, ROOF_DARK, ROOF_DARK);
    }
    cuboid(&mut mesh, [0.44, 0.9, 0.44], [0.56, 1.0, 0.56], ROOF_DARK);
    cuboid(&mut mesh, [0.0, 0.72, 0.46], [1.0, 0.76, 0.54], ROOF_DARK);
    cuboid(&mut mesh, [0.1, 0.86, 0.46], [0.9, 0.9, 0.54], ROOF_DARK);
    mesh
}

/// The square cross-section of a pylon leg at `point`, inset by half a leg at a foot so the
/// leg's outer edge spans the box's x and z faces.
fn pylon_ring([x, y, z]: [f32; 3], foot: bool) -> [[f32; 3]; 4] {
    let half = PYLON_LEG / 2.0;
    let (x, z) = if foot {
        (
            if x < 0.5 { x + half } else { x - half },
            if z < 0.5 { z + half } else { z - half },
        )
    } else {
        (x, z)
    };
    [
        [x - half, y, z + half],
        [x + half, y, z + half],
        [x + half, y, z - half],
        [x - half, y, z - half],
    ]
}

/// The overhead cables as two dark bars along x, in a unit box.
fn wires() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.0, 0.97, 0.0], [1.0, 1.0, 0.03], ROOF_DARK);
    cuboid(&mut mesh, [0.0, 0.0, 0.97], [1.0, 0.03, 1.0], ROOF_DARK);
    mesh
}

/// The castle tower as an eight-sided drum under eight merlons, in a unit box.
fn tower_castle() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    prism(&mut mesh, (0.5, 0.5), 0.5, 0.0, 0.88, 8, WALL_GREY);
    for k in 0..8 {
        let angle = core::f32::consts::TAU * k as f32 / 8.0;
        let (sin, cos) = angle.sin_cos();
        let x = 0.5 + 0.42 * cos;
        let z = 0.5 + 0.42 * sin;
        cuboid(
            &mut mesh,
            [x - 0.06, 0.88, z - 0.06],
            [x + 0.06, 1.0, z + 0.06],
            WALL_GREY,
        );
    }
    mesh
}

/// The water tower as a tank on four legs under an eight-sided roof, in a unit box.
fn tower_water() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    prism(&mut mesh, (0.5, 0.5), 0.5, 0.6, 0.9, 8, WALL_GREY);
    cone(
        &mut mesh,
        (0.5, 0.5),
        0.5,
        0.9,
        [0.5, 1.0, 0.5],
        8,
        HANGAR_OLIVE,
    );
    for x in [0.2, 0.8] {
        for z in [0.2, 0.8] {
            cuboid(
                &mut mesh,
                [x - 0.025, 0.0, z - 0.025],
                [x + 0.025, 0.6, z + 0.025],
                ROOF_DARK,
            );
        }
    }
    mesh
}

/// The lighthouse as a low keeper's house under a shallow roof with a slim grey tower
/// at one end, a dark gallery and a white lamp cap, in a unit box.
fn lighthouse() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.0, 0.0, 0.0], [1.0, 0.045, 1.0], WALL_GREY);
    gable_roof(&mut mesh, [0.0, 0.045, 0.0], [1.0, 0.07, 1.0], WALL_BRICK);
    let tower = |low: f32, high: f32, half_low: f32, half_high: f32| {
        move |x: bool, y: bool, z: bool| {
            let half = if y { half_high } else { half_low };
            [
                0.86 + if x { half } else { -half } * 0.75,
                if y { high } else { low },
                0.88 + if z { half } else { -half } * 0.85,
            ]
        }
    };
    hexahedron(&mut mesh, tower(0.0, 0.86, 0.1, 0.09), WALL_GREY);
    hexahedron(&mut mesh, tower(0.86, 0.92, 0.1, 0.1), ROOF_DARK);
    hexahedron(&mut mesh, tower(0.92, 1.0, 0.07, 0.005), WALL_WHITE);
    mesh
}

/// A bridge tower's two red legs and three cross beams, in a unit box.
fn tower_bridge_frame() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.0, 0.0, 0.4], [0.15, 1.0, 0.6], STEEL_RED);
    cuboid(&mut mesh, [0.85, 0.0, 0.4], [1.0, 1.0, 0.6], STEEL_RED);
    for (low, high) in [(0.30, 0.34), (0.62, 0.66), (0.94, 1.0)] {
        cuboid(&mut mesh, [0.15, low, 0.42], [0.85, high, 0.58], STEEL_RED);
    }
    mesh
}

/// The bridge tower as two red legs, three cross beams and a deck plate, in a unit box.
fn tower_bridge() -> OpenModelMesh {
    let mut mesh = tower_bridge_frame();
    cuboid(&mut mesh, [0.0, 0.12, 0.0], [1.0, 0.14, 1.0], ROOF_DARK);
    mesh
}

/// The Golden Gate tower (0x0248-0x024B) as the bridge tower's legs and beams carrying the road
/// through: an 8 m deck along `z` between the legs at the game shape's height, so the bridge's
/// road pieces either side meet it rather than a plate below them.
fn tower_bridge_road() -> OpenModelMesh {
    let mut mesh = tower_bridge_frame();
    cuboid(
        &mut mesh,
        [0.25, 0.39, 0.0],
        [0.75, 0.42, 1.0],
        nature::ROADBED,
    );
    mesh
}

/// The billboard as a framed board on three legs over a foot plate, in a unit box.
fn billboard() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.0, 0.7, 0.45], [1.0, 1.0, 0.55], WALL_GREY);
    cuboid(&mut mesh, [0.0, 0.68, 0.44], [1.0, 0.7, 0.56], STEEL_RED);
    for x in [0.2, 0.5, 0.8] {
        cuboid(
            &mut mesh,
            [x - 0.02, 0.0, 0.48],
            [x + 0.02, 0.68, 0.52],
            STEEL_RED,
        );
    }
    cuboid(&mut mesh, [0.0, 0.0, 0.0], [1.0, 0.01, 1.0], ROOF_DARK);
    mesh
}

/// Appends a closed `sides`-sided prism about `(x, z)`, from `low` to `high`, on `paint`.
pub(super) fn prism(
    mesh: &mut OpenModelMesh,
    (x, z): (f32, f32),
    radius: f32,
    low: f32,
    high: f32,
    sides: usize,
    paint: Paint,
) {
    let ring = |segment: usize, y: f32| -> [f32; 3] {
        let angle = core::f32::consts::TAU * segment as f32 / sides as f32;
        let (sin, cos) = angle.sin_cos();
        [x + radius * cos, y, z + radius * sin]
    };
    let around = || (0..sides).zip((1..sides).chain(core::iter::once(0)));
    let low_centre = [x, low, z];
    let high_centre = [x, high, z];
    for (segment, next) in around() {
        let b0 = ring(segment, low);
        let b1 = ring(next, low);
        let t0 = ring(segment, high);
        let t1 = ring(next, high);
        quad(mesh, [b0, t0, t1, b1], paint);
        tri(mesh, low_centre, b0, b1, paint);
        tri(mesh, high_centre, t1, t0, paint);
    }
}

/// Appends a closed `sides`-sided cone from a ring of `radius` at `low` about `(x, z)` to
/// `apex`, its base capped, on `paint`.
fn cone(
    mesh: &mut OpenModelMesh,
    (x, z): (f32, f32),
    radius: f32,
    low: f32,
    apex: [f32; 3],
    sides: usize,
    paint: Paint,
) {
    let ring = |segment: usize| -> [f32; 3] {
        let angle = core::f32::consts::TAU * segment as f32 / sides as f32;
        let (sin, cos) = angle.sin_cos();
        [x + radius * cos, low, z + radius * sin]
    };
    let centre = [x, low, z];
    for (segment, next) in (0..sides).zip((1..sides).chain(core::iter::once(0))) {
        let b0 = ring(segment);
        let b1 = ring(next);
        tri(mesh, b0, apex, b1, paint);
        tri(mesh, centre, b0, b1, paint);
    }
}

/// Appends a closed loft through `rings`, each four corners counter-clockwise about `+z`: sides
/// on `side`, top on `top`, and both ends on `end`.
pub(super) fn loft(
    mesh: &mut OpenModelMesh,
    rings: &[[[f32; 3]; 4]],
    side: Paint,
    top: Paint,
    end: Paint,
) {
    for (back, front) in rings.iter().zip(rings.iter().skip(1)) {
        for (i, (((&b, &b_next), &f), &f_next)) in back
            .iter()
            .zip(back.iter().cycle().skip(1))
            .zip(front)
            .zip(front.iter().cycle().skip(1))
            .enumerate()
        {
            let paint = if i == 2 { top } else { side };
            quad(mesh, [b, b_next, f_next, f], paint);
        }
    }
    if let (Some(&[fbl, fbr, ftr, ftl]), Some(&[lbl, lbr, ltr, ltl])) =
        (rings.first(), rings.last())
    {
        quad(mesh, [fbl, ftl, ftr, fbr], end);
        quad(mesh, [lbl, lbr, ltr, ltl], end);
    }
}

/// Appends the envelope's 12 gores and its bottom cap, gore `k` red when even and cream when odd.
fn push_envelope(mesh: &mut OpenModelMesh) {
    let ring = |k: usize, y: f32, radius: f32| -> [f32; 3] {
        let angle = core::f32::consts::TAU * k as f32 / GORES as f32;
        let (sin, cos) = angle.sin_cos();
        [0.5 + radius * cos, y, 0.5 + radius * sin]
    };
    let gores = || (0..GORES).zip((1..GORES).chain(core::iter::once(0)));
    for (&(back_y, back_radius), &(front_y, front_radius)) in RINGS.iter().zip(RINGS.iter().skip(1))
    {
        for (k, next) in gores() {
            let paint = if k.is_multiple_of(2) { TAIL } else { CREAM };
            let b0 = ring(k, back_y, back_radius);
            let b1 = ring(next, back_y, back_radius);
            let f0 = ring(k, front_y, front_radius);
            let f1 = ring(next, front_y, front_radius);
            if back_radius < f32::EPSILON {
                // The top ring is a point, so only the quad's lower triangle has area.
                tri(mesh, b0, f1, f0, paint);
            } else {
                tri(mesh, b0, b1, f1, paint);
                tri(mesh, b0, f1, f0, paint);
            }
        }
    }
    if let Some(&(cap_y, cap_radius)) = RINGS.last() {
        let centre = [0.5, cap_y, 0.5];
        for (k, next) in gores() {
            let paint = if k.is_multiple_of(2) { TAIL } else { CREAM };
            tri(
                mesh,
                centre,
                ring(k, cap_y, cap_radius),
                ring(next, cap_y, cap_radius),
                paint,
            );
        }
    }
}

/// The squared area of `a`-`b`-`c`: zero when the corners are collinear.
pub(super) fn area_squared([a, b, c]: [[f32; 3]; 3]) -> f32 {
    let [ax, ay, az] = a;
    let [bx, by, bz] = b;
    let [cx, cy, cz] = c;
    let [ux, uy, uz] = [bx - ax, by - ay, bz - az];
    let [vx, vy, vz] = [cx - ax, cy - ay, cz - az];
    let [nx, ny, nz] = [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx];
    nx * nx + ny * ny + nz * nz
}

/// Appends `a`-`b`-`c` wound outward, coloured on `paint` by its unit normal.
pub(super) fn tri(mesh: &mut OpenModelMesh, a: [f32; 3], b: [f32; 3], c: [f32; 3], paint: Paint) {
    let [ax, ay, az] = a;
    let [bx, by, bz] = b;
    let [cx, cy, cz] = c;
    let [ux, uy, uz] = [bx - ax, by - ay, bz - az];
    let [vx, vy, vz] = [cx - ax, cy - ay, cz - az];
    let [nx, ny, nz] = [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx];
    let len = (nx * nx + ny * ny + nz * nz).sqrt();
    let normal = [nx / len, ny / len, nz / len];
    mesh.triangles.push(([a, b, c], shade(normal, paint)));
}

/// Appends the nonzero-area triangles of `corners` on `paint`.
pub(super) fn quad(mesh: &mut OpenModelMesh, corners: [[f32; 3]; 4], paint: Paint) {
    let [a, b, c, d] = corners;
    for [x, y, z] in [[a, b, c], [a, c, d]] {
        if area_squared([x, y, z]) > 0.0 {
            tri(mesh, x, y, z, paint);
        }
    }
}

/// Appends the 12 outward triangles of the box `min..max` on `paint`.
pub(super) fn cuboid(mesh: &mut OpenModelMesh, min: [f32; 3], max: [f32; 3], paint: Paint) {
    let [x0, y0, z0] = min;
    let [x1, y1, z1] = max;
    for corners in [
        [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]],
        [[x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]],
        [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]],
        [[x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]],
        [[x0, y0, z0], [x0, y1, z0], [x1, y1, z0], [x1, y0, z0]],
        [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]],
    ] {
        quad(mesh, corners, paint);
    }
}

/// A park bench: a seat, a backrest and two end frames, all in one wood tone (#2090).
fn bench_wood() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.0, 0.42, 0.0], [1.0, 0.52, 0.45], WALL_TAN);
    cuboid(&mut mesh, [0.0, 0.52, 0.0], [1.0, 0.95, 0.1], WALL_TAN);
    cuboid(&mut mesh, [0.0, 0.0, 0.0], [0.08, 0.42, 0.45], ROOF_DARK);
    cuboid(&mut mesh, [0.92, 0.0, 0.0], [1.0, 0.42, 0.45], ROOF_DARK);
    mesh
}

/// A dark wheelie bin: a tall body with a slightly wider lid (#2090).
fn bin_trash() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.1, 0.0, 0.1], [0.9, 0.9, 0.9], ROOF_DARK);
    cuboid(&mut mesh, [0.05, 0.9, 0.05], [0.95, 1.0, 0.95], WALL_GREY);
    mesh
}

/// An open trough: a floor and four low walls around it (#2090).
fn trough() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.0, 0.0, 0.0], [1.0, 0.2, 1.0], WALL_GREY);
    cuboid(&mut mesh, [0.0, 0.2, 0.0], [1.0, 0.5, 0.1], WALL_GREY);
    cuboid(&mut mesh, [0.0, 0.2, 0.9], [1.0, 0.5, 1.0], WALL_GREY);
    cuboid(&mut mesh, [0.0, 0.2, 0.1], [0.1, 0.5, 0.9], WALL_GREY);
    cuboid(&mut mesh, [0.9, 0.2, 0.1], [1.0, 0.5, 0.9], WALL_GREY);
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plate_outline_is_an_open_frame() {
        let mesh = generator_mesh("plate:outline").expect("a known generator");
        let corners = || mesh.triangles.iter().flat_map(|(c, _)| c.iter());
        for axis in 0..3 {
            let low = corners().map(|c| c[axis]).fold(f32::MAX, f32::min);
            let high = corners().map(|c| c[axis]).fold(f32::MIN, f32::max);
            assert!(low.abs() < 1e-5 && (high - 1.0).abs() < 1e-5, "axis {axis}");
        }
        for face in [
            [0.5, 0.5, 0.0],
            [0.5, 0.5, 1.0],
            [0.5, 0.0, 0.5],
            [0.5, 1.0, 0.5],
            [0.0, 0.5, 0.5],
            [1.0, 0.5, 0.5],
        ] {
            for (vertices, _) in &mesh.triangles {
                let n = vertices.len() as f32;
                let centroid: [f32; 3] =
                    core::array::from_fn(|a| vertices.iter().map(|v| v[a]).sum::<f32>() / n);
                let distance = (0..3)
                    .map(|a| (centroid[a] - face[a]).powi(2))
                    .sum::<f32>()
                    .sqrt();
                assert!(distance > 0.1, "a triangle covers the face centre {face:?}");
            }
        }
    }

    #[test]
    fn the_sphere_and_plate_fill_the_unit_box() {
        for name in ["sphere", "plate"] {
            let mesh = generator_mesh(name).expect("a known generator");
            let corners = || mesh.triangles.iter().flat_map(|(c, _)| c.iter());
            for axis in 0..3 {
                let low = corners().map(|c| c[axis]).fold(f32::MAX, f32::min);
                let high = corners().map(|c| c[axis]).fold(f32::MIN, f32::max);
                assert!(
                    low.abs() < 1e-5 && (high - 1.0).abs() < 1e-5,
                    "{name} axis {axis}"
                );
            }
        }
        let sphere = generator_mesh("sphere").expect("sphere");
        let (corners, _) = &sphere.triangles[1];
        let distance = corners[0]
            .iter()
            .map(|v| (v - 0.5) * (v - 0.5))
            .sum::<f32>()
            .sqrt();
        assert!((distance - 0.5).abs() < 1e-5);
    }

    #[test]
    fn the_egg_mesh_is_unchanged() {
        // Pinned from egg() before lat_long_sphere was factored out.
        let egg = egg();
        assert_eq!(egg.triangles.len(), 80);
        let (corners, paint) = &egg.triangles[0];
        assert_eq!(*paint, 62, "the cream palette index");
        let expected = [
            [0.5, 1.0, 0.5],
            [0.676_776_65, 0.933_012_7, 0.676_776_65],
            [0.75, 0.933_012_7, 0.5],
        ];
        for (corner, want) in corners.iter().zip(expected) {
            for (value, want) in corner.iter().zip(want) {
                assert!((value - want).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn every_generator_gives_a_mesh_in_the_unit_box() {
        for &name in GENERATORS.iter().chain(LETTER_NAMES) {
            let mesh = generator_mesh(name).expect("a known generator has a mesh");
            let least = match name {
                "blank" => 0,
                _ if nature::FLAT.contains(&name)
                    || dock::FLAT.contains(&name)
                    || flat_plan::FLAT.contains(&name) =>
                {
                    1
                }
                _ => 12,
            };
            assert!(
                mesh.triangles.len() >= least,
                "{name} has at least {least} triangles: a ground piece one, a solid one a box's 12"
            );
            assert_eq!(mesh.yaw_quarters, 0, "{name} has no yaw quarters");
            for (corners, _) in &mesh.triangles {
                for corner in corners {
                    for value in corner {
                        assert!(
                            (-1e-5..=1.0 + 1e-5).contains(value),
                            "{name}: {corner:?} lies in the unit box"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn the_tandem_helicopter_turns_two_upright_rotors_fore_and_aft() {
        let mesh = generator_mesh("helicopter:tandem").expect("tandem helicopter");
        let hubs: Vec<[f32; 3]> = mesh.parts.iter().map(|p| p.pivot).collect();
        assert_eq!(hubs.len(), 2, "two rotors and no tail rotor");
        assert!(
            mesh.parts
                .iter()
                .all(|p| (p.axis[1] + 1.0).abs() < 1e-6 && p.operand == PROPELLER_OPERAND)
        );
        assert!(
            hubs[0][2] < 0.5 && hubs[1][2] > 0.5,
            "one aft, one forward: {hubs:?}"
        );
    }

    #[test]
    fn an_unknown_generator_has_no_mesh() {
        assert!(generator_mesh("nope").is_none());
    }

    #[test]
    fn building_generators_fill_the_unit_box() {
        let names = [
            "building:flat:grey",
            "building:flat:tan",
            "building:flat:brick",
            "building:gable:grey",
            "building:gable:tan",
            "building:gable:brick",
            "hangar:truss:olive",
            "hangar:truss:grey",
            "hangar:truss:blue",
            "hangar:open:grey",
            "tower:control",
            "church",
            "lot:church",
            "lot:fire_hall",
            "lot:house",
            "lot:house:2",
            "landmark:alcatraz",
            "building:tower:grey",
            "building:tower:tan",
            "town_block:0",
            "town_block:1",
            "town_block:2",
            "town_block:3",
            "town_block:4",
            "town_block:5",
            "town_block:6",
            "town_block:7",
            "pylon",
            "wires",
            "tower:castle",
            "tower:water",
            "lighthouse",
            "tower:bridge",
            "tower:bridge:road",
            "billboard",
        ];
        for name in names {
            let mesh = generator_mesh(name).expect("a known building has a mesh");
            let mut min = [f32::INFINITY; 3];
            let mut max = [f32::NEG_INFINITY; 3];
            for (corners, _) in &mesh.triangles {
                for corner in corners {
                    for (axis, &value) in corner.iter().enumerate() {
                        min[axis] = min[axis].min(value);
                        max[axis] = max[axis].max(value);
                    }
                }
            }
            for (&lo, &hi) in min.iter().zip(&max) {
                assert!(lo.abs() <= 1e-5, "{name}: min {lo} is zero");
                assert!((hi - 1.0).abs() <= 1e-5, "{name}: max {hi} is one");
            }
        }
    }

    /// Whether `index` lies on `paint`'s ramp.
    fn on_ramp(index: u8, paint: Paint) -> bool {
        (paint.base.saturating_add(paint.dim)..=paint.base.saturating_add(paint.bright))
            .contains(&index)
    }

    #[test]
    fn the_chimney_is_red_at_both_ends_and_white_between() {
        let mesh = generator_mesh("tower:chimney").expect("chimney");
        let paints_between = |low: f32, high: f32| -> Vec<u8> {
            mesh.triangles
                .iter()
                .filter(|(corners, _)| {
                    corners
                        .iter()
                        .all(|c| c[1] >= low - 1e-5 && c[1] <= high + 1e-5)
                })
                .map(|(_, paint)| *paint)
                .collect()
        };
        assert!(
            paints_between(0.0, 0.2)
                .iter()
                .any(|&p| on_ramp(p, STEEL_RED))
        );
        assert!(
            paints_between(0.8, 1.0)
                .iter()
                .any(|&p| on_ramp(p, STEEL_RED))
        );
        assert!(
            paints_between(0.2, 0.8)
                .iter()
                .all(|&p| on_ramp(p, CHIMNEY_CONCRETE))
        );
        assert!(!paints_between(0.2, 0.8).is_empty());
    }

    #[test]
    fn the_transformer_has_four_conductors_and_nothing_dark() {
        let mesh = generator_mesh("transformer").expect("transformer");
        assert!(
            mesh.triangles
                .iter()
                .all(|(_, paint)| !on_ramp(*paint, ROOF_DARK))
        );
        let high = mesh
            .triangles
            .iter()
            .filter(|(corners, _)| corners.iter().any(|c| c[1] > 0.95))
            .count();
        assert!(
            high >= 4 * 4,
            "four conductors reach the top: {high} triangles"
        );
    }

    #[test]
    fn the_lattice_pylon_is_long_in_x_and_never_dark() {
        let mesh = generator_mesh("pylon:lattice").expect("lattice pylon");
        let (mut x, mut z) = (
            (f32::INFINITY, f32::NEG_INFINITY),
            (f32::INFINITY, f32::NEG_INFINITY),
        );
        for (corners, paint) in &mesh.triangles {
            assert!(!on_ramp(*paint, ROOF_DARK), "no dark triangle");
            for c in corners {
                x = (x.0.min(c[0]), x.1.max(c[0]));
                z = (z.0.min(c[2]), z.1.max(c[2]));
            }
        }
        assert!(
            x.1 - x.0 > z.1 - z.0,
            "x extent {x:?} exceeds z extent {z:?}"
        );
    }

    #[test]
    fn town_blocks_differ_by_seed() {
        let zero = generator_mesh("town_block:0").expect("block 0 has a mesh");
        let one = generator_mesh("town_block:1").expect("block 1 has a mesh");
        assert_ne!(zero.triangles, one.triangles, "the blocks differ");
        assert!(
            generator_mesh("town_block:8").is_none(),
            "seed 8 has no block"
        );
    }

    #[test]
    fn a_letter_fills_only_its_glyph() {
        let mesh = generator_mesh("letter:I").expect("I has a mesh");
        assert_eq!(
            mesh.triangles.len(),
            84,
            "I is 7 merged boxes of 12 triangles"
        );
    }

    #[test]
    fn bird_wings_flap_on_word_0x1a() {
        let mesh = generator_mesh("bird").expect("bird has a mesh");
        assert_eq!(mesh.parts.len(), 2, "bird has one part per wing");
        for part in &mesh.parts {
            assert_eq!(part.operand, 0x1A, "a wing turns on word 0x1A");
            assert!(
                part.triangles.start < part.triangles.end,
                "a wing has triangles"
            );
            assert!(
                part.triangles.end <= mesh.triangles.len(),
                "a wing's triangles lie in the mesh"
            );
        }
        assert_ne!(
            mesh.parts[0].axis, mesh.parts[1].axis,
            "the wings turn opposite ways"
        );
        assert_eq!(
            mesh.parts[0].axis.map(|value| -value),
            mesh.parts[1].axis,
            "the wings' axes are opposite"
        );
    }

    #[test]
    fn the_church_lot_has_a_spire_and_a_full_lawn() {
        let mesh = generator_mesh("lot:church").expect("the church lot has a mesh");
        let corners = || {
            mesh.triangles
                .iter()
                .flat_map(|(corners, _)| corners.iter())
        };
        assert!(
            corners().any(|c| c[1] >= 0.99),
            "the spire reaches the box top"
        );
        for (x, z) in [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)] {
            assert!(
                corners().any(|c| (c[0] - x).abs() < 1e-6 && (c[2] - z).abs() < 1e-6),
                "the lawn reaches the corner ({x}, {z})"
            );
        }
    }

    #[test]
    fn the_fire_hall_doors_face_the_lots_minus_x_edge_under_a_spire() {
        let mesh = generator_mesh("lot:fire_hall").expect("the fire hall has a mesh");
        let corners = || {
            mesh.triangles
                .iter()
                .flat_map(|(corners, _)| corners.iter())
        };
        assert!(
            corners().any(|c| c[1] >= 0.99 && c[0] < 0.5),
            "the spire reaches the box top on the hall's half"
        );
        assert!(
            corners().filter(|c| c[0] == 0.0 && c[1] > 0.3).count() >= 3 * 4,
            "three doors stand on the -x edge"
        );
    }

    #[test]
    fn the_alcatraz_lighthouse_is_the_highest_point() {
        let mesh = generator_mesh("landmark:alcatraz").expect("alcatraz has a mesh");
        let top = mesh
            .triangles
            .iter()
            .flat_map(|(corners, _)| corners.iter())
            .max_by(|a, b| a[1].total_cmp(&b[1]))
            .expect("the mesh has corners");
        assert!((top[1] - 1.0).abs() < 1e-5, "the lamp reaches the box top");
        assert!(
            (top[0] - 0.2).abs() < 0.05 && (top[2] - 0.47).abs() < 0.05,
            "the highest corner {top:?} is the lighthouse's"
        );
    }

    #[test]
    fn blank_draws_no_triangles() {
        let mesh = generator_mesh("blank").expect("blank is a generator");
        assert!(mesh.triangles.is_empty());
    }

    #[test]
    fn every_generator_triangle_has_area() {
        for &name in GENERATORS.iter().chain(LETTER_NAMES) {
            let mesh = generator_mesh(name).expect("a known generator has a mesh");
            for (corners, _) in &mesh.triangles {
                assert!(
                    area_squared(*corners) > 0.0,
                    "{name}: {corners:?} has nonzero area"
                );
            }
        }
    }

    #[test]
    fn every_generator_is_closed() {
        use std::collections::BTreeMap;

        // Ground pieces are one-sided quads on the ground, not closed; so is the palm strip's.
        // A round tree's clumps lose the faces hidden inside their neighbours.
        for &name in GENERATORS.iter().chain(LETTER_NAMES).filter(|name| {
            !nature::FLAT.contains(name)
                && !dock::FLAT.contains(name)
                && !flat_plan::FLAT.contains(name)
                && **name != "strip:palms"
                && !name.starts_with("tree:lowpoly:round")
                && !name.starts_with("tree:lowpoly:edge")
        }) {
            let mesh = generator_mesh(name).expect("a known generator has a mesh");
            let mut edges = BTreeMap::new();
            for (corners, _) in &mesh.triangles {
                let [a, b, c] = *corners;
                let [a, b, c] = [round_corner(a), round_corner(b), round_corner(c)];
                for (start, end) in [(a, b), (b, c), (c, a)] {
                    let edge = if start < end {
                        (start, end)
                    } else {
                        (end, start)
                    };
                    let count = edges.entry(edge).or_insert(0u32);
                    *count = count.saturating_add(1);
                }
            }
            for (edge, count) in edges {
                assert!(
                    count.is_multiple_of(2),
                    "{name}: edge {edge:?} borders {count} triangles"
                );
            }
        }
    }

    /// `corner` on the 1e-4 grid, as an integer triple.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a unit-box coordinate times 1e4 rounds into an i32"
    )]
    fn round_corner(corner: [f32; 3]) -> [i32; 3] {
        corner.map(|value| (value * 10_000.0).round() as i32)
    }
}
