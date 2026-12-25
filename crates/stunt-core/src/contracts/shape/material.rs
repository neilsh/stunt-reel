//! Modern-look materials of open-model faces, and the table a [`SodVertex`]'s surface slot names.

use super::{SodModelIr, SodVertex};

/// When an [`EmissiveMaterial`] glows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
pub enum Activation {
    /// By the frame's night share: not at all by day, fading in at dusk.
    #[default]
    NightGated,
    /// Day and night.
    Always,
}

/// The windows the modern look draws under surface detail, on an upright face of a scenery prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
pub enum WindowMode {
    /// None.
    #[default]
    None,
    /// A procedural grid of window panes over the face, from world height 4.6 m up.
    Grid,
    /// The whole face is one pane.
    Glass,
}

/// What the modern look's surface detail draws a level face of terrain or a scenery prop as.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
pub enum GroundKind {
    /// By its palette colour: a water-ramp blue is water, other colours take their family's
    /// ground pattern.
    #[default]
    ByColour,
    /// No ground pattern and no water.
    Plain,
    /// The green family's pattern, whatever the colour.
    Grass,
    /// The warm family's pattern, whatever the colour.
    Sand,
    /// The grey family's pattern, whatever the colour.
    Tarmac,
    /// Rippling water, whatever the colour.
    Water,
}

/// How the modern look reflects the sun and the sky off an open-model face.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
pub enum Sheen {
    /// No reflection.
    #[default]
    Matt,
    /// Reflects most light, tinted by the face's colour.
    Metal,
    /// A pane with a sharp highlight, reflecting more at a grazing angle.
    Glass,
    /// Glossy paint: the reflection lies over the colour and never darkens it.
    Paint,
}

/// What the modern look adds to or draws on a face; no other look reads it (`[I3]`), except `crisp`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct EmissiveMaterial {
    /// The light's colour, linear RGB, as glTF's `emissiveFactor`.
    pub colour: [f32; 3],
    /// What [`Self::colour`] is multiplied by.
    pub strength: f32,
    /// When it glows.
    pub activation: Activation,
    /// The windows drawn on the face.
    pub window: WindowMode,
    /// What a level face is drawn as.
    #[cfg_attr(feature = "serde", serde(default))]
    pub ground: GroundKind,
    /// How it reflects light. A face with a sheen takes no ground pattern and never draws as
    /// water.
    #[cfg_attr(feature = "serde", serde(default))]
    pub sheen: Sheen,
    /// Whether the face takes no outline, so marks under a Mode 13h pixel wide do not swell
    /// over their neighbours. Unlike the rest, the outline pass reads it in every look that
    /// draws open models.
    #[cfg_attr(feature = "serde", serde(default))]
    pub crisp: bool,
}

impl EmissiveMaterial {
    /// A face that glows in the sRGB colour `rgb` at night and is unchanged by day.
    #[must_use]
    pub fn night(rgb: [u8; 3]) -> Self {
        Self {
            colour: rgb.map(srgb_to_linear),
            strength: 1.0,
            ..Self::default()
        }
    }
}

