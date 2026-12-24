//! Which object is under a point of the view: a CPU pick over the frame's bounding spheres.
//!
//! The renderer projects each drawn actor, view-facing prop and world placement's bounding
//! sphere into the view as it prepares a frame (the diagnostic labels' candidates,
//! `crate::labels::Candidate`); a pick tests a point against those ellipses. It is coarse:
//! a sphere is larger than its shape, and depth is the sphere centre's, so a large object close
//! by can win over a small one in front of part of it.

use stunt_core::scene::DrawSource;

use crate::labels::Candidate;

/// Which object of a frame a pick found: an identity that stays the same from frame to frame
/// while the object is drawn, so [`crate::Renderer::pick_rect`] finds it again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PickedObject {
    /// One of the frame's actors (`SceneFrame::actors`), by the slot or model it draws for.
    Actor(DrawSource),
    /// One of the frame's view-facing props (`SceneFrame::view_facing`), such as a flat tree.
    ViewFacing(DrawSource),
    /// A world placement the island's mesh holds, by its index among the scene's world
    /// placements that have a mesh and a shape extent
    /// ([`crate::Renderer::placement_record`]).
    Placement(usize),
}

/// What [`crate::Renderer::pick`] found under a point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pick {
    /// The object's shape id.
    pub shape: u16,
    /// Which object it is, for [`crate::Renderer::pick_rect`] on later frames.
    pub object: PickedObject,
    /// The box round its projected sphere, `[x, y, width, height]` in the caller's pixels.
    pub rect: [f32; 4],
}

/// The candidate whose projected ellipse holds `at` (view pixels) with the least depth, an actor
/// before a prop or placement at equal depth; `None` when no ellipse holds it.
pub(crate) fn pick(candidates: &[Candidate], at: [f32; 2]) -> Option<&Candidate> {
    candidates.iter().filter(|c| holds(c, at)).min_by(|a, b| {
        a.depth
            .total_cmp(&b.depth)
            .then(b.is_actor().cmp(&a.is_actor()))
    })
}

/// The candidate for `object`, wherever the frame lists it.
pub(crate) fn find(candidates: &[Candidate], object: PickedObject) -> Option<&Candidate> {
    candidates.iter().find(|c| c.object == object)
}

/// True when `at` lies inside (or on) `candidate`'s ellipse.
fn holds(candidate: &Candidate, [x, y]: [f32; 2]) -> bool {
    let [hx, hy] = candidate.half;
    if hx <= 0.0 || hy <= 0.0 {
        return false;
    }
    let dx = (x - candidate.centre[0]) / hx;
    let dy = (y - candidate.centre[1]) / hy;
    dx * dx + dy * dy <= 1.0
}

/// How a destination shows the view, for mapping points between its canvas and view pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ViewMapping {
    /// The canvas's backing surface, `[width, height]` pixels.
    pub(crate) surface: [f32; 2],
    /// The rectangle the view fills in it, `[x, y, width, height]` surface pixels.
    pub(crate) frame: [f32; 4],
    /// The view's `[columns, rows]` view pixels.
    pub(crate) grid: [f32; 2],
}

/// The view pixel under the point (`x`, `y`) of a `width` x `height` canvas showing `mapping`.
pub(crate) fn to_view(
    [x, y]: [f32; 2],
    [width, height]: [f32; 2],
    mapping: &ViewMapping,
) -> [f32; 2] {
    let ViewMapping {
        surface,
        frame,
        grid: [columns, rows],
    } = *mapping;
    let sx = surface[0] / width.max(1.0);
    let sy = surface[1] / height.max(1.0);
    [
        (x * sx - frame[0]) / frame[2].max(1.0) * columns,
        (y * sy - frame[1]) / frame[3].max(1.0) * rows,
    ]
}

