//! How far each actor's wheels have rolled, which no film records: counted from the distance
//! it drives, for the joints on [`ROLL_OPERAND`].

use std::collections::HashMap;

use crate::contracts::{ActorTransform, SodModelIr};
use crate::flm::{FilmTimeline, SliceKeyframe, TIMELINE_HZ};
use crate::sod::ROLL_OPERAND;

/// Up to this many turns a second a wheel turns truly.
const KNEE: f64 = 0.5;
/// The turns a second a wheel nears but never passes: at 30 frames a second eight spokes then
/// never seem to turn backwards.
const TOP: f64 = 1.8;
/// The true turns a second shown as [`TOP`]; films drive vehicles at 2 to 60.
const FAST: f64 = 40.0;

/// How a shape's wheels answer to its motion.
#[derive(Debug, Clone, Copy)]
struct Roller {
    /// The largest wheel's pivot over the model's lowest point, in metres.
    radius: f32,
    /// The way the model rolls forward, in its own frame: its axle crossed with up.
    forward: [f32; 3],
}

impl Roller {
    /// The roller of `shape`, `None` without a wheel that stands clear of its lowest point.
    fn new(shape: &SodModelIr) -> Option<Self> {
        let wheels = || {
            shape
                .joint_turns()
                .filter(|turn| turn.operand == ROLL_OPERAND)
        };
        let [x, y, z] = wheels().next()?.axis;
        debug_assert!(
            y.abs() < 1e-5
                && wheels().all(|turn| {
                    turn.axis
                        .iter()
                        .zip([x, y, z])
                        .all(|(a, b)| (a - b).abs() < 1e-5)
                }),
            "{}: its wheels do not share one level axle",
            shape.name
        );
        let lowest = shape.extent()?.min[1];
        let radius = wheels()
            .map(|turn| turn.pivot[1] - lowest)
            .fold(0.0, f32::max);
        (radius > 0.0).then_some(Self {
            radius,
            forward: [-z, 0.0, x],
        })
    }

    /// The turns shown for rolling from `from` to `to` in `ticks`: true ones up to [`KNEE`] a
    /// second, then up to [`TOP`] by the logarithm of the speed.
    fn turns(self, from: &ActorTransform, to: &ActorTransform, ticks: u32) -> f64 {
        let [m0, m1, m2, _, m4, m5, m6, _, m8, m9, m10, ..] = from.compute_world_matrix();
        let [x, y, z] = self.forward;
        let nose = [[m0, m4, m8], [m1, m5, m9], [m2, m6, m10]]
            .map(|[a, b, c]| a.mul_add(x, b.mul_add(y, c * z)));
        let along: f32 = nose
            .iter()
            .zip(to.position_meters.iter().zip(from.position_meters))
            .map(|(n, (to, from))| n * (to - from))
            .sum();
        let true_turns = f64::from(along) / (std::f64::consts::TAU * f64::from(self.radius));
        let seconds = f64::from(ticks) / f64::from(TIMELINE_HZ);
        if ticks == 0 {
            return 0.0;
        }
        let rate = true_turns.abs() / seconds;
        if std::env::var_os("WHEEL_RATES").is_some() && rate > 0.01 {
            eprintln!("RATE {rate:.2}");
        }
        let shown = if rate <= KNEE {
            rate
        } else {
            let share = (rate - KNEE).ln_1p() / (FAST - KNEE).ln_1p();
            KNEE + (TOP - KNEE) * share.min(1.0)
        };
        (shown * seconds).copysign(true_turns)
    }
}

/// Each wheeled slot's turns so far, one `(tick, turns)` entry a slice that holds it, so the
/// angle is a function of the tick alone.
///
/// Read from the film's own shapes: a shape swapped in by
/// [`crate::scene::FilmScene::set_override`] over a game shape keeps still wheels.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct WheelRolls {
    slots: HashMap<u32, Vec<(u32, f64)>>,
}

