//! Flat ground plans (issues #2298-#2306): families of ground tiles, each drawn by painting areas
//! and markings onto a [`Canvas`] in layers. A tile's edge crossings, where its colours meet each
//! side, sit where the original's do, so tiles laid side by side line up.
//!
//! A later layer cuts its outline out of the layers under it, so the mesh is tiled: no two of its
//! faces share a point of the plane, and nothing fights for depth.

use super::{OpenModelMesh, Paint, cuboid, gable_roof, tri};

mod air;
mod airfield;
mod curve;
mod runway_glyphs;

#[cfg(test)]
/// Every name of this module's families that a prop row draws, or a test pins.
pub(super) const FLAT: &[&str] = &[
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
    "flat:air:white@0-18,0-48:white@30-48,0-48",
    "flat:air:white@0-48,0-4:white@0-48,9-13:white@0-48,18-22:white@0-48,26-30:white@0-48,35-39:white@0-48,44-48",
    "flat:plan:apron@0-24,0-48:tar@24-48,0-48:apron@o24-46,4-20:tar@o8-20,1-13:tar@14,13-14,24~1:tar@2-6,10-30:tar@22-26,10-22:grass@23-25,12-20:tar@2-22,32-46",
    "flat:plan:concrete@0-48,0-48:mark@4,16-44,16:mark@4,32-44,32:mark@4,8-4,16:mark@4,32-4,40:mark@8,8-8,16:mark@8,32-8,40:mark@12,8-12,16:mark@12,32-12,40:mark@16,8-16,16:mark@16,32-16,40:mark@20,8-20,16:mark@20,32-20,40:mark@24,8-24,16:mark@24,32-24,40:mark@28,8-28,16:mark@28,32-28,40:mark@32,8-32,16:mark@32,32-32,40:mark@36,8-36,16:mark@36,32-36,40:mark@40,8-40,16:mark@40,32-40,40:mark@44,8-44,16:mark@44,32-44,40",
    "flat:plan:concrete@0-48,0-48:pale@6-18,6-42:pale@30-42,6-42",
    "flat:plan:dirt@0-48,0-48:dash@1,1-47,47:dash@47,1-1,47",
    "flat:plan:field@0-48,0-48:none@p0,0/3,0/0,3:clay@2-26,2-26:field@6-20,6-20:clay@v13,13,2,2:white@4-6,4-6:white@19-21,3-5:white@19-21,19-21:white@3-5,19-21",
    "flat:plan:field@0-48,0-48:pale@0-48,0-22:grey@21-27,0-4:red@2-6,4-15:red@10-38,17-25:red@17-31,15-17:clay@o4-44,26-44:field@o8-40,30-40",
    "flat:plan:field@0-48,0-48:pale@6-42,6-42:roof@p6,42/12,36/36,36/42,42:red@9-10,19-24:earth@12-36,12-36:khaki@p12,16/16,12/36,32/32,36:water@p22,13/28,14/30,22/30,30/26,33/22,28/21,20",
    "flat:plan:field@0-48,0-48:pale@6-42,6-42:roof@p6,42/12,36/36,36/42,42:red@9-10,19-24:sand@12-18,12-36:cyan@18-36,12-36",
    "flat:plan:field@0-48,0-48:pale@6-42,6-42:roof@p6,42/12,36/36,36/42,42:red@9-10,19-24:sand@12-18,12-36:cyan@18-36,12-36:water@12-16,22-25",
    "flat:plan:field@p0,0/14,3/27,10/37,20/42,32/38,48/33,48/20,40/8,27/2,13:grey@30,30-48,30~2:sand@o15-33,20-38:water@o16-32,21-37",
    "flat:plan:grass@0-48,0-48:path@24-25,0-24:path@0-48,23-26:path@p24,24/27,24/3,48/0,48:path@33-39,21-27",
    "flat:plan:grey@0,48-4,40-12,34-24,32-48,32~1:grey@48,0-27,0-12,3-0,8~1",
    "flat:plan:grey@0-48,0-48:concrete@18-48,0-48:grey@33-48,0-24:pale@6-12,18-24:pale@6-12,30-42",
    "flat:plan:grey@0-48,0-48:none@p0,16/48,24/0,32:edge@0,2-48,2:edge@0,46-48,46:mark@0,8-36,14-48,18:mark@0,40-36,34-48,30:edge@0,14-44,23:edge@0,34-44,25",
    "flat:plan:grey@48,0-40,8-30,14-16,16-0,16~1:grey@0,48-21,48-34,46-48,40~1",
    "flat:curve:top-to-bottom",
    "flat:curve:top-to-bottom:lines",
    "flat:curve:top-to-corner",
    "flat:curve:top-to-corner:lines",
    "flat:curve:side-to-bottom",
    "flat:curve:side-to-bottom:lines",
    "flat:plan:grey@p0,0/29,0/48,48/19,48:edge@3,0-22,48:edge@25,0-44,48:dash@14,0-33,48",
    "flat:plan:grey@p0,0/4,0/14,48/9,48:grey@p44,0/48,0/26,48/20,48",
    "flat:plan:grey@p0,0/48,0/48,12/43,24/39,30/29,36/19,36/10,30/5,24/0,12:grey@10-19,30-48:field@p10,0/38,0/39,8/36,16/30,22/24,25/18,22/12,16/9,8:edge@11,30-11,48:edge@18,30-18,48:dash@14,31-14,48",
    "flat:plan:grey@p0,0/48,0/48,48/30,30/36,24/42,6/24,12/18,18:none@p24,3/42,3/24,9:none@p45,6/45,24/39,24",
    "flat:plan:grey@p0,12/15,12/12,6/20,0/48,48/36,48/8,24/0,24",
    "flat:plan:grey@p0,32/48,0/12,48/0,48",
    "flat:curve:top-to-corner:mirror:lines",
    "flat:plan:grey@p0,8/29,8/43,0/48,16/10,48/5,32/10,24/0,24",
    "flat:plan:grey@p29,24/48,0/48,30:none@p48,18/48,30/40,26:grey@p0,48/48,48/48,30/40,24/19,24/10,30/5,36:grey@10-19,0-30:field@p10,48/38,48/39,40/36,32/30,26/24,23/18,26/12,32/9,40:edge@11,0-11,24:edge@18,0-18,24:dash@14,0-14,24:dash@48,9-34,27:edge@48,2-30,25:edge@48,17-38,29",
    "flat:plan:paint@t8/3/0-48,0-48",
    "flat:plan:pale@0-48,0-48:field@p8,8/48,8/48,48/1,48/8,40:dark@p38,8/48,0/48,48:grass@p24,24/36,40/12,40:dirt@8-16,8-16:paint@9-10,9-10:paint@14-15,9-10:paint@9-10,14-15:paint@14-15,14-15",
    "flat:plan:sand@0-48,0-48:dune@p24,0/48,0/36,48/24,48:sand@p36,48/48,48/42,36",
    "flat:plan:tar@0-48,0-48:rust@0-1,9-39*16+3",
    "flat:plan:tar@0-48,0-48:rust@0-1,9-39*16+3:rail@0-48,12-13:rail@0-48,35-36",
    "flat:tile:field:water@96-156:sand@84-96+156-180",
    "flat:tile:field:water@96-156:sand@84-96+156-180:j1",
    "flat:tile:grey:none@12-36+108-132",
];

/// One palette index on every face (`[I3]`): ground pieces are unshaded.
const fn flat_paint(index: u8) -> Paint {
    Paint {
        base: index,
        dim: 0,
        bright: 0,
    }
}

const ASPHALT: Paint = flat_paint(38);
const MARKING: Paint = flat_paint(63);
const LAWN: Paint = flat_paint(196);

