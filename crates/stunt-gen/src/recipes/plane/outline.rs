//! The shapes the plane's parts share: a fuselage's rings, a wing's panels and the gear's places,
//! all in shares of the box.

use super::resolve::PlacedWing;
use super::spec::{Fuselage, Nose, Profile};

/// One cross-section of a lofted body: unit-box `z`, centre `y`, and half-width and half-height.
pub(super) type Ring = [f32; 4];

/// Sides of a lofted body's cross-section.
pub(super) const RING_SIDES: usize = 8;

/// The prop plane's main wheels: unit-box centre of each, on axles along `x`.
pub(super) const PROP_WHEELS: [[f32; 3]; 2] = [[0.36, 0.07, 0.72], [0.64, 0.07, 0.72]];

/// A wheel's radius as a share of the box's height.
pub(super) const WHEEL_RADIUS: f32 = 0.07;

/// The main legs' `x` and foot, each centred on its wheel; the gear sets each top and `z`.
pub(super) const PROP_LEGS: [([f32; 3], [f32; 3]); 2] = [
    ([0.35, 0.07, 0.715], [0.37, 0.30, 0.725]),
    ([0.63, 0.07, 0.715], [0.65, 0.30, 0.725]),
];

/// Fuselage section half-sizes at the six stations along `z`, as shares of its widest section.
const FIGHTER_PROFILE: [f32; 6] = [0.15, 0.45, 1.0, 1.0, 0.8, 0.5];

/// Fuselage section half-sizes for a tube that stays wide almost to the tail.
const TUBE_PROFILE: [f32; 6] = [0.2, 0.8, 1.0, 1.0, 0.9, 0.5];

/// Fuselage section half-sizes for a long, thin body that tapers to a point.
const SLIM_PROFILE: [f32; 6] = [0.5, 0.9, 1.0, 0.8, 0.4, 0.0];

/// Stations along the fuselage that [`FIGHTER_PROFILE`] and its siblings describe, tail to nose.
const FUSELAGE_STATIONS: [f32; 6] = [0.0, 0.2, 0.5, 0.8, 0.95, 1.0];

/// The fuselage loft's rings, tail to nose, with its nose overridden by [`Nose`].
#[must_use]
pub(super) fn fuselage_rings(f: &Fuselage) -> Vec<Ring> {
    let profile = match f.profile {
        Profile::Fighter => FIGHTER_PROFILE,
        Profile::Tube => TUBE_PROFILE,
        Profile::Slim => SLIM_PROFILE,
    };
    let mut rings: Vec<Ring> = FUSELAGE_STATIONS
        .into_iter()
        .zip(profile)
        .map(|(t, factor)| {
            [
                f.z[0] + (f.z[1] - f.z[0]) * t,
                f.y,
                f.half_width * factor,
                f.half_height * factor,
            ]
        })
        .collect();
    let nose = match f.nose {
        Nose::Point => 0.0,
        Nose::Round => 0.3,
        Nose::Cowl => profile[5],
    };
    if let Some(last) = rings.last_mut() {
        last[2] = f.half_width * nose;
        last[3] = f.half_height * nose;
    }
    rings
}

/// A wing panel's lower face in the unit box: root leading, tip leading, tip trailing and root
/// trailing corners.
pub(super) type Panel = [[f32; 3]; 4];

/// `wing`'s panels, each with the side it is on (`-1` or `1`) and whether it is the outer panel:
/// one per half, or two split at a gull bend.
#[must_use]
pub(super) fn wing_panels(wing: &PlacedWing) -> Vec<(f32, bool, Panel)> {
    let mut panels = Vec::new();
    for side in [-1.0f32, 1.0] {
        let tip_x = 0.5 + side * wing.span * 0.5;
        let root_leading = [0.5, wing.y, wing.z];
        let root_trailing = [0.5, wing.y, wing.z - wing.chord[0]];
        let tip_leading = [tip_x, wing.y + wing.dihedral, wing.z - wing.sweep];
        let tip_trailing = [
            tip_x,
            wing.y + wing.dihedral,
            wing.z - wing.sweep - wing.chord[1],
        ];
        if let Some([fraction, drop]) = wing.gull {
            let bend_x = 0.5 + side * fraction * wing.span * 0.5;
            let bend_y = wing.y - drop;
            let bend_leading_z = wing.z - fraction * wing.sweep;
            let bend_chord = wing.chord[0] + (wing.chord[1] - wing.chord[0]) * fraction;
            let bend_leading = [bend_x, bend_y, bend_leading_z];
            let bend_trailing = [bend_x, bend_y, bend_leading_z - bend_chord];
            panels.push((
                side,
                false,
                [root_leading, bend_leading, bend_trailing, root_trailing],
            ));
            panels.push((
                side,
                true,
                [bend_leading, tip_leading, tip_trailing, bend_trailing],
            ));
        } else {
            panels.push((
                side,
                true,
                [root_leading, tip_leading, tip_trailing, root_trailing],
            ));
        }
    }
    panels
}
