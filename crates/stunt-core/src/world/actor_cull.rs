//! `PLAYONE`'s cull of a queued actor (images `0x1A90`, `0x31CF`, `0x1B0C`) in the game's
//! integer arithmetic, on words rebuilt from `f32` positions
//! (`research/playone-exe/memory-map-main.md`).

use crate::contracts::CameraTransform;
use crate::sod::view_matrix;

/// The frustum factors `DS:0x22A0` and `0x22A2`, Q16 per unit of depth: half the 320x185
/// film view's width and height times 256 (`0x11A4`, `0x11B9`).
pub(super) const FRUSTUM: [i64; 2] = [40960, 23552];

/// The words the game queues for an actor its cull keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueuedActor {
    /// The depth word, entry `+0xA`: larger is farther.
    pub depth: i16,
    /// The entry's scale byte `+0xE`: how far the depth word was shifted to fit.
    pub exponent: i8,
}

/// The view a film camera culls actors from.
#[derive(Debug, Clone, Copy)]
pub struct ActorCull {
    /// The eye in `DOS` axes, 16.16 metres.
    eye: [i32; 3],
    matrix: [[i16; 3]; 3],
    /// The lens words `0x229C` and `0x229E`.
    mantissa: u16,
    shift: u8,
}

/// `[I1]` metres as the game's 16.16 position in `DOS` axes.
pub(super) fn dos_fixed([x, y, z]: [f32; 3]) -> [i32; 3] {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a film position is a 16.16 word, so it fits; a float cast saturates"
    )]
    [-x, -y, z].map(|c| (f64::from(c) * 65536.0).round() as i32)
}

/// The low word of `value`, as the game's 16-bit registers keep it.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the truncation is the wrap the game's registers do"
)]
pub(super) const fn word(value: i64) -> i16 {
    value as i16
}

/// The low long of `value`, as a 32-bit register pair keeps it.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the truncation is the wrap the game's registers do"
)]
pub(super) const fn long(value: i64) -> i32 {
    value as i32
}

impl ActorCull {
    /// `camera`'s cull; `None` for a camera no film slot drives, which the game has no words
    /// for.
    #[must_use]
    pub fn new(camera: &CameraTransform) -> Option<Self> {
        let (mantissa, shift) = camera.lens_words();
        Some(Self {
            eye: dos_fixed(camera.eye),
            matrix: view_matrix(camera.view_bam?, camera.lens),
            mantissa,
            shift,
        })
    }

    /// The entry of an actor whose slot is at `position` (`[I1]` metres) and whose shape's
    /// header holds `bounding_size` and `scale_index`; `None` when the game queues no draw:
    /// the shape is too small for its distance, or its box is behind the eye or outside the
    /// view.
    #[must_use]
    pub fn queue(
        &self,
        position: [f32; 3],
        bounding_size: u16,
        scale_index: u8,
    ) -> Option<QueuedActor> {
        self.queue_fixed(dos_fixed(position), bounding_size, scale_index)
    }

    /// The words of the point at `position` (`[I1]` metres) with no cull, for a shape with no
    /// header to cull it by.
    #[must_use]
    pub fn entry_unculled(&self, position: [f32; 3]) -> QueuedActor {
        let (view, exponent) = self.view(dos_fixed(position));
        let [_, _, z] = view;
        QueuedActor {
            depth: z,
            exponent: i8::try_from(exponent).unwrap_or(0),
        }
    }

    /// The eye in `DOS` axes, 16.16 metres.
    pub(super) const fn eye(&self) -> [i32; 3] {
        self.eye
    }

    /// The lens word `0x229C`.
    pub(super) const fn mantissa(&self) -> u16 {
        self.mantissa
    }

    /// The lens word `0x229E`.
    pub(super) const fn shift(&self) -> u8 {
        self.shift
    }

    /// Image `0x88F0`: each view word is the high word of a row's 32-bit sum.
    pub(super) fn rotate(&self, relative: [i64; 3]) -> [i16; 3] {
        self.matrix.map(|row| {
            let sum = row.iter().zip(relative).fold(0i64, |sum, (&m, c)| {
                sum.wrapping_add(i64::from(m).wrapping_mul(c))
            });
            word(sum >> 16)
        })
    }

    /// The view words of `position` (`DOS` axes, 16.16) and the exponent they are at.
    fn view(&self, position: [i32; 3]) -> ([i16; 3], i64) {
        let mut relative = position;
        for (r, e) in relative.iter_mut().zip(self.eye) {
            *r = r.wrapping_sub(e);
        }
        // `0x31CF`: shift right by one more than the bit length of the largest high word.
        let high = relative
            .map(i32::unsigned_abs)
            .into_iter()
            .fold(0, u32::max)
            >> 16;
        // `high` is at most 0x8000, so the shift is at most 17.
        let s = 33u32.saturating_sub(high.leading_zeros());
        let relative = relative.map(|c| i64::from(word(i64::from(c >> s))));
        (self.rotate(relative), 16i64.saturating_sub(i64::from(s)))
    }