/// The named ground colours of this module's families, in the island palette (`[I3]`).
const COLOURS: &[(&str, Paint)] = &[
    ("grey", ASPHALT),
    ("sand", flat_paint(88)),
    ("lawn", LAWN),
    ("field", flat_paint(194)),
    ("water", flat_paint(208)),
    ("olive", flat_paint(178)),
    ("dark", flat_paint(193)),
    // Pinkish beige, a dusty grey-green, light and dark brown earth, brown-olive, yellow-olive and
    // navy water, picked from pictures of the shapes.
    ("beige", flat_paint(151)),
    ("sage", flat_paint(121)),
    ("dirt", flat_paint(72)),
    ("earth", flat_paint(105)),
    ("moss", flat_paint(114)),
    ("khaki", flat_paint(177)),
    ("navy", flat_paint(205)),
    ("cyan", flat_paint(224)),
    // Airfield greys and roofs: a lighter apron, pale pads, hangar roofs, red brick, brown
    // earth and slate blue.
    ("apron", flat_paint(39)),
    ("pale", flat_paint(48)),
    ("roof", flat_paint(45)),
    ("red", flat_paint(22)),
    ("brown", flat_paint(145)),
    ("slate", flat_paint(153)),
    // Lots, rails, parks and painted markings: concrete, dark tarmac, rust-brown ties, steel
    // rails, park grass, pale paths, red clay, white and grey paint and dune sand.
    ("concrete", flat_paint(43)),
    ("tar", flat_paint(11)),
    ("rust", flat_paint(132)),
    ("rail", flat_paint(40)),
    ("grass", flat_paint(197)),
    ("path", flat_paint(165)),
    ("clay", flat_paint(134)),
    ("white", flat_paint(62)),
    ("paint", flat_paint(52)),
    ("dune", flat_paint(82)),
];

/// The paint of colour `name`, if it is one of [`COLOURS`].
fn colour(name: &str) -> Option<Paint> {
    COLOURS
        .iter()
        .find(|(known, _)| *known == name)
        .map(|&(_, paint)| paint)
}

/// The mesh of generator `name` from this module, if it is one.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    if let Some(rest) = name.strip_prefix("ground:") {
        return ground_solid(rest);
    }
    let parts: Vec<&str> = name.strip_prefix("flat:")?.split(':').collect();
    let canvas = match parts.as_slice() {
        ["fill", c] => Canvas::filled(colour(c)?),
        ["cut", c, corners @ ..] => cut(colour(c)?, corners)?,
        ["disc", c] => disc(colour(c)?),
        ["tile", base, layers @ ..] => tile(base, layers)?,
        ["link", style, mouths @ ..] => link(RoadStyle::parse(style)?, mouths)?,
        ["apron", kind, size, count] => airfield::apron(kind, size, count)?,
        ["spur", size, hold, base, layers @ ..] => airfield::spur(size, hold, tile(base, layers)?)?,
        ["windsock", size] => airfield::windsock(size)?,
        ["air" | "plan", pieces @ ..] => air::compound(pieces)?,
        ["curve", rest @ ..] => {
            let plan = curve::pieces(rest)?;
            let pieces: Vec<&str> = plan.split(':').collect();
            air::compound(&pieces)?
        }
        _ => return None,
    };
    Some(canvas.into_mesh())
}

/// `text` as a fraction, read as a whole percent from 0 to 100.
fn percent(text: &str) -> Option<f32> {
    let value: u8 = text.parse().ok()?;
    (value <= 100).then(|| f32::from(value) / 100.0)
}

/// A corner's cut, `N` (`N` percent along both edges) or `NxM` (along `x`, then along `z`).
fn cut_size(text: &str) -> Option<[f32; 2]> {
    match text.split_once('x') {
        Some((x, z)) => Some([percent(x)?, percent(z)?]),
        None => percent(text).map(|both| [both, both]),
    }
}

/// The square with each corner cut off straight: `corners` gives the cuts of `(0, 0)`, `(1, 0)`,
/// `(1, 1)` and `(0, 1)` in turn, so one full cut leaves a triangle and two leave a strip.
fn cut(paint: Paint, corners: &[&str]) -> Option<Canvas> {
    let [a, b, c, d] = corners else {
        return None;
    };
    let cuts = [cut_size(a)?, cut_size(b)?, cut_size(c)?, cut_size(d)?];
    let square = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let mut outline = Vec::new();
    for (i, (&[x, z], &[cx, cz])) in square.iter().zip(&cuts).enumerate() {
        if cx == 0.0 || cz == 0.0 {
            outline.push([x, z]);
            continue;
        }
        // The cut's ends on the corner's two edges, toward the square's inside.
        let on_x = [if x == 0.0 { cx } else { 1.0 - cx }, z];
        let on_z = [x, if z == 0.0 { cz } else { 1.0 - cz }];
        // The outline meets corners 0 and 2 along an edge of constant x, 1 and 3 along one of z.
        if i % 2 == 0 {
            outline.extend([on_z, on_x]);
        } else {
            outline.extend([on_x, on_z]);
        }
    }
    let mut canvas = Canvas::blank();
    canvas.polygon(&outline, paint);
    Some(canvas)
}

/// A round patch filling the square.
fn disc(paint: Paint) -> Canvas {
    let ring: Vec<[f32; 2]> = (0..32u8)
        .map(|i| {
            let angle = core::f32::consts::TAU * f32::from(i) / 32.0;
            let (sin, cos) = angle.sin_cos();
            [0.5 + 0.5 * cos, 0.5 + 0.5 * sin]
        })
        .collect();
    let mut canvas = Canvas::blank();
    canvas.polygon(&ring, paint);
    canvas
}

