//! Which of a film's 64 object slots each thing takes.
//!
//! Cameras take slots 0 and 1, each shot the one the shot before did not view through. An
//! actor that some camera looks out of takes one of slots 2 to 7, the only others a film can
//! view through. Everything else takes the highest slot free.
#![expect(
    clippy::indexing_slicing,
    reason = "slot numbers are below 64 and lives are indexed by the caller's own list"
)]

use std::cmp::Reverse;

/// The highest slot a shot can view through.
const LAST_VIEW: u8 = 7;
/// The highest slot.
const LAST: u8 = 63;

/// When a thing is in the film, in film ticks, `start` included and `end` not.
#[derive(Clone, Debug)]
pub(crate) struct Life {
    pub start: i64,
    pub end: i64,
    /// Ties go to actors, then bullets, then explosions.
    pub rank: u8,
    /// Ties among actors go by name.
    pub name: String,
}

/// What a shot views through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum View {
    /// A camera of the shot's own, which this [`Life`] is.
    Camera(usize),
    /// The actor of this [`Life`], seen from inside.
    Inside(usize),
}

/// The slots given.
#[derive(Debug)]
pub(crate) struct Slots {
    /// One for each [`Life`].
    pub lives: Vec<u8>,
    /// One for each shot.
    pub views: Vec<u8>,
}

/// The first thing no slot was free for.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Full {
    pub life: usize,
    /// Whether it needed a slot a camera can view through.
    pub inside: bool,
}

/// Gives every life a slot, and every shot the slot it views through.
pub(crate) fn allocate(lives: &[Life], shots: &[View]) -> Result<Slots, Full> {
    let mut given: Vec<Option<u8>> = vec![None; lives.len()];
    let mut before = None;
    let mut inside = vec![false; lives.len()];
    for shot in shots {
        before = match *shot {
            View::Camera(life) => {
                let slot = u8::from(before == Some(0));
                given[life] = Some(slot);
                Some(slot)
            }
            View::Inside(life) => {
                inside[life] = true;
                None
            }
        };
    }

    // What the cameras have not taken, those seen from inside or the rest.
    let order = |wanted: bool, given: &[Option<u8>]| {
        let mut order: Vec<usize> = (0..lives.len())
            .filter(|&i| inside[i] == wanted && given[i].is_none())
            .collect();
        // A stable sort keeps the script's order among bullets and among explosions.
        order.sort_by_key(|&i| {
            let l = &lives[i];
            (l.start, Reverse(l.end - l.start), l.rank, &l.name)
        });
        order
    };

    // For each slot, the lives from inside-viewed actors, then when the last other one ends.
    let mut held: [Vec<(i64, i64)>; 64] = std::array::from_fn(|_| Vec::new());
    let mut free_from = [0i64; 64];

    for i in order(true, &given) {
        let life = &lives[i];
        // Slots the shots next to one of this actor's view through.
        let mut taken = Vec::new();
        for (n, shot) in shots.iter().enumerate() {
            if *shot != View::Inside(i) {
                continue;
            }
            for next in [n.checked_sub(1), Some(n + 1)].into_iter().flatten() {
                if let Some(&View::Inside(other)) = shots.get(next)
                    && other != i
                {
                    taken.extend(given[other]);
                }
            }
        }
        let slot = (2..=LAST_VIEW)
            .find(|&s| {
                !taken.contains(&s)
                    && held[usize::from(s)]
                        .iter()
                        .all(|&(a, b)| b <= life.start || life.end <= a)
            })
            .ok_or(Full {
                life: i,
                inside: true,
            })?;
        held[usize::from(slot)].push((life.start, life.end));
        given[i] = Some(slot);
    }

    for i in order(false, &given) {
        let life = &lives[i];
        let slot = (2..=LAST)
            .rev()
            .find(|&s| {
                free_from[usize::from(s)] <= life.start
                    && held[usize::from(s)]
                        .iter()
                        .all(|&(a, b)| b <= life.start || life.end <= a)
            })
            .ok_or(Full {
                life: i,
                inside: false,
            })?;
        free_from[usize::from(slot)] = life.end;
        given[i] = Some(slot);
    }

    let views = shots
        .iter()
        .map(|shot| match *shot {
            View::Camera(life) | View::Inside(life) => given[life].unwrap_or(0),
        })
        .collect();
    Ok(Slots {
        lives: given.into_iter().map(|s| s.unwrap_or(0)).collect(),
        views,
    })
}

#[cfg(test)]
mod tests {
    use super::{Full, Life, View, allocate};

    fn life(start: i64, end: i64, name: &str) -> Life {
        Life {
            start,
            end,
            rank: 0,
            name: name.to_owned(),
        }
    }

    #[test]
    fn cameras_alternate_and_others_fill_from_the_top() {
        let shot = |start| life(start, start + 5, "");
        let slots = allocate(
            &[
                life(0, 10, "a"),
                life(10, 20, "b"),
                life(5, 20, "c"),
                shot(0),
                shot(5),
                shot(10),
            ],
            &[View::Camera(3), View::Camera(4), View::Camera(5)],
        )
        .expect("they fit");
        assert_eq!(slots.views, [0, 1, 0]);
        // "b" takes "a"'s slot at the tick "a" leaves it.
        assert_eq!(slots.lives, [63, 63, 62, 0, 1, 0]);
    }

    #[test]
    fn shots_from_inside_two_actors_in_a_row_view_through_different_slots() {
        let slots = allocate(
            &[life(0, 10, "a"), life(10, 20, "b"), life(20, 30, "")],
            &[View::Inside(0), View::Inside(1), View::Camera(2)],
        )
        .expect("they fit");
        assert_eq!(slots.lives, [2, 3, 0]);
        assert_eq!(slots.views, [2, 3, 0]);
    }

    #[test]
    fn a_seventh_actor_with_a_camera_inside_does_not_fit() {
        let lives: Vec<Life> = (0..7).map(|i| life(0, 10, &i.to_string())).collect();
        let shots: Vec<View> = (0..7).map(View::Inside).collect();
        assert!(allocate(&lives, &shots).expect_err("six fit").inside);
    }

    #[test]
    fn the_sixty_third_thing_does_not_fit() {
        let lives: Vec<Life> = (0..63).map(|i| life(0, 10, &format!("{i:02}"))).collect();
        assert_eq!(
            allocate(&lives, &[]).expect_err("62 fit"),
            Full {
                life: 62,
                inside: false
            }
        );
        allocate(&lives[..62], &[]).expect("62 fit");
    }
}
