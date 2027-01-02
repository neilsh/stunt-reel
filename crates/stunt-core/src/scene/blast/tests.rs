use std::collections::HashMap;

use super::*;
use crate::contracts::{
    ActorTransform, BankVariables, BoxCode, CameraTransform, CollisionBox, CollisionCube,
    CollisionList, CollisionPlane, PaletteControls, SodModelIr, TrajectoryRecord,
    VisibilityCondition,
};
use crate::flm::SliceKeyframe;
use crate::scene::FilmScene;
use crate::scene::projection::IDENTITY_MATRIX;
use crate::sod::{AngleBank, ShadeLight};

/// CTRY's slot 11 from 851 to 884, as traced (`work/2026-12/1719_modern-particle-explosions/
/// ctry-words.txt`): rising to 47104 at 874, then falling, gone after.
const CTRY: [u16; 34] = [
    0, 2047, 4095, 6144, 8191, 10239, 12288, 14335, 16383, 18432, 20479, 22527, 24576, 26623,
    28671, 30719, 32767, 34815, 36863, 38911, 40959, 43007, 45055, 47104, 43194, 39284, 35374,
    31464, 27554, 23645, 19735, 15825, 11915, 8005,
];

/// CTRY's word `k` ticks from 868.
fn ctry(k: i32) -> Option<u16> {
    let index = usize::try_from(k.checked_add(868 - 851)?).ok()?;
    CTRY.get(index).copied()
}

/// The explosion shape's id in the synthetic films.
const BLAST: u16 = 0x0107;

fn actor(actor_id: u32, shape_id: u16, position_meters: [f32; 3], word: u16) -> ActorTransform {
    ActorTransform {
        actor_id,
        model_name: String::new(),
        shape_id,
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        position_meters,
        state_mask: 0,
        casts_shadow: false,
        view: false,
        joint_angles_bam: vec![(0, word)],
    }
}

/// A film one slice a tick from 840 to 900, slot 11 drawing [`BLAST`] with CTRY's words from
/// 851 to 884, and slot 3 drawing `other` until 850.
fn ctry_film(other: u16) -> FilmTimeline {
    let slices = (840..=900)
        .map(|tick: u32| {
            let mut actors = Vec::new();
            if tick <= 850 {
                actors.push(actor(3, other, [0.0; 3], 0));
            }
            if let Some(word) = tick
                .checked_sub(851)
                .and_then(|i| CTRY.get(usize::try_from(i).ok()?))
            {
                actors.push(actor(11, BLAST, [0.0; 3], *word));
            }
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
        })
        .collect();
    FilmTimeline::new(slices, Vec::new())
}

/// The age the #1719 spike read at `tick`: [`blast_age`] over the timeline sampled each call.
fn sampled_age(timeline: &FilmTimeline, slot: BlastSlot, tick: i32) -> f32 {
    blast_age(|k| {
        let at = tick.checked_add(k)?;
        if at < 0 {
            return None;
        }
        #[expect(clippy::cast_precision_loss, reason = "a small film tick")]
        let record = timeline.sample(at as f32)?;
        record
            .actors
            .iter()
            .find(|a| (a.actor_id, a.shape_id) == slot)
            .map(ActorTransform::animate)
    })
}

#[test]
fn the_age_is_the_word_while_it_rises() {
    let age = blast_age(ctry);
    assert!((age - 34815.0 / 65536.0).abs() < 1e-6, "{age}");
}

#[test]
fn the_age_rises_on_after_the_word_falls_and_ends_a_tick_after_the_last() {
    let at = |offset: i32| blast_age(|k| ctry(offset.checked_add(k)?));
    let mut previous = at(874 - 868);
    for tick in 875..=884 {
        let age = at(tick - 868);
        assert!(
            age > previous || age >= 1.0,
            "{tick}: {age} after {previous}"
        );
        previous = age;
    }
    // 47104 at the peak, ten of the eleven ticks to 1.
    let last = (47104.0 + (65536.0 - 47104.0) * 10.0 / 11.0) / 65536.0;
    assert!((previous - last).abs() < 1e-6, "{previous}");
}