/// A tile drawn from where its colours meet its edge: `base` (a colour, or `none` for bare
/// ground) fills it, then each `layers` entry `<colour>@<spans>` paints the area its spans of the
/// perimeter enclose, the spans `a-b` joined by `+` in 48ths of a side round the perimeter (`0`
/// at `(0, 0)`, `48` at `(1, 0)`, `96` at `(1, 1)`, `144` at `(0, 1)`, past `192` wrapping
/// round); colour `none` cuts its area back to bare ground. The edges therefore meet a
/// neighbour's wherever both use the same spans; inside, each area's sides run straight between
/// its spans (dented in where they would run along a side, so that stretch stays bare), zigzagged
/// with a last `j<seed>`, and an area of one span on one side reaches in to a
/// point a third as far as its chord is long, or as a strip `d` 48ths deep when written `a-b~d`.
/// A band of two spans written `<colour>@<a-b>+<c-d>/<style>` is marked down its middle as a
/// road in [`RoadStyle`] `style`.
fn tile(base: &str, layers: &[&str]) -> Option<Canvas> {
    let (seed, layers) = match layers.split_last() {
        Some((last, rest)) if last.starts_with('j') => (Some(last.get(1..)?.parse().ok()?), rest),
        _ => (None, layers),
    };
    let mut canvas = if base == "none" {
        Canvas::blank()
    } else {
        Canvas::filled(colour(base)?)
    };
    let mut roads = Vec::new();
    for layer in layers {
        let (name, spans) = layer.split_once('@')?;
        let (spans, style) = match spans.split_once('/') {
            Some((spans, style)) => (spans, Some(RoadStyle::parse(style)?)),
            None => (spans, None),
        };
        let paint = if name == "none" {
            None
        } else {
            Some(colour(name)?)
        };
        let mut spans: Vec<&str> = spans.split('+').collect();
        spans.sort_by_key(|text| {
            text.split_once('-')
                .and_then(|(a, _)| a.parse::<u16>().ok())
                .unwrap_or(0)
                % 192
        });
        let mut depth = None;
        let mut texts = Vec::with_capacity(spans.len());
        for text in spans {
            let (text, deep) = match text.split_once('~') {
                Some((text, deep)) => (text, Some(deep.parse::<u16>().ok()?)),
                None => (text, None),
            };
            depth = depth.or(deep);
            texts.push(text);
        }
        let mouths = texts.into_iter().map(span).collect::<Option<Vec<_>>>()?;
        if let Some(style) = style {
            // A marked band runs from the middle of its first span to that of its second.
            let [from, to] = mouths.as_slice() else {
                return None;
            };
            let line = [chord_middle(from)?, chord_middle(to)?];
            let [a, b] = line;
            let half = across(from, a, b)?.min(across(to, a, b)?);
            roads.push((line, half, style));
        }
        let mut outline: Vec<[f32; 2]> = Vec::new();
        let count = mouths.len();
        for (i, mouth) in mouths.iter().enumerate() {
            outline.extend_from_slice(mouth);
            let next = mouths.get(i.wrapping_add(1)).or_else(|| mouths.first());
            if let (Some(&from), Some(&to)) = (mouth.last(), next.and_then(|m| m.first())) {
                if along_a_side(from, to) {
                    if count > 1 || mouth.len() > 2 {
                        // A bare stretch of edge: dent in so the area leaves it.
                        outline.extend(stub_at(&[from, to], from_to(from, to) / 3.0));
                    }
                } else if let Some(seed) = seed {
                    outline.extend(zigzag(from, to, seed));
                }
            }
        }
        if count == 0 {
            return None;
        }
        match (mouths.as_slice(), outline.as_slice(), depth) {
            ([mouth], _, Some(depth)) => {
                // One span with a depth reaches in as a strip that deep.
                let inner = stub_by(mouth, f32::from(depth) / 48.0)?;
                outline.extend(inner.into_iter().rev());
            }
            ([mouth], [first, .., last], None) if mouth.len() == 2 => {
                // One span alone on one side reaches in to a point a third as far as its chord
                // is long.
                let (dx, dz) = (last[0] - first[0], last[1] - first[1]);
                let depth = dx.hypot(dz) / 3.0;
                if let Some(inner) = stub_at(mouth, depth) {
                    outline.push(inner);
                }
            }
            (_, _, Some(_)) => return None,
            _ => {}
        }
        if outline.len() < 3 {
            return None;
        }
        for piece in ear_pieces(&outline) {
            match paint {
                Some(paint) => canvas.convex(&piece, paint),
                None => canvas.subtract(&piece),
            }
        }
    }
    for (line, half, style) in roads {
        canvas.markings(&reach_out(&line), half, style);
    }
    Some(canvas)
}

/// Whether `from` and `to` both lie on the same side of the square.
fn along_a_side(from: [f32; 2], to: [f32; 2]) -> bool {
    let on_edge = |v: f32| !(1e-4..=1.0 - 1e-4).contains(&v);
    (0..2).any(|axis| {
        let (Some(&a), Some(&b)) = (from.get(axis), to.get(axis)) else {
            return false;
        };
        on_edge(a) && on_edge(b) && (a - b).abs() < 1e-4
    })
}

/// The distance from `from` to `to`.
fn from_to(from: [f32; 2], to: [f32; 2]) -> f32 {
    (to[0] - from[0]).hypot(to[1] - from[1])
}

/// Two points between `from` and `to`, pushed off the straight line by up to 8% of its length
/// but kept off the square's edge, for a ragged edge between two areas. They depend on `seed`
/// and the chord alone, not its direction, so two areas sharing a chord share its zigzag.
fn zigzag(from: [f32; 2], to: [f32; 2], seed: u32) -> Vec<[f32; 2]> {
    let swapped = (to[0], to[1]) < (from[0], from[1]);
    let (from, to) = if swapped { (to, from) } else { (from, to) };
    let (dx, dz) = (to[0] - from[0], to[1] - from[1]);
    let length = dx.hypot(dz);
    if length < 0.05 {
        return Vec::new();
    }
    let key = from.iter().chain(&to).fold(seed, |key, v| {
        key.wrapping_mul(31).wrapping_add(quantise(*v))
    });
    let mut random = Seeded::new(key);
    let (nx, nz) = (-dz / length, dx / length);
    let mut points: Vec<[f32; 2]> = [0.33f32, 0.66]
        .into_iter()
        .map(|t| {
            let push = (random.next() - 0.5) * 0.16 * length;
            [
                (from[0] + dx * t + nx * push).clamp(0.05, 0.95),
                (from[1] + dz * t + nz * push).clamp(0.05, 0.95),
            ]
        })
        .collect();
    if swapped {
        points.reverse();
    }
    points
}

/// `v` in 96ths, as a hash key.
fn quantise(v: f32) -> u32 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the value lies in 0..=1, so the rounded product fits"
    )]
    let key = (v * 96.0).round() as u32;
    key
}

/// The solid ground pieces `slab:<colour>` (a block filling the box) and `ridge:<colour>` (a
/// gabled ridge along `x` on a low plinth), shaded.
fn ground_solid(name: &str) -> Option<OpenModelMesh> {
    let (form, paint) = name.split_once(':')?;
    let paint = match paint {
        "olive" => Paint {
            base: 112,
            dim: 0,
            bright: 4,
        },
        "stone" => Paint {
            base: 32,
            dim: 10,
            bright: 16,
        },
        _ => return None,
    };
    let mut mesh = OpenModelMesh::default();
    match form {
        "slab" => cuboid(&mut mesh, [0.0; 3], [1.0; 3], paint),
        "ridge" => {
            cuboid(&mut mesh, [0.0; 3], [1.0, 0.06, 1.0], paint);
            gable_roof(&mut mesh, [0.0, 0.06, 0.0], [1.0; 3], paint);
        }
        _ => return None,
    }
    Some(mesh)
}

/// A seeded generator of fractions in `0..1`, hashed as `town_block` hashes its seed.
struct Seeded(u32);

impl Seeded {
    fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(2_654_435_761).wrapping_add(1))
    }

    /// The next 16 random bits.
    fn bits(&mut self) -> u16 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        u16::try_from(self.0 >> 16).unwrap_or(u16::MAX)
    }

    /// A fraction in `0..1`.
    fn next(&mut self) -> f32 {
        f32::from(self.bits()) / 65_536.0
    }
}

/// A road's markings: `centre` a yellow centre line and dashed white lanes, `edges` a yellow
/// centre line and white edge lines, `lanes` yellow edge lines and white lane lines, `dashed`
/// yellow edge lines and a dashed white centre, `three` two dashed white lines (three lanes),
/// `taxiway` an airfield taxiway's solid yellow centre line between double yellow edge lines,
/// `plain` none.
#[derive(Clone, Copy)]
enum RoadStyle {
    Three,
    Centre,
    Taxiway,
    Edges,
    Lanes,
    Dashed,
    Plain,
}

/// Road-line yellow.
const YELLOW: Paint = flat_paint(84);

/// A marking line's half width.
const LINE: f32 = 0.008;

impl RoadStyle {
    fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "centre" => Self::Centre,
            "edges" => Self::Edges,
            "lanes" => Self::Lanes,
            "dashed" => Self::Dashed,
            "three" => Self::Three,
            "plain" => Self::Plain,
            "taxiway" => Self::Taxiway,
            _ => return None,
        })
    }
}

