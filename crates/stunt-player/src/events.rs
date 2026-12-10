//! The film's events for the seek bar: camera cuts, explosions and titles (#2245), and the
//! tick arithmetic of the step and cut keys.
//!
//! Films record no crash: a crash shows on screen as an explosion, so it is marked as one.

use std::collections::HashSet;

use stunt_core::flm::FilmTimeline;
use stunt_core::scene::{BlastSlot, FilmScene, is_blast};

/// What happens at an event's tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EventKind {
    /// The film's camera cuts to another view.
    Cut,
    /// An explosion slot appears.
    Explosion,
    /// The film's on-screen text (`0x99`) changes to new lines.
    Title,
}

impl EventKind {
    /// The code the page reads: 0 cut, 1 explosion, 2 title.
    #[must_use]
    pub fn code(self) -> u8 {
        self as u8
    }
}

/// One event on the film's 50 Hz clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FilmEvent {
    /// Cumulative tick of the slice that carries it.
    pub tick: u32,
    /// What happens.
    pub kind: EventKind,
}

/// The events of `timeline`, sorted by tick then kind, at most one per tick and kind.
///
/// `is_explosion` says whether a shape id draws an explosion; an explosion is marked at each
/// slice where a slot drawing one appears that the slice before lacked.
#[must_use]
pub fn film_events(timeline: &FilmTimeline, is_explosion: impl Fn(u16) -> bool) -> Vec<FilmEvent> {
    let mut events = Vec::new();
    let mut live: HashSet<BlastSlot> = HashSet::new();
    for slice in timeline.slices() {
        if slice.record.camera.cut_from_previous {
            events.push(FilmEvent {
                tick: slice.tick,
                kind: EventKind::Cut,
            });
        }
        let now: HashSet<BlastSlot> = (slice.record.actors.iter())
            .map(|actor| (actor.actor_id, actor.shape_id))
            .filter(|&(_, shape)| is_explosion(shape))
            .collect();
        if now.iter().any(|slot| !live.contains(slot)) {
            events.push(FilmEvent {
                tick: slice.tick,
                kind: EventKind::Explosion,
            });
        }
        live = now;
    }
    events.extend(
        (timeline.credits_changes().iter())
            .filter(|change| change.lines.is_some())
            .map(|change| FilmEvent {
                tick: change.tick,
                kind: EventKind::Title,
            }),
    );
    events.sort_unstable();
    events.dedup();
    events
}

/// [`film_events`] with the scene's own explosion shapes.
#[must_use]
pub fn scene_events(scene: &FilmScene) -> Vec<FilmEvent> {
    film_events(scene.timeline(), |id| {
        scene
            .shape(id)
            .is_some_and(|shape| shape.sprites.iter().any(is_blast))
    })
}

/// The clock's tick as a whole tick, for comparing with event ticks.
fn whole(tick: f32) -> i64 {
    // A film is far shorter than i64's range; NaN rounds to 0.
    #[expect(clippy::cast_possible_truncation, reason = "a film tick")]
    let whole = tick.round() as i64;
    whole
}

/// The tick of the last cut before `tick` (rounded), skipping a cut the clock stands on.
#[must_use]
pub fn previous_cut(events: &[FilmEvent], tick: f32) -> Option<u32> {
    let now = whole(tick);
    (events.iter().rev())
        .find(|event| event.kind == EventKind::Cut && i64::from(event.tick) < now)
        .map(|event| event.tick)
}

/// The tick of the first cut after `tick` (rounded), skipping a cut the clock stands on.
#[must_use]
pub fn next_cut(events: &[FilmEvent], tick: f32) -> Option<u32> {
    let now = whole(tick);
    events
        .iter()
        .find(|event| event.kind == EventKind::Cut && i64::from(event.tick) > now)
        .map(|event| event.tick)
}

/// `tick` rounded and moved `by` whole ticks, clamped to `0..=total` (the clock's own seek
/// wraps, which a step past either end must not).
#[must_use]
pub fn stepped(tick: f32, by: i32, total: u32) -> f32 {
    let to = (whole(tick) + i64::from(by)).clamp(0, i64::from(total));
    #[expect(
        clippy::cast_precision_loss,
        reason = "a film tick, well inside f32's integers"
    )]
    let to = to as f32;
    to
}

#[cfg(test)]
mod tests {
    use stunt_core::contracts::{
        ActorTransform, BankVariables, CameraTransform, PaletteControls, TrajectoryRecord,
    };
    use stunt_core::credits::{CreditLines, CreditsChange};
    use stunt_core::flm::SliceKeyframe;

    use super::*;

    /// The explosion shape's id in the synthetic films.
    const BLAST: u16 = 0x0107;

    fn is_blast_shape(id: u16) -> bool {
        id == BLAST
    }

    fn actor(actor_id: u32, shape_id: u16) -> ActorTransform {
        ActorTransform {
            actor_id,
            model_name: String::new(),
            shape_id,
            rotation_quat: [0.0, 0.0, 0.0, 1.0],
            position_meters: [0.0; 3],
            state_mask: 0,
            casts_shadow: false,
            view: false,
            joint_angles_bam: Vec::new(),
        }
    }

