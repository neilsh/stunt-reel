//! The modern look's opt-in lamp lights (`--lamp-lights`, #2489): up to [`LAMP_LIGHTS_MAX`]
//! lamps of the world's open models a frame, each a point light a little above its dot, lighting
//! the geometry round it (`lamp_light` in `mode13h.wgsl`).
//!
//! The shortlist is a function of the frame alone (`[I4]`). Nothing is shadowed, so a light
//! passes through walls. Viewer-only, like the rest of the modern look: never scored or stored
//! (`docs/SPEC.md` `[I3]`).

use glam::Vec3;
use stunt_core::scene::GateView;
use stunt_core::world::{WorldLamp, WorldLamps};

/// The most lamp lights a frame keeps (`LAMP_LIGHTS` in `mode13h.wgsl`).
pub(crate) const LAMP_LIGHTS_MAX: usize = 16;

/// The farthest lamp from the eye, in metres, that lights anything.
const LAMP_LIGHT_FAR: f32 = 1500.0;

/// A lamp light's reach in metres: past it the light adds nothing.
const LAMP_LIGHT_REACH: f32 = 12.0;

/// How far above its lamp a light stands, in metres, so a lamp just off the ground (a runway's)
/// still lights the ground round it at a slant steep enough to show.
const LAMP_LIGHT_LIFT: f32 = 1.5;

/// What a light adds, times the facet's unlit colour and its own colour, to a facet facing it
/// from close by, before the night share and the lamps' boost.
const LAMP_LIGHT_GAIN: f32 = 1.0;

/// The warm white half of a light's colour (`POOL_WARM` in `mode13h.wgsl`); the lamp's own
/// colour, at full brightness, is the rest, as a night pool's is.
const POOL_WARM: [f32; 3] = [1.0, 0.82, 0.55];

/// The frame's lamp lights as the shader's `LampLights` holds them: light `i` at `2 * i` (its
/// eye-relative position, then its reach in metres) and `2 * i + 1` (its colour times its gain,
/// then padding), the kept lights first and a reach of 0 after them.
pub(crate) type LampLights = [[f32; 4]; 2 * LAMP_LIGHTS_MAX];

/// The colour of a light from a lamp glowing in the `(r, g, b)` palette entry, times its gain.
fn light_colour((r, g, b): (u8, u8, u8)) -> [f32; 3] {
    let own = [r, g, b].map(|c| f32::from(c) / 255.0);
    let peak = own.iter().copied().fold(1e-4, f32::max);
    let mut tint = POOL_WARM;
    for (tint, own) in tint.iter_mut().zip(own) {
        *tint = (0.5 * own / peak + 0.5 * *tint) * LAMP_LIGHT_GAIN;
    }
    tint
}

/// The lights of `lamps` for a frame seen from `eye` (world `[I1]` metres) through `view`'s
/// gates, coloured by `palette`: all zero when `night_share` is not above 0, else at most `cap`
/// (and [`LAMP_LIGHTS_MAX`]) of the standing lamps within [`LAMP_LIGHT_FAR`], the strongest for
/// their distance from the eye, a tie to the earlier lamp; lamps of one place and colour take
/// one light. Positions are relative to `eye`.
#[must_use]
pub(crate) fn lamp_lights(
    lamps: &WorldLamps,
    view: &GateView,
    palette: &[(u8, u8, u8); 256],
    eye: Vec3,
    night_share: f32,
    cap: usize,
) -> LampLights {
    let mut lights = LampLights::default();
    if night_share <= 0.0 {
        return lights;
    }
    let mut near: Vec<(f32, Vec3, &WorldLamp)> = lamps
        .open(view)
        .filter_map(|lamp| {
            let at = Vec3::from_array(lamp.position) - eye;
            let d2 = at.length_squared();
            (d2 < LAMP_LIGHT_FAR * LAMP_LIGHT_FAR).then(|| {
                let rank = LAMP_LIGHT_REACH * LAMP_LIGHT_REACH / d2.max(1.0);
                (rank, at, lamp)
            })
        })
        .collect();
    // A stable sort: equal ranks keep their walk order.
    near.sort_by(|a, b| b.0.total_cmp(&a.0));
    let cap = cap.min(LAMP_LIGHTS_MAX);
    let mut kept: Vec<(Vec3, &WorldLamp)> = Vec::with_capacity(cap);
    for (_, at, lamp) in near {
        if kept.len() >= cap {
            break;
        }
        // Copies of a lamp stand at bit-identical places.
        let place = |l: &WorldLamp| (l.position.map(f32::to_bits), l.index);
        let repeat = kept.iter().any(|(_, k)| place(k) == place(lamp));
        if !repeat {
            kept.push((at, lamp));
        }
    }
    for ([place, colour], (at, lamp)) in lights.as_chunks_mut::<2>().0.iter_mut().zip(kept) {
        let [r, g, b] = light_colour(
            palette
                .get(usize::from(lamp.index))
                .copied()
                .unwrap_or_default(),
        );
        *place = [at.x, at.y + LAMP_LIGHT_LIFT, at.z, LAMP_LIGHT_REACH];
        *colour = [r, g, b, 0.0];
    }
    lights
}

#[cfg(test)]
mod tests {
    use super::*;
    use stunt_core::contracts::{CameraTransform, VisibilityCondition};
    use stunt_core::world::GateNode;

    const EYE: [f32; 3] = [0.0, 2.0, 10.0];

    fn lamp(position: [f32; 3], index: u8) -> WorldLamp {
        WorldLamp {
            position,
            index,
            node: GateNode::ROOT,
            reach: None,
        }
    }