/// `candidate`'s ellipse box in the canvas pixels [`to_view`] reads, `[x, y, width, height]`.
pub(crate) fn to_canvas(
    candidate: &Candidate,
    [width, height]: [f32; 2],
    mapping: &ViewMapping,
) -> [f32; 4] {
    let ViewMapping {
        surface,
        frame,
        grid: [columns, rows],
    } = *mapping;
    let sx = width / surface[0].max(1.0);
    let sy = height / surface[1].max(1.0);
    let px = frame[2] / columns.max(1.0);
    let py = frame[3] / rows.max(1.0);
    let [cx, cy] = candidate.centre;
    let [hx, hy] = candidate.half;
    [
        (frame[0] + (cx - hx) * px) * sx,
        (frame[1] + (cy - hy) * py) * sy,
        2.0 * hx * px * sx,
        2.0 * hy * py * sy,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(object: PickedObject, centre: [f32; 2], half: f32, depth: f32) -> Candidate {
        Candidate {
            shape: 0x02A7,
            object,
            depth,
            centre,
            half: [half, half],
        }
    }

    #[test]
    fn the_nearer_of_two_ellipses_is_picked() {
        let far = at(PickedObject::Placement(0), [160.0, 100.0], 40.0, 90.0);
        let near = at(PickedObject::Placement(1), [170.0, 100.0], 20.0, 30.0);
        let candidates = [far, near];
        let picked = pick(&candidates, [165.0, 100.0]).expect("inside both");
        assert_eq!(picked.object, PickedObject::Placement(1));
        let only_far = pick(&candidates, [125.0, 100.0]).expect("inside the far one");
        assert_eq!(only_far.object, PickedObject::Placement(0));
    }

    #[test]
    fn a_point_outside_every_ellipse_picks_nothing() {
        let candidates = [at(
            PickedObject::Actor(DrawSource::Actor(0)),
            [160.0, 100.0],
            10.0,
            5.0,
        )];
        // Inside the box round the circle but outside the circle.
        assert_eq!(pick(&candidates, [168.0, 108.0]), None);
        assert_eq!(pick(&[], [160.0, 100.0]), None);
    }

    #[test]
    fn an_actor_beats_a_prop_at_equal_depth() {
        let candidates = [
            at(
                PickedObject::ViewFacing(DrawSource::ViewFacing(3)),
                [160.0, 100.0],
                10.0,
                50.0,
            ),
            at(
                PickedObject::Actor(DrawSource::Actor(2)),
                [160.0, 100.0],
                10.0,
                50.0,
            ),
            at(PickedObject::Placement(7), [160.0, 100.0], 10.0, 50.0),
        ];
        let picked = pick(&candidates, [160.0, 100.0]).expect("inside all");
        assert_eq!(picked.object, PickedObject::Actor(DrawSource::Actor(2)));
    }

    #[test]
    fn a_prop_is_found_again_after_an_earlier_one_drops_out() {
        let prop = |n| PickedObject::ViewFacing(DrawSource::ViewFacing(n));
        let before = [
            at(prop(2), [40.0, 100.0], 10.0, 20.0),
            at(prop(5), [200.0, 100.0], 10.0, 20.0),
        ];
        // Next frame prop 2's gate closes, so prop 5 is listed first.
        let after = [at(prop(5), [210.0, 100.0], 10.0, 20.0)];
        let picked = pick(&before, [200.0, 100.0]).expect("prop 5").object;
        assert_eq!(find(&after, picked).map(|c| c.centre), Some([210.0, 100.0]));
        assert_eq!(find(&after, prop(2)), None);
    }

    /// A 320x200 view filling `frame` of `surface`.
    fn shown(surface: [f32; 2], frame: [f32; 4]) -> ViewMapping {
        ViewMapping {
            surface,
            frame,
            grid: [320.0, 200.0],
        }
    }

    #[test]
    fn a_canvas_point_maps_to_the_same_view_pixel_at_any_scale() {
        // A 960x720 canvas backed by a 960x720 surface, its 4:3 frame the whole surface.
        let big = to_view(
            [480.0, 360.0],
            [960.0, 720.0],
            &shown([960.0, 720.0], [0.0, 0.0, 960.0, 720.0]),
        );
        let small = to_view(
            [160.0, 120.0],
            [320.0, 240.0],
            &shown([320.0, 240.0], [0.0, 0.0, 320.0, 240.0]),
        );
        assert_eq!(big, [160.0, 100.0]);
        assert_eq!(big, small);
        // CSS pixels on a high-density screen: a 480x360 canvas backed by 960x720.
        let dense = to_view(
            [240.0, 180.0],
            [480.0, 360.0],
            &shown([960.0, 720.0], [0.0, 0.0, 960.0, 720.0]),
        );
        assert_eq!(dense, big);
    }

    #[test]
    fn a_pillarboxed_frame_offsets_the_view() {
        // A 1280x720 surface showing a 960x720 4:3 frame between 160-pixel bars.
        let frame = [160.0, 0.0, 960.0, 720.0];
        let mapped = to_view(
            [160.0, 0.0],
            [1280.0, 720.0],
            &shown([1280.0, 720.0], frame),
        );
        assert_eq!(mapped, [0.0, 0.0]);
    }

    #[test]
    fn the_box_round_an_ellipse_maps_back_to_canvas_pixels() {
        let candidate = at(
            PickedObject::Actor(DrawSource::Actor(0)),
            [160.0, 100.0],
            10.0,
            1.0,
        );
        let rect = to_canvas(
            &candidate,
            [480.0, 360.0],
            &shown([960.0, 720.0], [0.0, 0.0, 960.0, 720.0]),
        );
        // 1.5 canvas pixels a view column (480 / 320) and 1.8 a view row (360 / 200).
        assert_eq!(rect, [225.0, 162.0, 30.0, 36.0]);
    }
}
