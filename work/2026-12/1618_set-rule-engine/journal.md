# Journal: `STUNT.EXE`'s in-flight rule engine

## 2026-12-02: the rule engine and the prop loader in STUNT.EXE

**Question**: what the game does with a `.SET` rule's fields while flying, and with the prop bytes `TYPESET` prints nothing for: zoom's scale, method 7, IF `+4`, the stale `change` bytes and `[BK-SET-02]` ([#1618](https://github.com/neilsh/stunt-reel/issues/1618)).

**Method**: static disassembly on commit `fa292fb`.
`corpus/stuntisl/NEV_001/STUNT.EXE` was unpacked with `python python/scripts/unlzexe.py` (and `--mz`) to `build/re/stunt.img` and `build/re/stunt_mz.exe` (248,460 bytes), as in [#1608](../1608_set-event-fields/journal.md#2026-12-02-the-rule-formatter-in-stuntexe-and-a-typeset-check); DGROUP is image `0x14860`.
`mise run re-tool -- xref 0xC830` (the events block's handle) and `xref 0xC7EF` (the event count) found the engine's readers; `mise run re-tool -- disasm 0x0 0xD510` and `disasm 0xD510 0x14860` were dumped to files and searched for actor offsets; DGROUP tables were read with a short Python reader.
`TYPESET.EXE` was unpacked the same way to `build/re/typeset.img` (39,786 bytes) for its strings.
Corpus counts used the 36 sets under `corpus/stuntisl/SETS/` (675 events, 715 prop records, 679 of them in slots other than 0).
No DOSBox-X run was made.

**Result**:

*Where the engine runs.*
The flight start at `0x45E4` calls `0x3791`, which resets every placed actor (`0x37C6`), then `0x5330`, which resets the rules; the per-tick routine at `0x464E` calls `0x5360`.
The other triggers come from the game's events: a crash jumps to `0x53AB` (from `0x7BB5` and `0xAE1D`), a weapon launch to `0x53E7` (from `0x5AB8`), and a collision calls `0x5415` (from `0x6C89`).
Each walks the events block (handle DS `0xC830`, count DS `0xC7EF`) from offset 2 in 67-byte steps, as the editor's printer does.

| Image offset | What it does |
|---|---|
| `0x5330` | Clears the 16 flags (DS `0x2CF8`), every IF `+3` bit except bit 7, and the weapon count (DS `0x2CB4`) |
| `0x5360` | Per tick: moves IF `+3` bit 2 to bit 3 and clears bit 2; if bit 1 is set, runs the rule's wait (`0x5D79`); else for IF type 3 subtracts the ticks elapsed from the word at `+1` and fires when it goes negative |
| `0x53AB` | Crash of the slot in `AL`: fires type-2 rules whose `+1` equals it |
| `0x53E7` | Increments the weapon count and fires type-4 rules whose word at `+1` equals it |
| `0x5415` | Collision of two actors: fires type-1 rules whose `+1` and `+2` match them, taking −1 and −2 through tests of the actors' flag bytes; stores the pair at DS `0x2CF7` and `0x2CF6` for the THEN targets −1 and −2 |
| `0x5D23` | Fires a rule: runs both AND clauses through the table at DS `0x2C72` and stops on the first that fails; sets IF `+3` bit 2; a type-1 rule whose bit 3 is set stops there; clears the IF type to 0 unless bit 7 is set; sets bit 0; runs the eight THEN slots through the table at DS `0x2C84` |
| `0x5D79` | A paused rule: finds its first `wait` slot whose word at `+5` is not negative, subtracts the ticks elapsed, and when it goes negative clears bit 1 and runs the slots after it |
| `0x5FCD` | A THEN target: a slot's actor from the table at DS `0xB6C6`, or for −1 and −2 the stored pair |

AND handlers (DS `0x2C72`, by type 0–8): `0x5DB6` nothing, `0x5DB8` before and `0x5DC1` after (the word at `+1` against the clock at DS `0xB6A6`), `0x5DC9` happened and `0x5DE7` hasn't (bit 0 of IF `+3` of event `+1` − 1, which must be 0–63), `0x5DEC` and `0x5DFD` the flag tests, `0x5E02` and `0x5E0E` the plane's speed (slot 0's actor `+0x3A`).
THEN handlers (DS `0x2C84`, by type 0–16): `0x5E22` do nothing, `0x5E1A` award (adds the word at `+3` to DS `0x928C`), `0x5E23` play, `0x5E5F` cut to, `0x5E7A` set time, `0x5E89` finish (stores `+3` + 1 at DS `0x91DB`), `0x5E92` change, `0x5F1C` wait, `0x5F2D` start recording, `0x5F46` stop recording, `0x5F58` stop, `0x5F79` kill, `0x5F82` explode, `0x5F8B` fade, `0x5FAF` set flag, `0x5FBE` modify flag, `0x5F3F` stop recording if autoediting (stop recording when DS `0x91D3` is 0).
Most actions queue their work through `0x6A11`, which runs it after the tick.

*IF `+3` and `+4`.*
So IF `+3` holds the rule's run state beside the One Shot switch: bit 0 has happened (read by the AND event tests), bit 1 paused on a `wait`, bit 2 fired this tick, bit 3 fired last tick (so a collision that lasts does not fire a repeating rule again), bit 7 repeat.
A one-shot rule switches itself off by setting its own IF type to 0, `never`.
`0x5330` clears bits 0–6 at the flight start, so a set's stored bits 0–6 have no effect; 4 of the 675 retail records store `0x01`, a stale has-happened bit, and 7 store `0x80`.
No instruction in the engine reads IF `+4`: every event access there is through `BP` at the record's start, the displacements used are `+0`–`+3`, and `lea si,[bp+4]` at `0x5D7B` is the base the wait scan adds 7 to before its first slot (`+0x0B`).
A search of both code dumps for an `ES`-based `+4` read found only code that walks other structures (`0x093E`–`0x142D`, `0x7C2D`).

*`wait`.*
`0x5F1C` sets IF `+3` bit 1, copies the slot's ticks at `+3` into its `+5`–`+6`, and sets `CX` to 1, so the slot loop ends after the wait; `0x5D79` counts `+5`–`+6` down in memory.
All 320 retail `wait` slots store 0 there.

*`change`.*
`0x5E98` maps the property at `+2` through a 24-word table at DS `0x5006` to an offset in the target's actor, then:

| Actor offset | Write |
|---|---|
| `0x00`, `0x01` (bit properties) | `byte = (byte & ~high) \| low` of the word at `+3` |
| `0x36` (watch obj) | sets byte `0x00` bit 1, cleared again when the value's high byte has bit 1; stores the word with its high byte masked to bit 1 |
| `0x04`–`0x0C` (WE, altitude, SN) | the word at `+3` and the word at `+5`, 32 bits |
| any other | the word at `+3` only |

The table: shape `0x02`, WE `0x04`, altitude `0x08`, SN `0x0C`, roll `0x10`, pitch `0x12`, yaw `0x14`, roll anim `0x3E`, pitch anim `0x40`, yaw anim `0x42`, heading pitch `0x44`, heading yaw `0x46`, heading pitch anim `0x48`, heading yaw anim `0x4A`, speed `0x3A`, acceleration `0x4E`, zoom `0x3C`, watch obj `0x36`, method `0x4C`, method obj `0x38`, visibility `0x01`, collideability `0x00`, auto zoom `0x00`, distance `0x3A`.
So distance and speed are one actor word, and only the positions and altitude read `+5`–`+6`.
Then `0x5EE2` calls `0xDBA8` (below); for the method it calls `0x5FEE` when the method is above 2, and sets any actor's method above 5 to 1 (Free) unless the actor is slot 0's, DS `0xB6C6`.
The retail values of the bit properties are visibility `0x0202` (17) and `0x0200` (5) and collideability `0x0808` (2) and `0x0800` (5): bit 1 of actor `0x01` and bit 3 of actor `0x00`.

*The stale `change` bytes.*
Of the 405 retail `change` slots of properties other than the positions and altitude, 337 store a non-negative low word with `+5`–`+6` = 0, 51 a negative low word with `+5`–`+6` = `FF FF`, and 17 neither.
Of those 17, 12 store `FF FF` above a non-negative low word, 2 yaw (property 6) and 10 heading yaw (property 11) slots, and 5 store 0 above a word whose top bit is set (two heading yaws, a yaw anim, a zoom of `0xC000` and a watch obj of `0xFFFF`).
So the 63 slots with nonzero `+5`–`+6` are the high word of a 32-bit value: a negative value's sign in 51, and in 12 an angle whose 32-bit value lies below −32,768, the same angle modulo 65,536.
The engine and the printer read only the low word for these properties, so the high word changes nothing.

*Zoom.*
The prop loader puts the record's `+0x20`, the prop's zoom, at actor `0x3C`, the word `change zoom` writes.
The editor's prop panel prints actor `0x3C` with the converter at `0xD40A` (`0xD22D`) and parses its zoom input with `0xD3FF` into actor `0x3C` and the camera table (`0xDAD4`–`0xDADA`), the converters the rule printer uses for `change zoom`.
In flight, `0x37C6` copies each of slots 0–7's actor `0x3C` into the camera zoom table at DS `0xB716` (`0x37E9`), and then the same routine sets slot 0's entry to `0x2000`, 1.0 (`0x38A6`); auto zoom (`0x5655`, when actor byte `0x00` bit 2 is set) recomputes the camera's zoom from the distance each tick and caps it at actor `0x3C` (`0x568C`–`0x5709`); the zoom keys move DS `0xB716` between `0x0800` and `0xFFFF` (`0x58EC`).
No in-flight copy from actor `0x3C` to DS `0xB716` other than these two was found.

*Method.*
The per-tick mover at `0x5512` adds each anim to its angle (`0x3E` to `0x10`, `0x48` to `0x44`, `0x4A` to `0x46`; `0x40` and `0x42` at `0x5674`–`0x5688`) and the acceleration `0x4E` / 16 to the speed `0x3A`, then jumps through the table at DS `0x2CA6` by the method word at `0x4C`.
That table holds six handlers, Face to Attach (`0x5556`, `0x556E`, `0x5562`, `0x557C`, `0x5584`, `0x55D0`); its next words are zero in the image, and its eighth is the weapon count at DS `0x2CB4`.
`STUNT.EXE`'s name table (DS `0x383B`) continues after Attach with an empty name and `Pilot CP`, `Pilot no CP`, `Left side`, `Right side`, `Rear`, `Bomb`, `Spotter`; `TYPESET`'s image holds the same seven as `Pilot w/Cockpit`, `Pilot No Cockpit`, `Left Side`, `Right Side`, `Back`, `Bomb`, `Spotter`, in its list of views, and its method names `Face` to `Attach` are followed directly by the finish results `success`, `general failure`, … (image `0x8AAC`).
Retail `change method` slots use 1 (20), 2 (8) and 5 (2), and the retail prop records' method bytes (`+0x30`) are 0–5.
The loader copies a stored method word unchanged, and the flight start sets slot 0's method to 0 (`0x3809`, and `0xCDB1` after loading), so only `change method` can give the stunt plane a method above 5.

*The prop loader and the actor.*
`0x8D17` lays the 40 actors out 90 (`0x5A`) bytes apart and points each one's `0x32` and `0x34` at its own `0x36` and `0x48`.
After the events, `0xCD61` reads each prop record's slot word, takes that slot's actor, copies the record's next 24 bytes (`+0x02`–`+0x19`) to actor `0x00`–`0x17`, then 38 bytes (`+0x1A`–`+0x3F`) to actor `0x36`–`0x5B`, so the last two land on the next actor's `0x00`–`0x01`.
The saver at `0xCF16` mirrors it: for each slot 0–39 whose shape (actor `0x02`) is nonzero, and for slot 1 whatever its shape, it writes the slot word, actor `0x00`–`0x17` and actor `0x36`–`0x5B`.
All 36 retail sets store slot 1, each with shape 0, and the loader sets slot 1's shape to 0 after loading (`0xCDA4`).
After copying, the loader keeps bits 0 and 2 of actor `0x01`, sets bit 1, moves a set bit 6 of actor `0x00` to bit 2 of `0x01`, and calls `0xDBA8`.
`0xDBA8` keeps bits 0–2 of actor `0x01`, sets bits 3 and 4 and clears bits 5–7; then, for every actor but slot 0's, it clears bits 1 and 2 when the shape (`0x02`) is 0, and for a method below 2 clears bit 3 when speed (`0x3A`) and acceleration (`0x4E`) are both 0 and bit 4 when the watch object (`0x36`) is negative and the three anims (`0x3E`–`0x42`) are 0.
The loader sets bit 1 again after it returns (`0xCD9E`).
Recomputed this way from each record's own fields, bits 3 and 4 of `+0x03` match the stored bits in all 679 retail records outside slot 0.
`0x37C6`, at the flight start, clears bit 1 of actor `0x01` where actor `0x50` (the record's `+0x34`) has bit 6 set, so bit 1 of `+0x03` is the prop's in-flight visible switch, the bit `change visibility` sets.
Actor byte `0x00` bit 0 is the moved-this-tick mark: `0x6986` clears it on every active actor, and `0x69EA` sets it when it moves one, first moving any method or watch object that has not moved yet (`0x558D`, `0x5719`).
Actor `0x16`, the record's `+0x18`, is a state word: the handlers the game installs when an actor explodes or is spawned set it and step it each tick (`0x59A6`, `0x59F2`, `0x5A29`, `0x5B35`, `0x5B9A`–`0x5BAE`, `0x5CDD`–`0x5CEA`, `0x5D14`), the drawing code reads it (`0x732D`), and the film recorder writes it to the tape when its flag bit 5 is set (`0x9987`).
What it draws was not read.
No instruction in either code dump reads actor `0x51`–`0x59`, the record's `+0x35`–`+0x3D`, by displacement; the film-replay code at `0x93DE` writes keyframes through the pointers at `0x32` and `0x34` into `0x36`–`0x59`, when bit 3, 4 or 5 of actor `0x01` is set.
In the retail sets those 9 bytes are nonzero in 79 of the 214 records in slots 0–7 and 123 of the 501 in slots 8–39.

**Verdict**: adopted.
Zoom has one scale, 8192 per unit: the set's prop zoom and `change zoom` write one actor word that the editor prints and parses at that scale, so `TYPESET`'s 2.5 for `0x4000` is its printer's error.
Method 7 is not a valid prop method: the mover has handlers for 0–5 only, `change method` keeps a method above 5 only on slot 0 and turns it into Free elsewhere, `STUNT.EXE` names 7 after a view, and `TYPESET`'s `general failure` is its six-name method list reading on into the finish results.
IF `+3` bits 0–3 are run state that the flight start clears; IF `+4` is read by no code found.
The stale `change` bytes are the high word of a 32-bit value the engine truncates.
The trailing word of a prop record is the next actor's first word because the loader and saver move 38 bytes from actor `0x36` of a 90-byte actor.
Of `[BK-SET-02]`, the game rebuilds bits 1, 3 and 4 of `+0x03` on load, bit 0 of `+0x02` is per-tick state, `+0x18` is an actor state word that the explosion and spawn handlers set, and `+0x35`–`+0x3D` has no reader found.

**Lives in**: [`set-events.md`](../../../research/formats/auxiliary/set-events.md) § 1 and Open questions, [`set.md`](../../../research/formats/auxiliary/set.md) § 3.1–3.3 and § 4, [`sets.md`](../../../research/stunt-exe/sets.md) § 7 and Open questions, and the [`set.ksy`](../../../research/formats/auxiliary/set.ksy) docs.