    /// [`Self::queue`] at `position` in `DOS` axes, 16.16 metres.
    #[expect(
        clippy::arithmetic_side_effects,
        reason = "a gap that is shifted by is at most `shift + 7`; products of 16-bit words are \
                  widened to i64"
    )]
    pub(super) fn queue_fixed(
        &self,
        position: [i32; 3],
        bounding_size: u16,
        scale_index: u8,
    ) -> Option<QueuedActor> {
        let (view, mut exponent) = self.view(position);
        let mut view = view.map(i64::from);
        // `0x1B0C`. A negative gap shifts the point down to the shape's own exponent instead.
        let mut gap = i64::from(scale_index) - exponent;
        if gap < 0 {
            view = view.map(|c| c >> (-gap).min(63));
            exponent = i64::from(scale_index);
            gap = 0;
        }
        if gap > i64::from(self.shift) + 7 {
            return None;
        }
        let [x, y, z] = view;
        let reach = i64::from(bounding_size) >> gap;
        let far_side = z + ((reach >> self.shift) >> 1);
        if far_side < 0 {
            return None;
        }
        let margin = (reach * i64::from(self.mantissa)) >> 16;
        for (offset, factor) in [x, y].into_iter().zip(FRUSTUM) {
            let limit = i64::from(word(((far_side * factor) >> 16) + margin));
            if offset > limit || offset + limit < 0 {
                return None;
            }
        }
        Some(QueuedActor {
            depth: word(z),
            exponent: i8::try_from(exponent).ok()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::DEFAULT_CAMERA_LENS;

    /// An eye at the origin with zero view words, which looks toward `[I1]` `+z`.
    fn cull(lens: u16) -> ActorCull {
        ActorCull::new(&CameraTransform {
            eye: [0.0; 3],
            lens,
            view_bam: Some([0; 3]),
            ..CameraTransform::default()
        })
        .expect("a slot's camera")
    }

    /// Whether the default lens keeps a shape of `bounding_size` metres at `position`.
    fn keeps(position: [f32; 3], bounding_size: u16) -> bool {
        cull(DEFAULT_CAMERA_LENS)
            .queue(position, bounding_size, 0)
            .is_some()
    }

    #[test]
    fn a_camera_no_slot_drives_has_no_cull() {
        assert!(ActorCull::new(&CameraTransform::default()).is_none());
    }

    #[test]
    fn a_point_is_dropped_just_past_the_view_s_edges() {
        // At 100 m the view reaches 0.625 of the depth sideways and 0.359 up and down.
        assert!(keeps([60.0, 0.0, 100.0], 0));
        assert!(!keeps([66.0, 0.0, 100.0], 0));
        assert!(!keeps([-66.0, 0.0, 100.0], 0));
        assert!(keeps([0.0, 34.0, 100.0], 0));
        assert!(!keeps([0.0, 40.0, 100.0], 0));
        assert!(!keeps([0.0, -40.0, 100.0], 0));
    }

    #[test]
    fn a_shape_s_size_widens_the_view_by_its_reach() {
        // 0.625 (100 + 20) + 20 = 95 m.
        assert!(keeps([90.0, 0.0, 100.0], 20));
        assert!(!keeps([100.0, 0.0, 100.0], 20));
    }

    #[test]
    fn a_point_behind_the_eye_is_dropped_unless_its_size_reaches_forward() {
        assert!(!keeps([0.0, 0.0, -10.0], 0));
        assert!(keeps([0.0, 0.0, -10.0], 30));
    }

    #[test]
    fn a_shape_too_small_for_its_distance_is_dropped() {
        // `scale_index` 9 is cut at 2^13 m under the default lens.
        let near = cull(DEFAULT_CAMERA_LENS).queue([0.0, 0.0, 8000.0], 512, 9);
        let far = cull(DEFAULT_CAMERA_LENS).queue([0.0, 0.0, 9000.0], 512, 9);
        assert!(near.is_some());
        assert_eq!(far, None);
    }

    #[test]
    fn the_depth_word_is_scaled_by_its_exponent() {
        let entry = cull(DEFAULT_CAMERA_LENS)
            .queue([0.0, 0.0, 100.0], 0, 9)
            .expect("in view");
        // The normaliser shifts by 8, so a word is 2^(1 - 8) m.
        assert_eq!(
            entry,
            QueuedActor {
                depth: 12799,
                exponent: 8
            }
        );
    }

    #[test]
    fn a_zoomed_lens_narrows_the_view() {
        // Lens 24576 is a zoom of 3: the view reaches 0.208 of the depth sideways.
        let zoomed = cull(24576);
        assert!(zoomed.queue([20.0, 0.0, 100.0], 0, 8).is_some());
        assert!(zoomed.queue([22.0, 0.0, 100.0], 0, 8).is_none());
    }
}
