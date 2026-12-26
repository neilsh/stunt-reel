//! The builder a recipe fills: placed solids with their colour and look, settled into the
//! prop's box and turned into an [`OpenModelMesh`] with corner colours and normals.

#![expect(
    clippy::indexing_slicing,
    reason = "x, y and z of a `[f32; 3]` indexed by an axis in 0..3"
)]

use core::ops::Range;

use stunt_core::contracts::{EmissiveMaterial, GroundKind, Sheen, WindowMode};
use stunt_core::world::{MeshJoint, NIGHT_FACE_ENTRIES, OpenModelMesh, SmoothTriangle};

use crate::colour::swatch;
use crate::decal::{Decal, emit_decals};
use crate::recipe::Budget;
use crate::solid::{Face, Solid, bounds, dot, facet, unit};
use crate::space::{Axis, Box3, Frame};

/// The ellipsoid a crown fills: its leaf normals lean away from its middle, so a crown of many
/// balls lights as one dome, and its colours darken low and inside, as cheap ambient occlusion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Canopy {
    /// The middle, in metres.
    pub centre: [f32; 3],
    /// The half sizes along the canopy's local x, y and z, in metres, each above zero.
    pub radii: [f32; 3],
    /// The unit directions of the canopy's local x, y and z in model space; [`Self::IDENTITY_AXES`]
    /// when unrotated.
    pub axes: [[f32; 3]; 3],
}

impl Canopy {
    /// The unrotated axes: local `x`, `y` and `z` point along model `+x`, `+y` and `+z`.
    pub const IDENTITY_AXES: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

    /// An unrotated canopy at `centre` with half sizes `radii`.
    #[must_use]
    pub const fn new(centre: [f32; 3], radii: [f32; 3]) -> Self {
        Self {
            centre,
            radii,
            axes: Self::IDENTITY_AXES,
        }
    }
}

/// How a solid shades: its normals and its colour across its corners.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Look {
    /// Facet normals and one colour, even on a smooth solid's faces.
    Flat,
    /// The solid's own smooth normals on its smooth faces, one colour.
    Smooth,
    /// As [`Self::Smooth`], and Mode 13h shades the smooth faces too, as Gouraud polygons.
    Gouraud,
    /// Normals leaning to the canopy's, and corners darker low and inside it.
    Canopy(Canopy),
    /// Facet normals, and corners darker low and inside the canopy.
    FlatShaded(Canopy),
    /// Night-lit faces in palette index [`NIGHT_FACE_ENTRIES`]`[0]` (`213`), with facet normals and
    /// un-recoloured corners.
    NightLit,
    /// As [`Self::Flat`], and the modern look adds the material's light to the faces.
    Emissive(EmissiveMaterial),
    /// As [`Self::Flat`], and the modern look draws these windows on the upright faces.
    Windows(WindowMode),
    /// As [`Self::Flat`], and the faces take no outline, so fine marks keep their size at a
    /// distance.
    Crisp,
}

impl Look {
    /// The look with `f` applied to its canopy, if it has one.
    fn map_canopy(self, f: impl FnOnce(Canopy) -> Canopy) -> Self {
        match self {
            Self::Canopy(c) => Self::Canopy(f(c)),
            Self::FlatShaded(c) => Self::FlatShaded(f(c)),
            other => other,
        }
    }
}

/// The greatest `|normal.y|` of a face [`Look::Windows`] marks: the modern look's
/// `WINDOW_VERTICAL` (`mode13h.wgsl`), past which it draws no window. Only a face past it takes
/// [`Model::ground`]'s kind.
pub const UPRIGHT_COS: f32 = 0.1;

/// The least `|normal.y|` of a level face: the modern look's `WATER_LEVEL_COS`
/// (`mode13h.wgsl`), above which an unmarked face in a water-ramp blue draws as water
/// ([`Model::ground`]).
pub const LEVEL_COS: f32 = 0.95;

/// How much of a canopy leaf's normal is the canopy's, the rest its own.
const CANOPY_LEAN: f32 = 0.65;
/// How much darker a canopy corner is at its lowest and innermost than on top and outside.
const CANOPY_SHADOW: f32 = 0.3;

/// A v1 single-axis joint: a range of solids turning about `pivot` on `axis` by the bank word
/// `operand`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Joint {
    /// The point it turns about, in model space.
    pub pivot: [f32; 3],
    /// The unit signed principal axis (`±x`, `±y` or `±z`) it turns about, right-handed.
    pub axis: [f32; 3],
    /// The non-zero bank word operand that angles it.
    pub operand: u16,
}

impl Joint {
    /// This joint with its axis snapped to the principal one it names.
    ///
    /// # Errors
    /// [`JointError::ZeroOperand`] or [`JointError::NonPrincipalAxis`].
    pub(crate) fn checked(self) -> Result<Self, JointError> {
        if self.operand == 0 {
            return Err(JointError::ZeroOperand);
        }
        let Some(axis) = principal_axis(self.axis) else {
            return Err(JointError::NonPrincipalAxis);
        };
        Ok(Self { axis, ..self })
    }
}

/// Why a [`Joint`] cannot be added to a model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JointError {
    /// The joint's angle-bank operand is zero.
    ZeroOperand,
    /// The joint's axis is not within `1e-5` of `±x`, `±y` or `±z`.
    NonPrincipalAxis,
    /// The jointed child carries lamps, which cannot turn with a joint.
    LampsInJoint,
    /// The jointed child already contains a joint.
    NestedJoint,
    /// A non-uniform scale or fit would stretch a jointed model's motion ellipse.
    NonUniformJointTransform,
}

impl std::fmt::Display for JointError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ZeroOperand => write!(f, "joint operand is zero"),
            Self::NonPrincipalAxis => {
                write!(f, "joint axis is not within 1e-5 of ±x, ±y or ±z")
            }
            Self::LampsInJoint => write!(f, "a jointed child cannot carry lamps"),
            Self::NestedJoint => write!(f, "a jointed child cannot already contain a joint"),
            Self::NonUniformJointTransform => {
                write!(
                    f,
                    "a jointed model cannot be scaled or fitted non-uniformly"
                )
            }
        }
    }
}

impl std::error::Error for JointError {}

/// How [`Model::finish_with`] settles the model into its box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FitMode {
    /// Stretch the model to touch every side of the box.
    #[default]
    Stretch,
    /// Keep local floor-centred metres unstretched.
    Exact,
}

/// What the modern look is told a solid or a face is made of.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Marks {
    ground: GroundKind,
    sheen: Sheen,
}

/// A shaded solid: a placed solid, its colour and look.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ShadedSolid {
    pub(crate) solid: Solid,
    pub(crate) rgb: [u8; 3],
    /// One colour and marks per face, in the faces' order, or empty when every face takes
    /// `rgb` and `marks`.
    pub(crate) face_paint: Vec<([u8; 3], Marks)>,
    pub(crate) look: Look,
    pub(crate) marks: Marks,
    /// Set on a decal, which is emitted after every other solid.
    pub(crate) decal: Option<Decal>,
}

/// A joint and the disjoint range of [`Model::solids`] that turns with it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct JointSpan {
    pub(crate) joint: Joint,
    pub(crate) solid_range: Range<usize>,
}

/// A model under construction, in metres, `y` up.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Model {
    pub(crate) solids: Vec<ShadedSolid>,
    lamps: Vec<([f32; 3], u8)>,
    pub(crate) joints: Vec<JointSpan>,
}

impl Model {
    /// An empty model.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The least and greatest corner of the model's vertices, or `None` when it has none.
    #[must_use]
    pub fn bounds(&self) -> Option<Box3> {
        if !self.solids.iter().any(|p| !p.solid.verts.is_empty()) {
            return None;
        }
        let (lo, hi) = bounds(
            self.solids
                .iter()
                .flat_map(|p| p.solid.verts.iter().copied()),
        );
        Box3::try_new(lo, hi).ok()
    }

    /// [`Self::bounds`] with the decals left out, as a fit measures the model.
    #[must_use]
    pub fn face_bounds(&self) -> Option<Box3> {
        let faces = || {
            self.solids
                .iter()
                .filter(|p| p.decal.is_none() && !p.solid.verts.is_empty())
        };
        faces().next()?;
        let (lo, hi) = bounds(faces().flat_map(|p| p.solid.verts.iter().copied()));
        Box3::try_new(lo, hi).ok()
    }

    /// Adds `solid` in `colour` with `look`.
    pub fn add(&mut self, solid: Solid, colour: impl Into<[u8; 3]>, look: Look) -> &mut Self {
        self.solids.push(ShadedSolid {
            solid,
            rgb: colour.into(),
            face_paint: Vec::new(),
            look,
            marks: Marks::default(),
            decal: None,
        });
        self
    }

    /// Adds `solid` with one of `colours` for each face, in order, so smooth normals blend
    /// across the colour changes; a face past the end of `colours` takes the first.
    pub fn add_painted(&mut self, solid: Solid, colours: Vec<[u8; 3]>, look: Look) -> &mut Self {
        self.solids.push(ShadedSolid {
            solid,
            rgb: colours.first().copied().unwrap_or_default(),
            face_paint: colours
                .into_iter()
                .map(|rgb| (rgb, Marks::default()))
                .collect(),
            look,
            marks: Marks::default(),
            decal: None,
        });
        self
    }

    /// Makes the modern look draw as `kind` the level and sloped faces (`|normal.y|` above
    /// [`UPRIGHT_COS`]) of every solid added so far whose colour `matches_colour`; a solid added with
    /// [`Self::add_painted`] is matched face by face.
    pub fn ground(
        &mut self,
        kind: GroundKind,
        matches_colour: impl Fn([u8; 3]) -> bool,
    ) -> &mut Self {
        self.mark(matches_colour, |marks| marks.ground = kind)
    }

    /// Makes the modern look reflect light as `sheen` off every face, at any slope, of every
    /// solid added so far whose colour `matches_colour`, matched as [`Self::ground`] does.
    ///
    /// Call it only where every face so far in those colours is that material.
    pub fn sheen(&mut self, sheen: Sheen, matches_colour: impl Fn([u8; 3]) -> bool) -> &mut Self {
        self.mark(matches_colour, |marks| marks.sheen = sheen)
    }

