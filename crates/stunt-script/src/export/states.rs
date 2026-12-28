//! A film as the state after each of its slices, read the way `FlmPlayer` reads it.

use glam::DVec3;
use stunt_core::flm::{
    FlmDocument, Op, SIF_ANIMATES, SIF_DRAW, SIF_EXISTS, SIF_SHADOW, SIFILM_MAX_OBJ,
};

pub(super) const VAR_SPIN: usize = 10;
pub(super) const VAR_UNKNOWN: usize = 11;
pub(super) const VAR_GEAR: usize = 12;
pub(super) const VAR_SUN: usize = 13;
pub(super) const VAR_BRIGHTNESS: usize = 14;
pub(super) const VAR_COLOUR: usize = 15;

/// An object slot.
#[expect(
    clippy::struct_excessive_bools,
    reason = "the slot's flags, one bit each in the film"
)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Slot {
    pub live: bool,
    /// The scene walk draws it.
    pub drawn: bool,
    pub shape: u16,
    pub shadow: bool,
    pub animates: bool,
    /// DOS axes in 16.16.
    pub fixed: [i32; 3],
    /// `[rz, rx, ry]`.
    pub words: [u16; 3],
    /// How many `create`s the slot has had.
    pub creates: u32,
    /// The animate word, which a `create` leaves as it was.
    pub animate: u16,
}

impl Slot {
    /// `(east, north, up)` metres.
    pub(super) fn at(&self) -> DVec3 {
        let [x, y, z] = self.fixed.map(|v| f64::from(v) / 65536.0);
        DVec3::new(-x, -z, -y)
    }

    /// `[heading, pitch, bank]` degrees, each within half a turn of zero.
    pub(super) fn angles(&self) -> [f64; 3] {
        let [rz, rx, ry] = self.words.map(|w| f64::from(w) * 360.0 / 65536.0);
        [180.0 - ry, rx, rz].map(wrap)
    }
}

/// `degrees` brought within `(-180, 180]`.
pub(super) fn wrap(degrees: f64) -> f64 {
    let d = degrees.rem_euclid(360.0);
    if d > 180.0 { d - 360.0 } else { d }
}

/// The film after one slice.
#[derive(Clone, Debug)]
pub(super) struct State {
    /// The tick the slice is reached at.
    pub tick: i64,
    /// Whether it lasts no time.
    pub instant: bool,
    pub slots: Vec<Slot>,
    pub view: usize,
    pub vars: [u16; 16],
    /// The slice's sounds, as `(flags, sample)`.
    pub sounds: Vec<(u8, u16)>,
    /// Caption changes; `None` clears.
    pub captions: Vec<Option<[Vec<u8>; 2]>>,
}

/// What the states came to beside the slots.
#[derive(Debug, Default)]
pub(super) struct States {
    pub states: Vec<State>,
    /// `before` records.
    pub befores: usize,
}

pub(super) fn read(film: &FlmDocument) -> States {
    let mut slots = vec![Slot::default(); SIFILM_MAX_OBJ];
    let mut flags = [0u8; SIFILM_MAX_OBJ];
    let mut vars = [0u16; 16];
    let (mut view, mut max_obj, mut tick) = (0usize, 0usize, 0i64);
    let mut out = States::default();
    for slice in film.slices() {
        tick += i64::from(slice.tick_duration());
        let mut sounds = Vec::new();
        let mut captions = Vec::new();
        for op in slice.ops() {
            match op {
                Op::Create(c) => {
                    let i = usize::from(c.slot);
                    let (Some(slot), Some(flag)) = (slots.get_mut(i), flags.get_mut(i)) else {
                        continue;
                    };
                    *flag = c.type_flags;
                    slot.creates += 1;
                    slot.live = c.type_flags & SIF_EXISTS != 0;
                    slot.shadow = c.type_flags & SIF_SHADOW != 0;
                    slot.animates = c.type_flags & SIF_ANIMATES != 0;
                    if let Some(shape) = c.shape_id {
                        slot.shape = shape;
                    }
                    if let Some(p) = c.position {
                        slot.fixed = p;
                    }
                    if let Some(r) = c.rotation {
                        slot.words = r;
                    }
                }
                Op::Interp(interp) => {
                    let Some(slot) = slots.get_mut(usize::from(interp.slot)) else {
                        continue;
                    };
                    if let Some(p) = interp.position {
                        slot.fixed = p;
                    }
                    if let Some(r) = interp.rotation {
                        slot.words = r;
                    }
                    if let Some(a) = interp.animate {
                        slot.animate = a;
                    }
                    slot.live = true;
                }
                Op::VarSet { var, value } => {
                    if let Some(v) = vars.get_mut(usize::from(*var)) {
                        *v = *value;
                    }
                }
                Op::ViewObj(v) => view = usize::from(*v),
                Op::CreditsClear => captions.push(None),
                Op::CreditsSet { line1, line2 } => {
                    captions.push(Some([line1.clone(), line2.clone()]));
                }
                Op::MaxObj(n) => max_obj = usize::from(*n),
                Op::Sound { arg1, arg2 } => sounds.push((*arg1, *arg2)),
                Op::Before { .. } => out.befores += 1,
            }
        }
        for (i, (slot, flag)) in slots.iter_mut().zip(flags).enumerate() {
            slot.drawn = slot.live && i < max_obj && flag & SIF_DRAW != 0 && slot.shape != 0;
        }
        out.states.push(State {
            tick,
            instant: slice.tick_duration() == 0,
            slots: slots.clone(),
            view,
            vars,
            sounds,
            captions,
        });
    }
    out
}