#[test]
fn the_cached_age_is_the_sampled_age_at_every_whole_tick() {
    let timeline = ctry_film(0x7F37);
    let words = BlastWords::new(&timeline, |id| id == BLAST);
    for tick in 851i16..=884 {
        let cached = words.age((11, BLAST), f32::from(tick));
        let sampled = sampled_age(&timeline, (11, BLAST), i32::from(tick));
        assert_eq!(cached, Some(sampled), "{tick}");
    }
    assert_eq!(words.age((11, BLAST), 850.0), None);
    assert_eq!(words.age((3, 0x7F37), 845.0), None);
}

#[test]
fn the_cached_age_never_falls_between_whole_ticks() {
    let words = BlastWords::new(&ctry_film(0x7F37), |id| id == BLAST);
    let mut previous = 0.0;
    for step in 0i16..=(34 * 8) {
        let tick = 851.0 + f32::from(step) / 8.0;
        let Some(age) = words.age((11, BLAST), tick) else {
            continue;
        };
        assert!(age >= previous, "{tick}: {age} after {previous}");
        previous = age;
    }
    assert!(previous > 0.97, "{previous}");
}

#[test]
fn a_slot_whose_shape_changes_to_an_explosion_starts_new() {
    // Slot 11 draws another shape until 850, then the explosion with a word already high.
    let mut timeline = ctry_film(0x7F04);
    let slices: Vec<SliceKeyframe> = timeline
        .slices()
        .iter()
        .cloned()
        .map(|mut slice| {
            for a in &mut slice.record.actors {
                if a.actor_id == 3 {
                    a.actor_id = 11;
                    a.joint_angles_bam = vec![(0, 60000)];
                }
            }
            slice
        })
        .collect();
    timeline = FilmTimeline::new(slices, Vec::new());
    let words = BlastWords::new(&timeline, |id| id == BLAST);
    // The explosion's track starts at 851 with no word before it, so it is rising there.
    assert_eq!(words.age((11, BLAST), 851.0), Some(0.0));
    assert_eq!(
        words.age((11, BLAST), 860.0),
        Some(f32::from(CTRY[9]) / 65536.0)
    );
}

fn draw(source: u32, shape_id: u16, position: [f32; 3]) -> ActorDraw {
    let [x, y, z] = position;
    let mut world_matrix = IDENTITY_MATRIX;
    world_matrix[12] = x;
    world_matrix[13] = y;
    world_matrix[14] = z;
    ActorDraw {
        source: DrawSource::Actor(source),
        shape_id,
        world_matrix,
        rotation: None,
        position,
        state_mask: 0,
        distance: 0.0,
        shadow_matrix: None,
        still_shadow_matrix: None,
        shadow_only: false,
        culled: false,
        light: ShadeLight::default(),
        bank: AngleBank::REST,
    }
}

/// A 2 m cube's extent for shape 1, a 4 by 2 by 2 m vehicle's for shape 2.
fn extents(id: u16) -> Option<ShapeExtent> {
    match id {
        1 => Some(ShapeExtent {
            min: [-1.0, 0.0, -1.0],
            max: [1.0, 2.0, 1.0],
            radius: 2.0,
        }),
        2 => Some(ShapeExtent {
            min: [-2.0, 0.0, -1.0],
            max: [2.0, 2.0, 1.0],
            radius: 3.0,
        }),
        // A 512 m flat ground tile, and a 4 m panel 2 cm thick.
        3 => Some(ShapeExtent {
            min: [-256.0, 0.0, -256.0],
            max: [256.0, 0.0, 256.0],
            radius: 362.0,
        }),
        4 => Some(ShapeExtent {
            min: [-2.0, 0.0, -2.0],
            max: [2.0, 0.02, 2.0],
            radius: 3.0,
        }),
        _ => None,
    }
}