    fn mark(
        &mut self,
        matches_colour: impl Fn([u8; 3]) -> bool,
        set: impl Fn(&mut Marks),
    ) -> &mut Self {
        for shaded in &mut self.solids {
            if matches_colour(shaded.rgb) {
                set(&mut shaded.marks);
            }
            for (rgb, marks) in &mut shaded.face_paint {
                if matches_colour(*rgb) {
                    set(marks);
                }
            }
        }
        self
    }

    /// [`Self::ground`] for the role colours that name a ground: [`swatch::GRASS`] as grass,
    /// [`swatch::SAND`] and [`swatch::DIRT`] as sand, [`swatch::ROAD`] and [`swatch::ASPHALT`]
    /// as tarmac.
    ///
    /// Call it only where every face in those colours is ground.
    pub fn ground_swatches(&mut self) -> &mut Self {
        self.ground(GroundKind::Grass, |c| c == swatch::GRASS.0)
            .ground(GroundKind::Sand, |c| {
                c == swatch::SAND.0 || c == swatch::DIRT.0
            })
            .ground(GroundKind::Tarmac, |c| {
                c == swatch::ROAD.0 || c == swatch::ASPHALT.0
            })
    }

    /// Adds an always-lit lamp at `at` glowing in palette `index`.
    pub fn lamp(&mut self, at: [f32; 3], index: u8) -> &mut Self {
        self.lamps.push((at, index));
        self
    }

    /// Appends `other`'s solids, lamps and joints, rebasing its joint ranges onto this model's
    /// solids.
    pub fn push(&mut self, other: Self) -> &mut Self {
        let Self {
            solids,
            lamps,
            joints,
        } = other;
        let base = self.solids.len();
        let joint_base = self.joints.len();
        self.solids.extend(solids.into_iter().map(|mut shaded| {
            if let Some(joint) = shaded.decal.as_mut().and_then(|d| d.joint.as_mut()) {
                *joint += joint_base;
            }
            shaded
        }));
        self.lamps.extend(lamps);
        self.joints.extend(joints.into_iter().map(|mut span| {
            span.solid_range = base + span.solid_range.start..base + span.solid_range.end;
            span
        }));
        self
    }

    /// Adds `child` when `budget` can pay its triangles.
    ///
    /// On rejection both `self` and `budget` are left untouched.
    pub fn try_add(&mut self, budget: &mut Budget, child: Self) -> bool {
        if budget.spend(child.tris()) {
            self.push(child);
            true
        } else {
            false
        }
    }

    /// [`Self::try_add`] of one `solid` in `colour` with `look`.
    pub fn try_add_solid(
        &mut self,
        budget: &mut Budget,
        solid: Solid,
        colour: impl Into<[u8; 3]>,
        look: Look,
    ) -> bool {
        let mut child = Self::new();
        child.add(solid, colour, look);
        self.try_add(budget, child)
    }

    /// [`Self::try_add`] of a closed flat-shaded box from `lo` to `hi`; `false` when they make no
    /// [`Box3`].
    ///
    /// A box with a zero extent is added: test [`Box3::has_volume`] first to skip it.
    pub fn try_add_box(
        &mut self,
        budget: &mut Budget,
        lo: [f32; 3],
        hi: [f32; 3],
        colour: impl Into<[u8; 3]>,
    ) -> bool {
        Box3::try_new(lo, hi)
            .is_ok_and(|b| self.try_add_solid(budget, Solid::box_(b), colour, Look::Flat))
    }

    /// Adds a transformed copy of `child` moved into `frame`.
    pub fn place(&mut self, child: &Self, frame: Frame) -> &mut Self {
        self.push(child.clone().apply(frame))
    }

    /// Adds a transformed copy of `child` at each of `frames`.
    pub fn place_each(
        &mut self,
        child: &Self,
        frames: impl IntoIterator<Item = Frame>,
    ) -> &mut Self {
        for frame in frames {
            self.place(child, frame);
        }
        self
    }

    /// Adds `child` as one jointed range turning about `joint`.
    ///
    /// # Errors
    /// [`JointError::LampsInJoint`] when `child` has lamps, [`JointError::NestedJoint`] when it
    /// already has a joint, [`JointError::ZeroOperand`] when `joint.operand` is zero, or
    /// [`JointError::NonPrincipalAxis`] when `joint.axis` is not within `1e-5` of `±x`, `±y` or
    /// `±z`.
    pub fn add_joint(&mut self, joint: Joint, child: Self) -> Result<&mut Self, JointError> {
        if !child.lamps.is_empty() {
            return Err(JointError::LampsInJoint);
        }
        if !child.joints.is_empty() {
            return Err(JointError::NestedJoint);
        }
        let joint = joint.checked()?;
        let Self {
            solids,
            lamps,
            joints: _,
        } = child;
        let base = self.solids.len();
        let end = base + solids.len();
        let joint_at = self.joints.len();
        self.solids.extend(solids.into_iter().map(|mut shaded| {
            if let Some(decal) = shaded.decal.as_mut() {
                decal.joint = Some(joint_at);
            }
            shaded
        }));
        self.lamps.extend(lamps);
        self.joints.push(JointSpan {
            joint,
            solid_range: base..end,
        });
        Ok(self)
    }

    /// The triangles so far.
    #[must_use]
    pub fn tris(&self) -> u32 {
        self.solids.iter().map(|p| p.solid.tris()).sum()
    }

    /// The model moved by `delta`.
    #[must_use]
    pub fn translate(mut self, delta: [f32; 3]) -> Self {
        let shift = |p: [f32; 3]| [p[0] + delta[0], p[1] + delta[1], p[2] + delta[2]];
        for shaded in &mut self.solids {
            let solid = core::mem::take(&mut shaded.solid);
            shaded.solid = solid.map(shift);
            shaded.look = shaded.look.map_canopy(|c| Canopy {
                centre: shift(c.centre),
                ..c
            });
        }
        for lamp in &mut self.lamps {
            lamp.0 = shift(lamp.0);
        }
        for span in &mut self.joints {
            span.joint.pivot = shift(span.joint.pivot);
        }
        self
    }

    /// The model moved so its box's floor-centre sits at `bottom_center`; an empty model is
    /// unchanged.
    #[must_use]
    pub fn at(self, bottom_center: [f32; 3]) -> Self {
        let Some(b) = self.bounds() else {
            return self;
        };
        let from = b.bottom_center();
        self.translate([0, 1, 2].map(|a| bottom_center[a] - from[a]))
    }

    /// Moves the model so its bounds are centred in `x` and `z` and it stands on `y = 0`, without
    /// scaling it; an empty model is unchanged.
    ///
    /// Call it once everything, lamps and decals included, is in the model.
    pub fn seat(&mut self) -> &mut Self {
        *self = core::mem::take(self).at([0.0; 3]);
        self
    }

    /// The model scaled about the origin by `factors`.
    ///
    /// A jointed model may only be scaled uniformly; the release build leaves a non-uniform call
    /// unchanged, and debug builds assert. Use [`Self::try_scale`] to handle the error.
    #[must_use]
    pub fn scale(self, factors: [f32; 3]) -> Self {
        if let Err(err) = self.check_scale(factors) {
            debug_assert!(false, "scale on a jointed model must be uniform: {err}");
            return self;
        }
        self.scale_unchecked(factors)
    }

    /// The model scaled about the origin by `factors`.
    ///
    /// # Errors
    /// [`JointError::NonUniformJointTransform`] when the model has joints and `factors` are not
    /// all equal.
    pub fn try_scale(self, factors: [f32; 3]) -> Result<Self, JointError> {
        self.check_scale(factors)?;
        Ok(self.scale_unchecked(factors))
    }

    /// The model stretched to fill `box3`.
    ///
    /// A jointed model may only be fitted uniformly; the release build leaves a non-uniform call
    /// unchanged, and debug builds assert. Use [`Self::try_fit`] to handle the error.
    #[must_use]
    pub fn fit(self, box3: Box3) -> Self {
        let plan = self.fit_plan(box3);
        match plan {
            Ok(Some(plan)) => self.apply_fit(&plan),
            Ok(None) => self,
            Err(err) => {
                debug_assert!(false, "fit on a jointed model must be uniform: {err}");
                self
            }
        }
    }

    /// The model stretched to fill `box3`.
    ///
    /// # Errors
    /// [`JointError::NonUniformJointTransform`] when the model has joints and filling `box3`
    /// would scale its axes unequally.
    pub fn try_fit(self, box3: Box3) -> Result<Self, JointError> {
        let plan = self.fit_plan(box3)?;
        match plan {
            Some(plan) => Ok(self.apply_fit(&plan)),
            None => Ok(self),
        }
    }

    /// The model turned `deg` degrees about `+y`, counter-clockwise seen from above.
    #[must_use]
    pub fn yaw_deg(self, deg: f32) -> Self {
        self.apply(Frame::yaw_deg(deg))
    }

    /// The model turned `deg` degrees about `axis` by the right hand.
    #[must_use]
    pub fn rotate_deg(self, axis: Axis, deg: f32) -> Self {
        self.apply(Frame::rotate_deg(axis, deg))
    }

    /// The model transformed by `frame`.
    ///
    /// A reflected frame reverses every face's winding and transforms each joint axis as a
    /// pseudovector `det(R) * R * axis`.
    #[must_use]
    pub fn apply(mut self, frame: Frame) -> Self {
        let reflected = frame.is_reflected();
        for shaded in &mut self.solids {
            let solid = core::mem::take(&mut shaded.solid);
            shaded.solid = solid.map(|p| frame.apply_point(p));
            if reflected {
                for face in &mut shaded.solid.faces {
                    face.v.swap(1, 2);
                }
            }
            shaded.look = shaded.look.map_canopy(|c| rotated_canopy(c, frame));
        }
        for lamp in &mut self.lamps {
            lamp.0 = frame.apply_point(lamp.0);
        }
        for span in &mut self.joints {
            span.joint.pivot = frame.apply_point(span.joint.pivot);
            let mapped = frame.apply_vec(span.joint.axis);
            let signed = if reflected {
                mapped.map(|v| -v)
            } else {
                mapped
            };
            span.joint.axis = unit(signed);
        }
        self
    }