/// A road joining two openings in the square's edge, each a span `a-b` of the perimeter in 48ths
/// of a side as for [`tile`], so each opening sits where a neighbour's road meets it. The road
/// leaves each opening square to it for a fifth of the tile, or `d` 48ths when written `a-b~d`,
/// then runs straight between, marked in `style` down its middle.
fn link(style: RoadStyle, parts: &[&str]) -> Option<Canvas> {
    let [first, last] = parts else {
        return None;
    };
    let opening = |text: &str| -> Option<[Vec<[f32; 2]>; 2]> {
        let (text, depth) = match text.split_once('~') {
            Some((text, depth)) => (text, f32::from(depth.parse::<u16>().ok()?) / 48.0),
            None => (text, 0.2),
        };
        let mouth = span(text)?;
        let stub = stub_by(&mouth, depth)?;
        Some([mouth, stub])
    };
    let ([start, out], [end, back]) = (opening(first)?, opening(last)?);
    let chords = [start, out, back, end];
    let mut canvas = Canvas::blank();
    let mut line = Vec::with_capacity(chords.len());
    for chord in &chords {
        line.push(chord_middle(chord)?);
    }
    let mut half = f32::INFINITY;
    for (pair, ends) in chords.windows(2).zip(line.windows(2)) {
        let ([a, b], &[from, to]) = (pair, ends) else {
            continue;
        };
        let mut corners = a.clone();
        corners.extend_from_slice(b);
        canvas.convex(&hull(corners), ASPHALT);
        half = half.min(across(a, from, to)?).min(across(b, from, to)?);
    }
    canvas.markings(&reach_out(&line), 0.85 * half, style);
    Some(canvas)
}

/// The chord of `mouth` moved `depth` in, square to it, toward the middle.
fn stub_by(mouth: &[[f32; 2]], depth: f32) -> Option<Vec<[f32; 2]>> {
    let (first, last) = (*mouth.first()?, *mouth.last()?);
    let [nx, nz] = inward(mouth)?;
    Some(vec![
        [first[0] + nx * depth, first[1] + nz * depth],
        [last[0] + nx * depth, last[1] + nz * depth],
    ])
}

/// The middle of `mouth`'s chord moved `depth` in, square to it, toward the middle.
fn stub_at(mouth: &[[f32; 2]], depth: f32) -> Option<[f32; 2]> {
    let middle = chord_middle(mouth)?;
    let [nx, nz] = inward(mouth)?;
    Some([
        (middle[0] + nx * depth).clamp(0.0, 1.0),
        (middle[1] + nz * depth).clamp(0.0, 1.0),
    ])
}

/// The unit normal of `mouth`'s chord that points toward the square's middle.
fn inward(mouth: &[[f32; 2]]) -> Option<[f32; 2]> {
    let (first, last) = (*mouth.first()?, *mouth.last()?);
    let (dx, dz) = (last[0] - first[0], last[1] - first[1]);
    let length = dx.hypot(dz).max(1e-6);
    let (nx, nz) = (-dz / length, dx / length);
    let middle = chord_middle(mouth)?;
    Some(if (0.5 - middle[0]) * nx + (0.5 - middle[1]) * nz < 0.0 {
        [-nx, -nz]
    } else {
        [nx, nz]
    })
}

