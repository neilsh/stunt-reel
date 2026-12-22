//! The part of the driver that steps a song: one interval each call, note lengths counted
//! down, and the song's relative volume applied to the volume changes it sends.

use stunt_core::xmidi::{Event, XmidiSong};

use crate::driver::Driver;

/// Notes the driver can hold at once; a further one takes the first place.
///
/// With all 32 held, the original's scan (`DRIVER3` `0x2DD5`) differs from ours when the
/// last place's note ends, and can leave the others ringing; no shipped song is affected.
const HELD_NOTES: usize = 32;

/// XMIDI's own controllers, which the driver handles itself and never passes to the synth:
/// channel lock, lock protect, voice stealing, loops, callbacks. No shipped song uses one,
/// and none of their effects is modelled.
const XMIDI_CONTROLLERS: [u8; 7] = [110, 111, 115, 116, 117, 118, 119];

/// A sounding note and the intervals left before its note-off.
#[derive(Debug, Clone, Copy)]
struct Held {
    channel: u8,
    key: u8,
    remaining: i64,
}

/// A song being stepped.
#[derive(Debug)]
pub(crate) struct Sequencer {
    events: Vec<Event>,
    next: usize,
    end_tick: u32,
    volume_percent: u32,
    held: [Option<Held>; HELD_NOTES],
    /// The last sustain value the song sent on each channel.
    sustain: [u8; 16],
}

impl Sequencer {
    /// A song at its start, at `volume_percent` of its own volume.
    pub(crate) fn new(song: &XmidiSong, volume_percent: u32) -> Self {
        Self {
            events: song.events().collect(),
            next: 0,
            end_tick: song.end_tick,
            volume_percent,
            held: [None; HELD_NOTES],
            sustain: [0; 16],
        }
    }

    /// One service call, for interval `tick`: ends the notes due, then sends the events due;
    /// on the song's end interval, releases the sustain pedals the song still holds.
    pub(crate) fn service(&mut self, tick: u32, driver: &mut Driver<'_>) {
        for slot in &mut self.held {
            if let Some(held) = slot {
                held.remaining -= 1;
                if held.remaining < 0 {
                    driver.note_off(held.channel, held.key);
                    *slot = None;
                }
            }
        }
        while let Some(&event) = self.events.get(self.next).filter(|e| e.tick() <= tick) {
            self.next += 1;
            self.send(event, driver);
        }
        if tick == self.end_tick {
            for channel in 0..16u8 {
                if self
                    .sustain
                    .get(usize::from(channel))
                    .is_some_and(|&v| v >= 64)
                {
                    driver.controller(channel, 64, 0);
                }
            }
        }
    }

    /// Passes one event to the synth.
    fn send(&mut self, event: Event, driver: &mut Driver<'_>) {
        match event {
            Event::Note(note) => {
                let held = Held {
                    channel: note.channel,
                    key: note.key,
                    remaining: i64::from(note.duration) - 1,
                };
                let free = self.held.iter().position(Option::is_none).unwrap_or(0);
                if let Some(slot) = self.held.get_mut(free) {
                    *slot = Some(held);
                }
                driver.note_on(note.channel, note.key, note.velocity);
            }
            Event::Program(change) => driver.program(change.channel, change.program),
            Event::PitchBend(bend) => driver.pitch_bend(bend.channel, bend.value),
            Event::Controller(change) => {
                if XMIDI_CONTROLLERS.contains(&change.controller) {
                    return;
                }
                if change.controller == 64
                    && let Some(sustain) = self.sustain.get_mut(usize::from(change.channel))
                {
                    *sustain = change.value;
                }
                let mut value = change.value;
                if change.controller == 7 && self.volume_percent != 100 {
                    let scaled = u64::from(value) * u64::from(self.volume_percent) / 100;
                    value = u8::try_from(scaled.min(127)).unwrap_or(127);
                }
                driver.controller(change.channel, change.controller, value);
            }
        }
    }
}