impl WheelRolls {
    /// The rolls of `timeline`, `shape` giving the model of a shape id.
    ///
    /// Only the movement between two neighbouring slices holding a slot in one shape counts.
    pub(super) fn new<'a>(
        timeline: &FilmTimeline,
        shape: impl Fn(u16) -> Option<&'a SodModelIr>,
    ) -> Self {
        let mut rollers: HashMap<u16, Option<Roller>> = HashMap::new();
        let mut slots: HashMap<u32, Vec<(u32, f64)>> = HashMap::new();
        let mut before: Option<&SliceKeyframe> = None;
        for slice in timeline.slices() {
            for actor in &slice.record.actors {
                let roller = *rollers
                    .entry(actor.shape_id)
                    .or_insert_with(|| shape(actor.shape_id).and_then(Roller::new));
                let Some(roller) = roller else {
                    continue;
                };
                let entries = slots.entry(actor.actor_id).or_default();
                let mut turns = entries.last().map_or(0.0, |&(_, turns)| turns);
                if let Some(before) = before
                    && let Some(was) = before
                        .record
                        .actors
                        .iter()
                        .find(|a| a.actor_id == actor.actor_id && a.shape_id == actor.shape_id)
                {
                    turns += roller.turns(was, actor, slice.tick.saturating_sub(before.tick));
                }
                entries.push((slice.tick, turns));
            }
            before = Some(slice);
        }
        Self { slots }
    }

    /// The turns `slot` has rolled at `tick`, between its entries by the tick's share.
    fn turns(&self, slot: u32, tick: f32) -> f64 {
        let Some(entries) = self.slots.get(&slot) else {
            return 0.0;
        };
        let tick = f64::from(tick);
        let next = entries.partition_point(|&(at, _)| f64::from(at) <= tick);
        let Some(&(from, turns)) = next.checked_sub(1).and_then(|i| entries.get(i)) else {
            return 0.0;
        };
        let Some(&(to, later)) = entries.get(next) else {
            return turns;
        };
        // `from <= tick < to`, so the two differ.
        let share = (tick - f64::from(from)) / f64::from(to.saturating_sub(from));
        turns + (later - turns) * share
    }

    /// The [`ROLL_OPERAND`] word of `slot` at `tick`, in 256 steps a turn, so that a wheel
    /// standing still keeps one pose.
    pub(super) fn word(&self, slot: u32, tick: f32) -> u16 {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a share of a turn times 256, rounded, is 0 to 256"
        )]
        let step = (self.turns(slot, tick).rem_euclid(1.0) * 256.0).round() as u16;
        step.wrapping_shl(8)
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::{FRAC_1_SQRT_2, TAU};

    use super::*;
    use crate::contracts::{
        BankVariables, CameraTransform, JointTurn, NodeKind, PaletteControls, SodVertex,
        TrajectoryRecord, VisibilityCondition,
    };
    use crate::sod::{AngleBank, pose_joints};

    /// The radius of the made-up wheel: its pivot's height over the model's lowest point.
    const RADIUS: f32 = 0.5;
    const AROUND: f32 = TAU * RADIUS;
    const UPRIGHT: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

    /// A model resting on `y = 0` with one wheel turning about `axle`.
    fn vehicle(axle: [f32; 3]) -> SodModelIr {
        let mut ir = SodModelIr::new("CAR");
        let vertex = |position| SodVertex {
            position,
            normal: [0.0, 1.0, 0.0],
            palette_index: 1,
            flags: 0,
            scenery_class: 0,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        };
        ir.vertices = vec![vertex([0.0, 0.0, 0.0]), vertex([0.0, 2.0 * RADIUS, 0.0])];
        ir.allocate_node(
            "WHEEL",
            None,
            [0.0; 16],
            VisibilityCondition::Always,
            NodeKind::ArticulatedJoint {
                joint_tag: String::new(),
                rest_matrix: [0.0; 16],
                turn: Some(JointTurn {
                    operand: ROLL_OPERAND,
                    pivot: [0.0, RADIUS, 0.0],
                    axis: axle,
                    vertex_offset: 0,
                    vertex_count: 2,
                }),
            },
        );
        ir
    }

    fn actor(position_meters: [f32; 3], rotation_quat: [f32; 4], shape_id: u16) -> ActorTransform {
        ActorTransform {
            actor_id: 3,
            model_name: String::new(),
            shape_id,
            rotation_quat,
            position_meters,
            state_mask: 0,
            casts_shadow: false,
            view: false,
            joint_angles_bam: Vec::new(),
        }
    }

    fn slice(tick: u32, actors: Vec<ActorTransform>) -> SliceKeyframe {
        SliceKeyframe {
            record: TrajectoryRecord {
                tick,
                camera: CameraTransform::default(),
                actors,
                audio_cues: Vec::new(),
                palette: PaletteControls::default(),
                bank: BankVariables::default(),
            },
            tick,
            tick_duration: 1,
        }
    }

    /// The rolls of one upright vehicle on `axle` at each `(tick, position)`.
    fn rolls(axle: [f32; 3], path: &[(u32, [f32; 3])]) -> WheelRolls {
        let slices = path
            .iter()
            .map(|&(tick, p)| slice(tick, vec![actor(p, UPRIGHT, 1)]))
            .collect();
        let shape = vehicle(axle);
        WheelRolls::new(&FilmTimeline::new(slices, Vec::new()), |id| {
            (id == 1).then_some(&shape)
        })
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-4
    }

    const X: [f32; 3] = [1.0, 0.0, 0.0];

    #[test]
    fn one_circumference_forward_is_one_turn() {
        // 50 ticks are a second, so one turn is below the cap of 1.5.
        let r = rolls(X, &[(0, [0.0; 3]), (50, [0.0, 0.0, AROUND])]);
        assert!(close(r.turns(3, 0.0), 0.0));
        assert!(close(r.turns(3, 25.0), 0.5));
        assert!(close(r.turns(3, 50.0), 1.0));
        assert!(close(r.turns(3, 900.0), 1.0));
        assert_eq!(r.word(3, 12.5), 0x4000);
        assert_eq!(r.word(3, 50.0), 0);
    }

    /// A tick read directly is the tick read after every tick before it.
    #[test]
    fn sampling_a_tick_directly_equals_sampling_up_to_it() {
        let path = [(0, [0.0; 3]), (50, [0.0, 0.0, 1.0]), (90, [0.0, 0.0, -2.0])];
        let played = rolls(X, &path);
        let words: Vec<u16> = (0..=70u8).map(|t| played.word(3, f32::from(t))).collect();
        assert_eq!(words.last(), Some(&rolls(X, &path).word(3, 70.0)));
    }

    /// Posed by the word, the point of the wheel on the ground stays where it was.
    #[test]
    fn the_contact_point_stands_still() {
        let step = AROUND / 256.0;
        let r = rolls(X, &[(0, [0.0; 3]), (1, [0.0, 0.0, step])]);
        let posed = pose_joints(
            &vehicle(X),
            AngleBank::REST.with(ROLL_OPERAND, r.word(3, 1.0)),
        )
        .expect("posable");
        let contact = posed.vertices.first().map_or([9.0; 3], |v| v.position);
        assert!((contact[2] + step).abs() < 1e-4, "{contact:?}");
    }

    #[test]
    fn backwards_turns_back_and_sideways_adds_nothing() {
        let back = rolls(X, &[(0, [0.0; 3]), (50, [0.0, 0.0, -AROUND / 4.0])]);
        assert!(close(back.turns(3, 50.0), -0.25));
        assert_eq!(back.word(3, 50.0), 0xC000);
        let side = rolls(X, &[(0, [0.0; 3]), (50, [AROUND, 1.0, 0.0])]);
        assert!(close(side.turns(3, 50.0), 0.0));
    }

    #[test]
    fn a_fast_actor_or_a_jump_turns_at_the_cap() {
        let r = rolls(
            X,
            &[
                (0, [0.0; 3]),
                (50, [0.0, 0.0, 100.0]),
                (51, [0.0, 0.0, -9000.0]),
            ],
        );
        assert!(close(r.turns(3, 50.0), 1.5));
        assert!(close(r.turns(3, 51.0), 1.5 - 1.5 / 50.0));
    }

    /// A model built longer in `x` turns about `-z`, and its nose is `+x`.
    #[test]
    fn a_model_longer_in_x_rolls_the_right_way() {
        let r = rolls([0.0, 0.0, -1.0], &[(0, [0.0; 3]), (50, [AROUND, 0.0, 0.0])]);
        assert!(close(r.turns(3, 50.0), 1.0));
    }

    /// The nose turns with the actor: a half turn about `+y` drives forward toward `-z`.
    #[test]
    fn forward_follows_the_actor_rotation() {
        let h = FRAC_1_SQRT_2;
        let shape = vehicle(X);
        for (quat, to) in [
            ([0.0, 1.0, 0.0, 0.0], [0.0, 0.0, -AROUND]),
            ([0.0, h, 0.0, h], [AROUND, 0.0, 0.0]),
        ] {
            let timeline = FilmTimeline::new(
                vec![
                    slice(0, vec![actor([0.0; 3], quat, 1)]),
                    slice(50, vec![actor(to, quat, 1)]),
                ],
                Vec::new(),
            );
            let r = WheelRolls::new(&timeline, |_| Some(&shape));
            assert!(
                close(r.turns(3, 50.0), 1.0),
                "{quat:?}: {}",
                r.turns(3, 50.0)
            );
        }
    }

    /// A change of shape, or a slot gone for a slice, adds nothing and keeps the turns so far;
    /// a slot whose shape has no wheel has none.
    #[test]
    fn a_new_shape_or_a_returning_slot_adds_nothing() {
        let quarter = AROUND / 4.0;
        let at = |z: f32, shape| vec![actor([0.0, 0.0, z], UPRIGHT, shape)];
        let timeline = FilmTimeline::new(
            vec![
                slice(0, at(0.0, 1)),
                slice(50, at(quarter, 1)),
                slice(100, at(2.0 * quarter, 2)),
                slice(150, at(3.0 * quarter, 2)),
                slice(200, Vec::new()),
                slice(250, at(4.0 * quarter, 2)),
            ],
            Vec::new(),
        );
        let shape = vehicle(X);
        let r = WheelRolls::new(&timeline, |_| Some(&shape));
        assert!(close(r.turns(3, 100.0), 0.25));
        assert!(close(r.turns(3, 150.0), 0.5));
        assert!(close(r.turns(3, 250.0), 0.5));
        let plain = SodModelIr::new("PLAIN");
        let none = WheelRolls::new(&timeline, |_| Some(&plain));
        assert_eq!(none, WheelRolls::default());
    }
}