/// An opening `a-b` round the perimeter, in 48ths of a side; `a-a` is the one point, where an
/// area only touches the edge, and a span of the whole perimeter is the square.
fn span(text: &str) -> Option<Vec<[f32; 2]>> {
    let (a, b) = text.split_once('-')?;
    let (a, b): (u16, u16) = (a.parse().ok()?, b.parse().ok()?);
    if a > b || b > 384 {
        return None;
    }
    if a == b {
        return Some(vec![perimeter(f32::from(a) / 48.0)]);
    }
    if b.saturating_sub(a) >= 192 {
        return Some(vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
    }
    Some(mouth(f32::from(a) / 48.0, f32::from(b) / 48.0))
}

/// `line` lengthened by 0.05 past each end along its end segments, so its markings reach the
/// square's edge.
fn reach_out(line: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let push = |end: [f32; 2], before: [f32; 2]| {
        let (dx, dz) = (end[0] - before[0], end[1] - before[1]);
        let length = dx.hypot(dz).max(1e-6);
        [end[0] + dx * 0.05 / length, end[1] + dz * 0.05 / length]
    };
    let mut out = line.to_vec();
    if let (Some(&first), Some(&second), Some(head)) = (line.first(), line.get(1), out.first_mut())
    {
        *head = push(first, second);
    }
    if let ([.., before, last], Some(tail)) = (line, out.last_mut()) {
        *tail = push(*last, *before);
    }
    out
}

/// The point `p` of the way round the square's perimeter, one unit a side from `(0, 0)`.
fn perimeter(p: f32) -> [f32; 2] {
    let p = p.rem_euclid(4.0);
    if p <= 1.0 {
        [p, 0.0]
    } else if p <= 2.0 {
        [1.0, p - 1.0]
    } else if p <= 3.0 {
        [3.0 - p, 1.0]
    } else {
        [0.0, 4.0 - p]
    }
}

/// An opening from `a` to `b` round the perimeter: its ends and the square's corners between.
fn mouth(a: f32, b: f32) -> Vec<[f32; 2]> {
    let mut points = vec![perimeter(a)];
    for corner in 1..8u8 {
        let at = f32::from(corner);
        if at > a && at < b {
            points.push(perimeter(at));
        }
    }
    points.push(perimeter(b));
    points
}

/// The middle of an opening's chord, from its first point to its last.
fn chord_middle(mouth: &[[f32; 2]]) -> Option<[f32; 2]> {
    let (first, last) = (mouth.first()?, mouth.last()?);
    Some([
        f32::midpoint(first[0], last[0]),
        f32::midpoint(first[1], last[1]),
    ])
}

/// Half the opening's width across the line from `from` to `to`.
fn across(mouth: &[[f32; 2]], from: [f32; 2], to: [f32; 2]) -> Option<f32> {
    let (first, last) = (mouth.first()?, mouth.last()?);
    let (dx, dz) = (to[0] - from[0], to[1] - from[1]);
    let length = dx.hypot(dz).max(1e-6);
    let (nx, nz) = (-dz / length, dx / length);
    Some(0.5 * ((last[0] - first[0]) * nx + (last[1] - first[1]) * nz).abs())
}

/// The convex hull of `points`, counter-clockwise.
fn hull(mut points: Vec<[f32; 2]>) -> Vec<[f32; 2]> {
    points.sort_by(|p, q| p[0].total_cmp(&q[0]).then(p[1].total_cmp(&q[1])));
    let turn = |o: [f32; 2], a: [f32; 2], b: [f32; 2]| {
        (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    };
    let chain = |points: &mut dyn Iterator<Item = [f32; 2]>| {
        let mut side: Vec<[f32; 2]> = Vec::new();
        for p in points {
            while let [.., a, b] = side.as_slice() {
                if turn(*a, *b, p) > 1e-9 {
                    break;
                }
                side.pop();
            }
            side.push(p);
        }
        side.pop();
        side
    };
    let mut lower = chain(&mut points.iter().copied());
    let upper = chain(&mut points.iter().rev().copied());
    lower.extend(upper);
    lower
}

/// Flat ground being painted: convex pieces in the unit square on `y = 0`, none overlapping, and
/// the lamps standing on it.
struct Canvas {
    pieces: Vec<(Vec<[f32; 2]>, Paint)>,
    /// Lamps at `x, z` in the square, each with its palette index, [`LAMP_HEIGHT`] up.
    lamps: Vec<([f32; 2], u8)>,
}

/// How high a ground lamp stands, in metres: a flat mesh's fit keeps a lamp's height in metres,
/// and this is above the ground plane's tolerance, so the lamp is not baked into the ground.
const LAMP_HEIGHT: f32 = 0.3;

/// Pieces and outlines smaller than this area are dropped as slivers.
const SLIVER: f32 = 1e-7;

impl Canvas {
    /// Bare ground: nothing drawn.
    fn blank() -> Self {
        Self {
            pieces: Vec::new(),
            lamps: Vec::new(),
        }
    }

    /// Stands a lamp glowing in palette `index` at `x, z`, if it is in the square.
    fn lamp(&mut self, at: [f32; 2], index: u8) {
        if at.iter().all(|v| (0.0..=1.0).contains(v)) {
            self.lamps.push((at, index));
        }
    }

    /// The whole square in `paint`.
    fn filled(paint: Paint) -> Self {
        let mut canvas = Self::blank();
        canvas.rect([0.0, 0.0], [1.0, 1.0], paint);
        canvas
    }

    /// Paints the rectangle from `low` to `high`.
    fn rect(&mut self, [x0, z0]: [f32; 2], [x1, z1]: [f32; 2], paint: Paint) {
        self.polygon(&[[x0, z0], [x1, z0], [x1, z1], [x0, z1]], paint);
    }

    /// Paints `outline`, a simple polygon star-shaped about its corners' mean, over what lies
    /// under it, clipped to the square.
    fn polygon(&mut self, outline: &[[f32; 2]], paint: Paint) {
        for piece in star_pieces(outline) {
            self.convex(&piece, paint);
        }
    }

    /// Paints the convex polygon `outline` over what lies under it, clipped to the square.
    fn convex(&mut self, outline: &[[f32; 2]], paint: Paint) {
        let mut piece = counter_clockwise(outline);
        for (a, b) in [
            ([0.0, 0.0], [1.0, 0.0]),
            ([1.0, 0.0], [1.0, 1.0]),
            ([1.0, 1.0], [0.0, 1.0]),
            ([0.0, 1.0], [0.0, 0.0]),
        ] {
            piece = split(&piece, a, b).0;
        }
        if area(&piece) < SLIVER {
            return;
        }
        self.subtract(&piece);
        self.pieces.push((piece, paint));
    }

    /// Paints the convex polygon `outline` only over the pieces under it, each keeping what lies
    /// outside it.
    fn overpaint(&mut self, outline: &[[f32; 2]], paint: Paint) {
        let outline = counter_clockwise(&dedup(outline.to_vec()));
        if area(&outline) < SLIVER {
            return;
        }
        let mut kept = Vec::with_capacity(self.pieces.len());
        let mut painted = Vec::new();
        for (piece, under) in self.pieces.drain(..) {
            let mut rest = piece;
            for (&a, &b) in outline.iter().zip(outline.iter().cycle().skip(1)) {
                let (inside, outside) = split(&rest, a, b);
                if area(&outside) >= SLIVER {
                    kept.push((outside, under));
                }
                rest = inside;
            }
            if area(&rest) >= SLIVER {
                painted.push((rest, paint));
            }
        }
        kept.extend(painted);
        self.pieces = kept;
    }

    /// Removes the convex `hole` from every piece.
    fn subtract(&mut self, hole: &[[f32; 2]]) {
        let hole = counter_clockwise(&dedup(hole.to_vec()));
        if area(&hole) < SLIVER {
            return;
        }
        let mut kept = Vec::with_capacity(self.pieces.len());
        for (piece, paint) in self.pieces.drain(..) {
            let mut rest = piece;
            for (&a, &b) in hole.iter().zip(hole.iter().cycle().skip(1)) {
                let (inside, outside) = split(&rest, a, b);
                if area(&outside) >= SLIVER {
                    kept.push((outside, paint));
                }
                rest = inside;
                if area(&rest) < SLIVER {
                    break;
                }
            }
        }
        self.pieces = kept;
    }

    /// Paints `style`'s lines along `line` for a road `half` wide each side, over what is drawn.
    fn markings(&mut self, line: &[[f32; 2]], half: f32, style: RoadStyle) {
        let length = arc_length(line);
        let solid = |canvas: &mut Self, at: f32, paint: Paint| {
            canvas.strip(line, (at - LINE, at + LINE), (0.0, length), paint);
        };
        let dashed = |canvas: &mut Self, at: f32| {
            let period = 0.12;
            for k in 0..64u8 {
                let s = f32::from(k) * period;
                if s >= length {
                    break;
                }
                canvas.strip(line, (at - LINE, at + LINE), (s, s + period * 0.5), MARKING);
            }
        };
        match style {
            RoadStyle::Centre => {
                solid(self, 0.0, YELLOW);
                dashed(self, -half * 0.5);
                dashed(self, half * 0.5);
            }
            RoadStyle::Edges => {
                solid(self, 0.0, YELLOW);
                solid(self, -half * 0.85, MARKING);
                solid(self, half * 0.85, MARKING);
            }
            RoadStyle::Lanes => {
                solid(self, -half * 0.85, YELLOW);
                solid(self, half * 0.85, YELLOW);
                solid(self, -half / 3.0, MARKING);
                solid(self, half / 3.0, MARKING);
            }
            RoadStyle::Dashed => {
                solid(self, -half * 0.85, YELLOW);
                solid(self, half * 0.85, YELLOW);
                dashed(self, 0.0);
            }
            RoadStyle::Taxiway => {
                solid(self, 0.0, YELLOW);
                for side in [-1.0, 1.0] {
                    solid(self, side * half * 0.8, YELLOW);
                    solid(self, side * half * 0.92, YELLOW);
                }
            }
            RoadStyle::Three => {
                dashed(self, -half / 3.0);
                dashed(self, half / 3.0);
            }
            RoadStyle::Plain => {}
        }
    }

    /// Paints the strip of `line` between the sideways offsets `d0..d1`, over the stretch
    /// `s0..s1` of its length.
    fn strip(
        &mut self,
        line: &[[f32; 2]],
        (d0, d1): (f32, f32),
        (s0, s1): (f32, f32),
        paint: Paint,
    ) {
        let (inner, outer) = (offset(line, d0), offset(line, d1));
        let mut start = 0.0;
        for (i, pair) in line.windows(2).enumerate() {
            let &[a, b] = pair else { continue };
            let length = (b[0] - a[0]).hypot(b[1] - a[1]);
            let end = start + length;
            let (from, to) = (s0.max(start), s1.min(end));
            if to > from && length > 0.0 {
                let (t0, t1) = ((from - start) / length, (to - start) / length);
                let at = |side: &[[f32; 2]], t: f32| {
                    let p = side.get(i).copied().unwrap_or_default();
                    let q = side.get(i.wrapping_add(1)).copied().unwrap_or_default();
                    [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t]
                };
                self.convex(
                    &[
                        at(&inner, t0),
                        at(&inner, t1),
                        at(&outer, t1),
                        at(&outer, t0),
                    ],
                    paint,
                );
            }
            start = end;
        }
    }

    /// The pieces as upward triangles on `y = 0`.
    fn into_mesh(self) -> OpenModelMesh {
        let mut mesh = OpenModelMesh::default();
        for (piece, paint) in self.pieces {
            let Some((&first, rest)) = piece.split_first() else {
                continue;
            };
            for pair in rest.windows(2) {
                let &[b, c] = pair else { continue };
                let cross =
                    (b[0] - first[0]) * (c[1] - first[1]) - (b[1] - first[1]) * (c[0] - first[0]);
                if cross.abs() < SLIVER {
                    continue;
                }
                let lift = |[x, z]: [f32; 2]| [x.clamp(0.0, 1.0), 0.0, z.clamp(0.0, 1.0)];
                // Upward runs from +x toward +z seen from above: a negative cross.
                if cross < 0.0 {
                    tri(&mut mesh, lift(first), lift(b), lift(c), paint);
                } else {
                    tri(&mut mesh, lift(first), lift(c), lift(b), paint);
                }
            }
        }
        mesh.lamps = self
            .lamps
            .into_iter()
            .map(|([x, z], index)| ([x, LAMP_HEIGHT, z], index))
            .collect();
        mesh
    }
}

/// The length of the polyline `line`.
fn arc_length(line: &[[f32; 2]]) -> f32 {
    line.windows(2)
        .map(|pair| match *pair {
            [a, b] => (b[0] - a[0]).hypot(b[1] - a[1]),
            _ => 0.0,
        })
        .sum()
}

/// `line` moved `d` to its left (from `+x` toward `+z` seen along it), mitred at each joint.
fn offset(line: &[[f32; 2]], d: f32) -> Vec<[f32; 2]> {
    let normal = |a: [f32; 2], b: [f32; 2]| {
        let [dx, dz] = [b[0] - a[0], b[1] - a[1]];
        let length = dx.hypot(dz).max(1e-6);
        [-dz / length, dx / length]
    };
    line.iter()
        .enumerate()
        .map(|(i, &p)| {
            let before = i.checked_sub(1).and_then(|j| line.get(j)).copied();
            let after = line.get(i.wrapping_add(1)).copied();
            let n = match (before, after) {
                (Some(a), Some(b)) => {
                    let (n1, n2) = (normal(a, p), normal(p, b));
                    let mitre = [n1[0] + n2[0], n1[1] + n2[1]];
                    let along = (mitre[0] * n1[0] + mitre[1] * n1[1]).max(0.2);
                    [mitre[0] / along, mitre[1] / along]
                }
                (Some(a), None) => normal(a, p),
                (None, Some(b)) => normal(p, b),
                (None, None) => [0.0, 0.0],
            };
            [p[0] + n[0] * d, p[1] + n[1] * d]
        })
        .collect()
}

/// `outline` cut into convex triangles fanned about its corners' mean.
fn star_pieces(outline: &[[f32; 2]]) -> Vec<Vec<[f32; 2]>> {
    if outline.len() < 3 {
        return Vec::new();
    }
    #[expect(clippy::cast_precision_loss, reason = "an outline has few corners")]
    let count = outline.len() as f32;
    let centre = outline
        .iter()
        .fold([0.0, 0.0], |[x, z], p| [x + p[0] / count, z + p[1] / count]);
    if is_convex(outline) {
        return vec![outline.to_vec()];
    }
    outline
        .iter()
        .zip(outline.iter().cycle().skip(1))
        .map(|(&a, &b)| vec![centre, a, b])
        .collect()
}

/// The simple polygon `outline` cut into triangles by clipping ears, for outlines that are not
/// star-shaped.
fn ear_pieces(outline: &[[f32; 2]]) -> Vec<Vec<[f32; 2]>> {
    let mut rest = counter_clockwise(&dedup(outline.to_vec()));
    let mut out = Vec::new();
    let mut misses = 0usize;
    while rest.len() > 3 && misses < rest.len() {
        let (Some(&a), Some(&b), Some(&c)) = (rest.first(), rest.get(1), rest.get(2)) else {
            break;
        };
        let turn = (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0]);
        let ear = turn > 1e-9 && !rest.iter().skip(3).any(|&p| within_triangle(p, [a, b, c]));
        if ear {
            out.push(vec![a, b, c]);
            rest.remove(1);
            misses = 0;
        } else {
            rest.rotate_left(1);
            misses = misses.saturating_add(1);
        }
    }
    if rest.len() == 3 {
        out.push(rest);
    }
    out
}

/// Whether `p` lies in the counter-clockwise triangle `t` or on its edges.
fn within_triangle(p: [f32; 2], t: [[f32; 2]; 3]) -> bool {
    let [a, b, c] = t;
    let side =
        |u: [f32; 2], v: [f32; 2]| (v[0] - u[0]) * (p[1] - u[1]) - (v[1] - u[1]) * (p[0] - u[0]);
    side(a, b) >= -1e-9 && side(b, c) >= -1e-9 && side(c, a) >= -1e-9
}

/// Whether `outline` turns the same way at every corner.
fn is_convex(outline: &[[f32; 2]]) -> bool {
    let mut turn: Option<bool> = None;
    let next = outline.iter().cycle().skip(1);
    let after = outline.iter().cycle().skip(2);
    for ((a, b), c) in outline.iter().zip(next).zip(after) {
        let cross = (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0]);
        if cross.abs() < 1e-9 {
            continue;
        }
        let left = cross > 0.0;
        if *turn.get_or_insert(left) != left {
            return false;
        }
    }
    true
}

