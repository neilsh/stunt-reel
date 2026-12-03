//! The angle bank a frame's actors read: `PLAYONE`'s words at `work:0x810E + operand`.

use crate::contracts::BankVariables;
use crate::sod::AngleBank;

/// Film ticks between the frame drawn and the `PLAYONE` frame before it, whose var 10 words
/// `0x12` and `0x14` read (`research/playone-exe/angle-bank.md` section 2).
///
/// Under the capture harness consecutive frames are mostly 0 or 1 tick apart
/// (`[Bounded Observation]`); of 0, 1 and 3, 0 gave the best mean over the reference films, so
/// word `0x12` is 0 at bank span 0 ([`crate::scene::FilmScene::frame_spanned`] takes it over
/// the tick before at span 1) and `0x14` takes this frame's var 10.
pub const PREVIOUS_FRAME_TICKS: f32 = 0.0;

/// The arm a shape gated on word `0x12` draws: the branch its `BVGT 0x12` takes.
///
/// The rotor of `0x3E57` and the propellers of `0x7F04` and `0x7F1A` draw their solid blades
/// below the gate's threshold and their line blades or spin flecks at or above it
/// (`research/playone-exe/angle-bank.md` section 4); which one a recorded page shows is
/// labelled per page where the film's words do not name it (section 4.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RotorArm {
    /// The solid blades: word `0x12` is 0, below every gate's threshold.
    Solid,
    /// The line blades or flecks: word `0x12` saturated, at or above every gate's threshold.
    Line,
}

impl RotorArm {
    /// Bank operand whose word picks the arm.
    pub const OPERAND: u16 = 0x12;

    /// The word `0x12` that draws this arm: 0, or `0xFF00`, var 10's change saturated.
    #[must_use]
    pub const fn word(self) -> u16 {
        match self {
            Self::Solid => 0,
            Self::Line => 0xFF00,
        }
    }
}

/// The angle bank at film tick `tick` for an actor whose `.FLM` animate value is `animate`.
///
/// `now` holds film variables 10 and 12 at this frame, `previous` at the frame before, and
/// `change_from` at the frame word `0x12` measures var 10's change from.
///
/// As `0x1D96` fills it (`research/playone-exe/angle-bank.md` section 1): `0x10` the film
/// clock shifted left 12, one sweep every 16 ticks; `0x12` the change of var 10 since
/// `change_from`, saturated at 255, shifted left 8; `0x14` the previous frame's var 10, low
/// byte shifted left 8; `0x16` the animate word (`0x1D66`); `0x18` var 12 and `0x1A` its
/// negation.
#[must_use]
pub fn angle_bank(
    tick: f32,
    animate: u16,
    now: BankVariables,
    previous: BankVariables,
    change_from: BankVariables,
) -> AngleBank {
    // Saturating float-to-int: a negative or NaN tick is tick 0.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "only the low four bits are kept"
    )]
    let clock = ((tick.floor() as u32 & 0xF) << 12) as u16;
    let change = now.var10.wrapping_sub(change_from.var10);
    let change = if change < 0x100 { change << 8 } else { 0xFF00 };
    let phase = (previous.var10 & 0xFF) << 8;
    AngleBank::new([
        clock,
        change,
        phase,
        animate,
        now.var12,
        now.var12.wrapping_neg(),
    ])
}
