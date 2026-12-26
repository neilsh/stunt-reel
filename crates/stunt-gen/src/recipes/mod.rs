//! Built-in recipes by family.

pub mod animal;
pub mod balloon;
pub mod barrier;
pub mod bin;
pub mod bridge;
mod bridge_approach;
mod bridge_arched;
mod bridge_cable;
mod bridge_gate;
mod bridge_half_arch;
mod bridge_long_truss;
mod bridge_mound_span;
mod bridge_overpass;
mod bridge_portal;
mod bridge_road_span;
mod bridge_towers;
mod bridge_twin_beam;
pub mod building;
pub mod canal;
pub mod canyon;
pub mod carrier_section;
pub mod channel;
pub mod cloud;
pub mod crag;
pub mod egg;
pub mod fence;
pub mod flag;
pub mod flat_tile;
pub mod flyer;
pub mod gravestone;
pub mod grounds;
pub mod harbour;
pub mod hedge;
pub mod helicopter;
pub mod hill;
pub mod interchange;
pub mod islet;
pub mod landmark;
pub mod line;
pub mod military;
pub mod monument;
pub mod paraglider;
pub mod plane;
pub mod playground;
pub mod pole;
pub mod prod_tool;
pub mod ramp;
pub mod set_piece;
pub mod signboard;
pub mod stadium;
pub mod stonehenge;
pub mod suspension_bridge;
pub mod tent;
pub mod tower;
pub mod town_block;
pub mod tree;
pub mod trough;
pub mod vehicle;
pub mod vessel;
pub mod wall;
pub mod windmill;

use crate::prelude::*;

/// Runs `draw` straight into `m`, or when `quarter`, into `bounds` with x and z swapped and then
/// turns that quarter about `+y`, so a design with a fixed long axis follows the box's.
pub(crate) fn quarter_turned(
    bounds: Box3,
    quarter: bool,
    m: &mut Model,
    draw: impl FnOnce(Box3, &mut Model),
) {
    if !quarter {
        draw(bounds, m);
        return;
    }
    let [w, h, l] = bounds.size();
    let Ok(turned) = Box3::from_size([l, h, w]) else {
        return;
    };
    let mut child = Model::new();
    draw(turned, &mut child);
    m.push(child.yaw_deg(90.0));
}