fn solids_of(actors: &[ActorDraw], moving: &[bool]) -> Vec<BlastSolid> {
    let site = BlastSite {
        centre: [0.0, 0.0, 0.0],
        size: 8.0,
        own: Some(0),
        actors,
        moving,
        small_share: 0.0,
        toward: None,
    };
    blast_solids(&site, extents, None, &[])
}

#[test]
fn what_blows_up_is_left_out_and_what_drives_past_is_kept() {
    let actors = [
        // The slot's own draw, a cube on it.
        draw(10, 1, [0.0; 3]),
        // At rest, its box 1.4 m off: grown by 2 m it holds the anchor (INTRO's slot 19).
        draw(19, 1, [2.4, 0.0, 0.0]),
        // A vehicle 2.1 m off (INTRO's slot 12): kept when moving.
        draw(12, 2, [0.0, 0.0, 2.1]),
        // A shape with no extent 0.4 m off: what blows up.
        draw(7, 9, [0.4, 0.0, 0.0]),
        // A cube 3 m off, at rest: its box is 2 m away, outside the grown margin.
        draw(24, 1, [0.0, 0.0, -4.0]),
    ];
    let moving = [false, false, true, false, false];
    let solids = solids_of(&actors, &moving);
    let centres: Vec<[f32; 3]> = solids.iter().map(|s| s.centre).collect();
    assert_eq!(centres, vec![[0.0, 1.0, 2.1], [0.0, 1.0, -4.0]]);
    // The same vehicle at rest holds the anchor in its grown box, so it is left out.
    let solids = solids_of(&actors, &[false; 5]);
    assert_eq!(solids.len(), 1);
}

/// The centres of the solids an 8 m blast at `centre` meets among view-facing props `facing`
/// and the actors `actors`, all moving.
fn met(
    centre: [f32; 3],
    small_share: f32,
    facing: &[ActorDraw],
    actors: &[ActorDraw],
) -> Vec<[f32; 3]> {
    let moving = vec![true; actors.len()];
    let site = BlastSite {
        centre,
        size: 8.0,
        own: None,
        actors,
        moving: &moving,
        small_share,
        toward: None,
    };
    blast_solids(&site, extents, None, facing)
        .iter()
        .map(|s| s.centre)
        .collect()
}

#[test]
fn a_flat_box_no_higher_than_a_quarter_side_over_the_anchor_is_ground() {
    // A 512 m tile at the anchor's foot and a panel a metre over it, within the 2 m.
    let ground = [draw(1, 3, [0.0, -0.5, 0.0]), draw(2, 4, [0.0, 1.0, 0.0])];
    assert!(met([0.0; 3], 0.0, &ground, &[]).is_empty());
}

#[test]
fn a_thin_flat_panel_well_above_the_anchor_stays() {
    let awning = [draw(1, 4, [0.0, 3.0, 0.0])];
    assert_eq!(met([0.0; 3], 0.0, &awning, &[]).len(), 1);
}

#[test]
fn a_box_that_holds_the_anchor_is_left_out_even_when_moving() {
    // A vehicle flying through the anchor, its slot 1.2 m off.
    let actors = [draw(5, 2, [1.2, -1.0, 0.0])];
    assert!(met([0.0; 3], 0.0, &[], &actors).is_empty());
}

#[test]
fn a_listed_collision_box_that_holds_the_anchor_is_left_out() {
    let collision = ShapeCollision {
        lists: vec![CollisionList {
            offset: 0,
            records: vec![CollisionRecord::Cube(CollisionCube {
                centre: [0, 0, 0],
                half_size: 2,
                nested: None,
            })],
        }],
        stop: None,
    };
    let records = placements(collision, &[(1, [0.0; 3], true)]);
    let site = BlastSite {
        centre: [0.0; 3],
        size: 8.0,
        own: None,
        actors: &[],
        moving: &[],
        small_share: 0.0,
        toward: None,
    };
    let bounds = placement_bounds(&records, extents);
    assert!(blast_solids(&site, extents, Some((&records, &bounds)), &[]).is_empty());
}