/// The sRGB byte `v` as linear light in `0..=1`.
fn srgb_to_linear(v: u8) -> f32 {
    let c = f32::from(v) / 255.0;
    if c <= 0.040_45 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// An unlit material of `window` and `ground`.
const fn unlit(window: WindowMode, ground: GroundKind) -> EmissiveMaterial {
    EmissiveMaterial {
        colour: [0.0; 3],
        strength: 0.0,
        activation: Activation::NightGated,
        window,
        ground,
        sheen: Sheen::Matt,
        crisp: false,
    }
}

/// The slots every [`MaterialTable`] starts with: slot 0, a face with no material, then an
/// unlit window grid and pane, then an unlit face of each named [`GroundKind`], so that a full
/// table never drops one.
const BUILT_IN: [EmissiveMaterial; 8] = [
    unlit(WindowMode::None, GroundKind::ByColour),
    unlit(WindowMode::Grid, GroundKind::ByColour),
    unlit(WindowMode::Glass, GroundKind::ByColour),
    unlit(WindowMode::None, GroundKind::Plain),
    unlit(WindowMode::None, GroundKind::Grass),
    unlit(WindowMode::None, GroundKind::Sand),
    unlit(WindowMode::None, GroundKind::Tarmac),
    unlit(WindowMode::None, GroundKind::Water),
];

/// How many slots a [`MaterialTable`] has: a slot is a non-negative `i8`
/// ([`SodVertex::surface`]).
pub const MATERIAL_SLOTS: usize = 128;

/// The distinct materials a mesh's, a shape's or a scene's faces name by slot.
///
/// The first eight slots are the same in every table, all unlit: 0 no material, 1
/// [`WindowMode::Grid`], 2 [`WindowMode::Glass`], then 3 to 7 [`GroundKind::Plain`],
/// [`GroundKind::Grass`], [`GroundKind::Sand`], [`GroundKind::Tarmac`] and
/// [`GroundKind::Water`]. The rest are added by [`Self::intern`].
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MaterialTable(Vec<EmissiveMaterial>);

impl MaterialTable {
    /// Whether it holds no material past the built-in slots.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Every slot's material, from slot 0, at most [`MATERIAL_SLOTS`].
    pub fn slots(&self) -> impl Iterator<Item = &EmissiveMaterial> {
        BUILT_IN.iter().chain(&self.0).take(MATERIAL_SLOTS)
    }

    /// The slot of `material`, added when the table lacks it; `None` when the table is full.
    pub fn intern(&mut self, material: EmissiveMaterial) -> Option<u8> {
        if let Some(slot) = self.slots().position(|m| *m == material) {
            return u8::try_from(slot).ok();
        }
        let slot = BUILT_IN.len().saturating_add(self.0.len());
        if slot >= MATERIAL_SLOTS {
            return None;
        }
        self.0.push(material);
        u8::try_from(slot).ok()
    }

    /// Adds `other`'s materials, and maps its slots to this table's.
    pub fn absorb(&mut self, other: &Self) -> SlotMap {
        SlotMap(other.slots().map(|m| self.intern(*m)).collect())
    }

    /// Moves `ir`'s own materials into this table and renumbers its vertices to match, leaving
    /// [`SodModelIr::materials`] empty; returns how many did not fit, whose faces lose them. A
    /// second call changes nothing.
    pub fn adopt(&mut self, ir: &mut SodModelIr) -> usize {
        if ir.materials.is_empty() {
            return 0;
        }
        let map = self.absorb(&core::mem::take(&mut ir.materials));
        for v in &mut ir.vertices {
            v.set_surface(map.slot(v.surface()));
        }
        map.dropped()
    }
}

/// One [`MaterialTable`]'s slots in another ([`MaterialTable::absorb`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotMap(Vec<Option<u8>>);

impl SlotMap {
    /// Where `slot` went; 0, no material, when the other table was full or never had it.
    #[must_use]
    pub fn slot(&self, slot: u8) -> u8 {
        self.0
            .get(usize::from(slot))
            .copied()
            .flatten()
            .unwrap_or(0)
    }

    /// How many materials did not fit.
    #[must_use]
    pub fn dropped(&self) -> usize {
        self.0.iter().filter(|s| s.is_none()).count()
    }
}

impl SodVertex {
    /// The slot of the vertex's face in the [`MaterialTable`] of its shape, or of its scene once
    /// [`MaterialTable::adopt`]ed; 0 for none.
    #[must_use]
    pub fn surface(&self) -> u8 {
        u8::try_from(self.smooth_normal[3]).unwrap_or(0)
    }

    /// Sets [`Self::surface`]; a slot past [`MATERIAL_SLOTS`] sets none.
    pub fn set_surface(&mut self, slot: u8) {
        self.smooth_normal[3] = i8::try_from(slot).unwrap_or(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lit(n: u8) -> EmissiveMaterial {
        EmissiveMaterial::night([n, 200, 0])
    }

    fn vertex(smooth_normal: [i8; 4]) -> SodVertex {
        SodVertex {
            position: [0.0; 3],
            normal: [0.0, 1.0, 0.0],
            palette_index: 7,
            flags: 0,
            scenery_class: 0,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal,
        }
    }

    /// A shape of one vertex per slot in `slots`, naming `materials`.
    fn shape(materials: &[EmissiveMaterial], slots: &[u8]) -> SodModelIr {
        let mut ir = SodModelIr::new("shape");
        for m in materials {
            ir.materials.intern(*m).expect("room in the table");
        }
        for &slot in slots {
            let mut v = vertex([1, 2, 3, 0]);
            v.set_surface(slot);
            ir.vertices.push(v);
        }
        ir
    }

    fn surfaces(ir: &SodModelIr) -> Vec<u8> {
        ir.vertices.iter().map(SodVertex::surface).collect()
    }

    #[test]
    fn a_surface_slot_is_kept_beside_the_normal() {
        let mut v = vertex([1, -2, 3, 0]);
        assert_eq!(v.surface(), 0, "no material until one is set");
        for (set, want) in [(3, 3), (127, 127), (128, 0), (255, 0)] {
            v.set_surface(set);
            assert_eq!(v.surface(), want, "set to {set}");
            assert_eq!(v.smooth_normal[..3], [1, -2, 3], "set to {set}");
        }
    }

    #[test]
    fn a_table_starts_with_the_unlit_slots_and_keeps_one_of_each_material() {
        let mut table = MaterialTable::default();
        assert!(table.is_empty());
        let built_in: Vec<_> = table
            .slots()
            .map(|m| (m.window, m.ground, m.strength))
            .collect();
        assert_eq!(
            built_in,
            [
                (WindowMode::None, GroundKind::ByColour, 0.0),
                (WindowMode::Grid, GroundKind::ByColour, 0.0),
                (WindowMode::Glass, GroundKind::ByColour, 0.0),
                (WindowMode::None, GroundKind::Plain, 0.0),
                (WindowMode::None, GroundKind::Grass, 0.0),
                (WindowMode::None, GroundKind::Sand, 0.0),
                (WindowMode::None, GroundKind::Tarmac, 0.0),
                (WindowMode::None, GroundKind::Water, 0.0),
            ]
        );
        assert_eq!(table.intern(lit(1)), Some(8));
        assert_eq!(table.intern(lit(2)), Some(9));
        assert_eq!(table.intern(lit(1)), Some(8), "the same material again");
        assert_eq!(table.slots().count(), 10);
    }

    #[test]
    fn a_full_table_takes_no_more_materials() {
        let mut table = MaterialTable::default();
        for n in 0..120 {
            assert_eq!(table.intern(lit(n)), Some(n + 8));
        }
        assert_eq!(table.intern(lit(200)), None);
        assert_eq!(table.intern(lit(7)), Some(15), "one it has still resolves");
        assert_eq!(table.slots().count(), MATERIAL_SLOTS);

        let mut ir = shape(&[lit(7), lit(200)], &[8, 9]);
        assert_eq!(table.adopt(&mut ir), 1, "one material did not fit");
        assert_eq!(surfaces(&ir), [15, 0], "whose faces lose it");
    }

    #[test]
    fn adopting_shapes_renumbers_their_faces_once() {
        let mut table = MaterialTable::default();
        let mut first = shape(&[lit(1), lit(2)], &[0, 1, 8, 9]);
        let mut second = shape(&[lit(3), lit(2)], &[7, 8, 9]);
        assert_eq!(table.adopt(&mut first), 0);
        assert_eq!(table.adopt(&mut second), 0);
        assert_eq!(surfaces(&first), [0, 1, 8, 9]);
        assert_eq!(surfaces(&second), [7, 10, 9], "lit(2) is shared");
        assert!(second.materials.is_empty());
        assert_eq!(table.adopt(&mut second), 0);
        assert_eq!(
            surfaces(&second),
            [7, 10, 9],
            "a second call changes nothing"
        );
        assert!(
            second
                .vertices
                .iter()
                .all(|v| v.smooth_normal[..3] == [1, 2, 3])
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn a_material_written_without_a_ground_kind_loads_as_by_colour() {
        let water = EmissiveMaterial {
            ground: GroundKind::Water,
            ..lit(1)
        };
        let mut json = serde_json::to_value(water).expect("serializes");
        assert_eq!(json["ground"], "water");
        assert_eq!(
            serde_json::from_value::<EmissiveMaterial>(json.clone()).expect("loads"),
            water
        );
        json.as_object_mut().expect("an object").remove("ground");
        assert_eq!(
            serde_json::from_value::<EmissiveMaterial>(json).expect("loads"),
            lit(1)
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn a_material_written_without_a_sheen_loads_as_matt() {
        for (sheen, name) in [
            (Sheen::Matt, "matt"),
            (Sheen::Metal, "metal"),
            (Sheen::Glass, "glass"),
            (Sheen::Paint, "paint"),
        ] {
            let material = EmissiveMaterial { sheen, ..lit(1) };
            let mut json = serde_json::to_value(material).expect("serializes");
            assert_eq!(json["sheen"], name);
            assert_eq!(
                serde_json::from_value::<EmissiveMaterial>(json.clone()).expect("loads"),
                material
            );
            json.as_object_mut().expect("an object").remove("sheen");
            assert_eq!(
                serde_json::from_value::<EmissiveMaterial>(json).expect("loads"),
                lit(1)
            );
        }
    }

    #[test]
    fn a_night_material_is_linear() {
        let EmissiveMaterial { colour, .. } = EmissiveMaterial::night([0, 255, 128]);
        assert_eq!(colour[0], 0.0);
        assert!((colour[1] - 1.0).abs() < 1e-6);
        assert!((colour[2] - 0.2158).abs() < 1e-3, "{}", colour[2]);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn a_material_saved_without_crisp_takes_an_outline() {
        let crisp = EmissiveMaterial {
            crisp: true,
            ..EmissiveMaterial::default()
        };
        let mut json = serde_json::to_value(crisp).expect("writes");
        let back: EmissiveMaterial = serde_json::from_value(json.clone()).expect("reads");
        assert_eq!(back, crisp);
        json.as_object_mut()
            .expect("an object")
            .remove("crisp")
            .expect("written");
        let old: EmissiveMaterial = serde_json::from_value(json).expect("reads");
        assert!(!old.crisp);
    }
}