    /// The model with every level face of the solids painted `from` repainted `to`.
    ///
    /// A face is level when `|normal.y|` is at least [`LEVEL_COS`], the cut the modern look uses
    /// to draw an unmarked level face in a water-ramp blue as water. A solid holding level and
    /// other faces is split in two over the same vertices; the solid count and joint ranges follow.
    /// A solid added with [`Self::add_painted`] is repainted face by face and never split.
    /// Smooth normals are computed per solid, so a `Look::Smooth` or `Look::Canopy` solid stops
    /// blending across the cut; use it on `Look::Flat` solids.
    #[must_use]
    pub fn recolour_level(mut self, from: impl Into<[u8; 3]>, to: impl Into<[u8; 3]>) -> Self {
        let (from, to) = (from.into(), to.into());
        let old = core::mem::take(&mut self.solids);
        let mut starts = Vec::with_capacity(old.len() + 1);
        for mut shaded in old {
            starts.push(self.solids.len());
            if !shaded.face_paint.is_empty() {
                for (face, (rgb, _)) in shaded.solid.faces.iter().zip(&mut shaded.face_paint) {
                    let normal = unit(facet(shaded.solid.corners(*face)));
                    if *rgb == from && normal[1].abs() >= LEVEL_COS {
                        *rgb = to;
                    }
                }
                self.solids.push(shaded);
                continue;
            }
            let level = |face: &Face| {
                let normal = unit(facet(shaded.solid.corners(*face)));
                normal[1].abs() >= LEVEL_COS
            };
            let (flat, rest): (Vec<Face>, Vec<Face>) = if shaded.rgb == from {
                shaded.solid.faces.iter().copied().partition(level)
            } else {
                (Vec::new(), Vec::new())
            };
            if flat.is_empty() {
                self.solids.push(shaded);
                continue;
            }
            let ShadedSolid {
                solid,
                look,
                marks,
                decal,
                ..
            } = shaded;
            if !rest.is_empty() {
                self.solids.push(ShadedSolid {
                    solid: Solid {
                        verts: solid.verts.clone(),
                        faces: rest,
                    },
                    rgb: from,
                    face_paint: Vec::new(),
                    look,
                    marks,
                    decal,
                });
            }
            self.solids.push(ShadedSolid {
                solid: Solid {
                    verts: solid.verts,
                    faces: flat,
                },
                rgb: to,
                face_paint: Vec::new(),
                look,
                marks,
                decal,
            });
        }
        starts.push(self.solids.len());
        for span in &mut self.joints {
            span.solid_range = starts[span.solid_range.start]..starts[span.solid_range.end];
        }
        self
    }

    /// The model mirrored across the plane through the origin normal to `axis`.
    #[must_use]
    pub fn mirror(self, axis: Axis) -> Self {
        self.apply(Frame::mirror(axis))
    }

    /// The model with every vertex and lamp moved by `f`, such as a shear or a bend in plan.
    ///
    /// Faces keep their winding, so `f` must not reflect; a face `f` collapses to no area is
    /// dropped. Joints and a canopy's direction are not moved: debug builds assert the model
    /// has no joints.
    #[must_use]
    pub(crate) fn warp(mut self, f: impl Fn([f32; 3]) -> [f32; 3]) -> Self {
        debug_assert!(self.joints.is_empty(), "warp on a jointed model");
        for shaded in &mut self.solids {
            let mut solid = core::mem::take(&mut shaded.solid).map(&f);
            let faces = core::mem::take(&mut solid.faces);
            let kept: Vec<bool> = faces
                .iter()
                .map(|face| {
                    let n = facet(solid.corners(*face));
                    dot(n, n) > 1e-12
                })
                .collect();
            let mut keep = kept.iter();
            solid.faces = faces
                .into_iter()
                .filter(|_| keep.next() == Some(&true))
                .collect();
            let mut keep = kept.iter();
            shaded.face_paint.retain(|_| keep.next() == Some(&true));
            shaded.solid = solid;
        }
        self.solids.retain(|shaded| !shaded.solid.faces.is_empty());
        for lamp in &mut self.lamps {
            lamp.0 = f(lamp.0);
        }
        self
    }

    /// The model with a mirrored copy of itself appended.
    #[must_use]
    pub fn mirror_and_merge(mut self, axis: Axis) -> Self {
        let mirrored = self.clone().mirror(axis);
        self.push(mirrored);
        self
    }

    /// The model stretched to touch every side of the box `size` (w, h, l in metres) about the
    /// floor's middle (`x` and `z` centred, `y` from 0), then each triangle with its corner
    /// colours (true sRGB, unsnapped) and corner normals, and palette index 0 for the caller
    /// to snap. Normals are taken after the stretch, so they stay true, and lamps move with the
    /// stretch.
    #[must_use]
    pub fn finish(self, size: [f32; 3]) -> OpenModelMesh {
        self.finish_with(size, FitMode::Stretch)
    }

    /// The model settled into `size` as `mode` says, with disjoint joint ranges in
    /// [`OpenModelMesh::joints`].
    ///
    /// [`FitMode::Exact`] keeps the model's local floor-centred metres unstretched.
    #[must_use]
    pub fn finish_with(self, size: [f32; 3], mode: FitMode) -> OpenModelMesh {
        match mode {
            FitMode::Stretch => self.finish_stretched(size),
            FitMode::Exact => self.finish_exact(),
        }
    }

    /// Checks that `factors` is uniform when this model has joints.
    fn check_scale(&self, factors: [f32; 3]) -> Result<(), JointError> {
        if self.joints.is_empty() || is_uniform(factors) {
            Ok(())
        } else {
            Err(JointError::NonUniformJointTransform)
        }
    }

    /// The plan for stretching this model to fill `target`, rejecting a non-uniform fit when it
    /// has joints.
    fn fit_plan(&self, target: Box3) -> Result<Option<FitPlan>, JointError> {
        let Some(source) = self.bounds() else {
            return Ok(None);
        };
        let source_lo = source.min();
        let source_hi = source.max();
        let target_lo = target.min();
        let target_size = target.size();
        let factors = [0, 1, 2].map(|a| {
            let span = source_hi[a] - source_lo[a];
            if span > 0.0 {
                target_size[a] / span
            } else {
                0.0
            }
        });
        if !self.joints.is_empty() && !is_uniform_fit(factors, source_lo, source_hi) {
            return Err(JointError::NonUniformJointTransform);
        }
        Ok(Some(FitPlan {
            source_lo,
            source_hi,
            target_lo,
            target_size,
            factors,
        }))
    }

    /// The model scaled by arbitrary `factors`; a jointed model's axes travel as pseudovectors.
    fn scale_unchecked(mut self, factors: [f32; 3]) -> Self {
        let det = factors[0] * factors[1] * factors[2];
        let reflected = det < 0.0;
        let sign = if reflected { -1.0 } else { 1.0 };
        let scale = |p: [f32; 3]| [0, 1, 2].map(|a| p[a] * factors[a]);
        for shaded in &mut self.solids {
            let solid = core::mem::take(&mut shaded.solid);
            shaded.solid = solid.map(scale);
            if reflected {
                for face in &mut shaded.solid.faces {
                    face.v.swap(1, 2);
                }
            }
            shaded.look = shaded.look.map_canopy(|c| map_canopy(c, scale, scale));
        }
        for lamp in &mut self.lamps {
            lamp.0 = scale(lamp.0);
        }
        for span in &mut self.joints {
            span.joint.pivot = scale(span.joint.pivot);
            span.joint.axis = unit(scale(span.joint.axis).map(|v| v * sign));
        }
        self
    }

    /// The model mapped by `plan`; target extents are never negative, so winding is unchanged.
    fn apply_fit(mut self, plan: &FitPlan) -> Self {
        let plan = *plan;
        let point = |p: [f32; 3]| plan.point(p);
        let vector = |v: [f32; 3]| plan.vector(v);
        for shaded in &mut self.solids {
            let solid = core::mem::take(&mut shaded.solid);
            shaded.solid = solid.map(point);
            shaded.look = shaded.look.map_canopy(|c| map_canopy(c, point, vector));
        }
        for lamp in &mut self.lamps {
            lamp.0 = point(lamp.0);
        }
        for span in &mut self.joints {
            span.joint.pivot = point(span.joint.pivot);
            span.joint.axis = unit(vector(span.joint.axis));
        }
        self
    }

    /// Emits the model stretched into `size`.
    fn finish_stretched(self, size: [f32; 3]) -> OpenModelMesh {
        let Self {
            solids,
            lamps,
            joints,
        } = self;
        let (lo, hi) = bounds(solids.iter().flat_map(|p| p.solid.verts.iter().copied()));
        let target_lo = [-size[0] / 2.0, 0.0, -size[2] / 2.0];
        let scale = [0, 1, 2].map(|a| {
            let span = hi[a] - lo[a];
            if span > 0.0 { size[a] / span } else { 1.0 }
        });
        let settle = |p: [f32; 3]| [0, 1, 2].map(|a| target_lo[a] + (p[a] - lo[a]) * scale[a]);
        let mut mesh = OpenModelMesh {
            keep_orientation: true,
            ..OpenModelMesh::default()
        };
        let mut starts = Vec::with_capacity(solids.len() + 1);
        starts.push(0usize);
        let mut emitted = 0usize;
        let mut decals = Vec::new();
        for mut shaded in solids {
            let solid = core::mem::take(&mut shaded.solid).map(settle);
            let look = shaded.look.map_canopy(|c| settled(c, settle, scale));
            if shaded.decal.is_some() {
                decals.push(ShadedSolid {
                    solid,
                    look,
                    ..shaded
                });
                starts.push(emitted);
                continue;
            }
            emitted += solid.faces.len();
            emit(
                &solid,
                shaded.rgb,
                &shaded.face_paint,
                look,
                shaded.marks,
                &mut mesh,
            );
            starts.push(emitted);
        }
        append_mesh_joints(&mut mesh, &starts, &joints, settle);
        emit_decals(&mut mesh, &decals);
        mesh.lamps = lamps
            .into_iter()
            .map(|(at, index)| (settle(at), index))
            .collect();
        mesh
    }