/// Twice the signed area of `polygon`, positive when it runs counter-clockwise in `(x, z)`.
fn signed_area2(polygon: &[[f32; 2]]) -> f32 {
    polygon
        .iter()
        .zip(polygon.iter().cycle().skip(1))
        .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
        .sum()
}

/// The area of `polygon`.
fn area(polygon: &[[f32; 2]]) -> f32 {
    if polygon.len() < 3 {
        return 0.0;
    }
    signed_area2(polygon).abs() * 0.5
}

/// `polygon` running counter-clockwise in `(x, z)`.
fn counter_clockwise(polygon: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut out = polygon.to_vec();
    if signed_area2(polygon) < 0.0 {
        out.reverse();
    }
    out
}

/// The parts of the convex `polygon` left of the line from `a` to `b` and right of it.
fn split(polygon: &[[f32; 2]], a: [f32; 2], b: [f32; 2]) -> (Vec<[f32; 2]>, Vec<[f32; 2]>) {
    let side = |p: [f32; 2]| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
    let (mut left, mut right) = (Vec::new(), Vec::new());
    for (&p, &q) in polygon.iter().zip(polygon.iter().cycle().skip(1)) {
        let (sp, sq) = (side(p), side(q));
        if sp >= 0.0 {
            left.push(p);
        }
        if sp <= 0.0 {
            right.push(p);
        }
        if (sp > 0.0 && sq < 0.0) || (sp < 0.0 && sq > 0.0) {
            let t = sp / (sp - sq);
            let cross = [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
            left.push(cross);
            right.push(cross);
        }
    }
    (dedup(left), dedup(right))
}

/// `polygon` without corners that repeat the one before.
fn dedup(polygon: Vec<[f32; 2]>) -> Vec<[f32; 2]> {
    let mut out: Vec<[f32; 2]> = Vec::with_capacity(polygon.len());
    for p in polygon {
        if out
            .last()
            .is_none_or(|q| (q[0] - p[0]).abs() > 1e-6 || (q[1] - p[1]).abs() > 1e-6)
        {
            out.push(p);
        }
    }
    if out.len() > 1
        && out
            .first()
            .zip(out.last())
            .is_some_and(|(a, b)| (a[0] - b[0]).abs() <= 1e-6 && (a[1] - b[1]).abs() <= 1e-6)
    {
        out.pop();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn covered(mesh: &OpenModelMesh) -> f32 {
        mesh.triangles
            .iter()
            .map(|([a, b, c], _)| {
                let (u, v) = ([b[0] - a[0], b[2] - a[2]], [c[0] - a[0], c[2] - a[2]]);
                0.5 * (u[0] * v[1] - u[1] * v[0]).abs()
            })
            .sum()
    }

    #[test]
    fn every_name_lies_flat_faces_up_and_spans_the_square() {
        for &name in FLAT {
            let mesh = mesh(name).unwrap_or_else(|| panic!("{name} has a mesh"));
            assert!(!mesh.triangles.is_empty(), "{name}");
            let (mut low, mut high) = ([1.0f32; 2], [0.0f32; 2]);
            for ([a, b, c], _) in &mesh.triangles {
                assert!(
                    [a, b, c].iter().all(|p| p[1] == 0.0),
                    "{name} lies on y = 0"
                );
                let (u, v) = ([b[0] - a[0], b[2] - a[2]], [c[0] - a[0], c[2] - a[2]]);
                assert!(
                    u[1] * v[0] - u[0] * v[1] > 0.0,
                    "{name}: {a:?} {b:?} {c:?} faces up"
                );
                for p in [a, b, c] {
                    low = [low[0].min(p[0]), low[1].min(p[2])];
                    high = [high[0].max(p[0]), high[1].max(p[2])];
                }
            }
            for axis in 0..2 {
                assert!(
                    low[axis] < 1e-4 && high[axis] > 1.0 - 1e-4,
                    "{name} spans 0..1: {low:?} {high:?}"
                );
            }
        }
    }

    /// Issue #2354's redrawn field and markings: our own pond, six stripes and a wide dash gap,
    /// each within its `stunt_gen::budget` (250, 200 and 200 from `shapes.csv`'s tris and near).
    #[test]
    fn the_2354_field_and_markings_are_our_own_and_in_budget() {
        let field = mesh(
            "flat:plan:field@p0,0/14,3/27,10/37,20/42,32/38,48/33,48/20,40/8,27/2,13:grey@30,30-48,30~2:sand@o15-33,20-38:water@o16-32,21-37",
        )
        .expect("0x02AA's field");
        assert!(field.triangles.len() <= 250, "{}", field.triangles.len());
        let water: Vec<_> = field
            .triangles
            .iter()
            .filter(|(_, paint)| *paint == 208)
            .collect();
        assert!(!water.is_empty(), "the field has a pond");
        for (corners, _) in water {
            for [x, _, z] in corners {
                assert!(
                    (16.0 / 48.0 - 1e-5..=32.0 / 48.0 + 1e-5).contains(x)
                        && (21.0 / 48.0 - 1e-5..=37.0 / 48.0 + 1e-5).contains(z),
                    "water corner at {x}, {z}"
                );
            }
        }

        let stripes = mesh(
            "flat:air:white@0-48,0-4:white@0-48,9-13:white@0-48,18-22:white@0-48,26-30:white@0-48,35-39:white@0-48,44-48",
        )
        .expect("0x0227's threshold stripes");
        assert!(
            stripes.triangles.len() <= 200,
            "{}",
            stripes.triangles.len()
        );
        let mut stripe_starts = std::collections::BTreeSet::new();
        for ([a, b, c], paint) in &stripes.triangles {
            if *paint == 62 {
                let low_z = a[2].min(b[2]).min(c[2]);
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "z is in 0..=1, so z * 1e4 fits an i32"
                )]
                let rounded = (low_z * 1e4).round() as i32;
                stripe_starts.insert(rounded);
            }
        }
        assert_eq!(stripe_starts.len(), 6, "{stripe_starts:?}");

        let dashes =
            mesh("flat:air:white@0-18,0-48:white@30-48,0-48").expect("0x05F6's centre-line dashes");
        assert!(dashes.triangles.len() <= 200, "{}", dashes.triangles.len());
        assert!(
            dashes.triangles.iter().any(|(_, paint)| *paint == 62),
            "the marking has white dashes"
        );
        for ([a, b, c], paint) in &dashes.triangles {
            if *paint == 62 {
                let x = (a[0] + b[0] + c[0]) / 3.0;
                assert!(
                    !(18.0 / 48.0 + 1e-5 < x && x < 30.0 / 48.0 - 1e-5),
                    "dash centroid in the gap: {x}"
                );
            }
        }
    }

    #[test]
    fn layers_tile_the_square_without_overlap() {
        // A filled square with layers over it covers the square exactly once.
        for name in [
            "flat:tile:khaki:sand@84-120:beige@72-84:j52",
            "flat:tile:moss:grey@52-92+148-188",
            "flat:tile:field:water@96-156:sand@84-96+156-180:j61",
            "flat:tile:water:field@180-252:sand@60-72+168-180:j69",
            "flat:tile:lawn:cyan@18-30+80-87+114-120+168-169:grey@186-196:j49",
            "flat:tile:field:water@180-198+108-180:j31",
            "flat:tile:water:field@180-216+24-60:sand@60-84+168-180:j62",
            "flat:apron:stands:48x80:2",
            "flat:apron:tiedown:64x44:5",
            "flat:windsock:12x16",
        ] {
            let area = covered(&mesh(name).expect(name));
            assert!((area - 1.0).abs() < 1e-3, "{name} covers {area}");
        }
    }

    #[test]
    fn a_spur_covers_its_tile_and_marks_only_the_paving() {
        for (spur, tile) in [
            (
                "flat:spur:24x128:35-:none:grey@160-320",
                "flat:tile:none:grey@160-320",
            ),
            (
                "flat:spur:24x128:20+:none:grey@118-272",
                "flat:tile:none:grey@118-272",
            ),
        ] {
            let (marked, bare) = (
                covered(&mesh(spur).expect(spur)),
                covered(&mesh(tile).expect(tile)),
            );
            assert!(
                (marked - bare).abs() < 1e-5,
                "{spur} covers {marked}, its tile {bare}"
            );
        }
    }

    #[test]
    fn a_full_corner_cut_leaves_a_triangle() {
        let area = covered(&mesh("flat:cut:khaki:0:0:0:100").expect("triangle"));
        assert!((area - 0.5).abs() < 1e-4, "covers {area}");
    }

    /// A fingerprint of `mesh`: its triangle count and a position-weighted sum of its corners and
    /// paints.
    fn fingerprint(mesh: &OpenModelMesh) -> (usize, f64) {
        let mut sum = 0.0f64;
        for (i, (corners, paint)) in mesh.triangles.iter().enumerate() {
            let weight = f64::from(u32::try_from(i).unwrap_or(0)) + 1.0;
            for (k, corner) in corners.iter().enumerate() {
                for (axis, value) in corner.iter().enumerate() {
                    let place = f64::from(u8::try_from(k).unwrap_or(0)) * 3.0
                        + f64::from(u8::try_from(axis).unwrap_or(0))
                        + 1.0;
                    sum += weight * place * f64::from(*value);
                }
            }
            sum += weight * f64::from(*paint);
        }
        (mesh.triangles.len(), sum)
    }

    #[test]
    fn the_older_ground_pieces_are_unchanged() {
        // Pinned before this module landed (#2306): its families leave the older pieces alone.
        for (name, want) in [
            ("flat:road", PINNED_ROAD),
            ("flat:runways", PINNED_RUNWAYS),
            ("flat:highway", PINNED_HIGHWAY),
            ("flat:coast", PINNED_COAST),
        ] {
            let got = fingerprint(&super::super::generator_mesh(name).expect(name));
            assert_eq!(got.0, want.0, "{name} triangle count");
            assert!((got.1 - want.1).abs() < 1e-3, "{name}: {got:?} is {want:?}");
        }
    }

    const PINNED_ROAD: (usize, f64) = (36, 44_353.619_797);
    const PINNED_RUNWAYS: (usize, f64) = (90, 273_475.393_191);
    const PINNED_HIGHWAY: (usize, f64) = (58, 133_071.639_236);
    const PINNED_COAST: (usize, f64) = (6, 3_821.400_002);

    #[test]
    fn a_link_meets_the_edge_only_at_its_openings() {
        // Openings on z = 0 from x = 0.25 to 0.75, and on z = 1 from x = 0.75 to 0.25.
        let road = mesh("flat:link:centre:12-36:108-132").expect("link");
        for ([a, b, c], _) in &road.triangles {
            for p in [a, b, c] {
                let on_z_edge = p[2] < 1e-4 || p[2] > 1.0 - 1e-4;
                assert!(
                    !on_z_edge || (0.25 - 1e-4..=0.75 + 1e-4).contains(&p[0]),
                    "{p:?}"
                );
                assert!(p[0] > 1e-4 && p[0] < 1.0 - 1e-4, "{p:?} on an x edge");
            }
        }
    }

    #[test]
    fn a_tile_meets_each_edge_only_in_its_spans() {
        // Khaki on z = 0 from x = 0.25 to 0.75 and on x = 1 from z = 0.25 to 0.75, nowhere else.
        let tile = mesh("flat:tile:none:khaki@12-36+60-84:j3").expect("tile");
        for ([a, b, c], _) in &tile.triangles {
            for p in [a, b, c] {
                if p[2] < 1e-4 {
                    assert!((0.25 - 1e-4..=0.75 + 1e-4).contains(&p[0]), "{p:?}");
                } else if p[0] > 1.0 - 1e-4 {
                    assert!((0.25 - 1e-4..=0.75 + 1e-4).contains(&p[2]), "{p:?}");
                } else {
                    assert!(p[0] > 1e-4 && p[2] < 1.0 - 1e-4, "{p:?} on a bare edge");
                }
            }
        }
    }

    #[test]
    fn a_marked_band_adds_markings_and_needs_two_spans() {
        let plain = mesh("flat:tile:none:grey@48-96+144-192").expect("plain");
        let marked = mesh("flat:tile:none:grey@48-96+144-192/three").expect("marked");
        assert!(marked.triangles.len() > plain.triangles.len());
        assert!((covered(&marked) - covered(&plain)).abs() < 1e-4);
        for name in [
            "flat:tile:none:grey@48-96/three",
            "flat:tile:none:grey@48-96+144-192/zigzag",
        ] {
            assert!(mesh(name).is_none(), "{name}");
        }
    }

    #[test]
    fn a_jagged_tile_differs_from_its_straight_one() {
        let straight = mesh("flat:tile:field:water@96-156:sand@84-96+156-180").expect("straight");
        let jagged = mesh("flat:tile:field:water@96-156:sand@84-96+156-180:j1").expect("jagged");
        assert_ne!(straight.triangles, jagged.triangles);
        assert!((covered(&jagged) - 1.0).abs() < 1e-3);
    }

    #[test]
    fn a_none_layer_cuts_back_to_bare_ground() {
        // A full square less a strip from x = 0.25 to 0.75 across it.
        let pair = mesh("flat:tile:grey:none@12-36+108-132").expect("pair");
        assert!((covered(&pair) - 0.5).abs() < 1e-4, "{}", covered(&pair));
    }

    #[test]
    fn curves_draw_the_plans_they_name() {
        // Pinned before the family landed (#2478): each curve draws the plan its old row named.
        for (name, plan) in [
            (
                "flat:curve:side-to-bottom",
                "flat:plan:grey@p0,0/21,12/16,21/0,12:grey@p21,12/32,24/28,32/16,21:grey@p32,24/48,48/40,48/28,32:grey@p0,12/16,21/12,30/0,24:grey@p16,21/26,34/18,40/12,30:grey@p26,34/35,48/27,48/18,40",
            ),
            (
                "flat:curve:side-to-bottom:lines",
                "flat:plan:grey@p0,0/21,12/16,21/0,12:grey@p21,12/32,24/28,32/16,21:grey@p32,24/48,48/40,48/28,32:grey@p0,12/16,21/12,30/0,24:grey@p16,21/26,34/18,40/12,30:grey@p26,34/35,48/27,48/18,40:dash@0,6-18,16-30,28-44,48:edge@0,2-20,14-31,26-46,48:edge@0,10-17,19-29,30-42,48:dash@0,18-14,26-22,37-31,48:edge@0,14-15,23-24,35-33,48:edge@0,22-13,28-20,39-29,48",
            ),
            (
                "flat:curve:top-to-corner",
                "flat:plan:grey@p0,0/14,0/20,12/5,8:grey@p5,8/20,12/24,24/14,24:grey@p14,24/24,24/29,40/19,40:grey@p19,40/29,40/29,48/19,48:grey@p24,0/38,0/44,8/32,12:grey@p32,12/44,8/48,24/38,28:grey@p38,28/48,24/48,48/38,48",
            ),
            (
                "flat:curve:top-to-corner:lines",
                "flat:plan:grey@p0,0/14,0/20,12/5,8:grey@p5,8/20,12/24,24/14,24:grey@p14,24/24,24/29,40/19,40:grey@p19,40/29,40/29,48/19,48:grey@p24,0/38,0/44,8/32,12:grey@p32,12/44,8/48,24/38,28:grey@p38,28/48,24/48,48/38,48:dash@7,0-12,10-19,24-24,40-24,48:edge@3,0-8,9-16,24-21,40-21,48:edge@11,0-17,11-22,24-27,40-27,48:dash@31,0-38,10-43,26-43,48:edge@27,0-34,11-40,27-40,48:edge@35,0-42,9-46,25-46,48",
            ),
            (
                "flat:curve:top-to-corner:mirror:lines",
                "flat:plan:grey@p0,48/14,48/20,36/5,40:grey@p5,40/20,36/24,24/14,24:grey@p14,24/24,24/29,8/19,8:grey@p19,8/29,8/29,0/19,0:grey@p24,48/38,48/44,40/32,36:grey@p32,36/44,40/48,24/38,20:grey@p38,20/48,24/48,0/38,0:dash@7,48-12,38-19,24-24,8-24,0:edge@3,48-8,39-16,24-21,8-21,0:edge@11,48-17,37-22,24-27,8-27,0:dash@31,48-38,38-43,22-43,0:edge@27,48-34,37-40,21-40,0:edge@35,48-42,39-46,23-46,0",
            ),
            (
                "flat:curve:top-to-bottom",
                "flat:plan:grey@p0,0/10,0/10,18/0,24:grey@p0,24/10,18/14,34/4,38:grey@p4,38/14,34/24,48/9,48:grey@p19,0/29,0/29,12/19,12:grey@p19,12/29,12/36,28/24,30:grey@p24,30/36,28/48,48/34,48",
            ),
            (
                "flat:curve:top-to-bottom:lines",
                "flat:plan:grey@p0,0/10,0/10,18/0,24:grey@p0,24/10,18/14,34/4,38:grey@p4,38/14,34/24,48/9,48:grey@p19,0/29,0/29,12/19,12:grey@p19,12/29,12/36,28/24,30:grey@p24,30/36,28/48,48/34,48:dash@5,0-5,21-9,36-16,48:edge@2,0-2,23-6,37-12,48:edge@8,0-8,19-12,35-21,48:dash@24,0-24,12-30,29-41,48:edge@21,0-21,12-26,30-37,48:edge@27,0-27,12-34,28-45,48",
            ),
        ] {
            let parts: Vec<&str> = name
                .strip_prefix("flat:curve:")
                .expect("a curve name")
                .split(':')
                .collect();
            let pieces = curve::pieces(&parts).expect(name);
            assert_eq!(format!("flat:plan:{pieces}"), plan, "{name}");
            assert_eq!(
                mesh(name).expect(name).triangles,
                mesh(plan).expect(plan).triangles,
                "{name}"
            );
        }
    }

    #[test]
    fn unknown_parameters_have_no_mesh() {
        for name in [
            "flat:curve",
            "flat:curve:bogus",
            "flat:curve:top-to-bottom:lines:mirror",
            "flat:fill:mauve",
            "flat:cut:lawn:0:0:0",
            "ground:slab:mauve",
            "ground:dome:olive",
            "flat:link:wavy:0-24:96-120",
            "flat:link:centre:0-24",
            "flat:link:centre:24-12:96-120",
            "flat:link:centre:0-24:96-400",
            "flat:tile:mauve",
            "flat:tile:none:khaki",
            "flat:tile:none:khaki@24",
            "flat:tile:none:khaki@24-12",
            "flat:tile:none:mauve@0-24",
        ] {
            assert!(mesh(name).is_none(), "{name}");
        }
    }
}
