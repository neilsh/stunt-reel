//! Flat ground plans (issues #2298-#2306): families of ground tiles, each drawn by painting areas
//! and markings onto a [`Canvas`] in layers. A tile's edge crossings, where its colours meet each
//! side, sit where the original's do, so tiles laid side by side line up.
//!
//! A later layer cuts its outline out of the layers under it, so the mesh is tiled: no two of its
//! faces share a point of the plane, and nothing fights for depth.

use super::geometry::{Path, area, counter_clockwise, dedup};
use super::{OpenModelMesh, Paint, mark_paving, tri};

mod air;
mod airfield;
mod runway_glyphs;

#[cfg(test)]
/// Every name of this module's families that a prop row draws, or a test pins.
pub(super) const FLAT: &[&str] = &[
    "flat:fill:sage",
    "flat:fill:dirt",
    "flat:fill:moss",
    "flat:apron:stands:48x80:2",
    "flat:apron:tiedown:64x44:5",
    "flat:spur:24x128:35-:none:grey@160-320",
    "flat:spur:24x128:20+:none:grey@118-272",
    "flat:windsock:12x16",
    "flat:disc:moss",
    "flat:air:apron@0-24,0-13:roof@12-16,3-12:grey@0-48,13-16:grey@0-48,33-36:grey@0-48,40-41:grey@41-43,13-41:apron@6-23,41-48:red@6-15,42-48:red@16-20,45-48:runway@0-48,19-26",
    "flat:air:apron@0-24,0-15:roof@3-8,2-11:roof@13-18,2-11:grey@0-48,15-19:grey@0-48,38-42:grey@0-48,46-48:runway@0-48,22-31",
    "flat:air:apron@0-48,0-15:roof@3-15,0-11:roof@40-45,3-12:grey@0-48,15-19:grey@19-48,38-42:grey@23-25,42-46:grey@0-48,46-48:runway@0-48,22-31",
    "flat:air:apron@0-48,0-15:roof@6-18,0-11:roof@21-33,0-11:roof@36-48,0-11:grey@0-48,15-19:grey@0-48,46-48:runway@0-48,22-31",
    "flat:air:apron@0-48,0-22:grey@0-48,22-48:none@0-48,26-32:none@0-48,38-44:grey@6,32-12,26~2:grey@36,26-42,32~2:grey@14,38-20,44~2:grey@28,44-34,38~2:runway@0-48,32-38:none@5-43,19-21:pale@o7-17,0-10:pale@o31-41,0-10",
    "flat:air:apron@0-48,0-48:none@0-31,4-44:pale@34-45,6-22:pale@34-45,26-42",
    "flat:air:apron@0-48,32-48:grey@0-48,0-4:grey@0-48,28-32:grey@13,10-33,22~6:runway@0-48,5-13:runway@0-48,19-26:pale@o7-17,38-48:pale@o31-41,38-48",
    "flat:air:apron@41-48,0-48:apron@39-41,0-8:grey@33-39,0-48:grey@0-6,0-48:grey@3,46-17,28~5:grey@22,20-36,4~6:runway@15-24,0-48",
    "flat:air:apron@41-48,0-48:apron@39-48,40-48:grey@33-39,0-48:grey@0-6,0-48:grey@3,2-17,20~5:grey@23,25-35,46~6:runway@15-24,0-48",
    "flat:air:grey@0-1,0-48:grey@3-5,0-48:grey@7-8,0-48:grey@0-8,46-48:grey@37-38,0-48:grey@39-42,0-48:grey@44-46,0-48:grey@47-48,0-48",
    "flat:air:grey@0-1,0-48:grey@3-5,0-48:grey@7-8,0-48:grey@37-38,0-48:grey@39-42,0-48:grey@44-46,0-48:grey@47-48,0-48:apron@18-30,0-48:none@19-29,0-25",
    "flat:air:grey@0-1,0-48:grey@3-5,0-48:grey@7-8,0-48:grey@37-38,0-48:grey@39-42,0-48:grey@44-46,0-48:grey@47-48,0-48:apron@18-37,0-48:none@19-28,18-44:none@18-20,44-48:none@28-30,40-48:roof@22-28,30-42:pale@v34,13,3,5:pale@v34,35,3,5",
    "flat:air:grey@0-1,0-48:grey@3-5,0-48:grey@7-8,0-48:grey@37-38,0-48:grey@39-42,0-48:grey@44-46,0-48:grey@47-48,0-48:apron@8-37,0-48:pale@20-28,0-12:pale@20-28,36-48:pale@v14,13,3,5:pale@v14,35,3,5:pale@v34,13,3,5:pale@v34,35,3,5:field@16-19,19-30:field@29-32,19-30:slate@v24,24,3,6",
    "flat:air:grey@0-3,0-48:grey@43-48,0-48:grey@25-39,0-48:keys@25-39,18-22",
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
    "flat:air:paint@t8.L/3/0-48,0-48",
    "flat:air:paint@t8.R/3/0-48,0-48",
    "flat:plan:apron@0-24,0-48:tar@24-48,0-48:apron@o24-46,4-20:tar@o8-20,1-13:tar@14,13-14,24~1:tar@2-6,10-30:tar@22-26,10-22:grass@23-25,12-20:tar@2-22,32-46",
    "flat:plan:concrete@0-48,0-48:mark@4,16-44,16:mark@4,32-44,32:mark@4,8-4,16:mark@4,32-4,40:mark@8,8-8,16:mark@8,32-8,40:mark@12,8-12,16:mark@12,32-12,40:mark@16,8-16,16:mark@16,32-16,40:mark@20,8-20,16:mark@20,32-20,40:mark@24,8-24,16:mark@24,32-24,40:mark@28,8-28,16:mark@28,32-28,40:mark@32,8-32,16:mark@32,32-32,40:mark@36,8-36,16:mark@36,32-36,40:mark@40,8-40,16:mark@40,32-40,40:mark@44,8-44,16:mark@44,32-44,40",
    "flat:plan:concrete@0-48,0-48:pale@6-18,6-42:pale@30-42,6-42",
    "flat:plan:field@0-48,0-48:none@p0,0/3,0/0,3:clay@2-26,2-26:field@6-20,6-20:clay@v13,13,2,2:white@4-6,4-6:white@19-21,3-5:white@19-21,19-21:white@3-5,19-21",
    "flat:plan:field@0-48,0-48:pale@6-42,6-42:roof@p6,42/12,36/36,36/42,42:red@9-10,19-24:earth@12-36,12-36:khaki@p12,16/16,12/36,32/32,36:water@p22,13/28,14/30,22/30,30/26,33/22,28/21,20",
    "flat:plan:field@0-48,0-48:pale@6-42,6-42:roof@p6,42/12,36/36,36/42,42:red@9-10,19-24:sand@12-18,12-36:cyan@18-36,12-36",
    "flat:plan:field@0-48,0-48:pale@6-42,6-42:roof@p6,42/12,36/36,36/42,42:red@9-10,19-24:sand@12-18,12-36:cyan@18-36,12-36:water@12-16,22-25",
    "flat:plan:grass@0-48,0-48:path@24-25,0-24:path@0-48,23-26:path@p24,24/27,24/3,48/0,48:path@33-39,21-27",
    "flat:plan:grey@0,48-4,40-12,34-24,32-48,32~1:grey@48,0-27,0-12,3-0,8~1",
    "flat:plan:grey@0-48,0-48:concrete@18-48,0-48:grey@33-48,0-24:pale@6-12,18-24:pale@6-12,30-42",
    "flat:plan:grey@0-48,0-48:none@p0,16/48,24/0,32:edge@0,2-48,2:edge@0,46-48,46:mark@0,8-36,14-48,18:mark@0,40-36,34-48,30:edge@0,14-44,23:edge@0,34-44,25",
    "flat:plan:grey@48,0-40,8-30,14-16,16-0,16~1:grey@0,48-21,48-34,46-48,40~1",
    "flat:plan:grey@p0,0/29,0/48,48/19,48:edge@3,0-22,48:edge@25,0-44,48:dash@14,0-33,48",
    "flat:plan:grey@p0,0/48,0/48,12/43,24/39,30/29,36/19,36/10,30/5,24/0,12:grey@10-19,30-48:field@p10,0/38,0/39,8/36,16/30,22/24,25/18,22/12,16/9,8:edge@11,30-11,48:edge@18,30-18,48:dash@14,31-14,48",
    "flat:plan:grey@p0,0/48,0/48,48/30,30/36,24/42,6/24,12/18,18:none@p24,3/42,3/24,9:none@p45,6/45,24/39,24",
    "flat:plan:grey@p0,32/48,0/12,48/0,48",
    "flat:plan:grey@p29,24/48,0/48,30:none@p48,18/48,30/40,26:grey@p0,48/48,48/48,30/40,24/19,24/10,30/5,36:grey@10-19,0-30:field@p10,48/38,48/39,40/36,32/30,26/24,23/18,26/12,32/9,40:edge@11,0-11,24:edge@18,0-18,24:dash@14,0-14,24:dash@48,9-34,27:edge@48,2-30,25:edge@48,17-38,29",
    "flat:plan:paint@t8/3/0-48,0-48",
    "flat:plan:pale@0-48,0-48:field@p8,8/48,8/48,48/1,48/8,40:dark@p38,8/48,0/48,48:grass@p24,24/36,40/12,40:dirt@8-16,8-16:paint@9-10,9-10:paint@14-15,9-10:paint@9-10,14-15:paint@14-15,14-15",
    "flat:plan:tar@0-48,0-48:rust@0-1,9-39*16+3",
    "flat:plan:tar@0-48,0-48:rust@0-1,9-39*16+3:rail@0-48,12-13:rail@0-48,35-36",
    "flat:air:grey@3-43,13-16:grey@19-43,33-36:grey@5-44,40-41:grey@43-44,3-41:grey@38-39,13-41:grey@4-5,13-46:apron@9-28,0-13:apron@32-36,0-13:apron@33-36,41-48:roof@10-11,0-9*3+2:roof@17-19,0-9:roof@22-23,3-10:roof@25-26,2-9*2+2:roof@34-35,3-12:roof@44-45,0-12:red@33-35,42-48:roof@2-3,6-12:roof@3-4,42-48*2+2:runway@0-48,19-26",
    "flat:air:grey@0-39,13-16:grey@0-38,33-36:grey@0-40,40-41:grey@39-40,3-41:grey@37-38,33-41:grey@28-29,13-41:apron@15-23,0-13:apron@0-8,0-13:apron@17-23,41-48:roof@19-21,3-12:roof@1-3,2-9*2+3:roof@40-42,0-12:red@17-20,42-48:red@21-22,45-48:runway@0-48,19-26",
    "flat:air:grey@8-48,13-16:grey@39-48,33-36:grey@40-41,36-39:grey@10-48,40-41:grey@8-9,7-13:grey@9-10,13-46:apron@18-48,0-13:roof@20-23,0-9*3+4:roof@34-38,0-9:roof@46-47,3-10:roof@6-8,6-12:roof@7-9,42-48*2+3:runway@0-48,19-26",
    "flat:plan:grey@18-27,0-1:grey@0-27,9-10:grey@33-42,9-10:grey@4-42,18-19:grey@4-48,27-28:grey@11-41,37-38:grey@3-19,40-41:grey@11-19,47-48:grey@0-1,9-28:grey@4-5,9-28:grey@11-12,9-38:grey@18-19,0-48:grey@26-27,0-38:grey@33-34,9-38:grey@41-42,9-28:grey@40-41,28-38:red@6-7,12-13*3+7:red@35-36,12-13:pale@9-10,13-14*3+7:pale@38-39,13-14:dark@7-8,15-16*3+7:dark@36-37,15-16:clay@9-10,16-17*3+7:clay@38-39,16-17:pale@6-7,20-21*3+7:pale@35-36,20-21:red@9-10,22-23*3+7:red@38-39,22-23:dark@6-7,24-25*3+7:dark@35-36,24-25:clay@8-9,25-26*3+7:clay@37-38,25-26:red@13-14,30-31*2+7:red@28-29,30-31*2+7:pale@16-17,31-32*2+7:pale@31-32,31-32*2+7:dark@14-15,33-34*2+7:dark@29-30,33-34*2+7:clay@16-17,35-36*2+7:clay@31-32,35-36*2+7:red@20-21,3-4:dark@23-24,2-3:pale@23-24,5-6:clay@20-21,7-8",
    "flat:plan:grey@24-33,0-1:grey@24-33,8-9:grey@16-41,16-17:grey@0-48,24-25:grey@0-48,32-33:grey@8-41,40-41:grey@16-25,47-48:grey@32-41,47-48:grey@0-1,24-32:grey@8-9,24-40:grey@16-17,16-48:grey@24-25,0-48:grey@32-33,0-48:grey@40-41,16-48:grey@47-48,24-32:pale@5-6,26-27*2+8:pale@29-30,26-27*3+8:red@3-4,28-29*2+8:red@27-28,28-29*3+8:dark@2-3,30-31*2+3:dark@10-11,30-31*3+16:dark@13-14,30-31*3+16:dark@34-35,30-31*2+3:clay@6-7,31-32*2+8:clay@30-31,31-32*3+8:red@10-11,34-35*4+8:dark@13-14,35-36*4+8:pale@12-13,37-38*4+8:clay@10-11,39-40*4+8:dark@14-15,39-40*4+8:red@18-19,18-19*3+8:dark@21-22,19-20*3+8:pale@20-21,21-22*3+8:clay@18-19,23-24*3+8:dark@22-23,23-24*3+8:pale@21-22,42-43*2+16:red@19-20,44-45*2+16:dark@18-19,46-47*2+3:dark@34-35,46-47*2+3:red@26-27,2-3:dark@29-30,3-4:pale@28-29,5-6:clay@26-27,7-8:dark@30-31,7-8:pale@29-30,10-11:red@27-28,12-13:dark@26-27,14-15*2+3:clay@30-31,15-16",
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
/// A road's centre dashes, softer than its solid lines.
const DASH: Paint = flat_paint(47);
const LAWN: Paint = flat_paint(196);
const APRON: Paint = flat_paint(39);
const CONCRETE: Paint = flat_paint(43);
/// The airfield's light slabs.
const SLAB_CONCRETE: Paint = flat_paint(46);

/// The paints the modern look draws as paving ([`mark_paving`]).
const PAVING: [Paint; 4] = [ASPHALT, APRON, CONCRETE, SLAB_CONCRETE];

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
    ("apron", APRON),
    ("pale", flat_paint(48)),
    ("roof", flat_paint(45)),
    ("red", flat_paint(22)),
    ("brown", flat_paint(145)),
    ("slate", flat_paint(153)),
    // Lots, rails, parks and painted markings: concrete, dark tarmac, rust-brown ties, steel
    // rails, park grass, pale paths, red clay, white and grey paint and dune sand.
    ("concrete", CONCRETE),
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
    let parts: Vec<&str> = name.strip_prefix("flat:")?.split(':').collect();
    let canvas = match parts.as_slice() {
        ["fill", c] => Canvas::filled(colour(c)?),
        ["disc", c] => disc(colour(c)?),
        ["apron", kind, size, count] => airfield::apron(kind, size, count)?,
        ["spur", size, hold, base, layers @ ..] => airfield::spur(size, hold, tile(base, layers)?)?,
        ["windsock", size] => airfield::windsock(size)?,
        ["air" | "plan", pieces @ ..] => air::compound(pieces)?,
        _ => return None,
    };
    Some(canvas.into_mesh())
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

/// A road's markings: `centre` a yellow centre line and dashed grey lanes, `edges` a yellow
/// centre line and white edge lines, `dashed` yellow edge lines and a dashed grey centre,
/// `taxiway` an airfield taxiway's solid yellow centre line between double yellow edge lines,
/// `plain` none.
#[derive(Clone, Copy)]
enum RoadStyle {
    Centre,
    Taxiway,
    Edges,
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
            "dashed" => Self::Dashed,
            "plain" => Self::Plain,
            "taxiway" => Self::Taxiway,
            _ => return None,
        })
    }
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
                canvas.strip(line, (at - LINE, at + LINE), (s, s + period * 0.5), DASH);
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
        Path::new(line).visit_strip((s0, s1), &inner, &outer, |corners| {
            self.convex(&corners, paint);
        });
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
                let start = mesh.triangles.len();
                if cross < 0.0 {
                    tri(&mut mesh, lift(first), lift(b), lift(c), paint);
                } else {
                    tri(&mut mesh, lift(first), lift(c), lift(b), paint);
                }
                if PAVING.contains(&paint) {
                    mark_paving(&mut mesh, start);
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
    Path::new(line).length()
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
    super::geometry::triangles(outline).map_or_else(Vec::new, |pieces| {
        pieces.into_iter().map(Vec::from).collect()
    })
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

#[cfg(test)]
mod tests {
    use super::*;

    /// The mesh of `name`, drawing a `flat:tile` name, which no row has now, with [`tile`],
    /// which the spurs still use.
    fn mesh(name: &str) -> Option<OpenModelMesh> {
        let Some(rest) = name.strip_prefix("flat:tile:") else {
            return super::mesh(name);
        };
        let mut parts = rest.split(':');
        let base = parts.next()?;
        Some(tile(base, &parts.collect::<Vec<_>>())?.into_mesh())
    }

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
        let (name, want) = ("flat:coast", PINNED_COAST);
        let got = fingerprint(&super::super::generator_mesh(name).expect(name));
        assert_eq!(got.0, want.0, "{name} triangle count");
        assert!((got.1 - want.1).abs() < 1e-3, "{name}: {got:?} is {want:?}");
    }

    const PINNED_COAST: (usize, f64) = (6, 3_821.400_002);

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
        let marked = mesh("flat:tile:none:grey@48-96+144-192/dashed").expect("marked");
        assert!(marked.triangles.len() > plain.triangles.len());
        assert!(
            covered(&marked) >= covered(&plain) - 1e-4,
            "no road is lost"
        );
        for name in [
            "flat:tile:none:grey@48-96/dashed",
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
    fn unknown_parameters_have_no_mesh() {
        for name in [
            "flat:fill:mauve",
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