    /// Emits the model unchanged in its local floor-centred metres.
    fn finish_exact(self) -> OpenModelMesh {
        let Self {
            solids,
            lamps,
            joints,
        } = self;
        let mut mesh = OpenModelMesh {
            keep_orientation: true,
            exact_bounds: true,
            ..OpenModelMesh::default()
        };
        let mut starts = Vec::with_capacity(solids.len() + 1);
        starts.push(0usize);
        let mut emitted = 0usize;
        let mut decals = Vec::new();
        for shaded in solids {
            if shaded.decal.is_some() {
                decals.push(shaded);
                starts.push(emitted);
                continue;
            }
            emitted += shaded.solid.faces.len();
            emit(
                &shaded.solid,
                shaded.rgb,
                &shaded.face_paint,
                shaded.look,
                shaded.marks,
                &mut mesh,
            );
            starts.push(emitted);
        }
        append_mesh_joints(&mut mesh, &starts, &joints, |p| p);
        emit_decals(&mut mesh, &decals);
        mesh.lamps = lamps;
        mesh
    }
}

/// The affine fit from a source box to a target box.
#[derive(Clone, Copy, Debug)]
struct FitPlan {
    source_lo: [f32; 3],
    source_hi: [f32; 3],
    target_lo: [f32; 3],
    target_size: [f32; 3],
    factors: [f32; 3],
}

impl FitPlan {
    /// `p` mapped from the source box into the target box.
    fn point(self, p: [f32; 3]) -> [f32; 3] {
        [0, 1, 2].map(|a| {
            let span = self.source_hi[a] - self.source_lo[a];
            let t = if span > 0.0 {
                (p[a] - self.source_lo[a]) / span
            } else {
                0.5
            };
            self.target_lo[a] + self.target_size[a] * t
        })
    }

    /// `v` mapped by the fit's linear part.
    fn vector(self, v: [f32; 3]) -> [f32; 3] {
        [0, 1, 2].map(|a| v[a] * self.factors[a])
    }
}

/// `c` moved by `settle`, its radii by `scale`.
fn settled(c: Canopy, settle: impl Fn([f32; 3]) -> [f32; 3], scale: [f32; 3]) -> Canopy {
    if axes_are_identity(c.axes) && scale.iter().all(|s| *s >= 0.0) {
        return Canopy {
            centre: settle(c.centre),
            radii: [0, 1, 2].map(|a| (c.radii[a] * scale[a]).max(1e-6)),
            axes: c.axes,
        };
    }
    map_canopy(c, settle, |v| [0, 1, 2].map(|a| v[a] * scale[a]))
}

/// Whether `axes` is the identity basis.
fn axes_are_identity(axes: [[f32; 3]; 3]) -> bool {
    axes.iter().enumerate().all(|(k, row)| {
        row.iter().enumerate().all(|(a, value)| {
            let want = if k == a { 1.0 } else { 0.0 };
            (*value - want).abs() <= 1e-7
        })
    })
}

/// `c` transformed by the orthonormal `frame`.
fn rotated_canopy(c: Canopy, frame: Frame) -> Canopy {
    Canopy {
        centre: frame.apply_point(c.centre),
        radii: c.radii,
        axes: c.axes.map(|axis| frame.apply_vec(axis)),
    }
}

/// `c` with its centre mapped as a point and its axes and radii by the linear map `map_vec`.
fn map_canopy(
    c: Canopy,
    map_point: impl Fn([f32; 3]) -> [f32; 3],
    map_vec: impl Fn([f32; 3]) -> [f32; 3],
) -> Canopy {
    let mut axes = c.axes;
    let mut radii = c.radii;
    for (((axis, old_radius), out_axis), out_radius) in c
        .axes
        .iter()
        .zip(c.radii.iter())
        .zip(axes.iter_mut())
        .zip(radii.iter_mut())
    {
        let mapped = map_vec(*axis);
        let len = dot(mapped, mapped).sqrt();
        if len > 1e-6 {
            *out_axis = mapped.map(|v| v / len);
            *out_radius = (*old_radius * len).max(1e-6);
        } else {
            *out_radius = 1e-6;
        }
    }
    Canopy {
        centre: map_point(c.centre),
        radii,
        axes,
    }
}

/// Appends `joints`' ranges as [`MeshJoint`]s, mapping each pivot by `map_pivot`.
fn append_mesh_joints(
    mesh: &mut OpenModelMesh,
    starts: &[usize],
    joints: &[JointSpan],
    map_pivot: impl Fn([f32; 3]) -> [f32; 3],
) {
    let total = starts.last().copied().unwrap_or(0);
    for span in joints {
        let start = starts.get(span.solid_range.start).copied().unwrap_or(total);
        let end = starts.get(span.solid_range.end).copied().unwrap_or(total);
        mesh.joints.push(MeshJoint {
            triangles: start..end,
            pivot: map_pivot(span.joint.pivot),
            axis: span.joint.axis,
            operand: span.joint.operand,
        });
    }
}

/// The signed principal axis `axis` names, when it is within `1e-5` of one.
fn principal_axis(axis: [f32; 3]) -> Option<[f32; 3]> {
    const AXES: [[f32; 3]; 6] = [
        [1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, -1.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, -1.0],
    ];
    const TOL: f32 = 1e-5;
    AXES.into_iter()
        .find(|p| (0..3).all(|a| (axis[a] - p[a]).abs() <= TOL))
}

/// Whether all three scale factors agree within tolerance.
fn is_uniform(factors: [f32; 3]) -> bool {
    let lo = factors.iter().copied().fold(f32::INFINITY, f32::min);
    let hi = factors.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    hi - lo <= 1e-5 * hi.abs().max(lo.abs()).max(1.0)
}

/// Whether a fit's scale factors agree on every axis whose source span is positive.
fn is_uniform_fit(factors: [f32; 3], source_lo: [f32; 3], source_hi: [f32; 3]) -> bool {
    let mut reference: Option<f32> = None;
    for a in 0..3 {
        if source_hi[a] - source_lo[a] <= 0.0 {
            continue;
        }
        match reference {
            None => reference = Some(factors[a]),
            Some(r) => {
                if (factors[a] - r).abs() > 1e-5 * r.abs().max(1.0) {
                    return false;
                }
            }
        }
    }
    true
}

/// Appends `solid`'s triangles to `mesh` in `rgb` with `look` and `marks`, or in each face's
/// own `face_paint`.
pub(crate) fn emit(
    solid: &Solid,
    rgb: [u8; 3],
    face_paint: &[([u8; 3], Marks)],
    look: Look,
    marks: Marks,
    mesh: &mut OpenModelMesh,
) {
    let smooth = smooth_normals(solid);
    for (at, (face, vertex_normals)) in solid
        .faces
        .iter()
        .zip(face_normals(solid, &smooth))
        .enumerate()
    {
        let (rgb, Marks { ground, sheen }) = face_paint.get(at).copied().unwrap_or((rgb, marks));
        let corners = solid.corners(*face);
        let flat = unit(facet(corners));
        let (paint, normals) = match look {
            Look::NightLit => (NIGHT_FACE_ENTRIES[0], [flat; 3]),
            Look::Flat
            | Look::FlatShaded(_)
            | Look::Emissive(_)
            | Look::Windows(_)
            | Look::Crisp => (0, [flat; 3]),
            Look::Smooth | Look::Gouraud => (0, vertex_normals),
            Look::Canopy(c) => {
                let mut n = [[0.0; 3]; 3];
                for (k, p) in corners.iter().enumerate() {
                    let own = vertex_normals.get(k).copied().unwrap_or(flat);
                    let offset = [0, 1, 2].map(|a| p[a] - c.centre[a]);
                    let local = [0, 1, 2].map(|i| dot(offset, c.axes[i]));
                    let dome = unit([0, 1, 2].map(|a| {
                        c.axes[0][a] * (local[0] / (c.radii[0] * c.radii[0]))
                            + c.axes[1][a] * (local[1] / (c.radii[1] * c.radii[1]))
                            + c.axes[2][a] * (local[2] / (c.radii[2] * c.radii[2]))
                    }));
                    let lean = unit(
                        [0, 1, 2].map(|a| own[a] * (1.0 - CANOPY_LEAN) + dome[a] * CANOPY_LEAN),
                    );
                    if let Some(slot) = n.get_mut(k) {
                        *slot = if dot(lean, lean) > 0.0 { lean } else { own };
                    }
                }
                (0, n)
            }
        };
        let colours = match look {
            Look::Canopy(c) | Look::FlatShaded(c) => corners.map(|p| shaded(rgb, p, c)),
            Look::Flat
            | Look::Smooth
            | Look::Gouraud
            | Look::NightLit
            | Look::Emissive(_)
            | Look::Windows(_)
            | Look::Crisp => [rgb; 3],
        };
        emit_face(mesh, corners, paint, colours, normals);
        if look == Look::Gouraud && face.smooth {
            // The pack loader sets the ramp once it has snapped the face to the palette.
            mesh.smooth.push(SmoothTriangle {
                triangle: mesh.triangles.len().saturating_sub(1),
                normals,
                ramp: [paint; 2],
            });
        }
        let upright = flat[1].abs() <= UPRIGHT_COS;
        let mut material = match look {
            Look::Emissive(material) => Some(material),
            Look::Crisp => Some(EmissiveMaterial {
                crisp: true,
                ..EmissiveMaterial::default()
            }),
            Look::Windows(window) if upright => Some(EmissiveMaterial {
                window,
                ..EmissiveMaterial::default()
            }),
            _ => None,
        };
        if !upright && ground != GroundKind::ByColour {
            material = Some(EmissiveMaterial {
                ground,
                ..material.unwrap_or_default()
            });
        }
        if sheen != Sheen::Matt {
            material = Some(EmissiveMaterial {
                sheen,
                ..material.unwrap_or_default()
            });
        }
        if let Some(material) = material {
            mesh.set_material(mesh.triangles.len().saturating_sub(1), material);
        }
    }
}

/// Appends one triangle with its paint and both of its corner-attribute arrays, so the three
/// arrays can never drift apart.
fn emit_face(
    mesh: &mut OpenModelMesh,
    corners: [[f32; 3]; 3],
    paint: u8,
    colours: [[u8; 3]; 3],
    normals: [[f32; 3]; 3],
) {
    mesh.triangles.push((corners, paint));
    mesh.corner_colours.push(colours);
    mesh.corner_normals.push(normals);
}