#[test]
fn a_solid_under_the_small_share_of_the_side_stops_smoke_but_no_explosion() {
    // A 2 m cube beside a 16 m cel.
    let prop = [draw(1, 1, [3.0, 0.0, 0.0])];
    let site = |small_share| BlastSite {
        centre: [0.0; 3],
        size: 16.0,
        own: None,
        actors: &[],
        moving: &[],
        small_share,
        toward: None,
    };
    assert!(blast_solids(&site(BLAST_SMALL_SHARE), extents, None, &prop).is_empty());
    assert_eq!(blast_solids(&site(0.0), extents, None, &prop).len(), 1);
}

#[test]
fn a_wall_a_metre_off_and_a_truck_driving_past_stay() {
    let wall = [draw(1, 1, [2.0, 0.0, 0.0])];
    let truck = [draw(2, 2, [0.0, 0.0, 3.0])];
    assert_eq!(met([0.0; 3], BLAST_SMALL_SHARE, &wall, &truck).len(), 2);
}

#[test]
fn actors_split_into_those_painted_before_and_after_the_effect() {
    let mut shadow = draw(4, 1, [1.0, 0.0, 0.0]);
    shadow.shadow_only = true;
    let actors = [
        // 0: painted before the explosion's own actor.
        draw(1, 1, [3.0, 0.0, 0.0]),
        // 1: the explosion's.
        draw(2, 1, [0.0; 3]),
        // 2: painted after, near.
        draw(3, 1, [0.0, 0.0, 3.0]),
        // 3: a shadow only.
        shadow,
        // 4: farther than the cel's side.
        draw(5, 1, [20.0, 0.0, 0.0]),
        // 5: too big: the 512 m tile.
        draw(6, 3, [0.0; 3]),
    ];
    let (before, after) = painted_solids(&[0, 1, 2, 3, 4, 5], 1, &actors, extents);
    let centres = |solids: &[BlastSolid]| -> Vec<[f32; 3]> {
        (solids.iter())
            .filter(|s| beside(s, [0.0; 3], 8.0))
            .map(|s| s.centre)
            .collect()
    };
    assert_eq!(centres(&before), vec![[3.0, 1.0, 0.0]]);
    assert_eq!(centres(&after), vec![[0.0, 1.0, 3.0]]);
    assert_eq!((before.len(), after.len()), (1, 3));
    // An effect the walk paints no actor for has nothing on either side.
    assert_eq!(
        painted_solids(&[0, 2], 1, &actors, extents),
        (Vec::new(), Vec::new())
    );
}

#[test]
fn a_solid_beside_the_line_to_a_second_point_counts() {
    let mut site = BlastSite {
        centre: [0.0; 3],
        size: 4.0,
        own: None,
        actors: &[],
        moving: &[],
        small_share: 0.0,
        toward: None,
    };
    let prop = [draw(1, 1, [0.0, 0.0, 40.0])];
    assert!(blast_solids(&site, extents, None, &prop).is_empty());
    site.toward = Some([0.0, 0.0, 80.0]);
    assert_eq!(blast_solids(&site, extents, None, &prop).len(), 1);
    // The line ends at the second point.
    site.toward = Some([0.0, 0.0, 20.0]);
    assert!(blast_solids(&site, extents, None, &prop).is_empty());
}

#[test]
fn an_actor_within_half_a_metre_is_left_out_even_when_moving() {
    let actors = [draw(10, 1, [9.0, 0.0, 0.0]), draw(0, 2, [0.3, 0.0, 0.0])];
    assert!(solids_of(&actors, &[true, true]).is_empty());
}

