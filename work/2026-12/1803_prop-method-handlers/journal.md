# Journal: `STUNT.EXE`'s prop method handlers

## 2026-12-05: the six prop method handlers in STUNT.EXE

**Question**: which actor fields each prop method handler behind the per-tick mover reads and writes, in what order and in what units ([#1803](https://github.com/neilsh/stunt-reel/issues/1803)).

**Method**: static disassembly of the unpacked unpatched `NEV_001/STUNT.EXE` with `mise run re-tool -- disasm --image <data root>/builds/unpatched/NEV_001/STUNT.EXE <start> <end>` over `0x5512`–`0x58FF`, the shared routines it calls and their writers and readers.
A first draft was written by a DeepSeek model and every item below was checked against the disassembly by Claude Opus; the mover's prelude (`0x5512`–`0x5561`) and the placement clamp (`0x58D7`–`0x58EB`) were re-read for this entry.
No DOSBox-X or `TYPESET` run was made: the cloud session has neither.

**Result**:

Image offsets are into the unpacked unpatched `NEV_001/STUNT.EXE`.
DS is DGROUP paragraph `0x1486`.
`SI` is the 90-byte (`0x5A`) actor of the prop being moved, and `DI` is the method-object actor.
Actor `0x36..0x5B` is record `+0x1A..+0x3F` (actor = record + `0x1C`).
Actor `0x00..0x17` is record `+0x02..+0x19` (loader `0xCD61`).
Every item below was read from the disassembly unless it is marked *guess*.

*Dispatch.*

- `0x69EA` sets actor `+0x00` bit 0 (moved) and copies the 6 words at `+0x04` to `+0x24`.
  If bit 7 is set it jumps to `0x942A`.
  Otherwise it does `jmp [si+30h]`.
- `+0x30 = 0x5512` is stored at `0x37F0`, `0x5F0B`, `0xBEA1`, `0xCD82` and `0xCFEE`.
- `0x5512` runs the pre-dispatch steps in this order.
  Each step is skipped if its rate word is 0, and each multiplies by `DS:0x922A` (unsigned `mul`, low word kept, wrapping):
  1. `+0x10 += +0x3E * dt`
  2. `+0x44 += +0x48 * dt`
  3. `+0x46 += +0x4A * dt`
  4. `+0x3A += (+0x4E * dt) >> 4` (`sar`)
- It then does `jmp word [2CA6h + 2*(+0x4C word)]`, with no range check.
- `DS:0x922A` has two writers, found with `mise run re-tool -- xref 0x922A --image <STUNT.EXE> --code-end 0x10000`: `0x6942`, as `[si+0Eh] - [si+12h]`, after which `[si+12h]` takes the old `[si+0Eh]`; and `0x8CE6`, in `0x8CD9` (reached from `0x1105`), as `[9206h] - [920Ch]`, after which `[920Ch]` takes the old `[9206h]`.
  Which runs last before the mover was not read.
  *Guess*: both are a delta of a tick counter, the second of a global one.
  The xref finds 57 references; the mover's own readers are `0x5519`, `0x5527`, `0x5535`, `0x5543`, `0x5676`, `0x5684` and `0x5794`, and `0x13BC` is one of the others.

| DS | Word | Method | Entry |
|---|---|---|---|
| `0x2CA6` | `0x5556` | Face | `0x5556..0x5561` |
| `0x2CA8` | `0x556E` | Free | `0x556E..0x557B` |
| `0x2CAA` | `0x5562` | Seek | `0x5562..0x556D`, falls into Free |
| `0x2CAC` | `0x557C` | Spot | `0x557C..0x5583`; body `0x580F..0x589D` |
| `0x2CAE` | `0x5584` | Follow | `0x5584..0x55CF` |
| `0x2CB0` | `0x55D0` | Attach | `0x55D0..0x5654`; `0x55F0..0x5604` is shared with Follow |
| `0x2CB2`, `0x2CB4` | `0`, `0` in the image | none | `0x2CB4` is the weapon count (sets.md § 7) |

*Shared routines.*

- **`0x5655`, the tail.**
  If `+0x00` bit 2 is set, it runs `0x568C` (autozoom).
  Then, if `+0x00` bit 1 is set, it calls `0x570F(+0x36)`, sets `+0x14 = cx` and `+0x12 = ax`, and returns.
  Otherwise it does `+0x12 += +0x40*dt` and `+0x14 += +0x42*dt`.
- **`0x568C`, autozoom.**
  It works from the distance to actor `[B6C6 + 2*(+0x36)]`, using its position as it stands, with no step.
  The value is floored at `0x2000` on the shift-right path and saturates at `0xFFFF`.
  It is capped at `+0x3C`, then stored at `DS:0xB716 + bx`; `bx` comes from the caller of the mover.
- **`0x570F(ax = slot)`.**
  It steps the object through `0x69EA` if its moved bit is clear.
  It computes the 32-bit delta object − self over `+0x04/+0x08/+0x0C` and returns pitch in `ax` and yaw in `cx`.
- **`0x578E(bp = pitch, bx = yaw)`.**
  It returns if `+0x3A == 0`.
  It computes `S = imul((dt<<5), +0x3A)`, a 32-bit value.
  - Slow path (`-0x80 < S.hi < 0x80`): `k = S >> 8` (16-bit), `dir = 0x05D2(bp, bx)`, then `pos[i] += sext((dir[i]*k) >> 8)`.
  - Fast path (`0x57E5`): it **reloads `bp = +0x12`, `bx = +0x14`**, then `pos[i] += dir[i] * (S >> 16)`.
- **The `0x05D2` result** is `ax`/`bx`/`cx`, which go to X `+0x04`, Y `+0x08` and Z `+0x0C` (each 32-bit).
- **`0x589E` placement.**
  `self.X = obj.X + sext((ax*d) >> 8)`, `self.Z = obj.Z + sext((cx*d) >> 8)` and `self.Y = obj.Y + sext((bx*d) >> 8)`, where `d = +0x3A`.
  **If the Y result is ≥ 0, Y is set to 0**: `js 58E5h` skips the clear, so Y is clamped to `<= 0`.
- **`0x58EC` zoom.**
  `dx <<= 3`.
  If `dx >= 0`, `[B716+bx] -= dx`, floored at `0x0800`.
  Otherwise `[B716+bx] += |dx|`, saturating at `0xFFFF`.
- **`0F59:04E5`** (image `0xFA75`) switches DS to `0x218B` and shifts each angle right by 4 (4096 steps).
  It reads tables at `0x19AA` and `0x21AA`, which are 1024 words apart.
  *Guess*: these are sine and cosine with a quarter-turn offset.
  It writes 9 words at `[di+0..+0x10]` (a 3x3 matrix).
  `0F59:06B0` multiplies by that matrix.

*Per handler.*

- **Face.**
  `0x5655` runs first.
  Then `0x578E(+0x12, +0x14)`, so the prop moves along its own pitch/yaw after they are animated or watch-aimed.
- **Free.**
  `push bx` saves `bx`, then `0x578E(+0x44, +0x46)`, then `0x5655`.
  On the slow path it moves along its heading.
  On the fast path it moves along `+0x12/+0x14` (from the previous tick's tail).
- **Seek.**
  It calls `0x570F(+0x38)`, sets `+0x46 = cx` and `+0x44 = ax`, then runs Free's body.
  Its heading animations `+0x48/+0x4A` are overwritten each tick.
  The same fast-path caveat applies.
- **Spot.**
  `0x580F` runs, then `0x5655`.
  1. If `DS:0x91D5 != 0`, it reads input from `0x67AA`: `bx`/`dx` from `xchg` with 0 on `DS:0x91FA/0x91FC`, and `al = [91F4h] & 3`, also stored to `0x91F5`.
     - Bit 0: `+0x3A += dx`; if the result is negative, it is set to 0.
     - Bit 1: zoom through `0x58EC`, using the caller's `bx`.
     - Otherwise: `+0x46 += bx<<3` and `+0x44 += dx<<3`.
     `0x91D5` is written at `0x3781`, `0x3956`, `0x3A1D`, `0x3A33`, `0x3A4B` (`0xFF`) and `0x3A97`, and read at `0x4FD2`.
  2. It steps the object at `+0x38`.
  3. It sets `self+0x10` from the object's roll `r`.
     If `-0x4000 < r <= 0x4000` the value is `r >> 1`; otherwise it is `(0x8000 - r) >> 1`.
  4. It sets `yaw = obj+0x14 + self+0x46` and `pitch = self+0x44 + (obj+0x12 >> 1)`.
     If the pitch, taken as unsigned, is `< 0x4000` or `>= 0xC000`, it adds `0x8000` to the yaw.
  5. It calls `0x05D2`, negates the result, and places through `0x589E`.
- **Follow.**
  It steps the object at `+0x38`.
  If `+0x3A == 0`, it copies the object's 9 words `+0x04..+0x15` (position and orientation) to self and returns.
  Otherwise it copies the object's `+0x10/+0x12/+0x14` to self.
  It then computes `dir = −0x05D2(pitch = obj pitch + self+0x44, yaw = obj yaw + self+0x46)` and places through `0x589E`.
  It doesn't call `0x5655`.
- **Attach.**
  The object step and the zero-distance copy are the same as Follow.
  Otherwise it copies the object's orientation and builds the matrix with `0x04E5(bx = roll, bp = pitch, si = yaw)` into `DS:0x80D2`.
  It computes `v = −0x05D2(self+0x44, self+0x46)` and rotates it with `0x06B0` by the matrix at `0x80D2`.
  It takes bits 15..30 of each 32-bit result, using `shl`/`rcl` and keeping the high word.
  It then places through `0x589E`.
  It doesn't call `0x5655`.
- **Effects of the order.**
  - `+0x40/+0x42` and the watch and autozoom bits matter only for Face, Free, Seek and Spot.
  - The roll animation `+0x3E` is overwritten in Follow, in Attach on the nonzero path, and in Spot (which sets `+0x10` at `0x5870`).
  - The acceleration `+0x4E` acts on `+0x3A` for every method.

**Left open**: the flip experiments below need DOSBox-X and `TYPESET`, so they wait for a local run.

*Fields a TYPESET flip experiment should test.*

- **Seek.**
  - Record `+0x1C` (actor `0x38`): the target object.
  - `+0x1E` (`0x3A`): set it to 0, to a small value, and to a value large enough to take the fast path.
    The fast path needs `S >= 0x800000` or `S <= -0x7F0001` (`S = dt*32*speed`; the slow path is `-0x80 < S.hi < 0x80`).
  - `+0x28/+0x2A` (`0x44/0x46`) and `+0x2C/+0x2E` (`0x48/0x4A`): expect no effect.
  - `+0x32` (`0x4E`): the speed should ramp.
  - `+0x24/+0x26` (`0x40/0x42`) and the watch bit: expect no effect on the path on the slow path, but an effect on the fast path.
- **Follow.**
  - `+0x1C`: the target object.
  - `+0x1E`: 0 should copy the pose exactly; nonzero should place at that distance.
  - `+0x28/+0x2A` (`0x44/0x46`): world-angle offsets.
  - `+0x2C/+0x2E`: the offsets should drift.
  - `+0x32`: the distance should ramp.
  - Expect no effect from `+0x22..+0x27`, the watch and autozoom bits, `+0x1A` (`0x36`) or `+0x20` (`0x3C`).
  - Check that altitude is clamped when the placed Y would be `>= 0` (it is set to 0, so Y `<= 0`).
- **Attach.**
  - Use the same fields as Follow.
  - Give the object a nonzero pitch or roll: Attach's offsets rotate with the object, and Follow's don't.
  - Give the object zero orientation: the two should then coincide (*guess*: assumes `0x04E5` gives the identity matrix at zero angles).

**Next**: run these flips on a local machine and record them under a new dated heading.

## 2026-12-05: TYPESET byte flips on Seek, Follow and Attach props

**Question**: which record bytes `TYPESET` prints for a Seek, Follow or Attach prop, and whether they match the fields the handlers above read ([#1803](https://github.com/neilsh/stunt-reel/issues/1803)).

**Method**: `BOMBING.SET` has no Seek, Follow or Attach prop, so three copies were made with slot 1's (prop #2, the Spot prop "Spotter Plane") method byte `+0x30` (file offset `0x107`) set to `2`, `4` and `5`.
Each copy was swept with `mise run typeset-flip -- --set <copy> --slots 1 --offsets 0x1A-0x33 --bits "" --out build/tf-<method>` on DOSBox-X 2026.10.01, every single-bit flip and the `0x00` and `0xFF` fills of each byte: 243, 243 and 244 variants; each run's summary line reported 0 with no dump.
`--bits ""` was needed: with the default bits the sweep stops with `too many values to unpack (expected 1, got 2)`, because `stuntreel set edit` now writes a cleared bit 0 of `+0x02`, or a cleared bit 1, 3 or 4 of `+0x03`, to two file offsets (`0xD5` and `0xD9`, `0xD6` and `0xDA` for this slot).
No flight was run: no `mise` task drives `STUNT.EXE` through a flight from a set.

**Result**:

| Bytes | Seek prints | Follow and Attach print |
|---|---|---|
| `+0x1A`–`+0x1B` | Watch Object | Watch Object |
| `+0x1C`–`+0x1D` | Method Object | Method Object |
| `+0x1E`–`+0x1F` | Speed (680 for the word that prints Distance 160) | Distance |
| `+0x20`–`+0x21` | Zoom | Zoom |
| `+0x22`–`+0x27` | nothing | nothing |
| `+0x28`–`+0x2B` | nothing | Offset Pitch, Offset Yaw |
| `+0x2C`–`+0x2F` | nothing | Offset Pitch Anim, Offset Yaw Anim |
| `+0x30`–`+0x31` | method word | method word |
| `+0x32`–`+0x33` | Acceleration | Distance Anim |

- The base dumps print N/S, E/W and Altitude for Seek, from bytes outside the sweep, and no position for Follow or Attach.
- Seek prints no heading or heading anim, which matches the handler overwriting actor `0x44`/`0x46` each tick and leaving actor `0x48`/`0x4A` without effect.
- Follow and Attach print the same lines from the same bytes; `TYPESET` does not tell them apart except by the method name.
- No Seek, Follow or Attach dump prints `+0x22`–`+0x27`.
  For Follow and Attach that matches the handlers, which skip the tail that steps actor `0x40`/`0x42` and overwrite the roll the roll anim steps.
  For Seek it does not: Seek runs the tail and keeps its roll, so by the disassembly its roll anim (`+0x22`) acts in flight, and its pitch and yaw anims (`+0x24`–`+0x27`) act while Watch is off, although `TYPESET` prints none of them.
- *Ruled out*, for these dumps (prop #2, Watch on): that `TYPESET` prints a Seek prop's offsets or heading, or a Follow or Attach prop's speed, from `+0x28`–`+0x2F`.

**Left open**: the in-flight half of the flip list above (fast-path speed, the Y clamp, Attach's rotation with a pitched or rolled object) needs a flight in `STUNT.EXE`, which no task here runs.

**Next**: a task that flies a set in DOSBox-X and logs a prop's position would answer it.