/// `rgb` at `p`, darker low in the canopy and towards its middle, never lighter.
fn shaded(rgb: [u8; 3], p: [f32; 3], c: Canopy) -> [u8; 3] {
    let offset = [0, 1, 2].map(|a| p[a] - c.centre[a]);
    let local = [0, 1, 2].map(|k| dot(offset, c.axes[k]));
    let up = (local[1] / c.radii[1]).clamp(-1.0, 1.0) * 0.5 + 0.5;
    let out = [0, 2]
        .map(|k| (local[k] / c.radii[k]).powi(2))
        .iter()
        .sum::<f32>()
        .sqrt()
        .min(1.0);
    let light = 1.0 - CANOPY_SHADOW * (1.0 - f32::midpoint(up, out));
    rgb.map(|v| to_u8(f32::from(v) * light))
}

/// `v` rounded into a byte.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to 0..=255 first"
)]
fn to_u8(v: f32) -> u8 {
    v.clamp(0.0, 255.0).round() as u8
}

/// Each vertex's normal over the smooth faces sharing it, weighted by area; zero where none do.
fn smooth_normals(solid: &Solid) -> Vec<[f32; 3]> {
    let mut normals = vec![[0.0; 3]; solid.verts.len()];
    for face in solid.faces.iter().filter(|f| f.smooth) {
        let n = facet(solid.corners(*face));
        for &i in &face.v {
            if let Some(slot) = normals.get_mut(usize::try_from(i).unwrap_or(usize::MAX)) {
                for a in 0..3 {
                    slot[a] += n[a];
                }
            }
        }
    }
    normals.into_iter().map(unit).collect()
}