fn placements(collision: ShapeCollision, shapes: &[(u16, [f32; 3], bool)]) -> PlacementRecords {
    use crate::world::{PlacementRecord, ScnNode};
    PlacementRecords {
        records: shapes
            .iter()
            .map(|&(shape, position, listed)| PlacementRecord {
                shape,
                position,
                raw: [0; 3],
                node: ScnNode(0),
                stand_in: false,
                path: None,
                collision: listed.then_some(0),
                drawn: true,
                mesh: None,
            })
            .collect(),
        collisions: vec![collision],
        collision_scales: vec![1.0],
        ..Default::default()
    }
}

#[test]
fn a_box_leading_to_a_plane_stands_for_it_and_one_leading_to_boxes_does_not() {
    let leaf =
        |min: [i16; 3], max: [i16; 3], code| CollisionRecord::Box(CollisionBox { min, max, code });
    let collision = ShapeCollision {
        lists: vec![
            CollisionList {
                offset: 0,
                records: vec![
                    // Leads to list 1, which holds only boxes: skipped, its leaves stand.
                    leaf([-4, -4, -4], [4, 0, 4], BoxCode::Nested(CollisionListId(1))),
                    // Leads to list 2, which leads to a plane: kept.
                    CollisionRecord::Cube(CollisionCube {
                        centre: [0, -1, 6],
                        half_size: 1,
                        nested: Some(CollisionListId(2)),
                    }),
                    // A plane at the top: skipped.
                    CollisionRecord::Plane(CollisionPlane {
                        normal: [0, -1, 0],
                        distance: 0,
                        nested: None,
                    }),
                ],
            },
            CollisionList {
                offset: 1,
                records: vec![leaf([-1, -1, -1], [1, 0, 1], BoxCode::Plain)],
            },
            CollisionList {
                offset: 2,
                records: vec![leaf(
                    [0, 0, 0],
                    [0, 0, 0],
                    BoxCode::Nested(CollisionListId(3)),
                )],
            },
            CollisionList {
                offset: 3,
                records: vec![CollisionRecord::Plane(CollisionPlane {
                    normal: [1, 0, 0],
                    distance: 0,
                    nested: Some(CollisionListId(2)),
                })],
            },
        ],
        stop: None,
    };
    assert_eq!(
        collision_solids(&collision, 1.0),
        vec![
            ([-1.0, 0.0, 5.0], [1.0, 2.0, 7.0]),
            ([-1.0, 0.0, -1.0], [1.0, 1.0, 1.0]),
            ([0.0; 3], [0.0; 3]),
        ]
    );
}

#[test]
fn a_placement_without_collision_lists_stands_as_its_extent_unless_it_holds_the_anchor() {
    let records = placements(
        ShapeCollision::default(),
        &[
            // A cube 3 m off: kept.
            (1, [3.0, 0.0, 0.0], false),
            // A vehicle whose box holds the anchor, ground the blast stands on: left out.
            (2, [0.5, -1.0, 0.0], false),
            // Far away: left out.
            (1, [40.0, 0.0, 0.0], false),
        ],
    );
    let site = BlastSite {
        centre: [0.0, 0.0, 0.0],
        size: 8.0,
        own: Some(0),
        actors: &[],
        moving: &[],
        small_share: 0.0,
        toward: None,
    };
    let bounds = placement_bounds(&records, extents);
    let solids = blast_solids(&site, extents, Some((&records, &bounds)), &[]);
    assert_eq!(
        solids,
        vec![BlastSolid::aligned([2.0, 0.0, -1.0], [4.0, 2.0, 1.0])]
    );
}