    fn world(lamps: Vec<WorldLamp>) -> WorldLamps {
        WorldLamps {
            lamps,
            gates: Vec::new(),
        }
    }

    /// A palette whose entry `i` is `(200, i, 0)`, so a light's colour tells its lamp.
    fn palette() -> [(u8, u8, u8); 256] {
        std::array::from_fn(|i| (200, u8::try_from(i).unwrap_or(0), 0))
    }

    fn shoot(lamps: &WorldLamps, night_share: f32, cap: usize) -> LampLights {
        let view = GateView::new(&CameraTransform {
            eye: EYE,
            target: [0.0; 3],
            ..CameraTransform::default()
        });
        lamp_lights(
            lamps,
            &view,
            &palette(),
            Vec3::from_array(EYE),
            night_share,
            cap,
        )
    }

    /// The kept lights' positions in world metres, undoing the eye and the lift.
    fn kept(lights: &LampLights) -> Vec<[f32; 3]> {
        lights
            .as_chunks::<2>()
            .0
            .iter()
            .take_while(|[place, _]| place[3] > 0.0)
            .map(|[place, _]| {
                [
                    place[0] + EYE[0],
                    place[1] + EYE[1] - LAMP_LIGHT_LIFT,
                    place[2] + EYE[2],
                ]
            })
            .collect()
    }

    /// `n` lamps in a row along `-z`, the `i`th `i` metres past the origin, listed far first.
    fn row(n: u8) -> WorldLamps {
        world(
            (0..n)
                .rev()
                .map(|i| lamp([0.0, 0.0, -f32::from(i)], i))
                .collect(),
        )
    }

    #[test]
    fn the_nearest_lamps_take_the_cap() {
        let zs = |cap| -> Vec<f32> {
            kept(&shoot(&row(30), 1.0, cap))
                .iter()
                .map(|p| p[2])
                .collect()
        };
        let want = |n: u8| (0..n).map(|i| -f32::from(i)).collect::<Vec<_>>();
        assert_eq!(zs(8), want(8));
        assert_eq!(zs(16), want(16));
        assert_eq!(zs(40), want(16), "never past the buffer");
    }

    #[test]
    fn a_tie_keeps_the_earlier_lamp() {
        let lamps = world(vec![lamp([3.0, 0.0, 0.0], 1), lamp([-3.0, 0.0, 0.0], 2)]);
        assert_eq!(kept(&shoot(&lamps, 1.0, 1)), [[3.0, 0.0, 0.0]]);
    }

    #[test]
    fn day_lights_nothing() {
        assert_eq!(shoot(&row(4), 0.0, 8), LampLights::default());
        assert_ne!(shoot(&row(4), 0.1, 8), LampLights::default());
    }

    #[test]
    fn a_lamp_past_the_far_limit_is_dropped_and_one_behind_the_eye_kept() {
        let behind = [0.0, 0.0, 40.0];
        let lamps = world(vec![
            lamp([0.0, 0.0, EYE[2] - LAMP_LIGHT_FAR - 1.0], 1),
            lamp(behind, 2),
        ]);
        assert_eq!(kept(&shoot(&lamps, 1.0, 8)), [behind]);
    }

    #[test]
    fn a_closed_gate_darkens_its_lamps() {
        // A stand-in's gate, closed to an eye 10 m off.
        let lamps = WorldLamps {
            lamps: vec![
                WorldLamp {
                    node: 0,
                    ..lamp([0.0, 1.0, 0.0], 1)
                },
                lamp([0.0, 0.0, 0.0], 2),
            ],
            gates: vec![GateNode {
                gate: VisibilityCondition::LodBranch {
                    point: [0.0; 3],
                    ext: 10,
                    splitdist: 105,
                    near: false,
                },
                parent: GateNode::ROOT,
            }],
        };
        assert_eq!(kept(&shoot(&lamps, 1.0, 8)), [[0.0; 3]]);
    }

    #[test]
    fn copies_of_one_lamp_take_one_light() {
        let at = [1.0, 0.0, 0.0];
        let lamps = world(vec![
            lamp(at, 1),
            lamp(at, 1),
            lamp(at, 2),
            lamp([0.0; 3], 1),
        ]);
        assert_eq!(kept(&shoot(&lamps, 1.0, 8)), [[0.0; 3], at, at]);
    }

    #[test]
    fn a_light_takes_half_the_lamp_s_colour_and_half_warm_white_and_is_stable() {
        let lamps = world(vec![lamp([0.0; 3], 100)]);
        let lights = shoot(&lamps, 1.0, 8);
        let want = [1.0, 0.25 + 0.41, 0.275, 0.0];
        for (got, want) in lights[1].iter().zip(want) {
            assert!((got - want).abs() < 1e-6, "{:?}", lights[1]);
        }
        assert_eq!(lights[0][3].to_bits(), LAMP_LIGHT_REACH.to_bits());
        assert_eq!(lights, shoot(&lamps, 1.0, 8));
    }

    #[test]
    fn the_shader_holds_the_same_count_and_warm_white() {
        let shader = include_str!("shaders/mode13h.wgsl");
        let [r, g, b] = POOL_WARM;
        for line in [
            format!("const LAMP_LIGHTS: u32 = {LAMP_LIGHTS_MAX}u;"),
            format!("const POOL_WARM: vec3<f32> = vec3<f32>({r:.1}, {g:.2}, {b:.2});"),
            format!("lights: array<vec4<f32>, {}>,", 2 * LAMP_LIGHTS_MAX),
        ] {
            assert!(shader.contains(&line), "mode13h.wgsl lacks `{line}`");
        }
    }
}