/// Each face's corner normals: the vertex's smooth normal on a smooth face, else the facet's.
fn face_normals<'a>(
    solid: &'a Solid,
    smooth: &'a [[f32; 3]],
) -> impl Iterator<Item = [[f32; 3]; 3]> + 'a {
    solid.faces.iter().map(move |face| {
        let flat = unit(facet(solid.corners(*face)));
        if face.smooth {
            face.v.map(|i| {
                smooth
                    .get(usize::try_from(i).unwrap_or(usize::MAX))
                    .copied()
                    .filter(|n| dot(*n, *n) > 0.0)
                    .unwrap_or(flat)
            })
        } else {
            [flat; 3]
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solid::{BallTier, Face, ball, cross, facing, unit};
    use crate::space::FaceFrame;

    /// Each triangle of `model`'s mesh: whether it faces away from upright, and its material.
    fn materials_of(model: Model) -> Vec<(bool, EmissiveMaterial)> {
        let mesh = model.finish_with([2.0, 3.0, 2.0], FitMode::Exact);
        let table: Vec<EmissiveMaterial> = mesh.materials.slots().copied().collect();
        mesh.triangles
            .iter()
            .enumerate()
            .map(|(i, (c, _))| {
                let level = unit(facet(*c))[1].abs() > UPRIGHT_COS;
                (level, table[usize::from(mesh.material_slot(i))])
            })
            .collect()
    }

    const BLUE: [u8; 3] = [10, 20, 200];

    fn cuboid_in(colour: [u8; 3], look: Look) -> Model {
        let mut m = Model::new();
        m.add(Solid::cuboid(2.0, 3.0, 2.0), colour, look);
        m
    }

    #[test]
    fn ground_marks_the_matching_solids_faces_past_upright() {
        let mut m = cuboid_in(BLUE, Look::Flat);
        m.add(Solid::cuboid(1.0, 1.0, 1.0), [200, 0, 0], Look::Flat);
        m.ground(GroundKind::Plain, |c| c == BLUE);
        let kinds: Vec<(bool, GroundKind)> = materials_of(m)
            .into_iter()
            .map(|(level, m)| (level, m.ground))
            .collect();
        let want: Vec<(bool, GroundKind)> = kinds
            .iter()
            .enumerate()
            .map(|(i, &(level, _))| {
                let blue = i < 12;
                let kind = if blue && level {
                    GroundKind::Plain
                } else {
                    GroundKind::ByColour
                };
                (level, kind)
            })
            .collect();
        assert_eq!(kinds, want);
        assert_eq!(
            kinds.iter().filter(|k| k.1 == GroundKind::Plain).count(),
            4,
            "the blue cuboid's top and bottom"
        );
    }

    #[test]
    fn ground_marks_a_painted_solids_faces_by_their_own_colour() {
        let slab = Solid::cuboid(1.0, 1.0, 1.0);
        let colours: Vec<[u8; 3]> = (0..slab.faces.len())
            .map(|i| if i % 2 == 0 { [200, 0, 0] } else { BLUE })
            .collect();
        let mut m = Model::new();
        m.add_painted(slab, colours.clone(), Look::Flat);
        m.ground(GroundKind::Water, |c| c == BLUE);
        let marked: Vec<bool> = materials_of(m)
            .into_iter()
            .map(|(level, m)| level && m.ground == GroundKind::Water)
            .collect();
        let mut plain = cuboid_in(BLUE, Look::Flat);
        plain.ground(GroundKind::Water, |c| c == BLUE);
        let want: Vec<bool> = materials_of(plain)
            .into_iter()
            .zip(colours)
            .map(|((level, _), c)| level && c == BLUE)
            .collect();
        assert!(want.iter().any(|w| *w), "a level blue face to mark");
        assert_eq!(marked, want);
    }

    #[test]
    fn ground_marks_only_the_solids_added_so_far() {
        let mut m = Model::new();
        m.ground(GroundKind::Sand, |_| true);
        m.add(Solid::cuboid(1.0, 1.0, 1.0), BLUE, Look::Flat);
        assert!(
            materials_of(m)
                .iter()
                .all(|(_, m)| m.ground == GroundKind::ByColour)
        );
    }

    #[test]
    fn a_ground_kind_survives_push_transforms_and_a_level_recolour() {
        let red = [200, 0, 0];
        let mut child = cuboid_in(BLUE, Look::Flat);
        child.ground(GroundKind::Water, |c| c == BLUE);
        let mut m = Model::new();
        m.push(child);
        let m = m
            .translate([1.0, 0.0, 0.0])
            .scale([1.0, 2.0, 1.0])
            .fit(Box3::try_new([0.0; 3], [2.0, 3.0, 2.0]).expect("a box"))
            .yaw_deg(30.0)
            .warp(|p| [p[0] + 0.1 * p[2], p[1], p[2]])
            .recolour_level(BLUE, red);
        assert_eq!(m.solids.len(), 2, "split in two");
        assert!(m.solids.iter().all(|s| s.marks.ground == GroundKind::Water));
        let materials = materials_of(m);
        assert!(
            materials
                .iter()
                .all(|&(level, m)| level == (m.ground == GroundKind::Water))
        );
        assert_eq!(materials.iter().filter(|m| m.0).count(), 4);
    }

    #[test]
    fn a_windowed_solid_keeps_its_window_upright_and_takes_the_kind_past_it() {
        let mut m = cuboid_in(BLUE, Look::Windows(WindowMode::Grid));
        m.ground(GroundKind::Plain, |_| true);
        for (level, material) in materials_of(m) {
            let want = if level {
                (WindowMode::None, GroundKind::Plain)
            } else {
                (WindowMode::Grid, GroundKind::ByColour)
            };
            assert_eq!((material.window, material.ground), want);
        }
    }

    #[test]
    fn an_emissive_face_keeps_its_light_and_gains_the_kind() {
        let glow = EmissiveMaterial::night([200, 100, 0]);
        let mut m = cuboid_in(BLUE, Look::Emissive(glow));
        m.ground(GroundKind::Tarmac, |_| true);
        for (level, material) in materials_of(m) {
            let ground = if level {
                GroundKind::Tarmac
            } else {
                GroundKind::ByColour
            };
            assert_eq!(material, EmissiveMaterial { ground, ..glow });
        }
    }

    #[test]
    fn sheen_marks_matching_faces_at_any_slope_and_only_those_added_so_far() {
        let red = [200, 0, 0];
        let mut m = cuboid_in(BLUE, Look::Flat);
        m.sheen(Sheen::Metal, |c| c == BLUE);
        assert!(materials_of(m).iter().all(|(_, m)| m.sheen == Sheen::Metal));

        let mut m = cuboid_in(red, Look::Flat);
        m.sheen(Sheen::Metal, |c| c == BLUE);
        m.add(Solid::cuboid(1.0, 1.0, 1.0), BLUE, Look::Flat);
        assert!(materials_of(m).iter().all(|(_, m)| m.sheen == Sheen::Matt));
    }

    #[test]
    fn sheen_marks_a_painted_solids_faces_by_their_own_colour() {
        let red = [200, 0, 0];
        let slab = Solid::cuboid(1.0, 1.0, 1.0);
        let mut colours = vec![red; slab.faces.len()];
        colours[0] = BLUE;
        let mut m = Model::new();
        m.add_painted(slab, colours, Look::Flat);
        m.sheen(Sheen::Glass, |c| c == BLUE);
        let marked = materials_of(m)
            .iter()
            .filter(|(_, m)| m.sheen == Sheen::Glass)
            .count();
        assert_eq!(marked, 1, "the one blue triangle");
    }

    #[test]
    fn a_sheen_survives_push_place_and_recolour_and_joins_the_other_marks() {
        let mut child = cuboid_in(BLUE, Look::Windows(WindowMode::Grid));
        child
            .sheen(Sheen::Paint, |_| true)
            .ground(GroundKind::Plain, |_| true);
        let mut pushed = Model::new();
        pushed.push(child);
        let mut m = Model::new();
        m.place(&pushed, Frame::IDENTITY);
        for (level, material) in materials_of(m.recolour_level(BLUE, [200, 0, 0])) {
            assert_eq!(material.sheen, Sheen::Paint);
            let want = if level {
                (WindowMode::None, GroundKind::Plain)
            } else {
                (WindowMode::Grid, GroundKind::ByColour)
            };
            assert_eq!((material.window, material.ground), want);
        }

        let glow = EmissiveMaterial::night([200, 100, 0]);
        let mut m = cuboid_in(BLUE, Look::Emissive(glow));
        m.sheen(Sheen::Glass, |_| true);
        let sheen = Sheen::Glass;
        assert!(
            materials_of(m)
                .iter()
                .all(|&(_, m)| m == EmissiveMaterial { sheen, ..glow })
        );
    }

    #[test]
    fn an_unmarked_model_has_no_materials() {
        let mut m = cuboid_in(BLUE, Look::Flat);
        m.ground(GroundKind::Grass, |_| false);
        let mesh = m.finish_with([2.0, 3.0, 2.0], FitMode::Exact);
        assert!(mesh.materials.is_empty());
        assert!((0..mesh.triangles.len()).all(|i| mesh.material_slot(i) == 0));
    }

    #[test]
    fn a_window_look_marks_the_upright_faces_only() {
        let mut m = Model::new();
        m.add(
            Solid::cuboid(2.0, 3.0, 2.0),
            [10, 20, 30],
            Look::Windows(WindowMode::Glass),
        );
        let mesh = m.finish_with([2.0, 3.0, 2.0], FitMode::Exact);
        let marked: Vec<bool> = (0..mesh.triangles.len())
            .map(|i| mesh.material_slot(i) != 0)
            .collect();
        let upright: Vec<bool> = mesh
            .triangles
            .iter()
            .map(|(c, _)| unit(facet(*c))[1].abs() <= UPRIGHT_COS)
            .collect();
        assert_eq!(marked, upright);
        assert_eq!(marked.iter().filter(|m| **m).count(), 8, "the four walls");
    }

    fn tri() -> Solid {
        Solid {
            verts: vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            faces: vec![Face {
                v: [0, 1, 2],
                smooth: false,
            }],
        }
    }

    fn one_solid(look: Look) -> Model {
        let mut m = Model::new();
        m.add(tri(), [10, 20, 30], look);
        m
    }

    fn signed_volume(mesh: &OpenModelMesh) -> f32 {
        mesh.triangles
            .iter()
            .map(|(corners, _)| {
                let [a, b, c] = *corners;
                dot(a, cross(b, c)) / 6.0
            })
            .sum()
    }

    fn assert_near(got: [f32; 3], want: [f32; 3]) {
        for a in 0..3 {
            assert!(
                (got[a] - want[a]).abs() < 1e-4,
                "{got:?} != {want:?} on axis {a}"
            );
        }
    }

    #[test]
    fn finish_fills_the_box_on_the_floor_with_unit_normals() {
        let mut m = Model::new();
        m.add(
            ball(BallTier::Ico).fit([0.0; 3], [1.0, 2.0, 3.0]),
            [90, 120, 40],
            Look::Smooth,
        );
        let mesh = m.finish([4.0, 5.0, 6.0]);
        let (lo, hi) = bounds(mesh.triangles.iter().flat_map(|(t, _)| t.iter().copied()));
        assert_eq!(lo, [-2.0, 0.0, -3.0], "least corner");
        assert_eq!(hi, [2.0, 5.0, 3.0], "greatest corner");
        assert!(mesh.keep_orientation, "built in its box's orientation");
        assert_eq!(
            mesh.corner_colours.len(),
            mesh.triangles.len(),
            "colours per triangle"
        );
        for n in mesh.corner_normals.iter().flatten() {
            assert!((dot(*n, *n) - 1.0).abs() < 1e-4, "unit normal {n:?}");
        }
    }

    #[test]
    fn warp_moves_every_vertex_and_lamp_and_keeps_winding() {
        let mut m = one_solid(Look::Flat);
        m.lamp([0.0, 1.0, 2.0], 0);
        let shear = |p: [f32; 3]| [p[0] + 0.5 * p[2], p[1], p[2]];
        let warped = m.clone().warp(shear);
        assert_eq!(warped.tris(), m.tris(), "same triangles");
        let (before, after) = (&m.solids[0].solid, &warped.solids[0].solid);
        for (a, b) in before.verts.iter().zip(&after.verts) {
            assert_near(*b, shear(*a));
        }
        assert_eq!(before.faces, after.faces, "winding kept");
        assert_near(warped.lamps[0].0, [1.0, 1.0, 2.0]);
        let flat = m.warp(|p| [p[0], 0.0, p[2]]);
        let (_, hi) = flat.solids[0].solid.bounds();
        assert!(hi[1] == 0.0, "flattened");
        assert!(
            flat.solids[0].solid.faces.iter().all(|face| {
                let n = facet(flat.solids[0].solid.corners(*face));
                dot(n, n) > 1e-12
            }),
            "faces collapsed to no area are dropped"
        );
    }

    #[test]
    fn a_canopy_only_darkens() {
        let c = Canopy::new([0.0; 3], [1.0; 3]);
        for p in [
            [0.0, -1.0, 0.0],
            [0.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 1.0],
        ] {
            let s = shaded([100, 150, 50], p, c);
            assert!(s[0] <= 100 && s[1] <= 150 && s[2] <= 50, "{p:?} -> {s:?}");
        }
        assert_eq!(
            shaded([100, 150, 50], [1.0, 1.0, 0.0], c),
            [100, 150, 50],
            "top outside is the colour"
        );
    }

    /// A lamp moves with the stretch and keeps its palette index.
    #[test]
    fn a_lamp_moves_with_the_stretch() {
        let size = [4.0, 5.0, 6.0];
        let mut m = Model::new();
        m.add(
            ball(BallTier::Ico).fit([-1.0, 0.0, -1.0], [1.0, 1.0, 1.0]),
            [90, 120, 40],
            Look::Smooth,
        );
        m.lamp([0.0, 1.0, 0.0], 218);
        let mesh = m.finish(size);
        let [(at, index)] = mesh.lamps.as_slice() else {
            panic!("one lamp, got {:?}", mesh.lamps);
        };
        for (got, want) in at.iter().zip([0.0, size[1], 0.0]) {
            assert!((*got - want).abs() < 1e-5, "{at:?}");
        }
        assert_eq!(*index, 218);
    }

    /// A mixed smooth and faceted solid keeps one colour and one normal per triangle, in the
    /// triangle's corner order, even though its flat fan skipped a collinear triangle.
    #[test]
    fn emission_keeps_each_corners_colour_and_normal_with_its_triangle() {
        let mut solid = Solid {
            verts: vec![
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                [0.0, 0.0, 1.0],
                [2.0, 0.0, 0.0],
                [3.0, 0.0, 0.0],
                [2.0, 1.0, 0.0],
            ],
            faces: vec![
                Face {
                    v: [0, 1, 2],
                    smooth: true,
                },
                Face {
                    v: [0, 1, 3],
                    smooth: true,
                },
                Face {
                    v: [4, 5, 6],
                    smooth: false,
                },
            ],
        };
        let flat = facing(
            &[
                [0.0, 0.0, 2.0],
                [1.0, 0.0, 2.0],
                [2.0, 0.0, 2.0],
                [2.0, 0.0, 3.0],
            ],
            [0.0, 1.0, 0.0],
        );
        assert_eq!(flat.tris(), 1, "the collinear triangle is skipped");
        solid.append(flat);

        let rgb = [60, 90, 30];
        let diagonal = unit([0.0, -1.0, 1.0]);
        let want_normals = [
            [diagonal, diagonal, [0.0, 0.0, 1.0]],
            [diagonal, diagonal, [0.0, -1.0, 0.0]],
            [[0.0, 0.0, 1.0]; 3],
            [[0.0, 1.0, 0.0]; 3],
        ];
        let mut smooth = OpenModelMesh::default();
        emit(
            &solid,
            rgb,
            &[],
            Look::Smooth,
            Marks::default(),
            &mut smooth,
        );
        assert_eq!(smooth.triangles.len(), solid.faces.len());
        assert_eq!(smooth.corner_normals, want_normals.to_vec());
        assert_eq!(smooth.corner_colours, vec![[rgb; 3]; solid.faces.len()]);

        let canopy = Canopy::new([0.5, 0.5, 0.5], [1.0; 3]);
        let mut shaded_mesh = OpenModelMesh::default();
        emit(
            &solid,
            rgb,
            &[],
            Look::Canopy(canopy),
            Marks::default(),
            &mut shaded_mesh,
        );
        assert_eq!(shaded_mesh.triangles.len(), solid.faces.len());
        assert_eq!(shaded_mesh.corner_colours.len(), solid.faces.len());
        assert_eq!(shaded_mesh.corner_normals.len(), solid.faces.len());
        for (i, (corners, _)) in shaded_mesh.triangles.iter().enumerate() {
            let want = corners.map(|p| shaded(rgb, p, canopy));
            assert_eq!(shaded_mesh.corner_colours[i], want, "triangle {i}");
        }
    }

    #[test]
    fn place_and_transforms_carry_solids_canopies_lamps_and_joints() {
        let canopy = Canopy::new([1.0, 2.0, 3.0], [2.0, 1.0, 4.0]);
        let mut inner = Model::new();
        inner.add(tri(), [10, 20, 30], Look::Canopy(canopy));
        inner.lamp([1.0, 0.0, 0.0], 217);
        let mut bridged = Model::new();
        bridged.add(tri(), [40, 50, 60], Look::Flat);
        let joint = Joint {
            pivot: [1.0, 2.0, 3.0],
            axis: [0.0, 1.0, 0.0],
            operand: 9,
        };
        inner.add_joint(joint, bridged).unwrap();

        let yaw = Frame::yaw_deg(90.0);
        let frame = yaw.then(Frame::translate([5.0, 6.0, 7.0]));
        let mut outer = Model::new();
        outer.place(&inner, frame);
        outer.place_each(
            &inner,
            [
                Frame::translate([0.0, 0.0, 0.0]),
                Frame::translate([1.0, 0.0, 0.0]),
            ],
        );

        assert_eq!(outer.solids.len(), 6, "three copies of two solids");
        assert_eq!(outer.lamps.len(), 3);
        assert_eq!(
            outer.lamps[0].0,
            frame.apply_point([1.0, 0.0, 0.0]),
            "first lamp follows the frame"
        );
        assert_eq!(outer.lamps[1].0, [1.0, 0.0, 0.0]);
        assert_eq!(outer.lamps[2].0, [2.0, 0.0, 0.0]);

        assert_near(
            outer.solids[0].solid.verts[0],
            frame.apply_point([1.0, 0.0, 0.0]),
        );
        let Look::Canopy(first_canopy) = outer.solids[0].look else {
            panic!("first solid is a canopy");
        };
        assert_near(first_canopy.centre, frame.apply_point([1.0, 2.0, 3.0]));
        assert_near(
            first_canopy.axes[0],
            yaw.apply_vec(Canopy::IDENTITY_AXES[0]),
        );
        assert_near(
            first_canopy.axes[2],
            yaw.apply_vec(Canopy::IDENTITY_AXES[2]),
        );
        assert_eq!(first_canopy.radii, [2.0, 1.0, 4.0]);

        let ranges: Vec<Range<usize>> = outer
            .joints
            .iter()
            .map(|span| span.solid_range.clone())
            .collect();
        assert_eq!(ranges, vec![1..2, 3..4, 5..6], "rebased disjoint ranges");
        for (span, expected_pivot) in outer.joints.iter().zip([
            frame.apply_point(joint.pivot),
            joint.pivot,
            [joint.pivot[0] + 1.0, joint.pivot[1], joint.pivot[2]],
        ]) {
            assert_near(span.joint.pivot, expected_pivot);
            assert_eq!(span.joint.axis, [0.0, 1.0, 0.0]);
            assert_eq!(span.joint.operand, 9);
        }

        let mesh = outer.clone().finish_with([1.0; 3], FitMode::Exact);
        let joint_ranges: Vec<Range<usize>> = mesh
            .joints
            .iter()
            .map(|joint| joint.triangles.clone())
            .collect();
        assert_eq!(joint_ranges, vec![1..2, 3..4, 5..6]);
        assert_eq!(mesh.joints[0].pivot, frame.apply_point(joint.pivot));
        assert_eq!(mesh.joints[0].axis, [0.0, 1.0, 0.0]);

        let fluent = inner.clone().yaw_deg(90.0).translate([5.0, 6.0, 7.0]);
        assert_eq!(
            fluent.solids[0].solid.verts[0], outer.solids[0].solid.verts[0],
            "yaw then translate matches place"
        );
        assert_eq!(fluent.lamps[0].0, outer.lamps[0].0);
    }

    #[test]
    fn mirror_keeps_winding_and_reflects_joint_axes_as_pseudovectors() {
        let mut m = Model::new();
        m.add(ball(BallTier::Ico), [10, 20, 30], Look::Flat);
        for (axis, pivot, operand) in [
            ([1.0, 0.0, 0.0], [1.0, 2.0, 3.0], 1),
            ([0.0, 1.0, 0.0], [-2.0, 4.0, 6.0], 2),
            ([0.0, 0.0, 1.0], [0.5, -1.0, 7.0], 3),
        ] {
            let mut child = Model::new();
            child.add(ball(BallTier::Ring), [40, 50, 60], Look::Flat);
            m.add_joint(
                Joint {
                    pivot,
                    axis,
                    operand,
                },
                child,
            )
            .unwrap();
        }
        let before = m.clone().finish_with([1.0; 3], FitMode::Exact);
        assert!(signed_volume(&before) > 0.0, "outward before mirror");
        let original = m.bounds().unwrap();

        let mirrored = m.clone().mirror(Axis::X);
        let after = mirrored.clone().finish_with([1.0; 3], FitMode::Exact);
        let volume = signed_volume(&after);
        assert!(
            volume > 0.0,
            "mirrored winding still faces outward: {volume}"
        );
        assert!((volume - signed_volume(&before)).abs() < 1e-4);

        let bounds = mirrored.bounds().unwrap();
        assert!(
            (bounds.min()[0] + original.max()[0]).abs() < 1e-5,
            "x bounds swap under mirror"
        );
        assert!((bounds.max()[0] + original.min()[0]).abs() < 1e-5);

        let want_axes = [[1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]];
        let want_pivots = [[-1.0, 2.0, 3.0], [2.0, 4.0, 6.0], [-0.5, -1.0, 7.0]];
        for ((span, axis), pivot) in mirrored.joints.iter().zip(want_axes).zip(want_pivots) {
            assert_eq!(span.joint.axis, axis);
            assert_eq!(span.joint.pivot, pivot);
        }
        for (joint, axis) in after.joints.iter().zip(want_axes) {
            assert_eq!(joint.axis, axis);
        }
        assert_eq!(
            mirrored,
            m.clone().apply(Frame::mirror(Axis::X)),
            "mirror is a reflected frame application"
        );
    }

    #[test]
    fn add_joint_rejects_lamps_nesting_zero_and_non_principal_axes() {
        let joint = Joint {
            pivot: [0.0; 3],
            axis: [0.0, 1.0, 0.0],
            operand: 3,
        };

        let mut lamped = one_solid(Look::Flat);
        lamped.lamp([0.0; 3], 217);
        let mut m = Model::new();
        assert_eq!(
            m.add_joint(joint, lamped).unwrap_err(),
            JointError::LampsInJoint
        );
        assert!(
            m.solids.is_empty() && m.joints.is_empty(),
            "unchanged on error"
        );

        let mut nested = one_solid(Look::Flat);
        nested.add_joint(joint, one_solid(Look::Flat)).unwrap();
        assert_eq!(
            m.add_joint(joint, nested).unwrap_err(),
            JointError::NestedJoint
        );

        assert_eq!(
            m.add_joint(
                Joint {
                    operand: 0,
                    ..joint
                },
                one_solid(Look::Flat)
            )
            .unwrap_err(),
            JointError::ZeroOperand
        );

        for axis in [
            [1.0, 1.0, 0.0],
            [0.0, 0.0, 0.0],
            [0.0, 0.5, 0.0],
            [1.0, 0.0, 1e-3],
        ] {
            assert_eq!(
                m.add_joint(Joint { axis, ..joint }, one_solid(Look::Flat))
                    .unwrap_err(),
                JointError::NonPrincipalAxis,
                "{axis:?}"
            );
        }
        assert!(
            m.solids.is_empty() && m.joints.is_empty(),
            "unchanged on error"
        );

        let near = Joint {
            axis: [0.0, 1.0, 1e-7],
            ..joint
        };
        m.add_joint(near, one_solid(Look::Flat)).unwrap();
        assert_eq!(m.joints.len(), 1);
        assert_eq!(m.joints[0].joint.axis, [0.0, 1.0, 0.0], "snapped principal");
        assert_eq!(m.joints[0].solid_range, 0..1);
    }

    #[test]
    fn try_add_spends_budget_and_leaves_everything_on_rejection() {
        let mut child = Model::new();
        child.add(ball(BallTier::Ico), [1, 2, 3], Look::Flat);
        child.lamp([0.0, 1.0, 0.0], 217);
        let tris = child.tris();
        assert_eq!(tris, 20);

        let mut budget = Budget(tris - 1);
        let mut m = Model::new();
        assert!(!m.try_add(&mut budget, child.clone()));
        assert_eq!(budget.left(), tris - 1, "budget untouched");
        assert_eq!(m.tris(), 0, "model untouched");
        assert!(m.lamps.is_empty());

        let mut budget = Budget(tris);
        assert!(m.try_add(&mut budget, child));
        assert_eq!(budget.left(), 0);
        assert_eq!(m.tris(), tris);
        assert_eq!(m.lamps.len(), 1);

        let mut jointed = Model::new();
        jointed.add(tri(), [1, 2, 3], Look::Flat);
        jointed
            .add_joint(
                Joint {
                    pivot: [0.0; 3],
                    axis: [0.0, 1.0, 0.0],
                    operand: 1,
                },
                one_solid(Look::Flat),
            )
            .unwrap();
        let mut budget = Budget(2);
        assert!(m.try_add(&mut budget, jointed));
        assert_eq!(m.joints[0].solid_range, 2..3, "rebased by push");
    }

    #[test]
    fn try_add_solid_and_box_add_what_the_budget_pays_for() {
        let mut budget = Budget(12);
        let mut m = Model::new();
        assert!(m.try_add_box(&mut budget, [0.0; 3], [1.0; 3], BLUE));
        assert_eq!((m.tris(), budget.left()), (12, 0));
        assert!(!m.try_add_solid(&mut budget, tri(), BLUE, Look::Smooth));
        assert_eq!(m.solids.len(), 1, "model untouched");

        let mut budget = Budget(13);
        assert!(!m.try_add_box(&mut budget, [1.0; 3], [0.0; 3], BLUE));
        assert_eq!(budget.left(), 13, "an inverted box costs nothing");
        assert!(m.try_add_box(&mut budget, [0.0; 3], [1.0, 0.0, 1.0], BLUE));
        assert!(m.try_add_solid(&mut budget, tri(), BLUE, Look::Smooth));
        assert_eq!(budget.left(), 0);
        assert_eq!(m.solids.last().map(|s| s.look), Some(Look::Smooth));
    }

    #[test]
    fn recolour_level_repaints_only_level_faces_of_the_named_colour() {
        let blue = [90, 160, 220];
        let grey = [100, 100, 100];
        let slate = [105, 112, 126];
        let mut m = Model::new();
        m.add(Solid::cuboid(2.0, 1.0, 2.0), blue, Look::Flat);
        m.add(
            Solid::cuboid(1.0, 1.0, 1.0).translate([4.0, 0.0, 0.0]),
            grey,
            Look::Flat,
        );
        let tris = m.tris();
        let out = m.recolour_level(blue, slate);
        assert_eq!(out.tris(), tris, "no face is lost or added");
        let mesh = out.finish_with([10.0; 3], FitMode::Exact);
        let mut level = 0;
        let mut side = 0;
        for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
            let normal = unit(facet(*corners));
            let colour = colours[0];
            if colour == grey {
                continue;
            }
            if normal[1].abs() >= LEVEL_COS {
                assert_eq!(colour, slate, "a level face is repainted");
                level += 1;
            } else {
                assert_eq!(colour, blue, "a wall keeps its colour");
                side += 1;
            }
        }
        assert_eq!(
            (level, side),
            (4, 8),
            "top and bottom repainted, four walls kept"
        );
    }

    #[test]
    fn recolour_level_keeps_joint_ranges_on_the_same_solids() {
        let blue = [90, 160, 220];
        let mut m = Model::new();
        m.add(Solid::cuboid(1.0, 1.0, 1.0), blue, Look::Flat);
        let mut child = Model::new();
        child.add(
            Solid::cuboid(1.0, 1.0, 1.0).translate([3.0, 0.0, 0.0]),
            blue,
            Look::Flat,
        );
        child.add(tri(), [1, 2, 3], Look::Flat);
        let joint = Joint {
            pivot: [3.0, 0.0, 0.0],
            axis: [0.0, 1.0, 0.0],
            operand: 1,
        };
        m.add_joint(joint, child).unwrap();
        assert_eq!(m.joints[0].solid_range, 1..3);
        let out = m.recolour_level(blue, [105, 112, 126]);
        assert_eq!(out.solids.len(), 5, "both blue cubes split in two");
        assert_eq!(
            out.joints[0].solid_range,
            2..5,
            "the span covers the child's solids"
        );
    }

    #[test]
    fn seat_centres_and_grounds_everything_without_scaling() {
        let canopy = Canopy::new([10.0, 9.0, -6.0], [1.0; 3]);
        let mut m = Model::new();
        m.add(Solid::cuboid(2.0, 2.0, 2.0), [90, 90, 90], Look::Flat);
        let front = FaceFrame {
            o: [-1.0, 0.0, 1.0],
            u: [2.0, 0.0, 0.0],
            v: [0.0, 2.0, 0.0],
        };
        let square = [[0.25, 0.25], [0.75, 0.25], [0.75, 0.75], [0.25, 0.75]];
        assert!(m.try_decal(&mut Budget(100), &front, 0.01, &square, [200, 0, 0]));
        let mut m = m.translate([10.0, 8.0, -6.0]);
        m.add(tri(), [10, 20, 30], Look::Canopy(canopy));
        m.lamp([10.0, 12.0, -6.0], 217);
        let mut child = Model::new();
        child.add(tri(), [40, 50, 60], Look::Flat);
        let joint = Joint {
            pivot: [10.0, 9.0, -6.0],
            axis: [0.0, 1.0, 0.0],
            operand: 9,
        };
        m.add_joint(joint, child).unwrap();

        let before = m.bounds().unwrap();
        let from = before.bottom_center();
        let want = m.clone().translate(from.map(|v| -v));
        m.seat();
        assert_eq!(m, want, "every part moved by one offset");
        let after = m.bounds().unwrap();
        assert_near(after.bottom_center(), [0.0; 3]);
        assert_near(after.size(), before.size());
        assert_near(m.joints[0].joint.axis, [0.0, 1.0, 0.0]);

        let mut empty = Model::new();
        empty.seat();
        assert_eq!(empty, Model::new());
    }

    #[test]
    fn night_lit_emits_palette_213_with_facet_normals_and_plain_corners() {
        let rgb = [70, 80, 90];
        let solid = tri();
        let flat = unit(facet(solid.corners(solid.faces[0])));
        let mut m = Model::new();
        m.add(solid, rgb, Look::NightLit);
        let mesh = m.finish_with([10.0, 10.0, 10.0], FitMode::Exact);
        assert_eq!(mesh.triangles.len(), 1);
        assert_eq!(mesh.triangles[0].1, 213);
        assert_eq!(mesh.triangles[0].1, NIGHT_FACE_ENTRIES[0]);
        assert_eq!(mesh.corner_colours, vec![[rgb; 3]]);
        assert_eq!(mesh.corner_normals, vec![[flat; 3]]);
    }

    #[test]
    fn rotated_canopy_shades_along_its_rotated_up_axis() {
        let rgb = [100, 150, 50];
        let rotated_axes = [[0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];
        let c = Canopy {
            centre: [0.0; 3],
            radii: [2.0, 1.0, 4.0],
            axes: rotated_axes,
        };
        let top =
            [0, 1, 2].map(|a| c.centre[a] + c.axes[0][a] * c.radii[0] + c.axes[1][a] * c.radii[1]);
        let bottom = [0, 1, 2].map(|a| c.centre[a] - c.axes[1][a] * c.radii[1]);
        assert_eq!(top, [-1.0, 2.0, 0.0]);
        assert_eq!(shaded(rgb, top, c), rgb, "top outside keeps the colour");
        let dark = shaded(rgb, bottom, c);
        assert!(dark[0] < rgb[0] && dark[1] < rgb[1] && dark[2] < rgb[2]);
        assert_eq!(dark, rgb.map(|v| to_u8(f32::from(v) * 0.7)));

        let mut m = Model::new();
        m.add(
            tri(),
            rgb,
            Look::Canopy(Canopy::new([0.0; 3], [2.0, 1.0, 4.0])),
        );
        let rotated = m.rotate_deg(Axis::Z, 90.0);
        let Look::Canopy(rc) = &rotated.solids[0].look else {
            panic!("rotated solid keeps its canopy");
        };
        assert_near(rc.axes[1], [-1.0, 0.0, 0.0]);
        assert_near(rc.axes[0], [0.0, 1.0, 0.0]);

        let stretched = settled(c, |p| p, [2.0, 2.0, 2.0]);
        assert_eq!(stretched.axes, rotated_axes);
        assert_eq!(stretched.radii, [4.0, 2.0, 8.0]);
        assert_eq!(shaded(rgb, [-2.0, 4.0, 0.0], stretched), rgb);

        let near_top = Solid {
            verts: vec![[-0.8, 0.2, 0.0], [-0.8, -0.2, 0.0], [-0.8, 0.0, 0.3]],
            faces: vec![Face {
                v: [0, 1, 2],
                smooth: false,
            }],
        };
        let mut mesh = OpenModelMesh::default();
        emit(
            &near_top,
            rgb,
            &[],
            Look::Canopy(c),
            Marks::default(),
            &mut mesh,
        );
        for normals in &mesh.corner_normals {
            for normal in normals {
                assert!(
                    normal[0] < 0.0,
                    "normals lean along rotated up (-x): {normal:?}"
                );
            }
        }
    }

    #[test]
    fn nonuniform_scale_and_fit_guard_jointed_models() {
        let mut m = Model::new();
        let mut child = Model::new();
        child.add(ball(BallTier::Ring), [1, 2, 3], Look::Flat);
        m.add_joint(
            Joint {
                pivot: [1.0, 0.0, 0.0],
                axis: [0.0, 1.0, 0.0],
                operand: 2,
            },
            child,
        )
        .unwrap();

        assert_eq!(
            m.clone().try_scale([2.0, 1.0, 1.0]),
            Err(JointError::NonUniformJointTransform)
        );
        let scaled = m.clone().try_scale([2.0, 2.0, 2.0]).unwrap();
        assert_eq!(scaled.joints[0].joint.pivot, [2.0, 0.0, 0.0]);
        assert_eq!(scaled.joints[0].joint.axis, [0.0, 1.0, 0.0]);
        let source = m.bounds().unwrap();
        assert_near(
            scaled.bounds().unwrap().min(),
            source.min().map(|v| v * 2.0),
        );

        let target = Box3::from_min_max([0.0, 0.0, 0.0], [4.0, 2.0, 2.0]).unwrap();
        assert_eq!(
            m.clone().try_fit(target),
            Err(JointError::NonUniformJointTransform)
        );
        let target_lo = [1.0, 2.0, 3.0];
        let square = Box3::from_min_max(
            target_lo,
            [0, 1, 2].map(|a| target_lo[a] + 2.0 * source.size()[a]),
        )
        .unwrap();
        let fitted = m.clone().try_fit(square).unwrap();
        let fitted_bounds = fitted.bounds().unwrap();
        assert_near(fitted_bounds.min(), square.min());
        assert_near(fitted_bounds.max(), square.max());
        let pivot = [1.0, 0.0, 0.0];
        let want_pivot = [0, 1, 2].map(|a| {
            let t = (pivot[a] - source.min()[a]) / source.size()[a];
            square.min()[a] + square.size()[a] * t
        });
        assert_near(fitted.joints[0].joint.pivot, want_pivot);
        assert_eq!(fitted.joints[0].joint.axis, [0.0, 1.0, 0.0]);

        let plain = one_solid(Look::Flat);
        let stretched = plain.fit(square);
        assert_near(stretched.bounds().unwrap().min(), square.min());
    }

    #[test]
    fn mirror_and_merge_duplicates_solids_lamps_and_joints() {
        let mut m = one_solid(Look::Flat);
        m.lamp([1.0, 2.0, 3.0], 217);
        // A jointed child cannot have lamps; the parent keeps the lamp.
        let joint_child = one_solid(Look::Flat);
        m.add_joint(
            Joint {
                pivot: [1.0, 2.0, 3.0],
                axis: [0.0, 1.0, 0.0],
                operand: 5,
            },
            joint_child,
        )
        .unwrap();
        let merged = m.mirror_and_merge(Axis::X);
        assert_eq!(merged.solids.len(), 4);
        assert_eq!(merged.lamps.len(), 2);
        assert_eq!(merged.joints.len(), 2);
        let ranges: Vec<Range<usize>> = merged
            .joints
            .iter()
            .map(|span| span.solid_range.clone())
            .collect();
        assert_eq!(ranges, vec![1..2, 3..4]);
        assert_eq!(merged.joints[0].joint.axis, [0.0, 1.0, 0.0]);
        assert_eq!(merged.joints[1].joint.axis, [0.0, -1.0, 0.0]);
    }

    #[test]
    fn bounds_and_at_use_the_floor_centre() {
        let mut empty = Model::new();
        assert_eq!(empty.bounds(), None);
        empty = empty.at([5.0, 6.0, 7.0]);
        assert_eq!(empty.bounds(), None);

        let mut m = Model::new();
        m.add(
            ball(BallTier::Ring).fit([0.0, 0.0, 0.0], [2.0, 3.0, 4.0]),
            [10, 20, 30],
            Look::Flat,
        );
        let placed = m.at([10.0, 5.0, -2.0]);
        let b = placed.bounds().unwrap();
        assert_near(b.min(), [9.0, 5.0, -4.0]);
        assert_near(b.max(), [11.0, 8.0, 0.0]);
        assert_near(b.bottom_center(), [10.0, 5.0, -2.0]);
    }
}