/// The placements' part of [`blast_solids`] as it was before the bounds: every record read.
fn every_record_solids(site: &BlastSite<'_>, records: &PlacementRecords) -> Vec<BlastSolid> {
    let reach = BLAST_SOLID_REACH * site.size;
    let mut solids = Vec::new();
    for record in records.records.iter().filter(|r| !r.stand_in) {
        let at = record.position;
        let bound = extents(record.shape).map(|e| 2.0f32.mul_add(e.radius, 1.0));
        if bound.is_some_and(|bound| length(sub(at, site.centre)) > reach + bound) {
            continue;
        }
        let listed = records.collision(record).zip(
            record
                .collision
                .and_then(|i| records.collision_scales.get(i as usize)),
        );
        let listed = listed.map_or_else(Vec::new, |(collision, &scale)| {
            collision_solids(collision, scale)
        });
        if !listed.is_empty() {
            solids.extend(
                (listed.into_iter())
                    .map(|(min, max)| BlastSolid::aligned(add(min, at), add(max, at)))
                    .filter(|solid| site.stops(solid)),
            );
            continue;
        }
        let Some(box_) =
            extents(record.shape).map(|e| BlastSolid::aligned(add(e.min, at), add(e.max, at)))
        else {
            continue;
        };
        if site.stops(&box_) {
            solids.push(box_);
        }
    }
    solids
}

#[test]
fn the_bounds_leave_out_no_placement_that_gives_a_solid() {
    let collision = ShapeCollision {
        lists: vec![CollisionList {
            offset: 0,
            records: vec![CollisionRecord::Cube(CollisionCube {
                centre: [2, 0, 0],
                half_size: 1,
                nested: None,
            })],
        }],
        stop: None,
    };
    // Shapes 1 and 2 have an extent, 9 none; 40 m is past every bound but 9's.
    let mut shapes = Vec::new();
    for x in [0.5, 3.0, 9.0, 13.0, 15.0, 17.0, 19.0, 40.0, f32::NAN] {
        for shape in [1, 2, 9] {
            for listed in [false, true] {
                shapes.push((shape, [x, 0.0, 0.0], listed));
            }
        }
    }
    let mut records = placements(collision, &shapes);
    for record in records.records.iter_mut().step_by(5) {
        record.stand_in = true;
    }
    let bounds = placement_bounds(&records, extents);
    for centre in [[0.0; 3], [20.0, 0.0, 0.0], [52.0, 0.0, 3.0]] {
        for size in [1.0, 8.0] {
            let site = BlastSite {
                centre,
                size,
                own: None,
                actors: &[],
                moving: &[],
                small_share: 0.0,
                toward: None,
            };
            // By their text, so that a solid at a position that is not a number equals itself.
            assert_eq!(
                format!(
                    "{:?}",
                    blast_solids(&site, extents, Some((&records, &bounds)), &[])
                ),
                format!("{:?}", every_record_solids(&site, &records)),
                "{centre:?} {size}"
            );
        }
    }
}

#[test]
fn a_segment_enters_a_box_where_its_grown_face_is() {
    let solid = BlastSolid::aligned([2.0, -1.0, -1.0], [3.0, 1.0, 1.0]);
    let t = solid.entry([0.0; 3], [4.0, 0.0, 0.0], 0.5).expect("a hit");
    assert!((t - 1.5 / 4.0).abs() < 1e-6, "{t}");
    assert_eq!(solid.entry([0.0; 3], [1.0, 0.0, 0.0], 0.5), None);
    assert_eq!(solid.entry([0.0, 3.0, 0.0], [4.0, 3.0, 0.0], 0.5), None);
    assert_eq!(
        solid.entry([2.5, 0.0, 0.0], [4.0, 0.0, 0.0], 0.0),
        Some(0.0)
    );
}