    fn slice(tick: u32, cut: bool, actors: Vec<ActorTransform>) -> SliceKeyframe {
        SliceKeyframe {
            record: TrajectoryRecord {
                tick,
                camera: CameraTransform {
                    cut_from_previous: cut,
                    ..CameraTransform::default()
                },
                actors,
                audio_cues: Vec::new(),
                palette: PaletteControls::default(),
                bank: BankVariables::default(),
            },
            tick,
            tick_duration: 1,
        }
    }

    fn at(tick: u32, kind: EventKind) -> FilmEvent {
        FilmEvent { tick, kind }
    }

    /// Like CTRY: a slice a tick from 840 to 900, slot 11 drawing [`BLAST`] from 851 for 34
    /// ticks, slot 3 drawing a plane throughout.
    fn ctry_like() -> FilmTimeline {
        let slices = (840..=900)
            .map(|tick| {
                let mut actors = vec![actor(3, 0x0200)];
                if (851..851 + 34).contains(&tick) {
                    actors.push(actor(11, BLAST));
                }
                slice(tick, false, actors)
            })
            .collect();
        FilmTimeline::new(slices, Vec::new())
    }

    #[test]
    fn an_explosion_is_marked_where_its_slot_appears() {
        let events = film_events(&ctry_like(), is_blast_shape);
        assert_eq!(events, vec![at(851, EventKind::Explosion)]);
    }

    #[test]
    fn an_explosion_present_from_the_start_is_marked_once() {
        let slices = (0..10)
            .map(|t| slice(t, false, vec![actor(4, BLAST)]))
            .collect();
        let events = film_events(&FilmTimeline::new(slices, Vec::new()), is_blast_shape);
        assert_eq!(events, vec![at(0, EventKind::Explosion)]);
    }

    #[test]
    fn a_returning_slot_is_a_new_explosion() {
        let slices = (0..6)
            .map(|t| {
                let actors = if t == 2 {
                    Vec::new()
                } else {
                    vec![actor(4, BLAST)]
                };
                slice(t, false, actors)
            })
            .collect();
        let events = film_events(&FilmTimeline::new(slices, Vec::new()), is_blast_shape);
        assert_eq!(
            events,
            vec![at(0, EventKind::Explosion), at(3, EventKind::Explosion)]
        );
    }

    #[test]
    fn cuts_land_on_flagged_slices_once_per_tick() {
        let mut slices = vec![
            slice(0, false, Vec::new()),
            slice(5, true, Vec::new()),
            slice(9, false, Vec::new()),
            slice(12, true, Vec::new()),
        ];
        // A zero-duration slice at the same tick, also flagged.
        let mut same = slice(12, true, Vec::new());
        same.tick_duration = 0;
        slices.push(same);
        let events = film_events(&FilmTimeline::new(slices, Vec::new()), is_blast_shape);
        assert_eq!(events, vec![at(5, EventKind::Cut), at(12, EventKind::Cut)]);
    }

    #[test]
    fn titles_are_the_credits_that_set_text() {
        let lines = Some(CreditLines::new(b"STUNT".to_vec(), Vec::new()));
        let credits = vec![
            CreditsChange {
                tick: 3,
                lines: lines.clone(),
            },
            CreditsChange {
                tick: 8,
                lines: None,
            },
            CreditsChange { tick: 20, lines },
        ];
        let slices = vec![slice(0, false, Vec::new()), slice(20, true, Vec::new())];
        let timeline = FilmTimeline::new(slices, Vec::new()).with_credits(credits);
        let events = film_events(&timeline, is_blast_shape);
        assert_eq!(
            events,
            vec![
                at(3, EventKind::Title),
                at(20, EventKind::Cut),
                at(20, EventKind::Title)
            ]
        );
    }

    #[test]
    fn the_codes_are_the_pages() {
        let codes = [EventKind::Cut, EventKind::Explosion, EventKind::Title].map(EventKind::code);
        assert_eq!(codes, [0, 1, 2]);
    }

    #[test]
    fn cut_keys_skip_the_cut_the_clock_stands_on() {
        let events = [
            at(5, EventKind::Cut),
            at(8, EventKind::Explosion),
            at(12, EventKind::Cut),
        ];
        assert_eq!(previous_cut(&events, 12.0), Some(5));
        assert_eq!(previous_cut(&events, 11.6), Some(5));
        assert_eq!(previous_cut(&events, 12.6), Some(12));
        assert_eq!(previous_cut(&events, 5.0), None);
        assert_eq!(next_cut(&events, 5.0), Some(12));
        assert_eq!(next_cut(&events, 4.4), Some(5));
        assert_eq!(next_cut(&events, 8.0), Some(12));
        assert_eq!(next_cut(&events, 12.0), None);
    }

    #[test]
    fn steps_clamp_to_the_film() {
        assert!((stepped(10.4, 1, 20) - 11.0).abs() < f32::EPSILON);
        assert!((stepped(10.0, -1, 20) - 9.0).abs() < f32::EPSILON);
        assert!(stepped(0.2, -1, 20).abs() < f32::EPSILON);
        assert!((stepped(19.8, 1, 20) - 20.0).abs() < f32::EPSILON);
    }
}