#[test]
fn the_ground_grid_gives_each_cell_its_own_plane() {
    // Rising 0.5 m a metre along x.
    let slope = |x: f32, _z: f32| {
        let normal = [-0.5f32, 1.0, 0.0];
        let len = (normal[0] * normal[0] + 1.0f32).sqrt();
        let normal = normal.map(|n| n / len);
        GroundPlane {
            normal,
            offset: normal[0] * x + normal[1] * (0.5 * x),
        }
    };
    let ground = BlastGround::sampled([0.0; 3], 8.0, slope);
    // 4 m up the slope the ground stands 2 m up: a point 1 m up is under it.
    assert!(ground.height([4.0, 1.0, 0.0], 0.0) < 0.0);
    assert!(ground.height([-4.0, -1.0, 0.0], 0.0) > 0.0);
    let lifted = ground.above([4.0, 1.0, 0.0], 0.5);
    assert!(ground.height(lifted, 0.5) >= 0.5 - 1e-4, "{lifted:?}");
    // Without a grid every point stands on the anchor's plane.
    let level = BlastGround::level(GroundPlane::LEVEL_ZERO);
    assert_eq!(level.height([40.0, 3.0, -9.0], 1.0), 3.0);
}

#[test]
fn a_scene_finds_its_explosions_only_when_asked() {
    let mut shape = SodModelIr::new("BLAST");
    shape.sprites.push(ShapeSprite {
        anchor: [0.0; 3],
        size: 8.0,
        selector: BLAST_SELECTOR,
        frames: vec![1, 2, 3],
        visibility: VisibilityCondition::Always,
    });
    let shapes = HashMap::from([(BLAST, shape)]);
    let scene = FilmScene::new(ctry_film(0x7F37), shapes, None);
    assert!(scene.frame(868.0).blasts.is_empty());
    let scene = scene.with_blasts();
    let frame = scene.frame(868.0);
    let [blast] = frame.blasts.as_slice() else {
        panic!("one explosion: {:?}", frame.blasts);
    };
    assert_eq!(blast.source, DrawSource::Actor(11));
    assert_eq!(blast.age, blast_age(ctry));
    assert_eq!(blast.image_id, None);
    assert!(scene.frame(845.0).blasts.is_empty());
    // At 851 the word is 0: the explosion still starts, as its first cel does.
    let first = scene.frame(851.0);
    let [blast] = first.blasts.as_slice() else {
        panic!("one explosion: {:?}", first.blasts);
    };
    assert!((blast.age - BLAST_FIRST_AGE).abs() < 1e-6, "{}", blast.age);
}

#[test]
fn a_scene_finds_its_smoke_columns_only_when_asked() {
    const SMOKE: u16 = 0x3A80;
    let puff = |y: f32, frames: Vec<u16>| ShapeSprite {
        anchor: [0.0, y, 0.0],
        size: 2.0,
        selector: crate::scene::SMOKE_SELECTOR,
        frames,
        visibility: VisibilityCondition::Always,
    };
    let mut smoke = SodModelIr::new("SMOKE");
    // Out of height order, and a clock-swept table that is not SMOKE.BIN's.
    smoke
        .sprites
        .push(puff(4.0, vec![0x1F13, 0x1F14, 0x1F11, 0x1F12]));
    smoke
        .sprites
        .push(puff(1.0, crate::scene::SMOKE_CELS.to_vec()));
    smoke.sprites.push(puff(2.0, (0x1F11..0x1F19).collect()));
    let shapes = HashMap::from([(SMOKE, smoke)]);
    let scene = FilmScene::new(ctry_film(SMOKE), shapes, None);
    assert!(scene.frame(845.0).smoke.is_empty());
    let scene = scene.with_smoke();
    let frame = scene.frame(845.0);
    assert!(frame.blasts.is_empty());
    let [column] = frame.smoke.as_slice() else {
        panic!("one column: {:?}", frame.smoke);
    };
    assert_eq!(column.source, DrawSource::Actor(3));
    assert_eq!(
        column.puffs.iter().map(|p| p.ordinal).collect::<Vec<_>>(),
        [1, 0]
    );
    assert_eq!(column.foot, column.puffs[0].centre);
    assert!((column.size - 3.0).abs() < 1e-5, "{}", column.size);
    // Slot 3 is gone by 868, and the explosion there is not smoke.
    assert!(scene.frame(868.0).smoke.is_empty());
}
