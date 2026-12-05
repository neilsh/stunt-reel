# Journal: flying `STUNT.EXE`'s prop method handlers

## 2026-12-05 Flying the method handlers in STUNT.EXE

**Question**: what a flight of `STUNT.EXE`'s method handlers shows for `dt`, Seek's fast path, the placement clamp, and the Attach and Follow offsets with a pitched or rolled object ([#1830](https://github.com/neilsh/stunt-reel/issues/1830)).

**Method**: the ten variants in `build/flight-sets/variants.json` were written from `corpus/siarchive/Misc/Sets/BOMBING.SET` in the data root `/home/user/stunt-reel.data`, with subject S = prop slot 3 and method object O = slot 10.
SEEK1–4 set `3.method=2` with `3.speed` `0x0100`, `0x0800`, `0x2000` and `0x7FFF`.
CLAMPU and CLAMPD set `3.method=4` (Follow) with `3.speed=0x2000` and offset pitch `+0x28` `0x4000` and `0xC000`.
ATTFLAT, ATTPIT and ATTROL set `3.method=5` (Attach) with offset pitch 0, offset yaw `+0x2A` `0x4000`, distance `0x2000`, and object pitch/roll 0/0, `0x2000`/0 and 0/`0x2000`.
FOLPIT sets `3.method=4` with the same offset and distance and object pitch `0x2000`.
Each variant was flown with `mise run debug-x -- --plan tools/dosbox-x/plans/set-methods.toml --stunt-set build/flight-sets/<NAME>.SET` on DOSBox-X 2026.10.01 built from source with `cycles=max`, the unpatched retail `STUNT.EXE` with its crack stub ([`set-methods.toml`](../../../tools/dosbox-x/plans/set-methods.toml)).
The plan arms after the boot's start click: `step-h` at image `0x579D` had a 150-hit budget, `place-pre` at `0x58DF` 150, `place-post` at `0x58EB` 150 and `attach` at `0x55D0` 100.
The ten flights ended `reason=timeout`; each probe that the method reaches hit its budget (150 for `step-h`, `place-pre` and `place-post`, 100 for `attach`).
`build/flight-sets/dtlog.txt` is a SEEK4 flight with no breakpoints, flown by Opus's hand-driving script `recon.py` along the same UI path, reading DS `0x9200`–`0x922F` every 0.3 s of wall clock (`dtlog:60` after the start click).
The UI path and the click (poking the game's mouse words DS `0x91F6`/`0x91F8`, the moved flag `0x91CE`, and the button byte `0x91F4` held with the debugger's `FM` freeze, since a timer callback rewrites it each tick) were found by Opus driving the debugger link by hand, reading A000 page dumps with the palette at DS `0x9294` and the hotspot lists through DS `0x34CC`; [`stunt.py`](../../../python/stunt_reel/dbx/stunt.py) replays them.
The traces, `variants.json`, `dtlog.txt`, `analyze.py` and `recon.py` were left in `build/flight-sets/` and copied to the project thread's files under `1830-flight-tests/`; the traces are also reproducible with the commands above.
The subject is the hit's captured SI actor whose `+0x4C` method is the variant's `3.method` and whose `+0x38` method object is 10; its SI is `0x9B86` (39814), and the `attach` probe's `DS:0xB6C6` table slot 3 holds `0x9B86` and slot 10 `0x9DFC` (40444).
The other handlers that fire are the two Spot props, SI `0x9AD2` (method 3, object 0) and SI `0x9B2C` (method 3, object 10).
The figures below are the output of `build/flight-sets/analyze.py`, run with `mise exec -- uv run python build/flight-sets/analyze.py`; the lines are quoted verbatim.
One flight per variant on one build supports at most `[Bounded Observation]` by [`SPEC.md` § 2.4](../../../docs/SPEC.md#24-evidentiary-tiers--contract-anchor-system).

**Result**:

The analysis script printed these lines.

```text
== runs ==
SEEK1 run: set=SEEK1.SET build=unpatched plan=set-methods reason=timeout hits step-h=150 place-pre=150 place-post=150 attach=0
SEEK2 run: set=SEEK2.SET build=unpatched plan=set-methods reason=timeout hits step-h=150 place-pre=150 place-post=150 attach=0
SEEK3 run: set=SEEK3.SET build=unpatched plan=set-methods reason=timeout hits step-h=150 place-pre=150 place-post=150 attach=0
SEEK4 run: set=SEEK4.SET build=unpatched plan=set-methods reason=timeout hits step-h=150 place-pre=150 place-post=150 attach=0
CLAMPU run: set=CLAMPU.SET build=unpatched plan=set-methods reason=timeout hits step-h=0 place-pre=150 place-post=150 attach=0
CLAMPD run: set=CLAMPD.SET build=unpatched plan=set-methods reason=timeout hits step-h=0 place-pre=150 place-post=150 attach=0
ATTFLAT run: set=ATTFLAT.SET build=unpatched plan=set-methods reason=timeout hits step-h=0 place-pre=150 place-post=150 attach=100
ATTPIT run: set=ATTPIT.SET build=unpatched plan=set-methods reason=timeout hits step-h=0 place-pre=150 place-post=150 attach=100
ATTROL run: set=ATTROL.SET build=unpatched plan=set-methods reason=timeout hits step-h=0 place-pre=150 place-post=150 attach=100
FOLPIT run: set=FOLPIT.SET build=unpatched plan=set-methods reason=timeout hits step-h=0 place-pre=150 place-post=150 attach=0

== 1 dt ==
dtlog rows=60; 9206 resets to 0 at t=17091.367 (row 7)
dtlog reset row: 9206=0 920C=0 922A=0
dtlog last row: t=17107.313 9206=763 920C=0 922A=0
dtlog rate after reset: (763-0)/(17107.313-17091.367)=47.849 counts/wall-second
dtlog 920C distinct after reset: 0x0000=54
dtlog 922A distinct after reset: 0x0000=47 0x0001=7
dtlog 922A distinct all rows: 0x0000=49 0x0001=9 0x01CC=2
SEEK1 step-h: hits=150
  SI 0x9B86 x150 method 2 object 10 subject
  subject SI 0x9B86 x150
SEEK2 step-h: hits=150
  SI 0x9B86 x150 method 2 object 10 subject
  subject SI 0x9B86 x150
SEEK3 step-h: hits=150
  SI 0x9B86 x150 method 2 object 10 subject
  subject SI 0x9B86 x150
SEEK4 step-h: hits=150
  SI 0x9B86 x150 method 2 object 10 subject
  subject SI 0x9B86 x150
SEEK1 speed +0x3A 0x0100=256; subject step-h hits=150
SEEK1 dt counts: 0x0000=31 0x0001=48 0x0002=1 0x0004=1 0x000C=4 0x000D=29 0x000E=24 0x000F=7 0x0010=3 0x0011=2
SEEK1 (dt,DX,signed h) pairs: (0x0000,0x0000,0)=31 (0x0001,0x0000,0)=48 (0x0002,0x0000,0)=1 (0x0004,0x0000,0)=1 (0x000C,0x0001,1)=4 (0x000D,0x0001,1)=29 (0x000E,0x0001,1)=24 (0x000F,0x0001,1)=7 (0x0010,0x0002,2)=3 (0x0011,0x0002,2)=2
SEEK1 formula mismatches=0; |h|>=0x80 hits=0
SEEK1 min dt for h>=0x80: 0x800000/(32*0x0100=0x2000=8192)=1024.000000 -> 1024; observed dt 0x0000..0x0011
SEEK1 boundary: dt=1023 h=0x007F; dt=1024 h=0x0080
SEEK1 place-pre: hits=150; subject x0; non-subject SI 0x9AD2 x75 (method 3 object 0) 0x9B2C x75 (method 3 object 10)
SEEK2 speed +0x3A 0x0800=2048; subject step-h hits=150
SEEK2 dt counts: 0x0000=34 0x0001=45 0x0003=1 0x000C=4 0x000D=29 0x000E=26 0x000F=7 0x0010=3 0x0011=1
SEEK2 (dt,DX,signed h) pairs: (0x0000,0x0000,0)=34 (0x0001,0x0001,1)=45 (0x0003,0x0003,3)=1 (0x000C,0x000C,12)=4 (0x000D,0x000D,13)=29 (0x000E,0x000E,14)=26 (0x000F,0x000F,15)=7 (0x0010,0x0010,16)=3 (0x0011,0x0011,17)=1
SEEK2 formula mismatches=0; |h|>=0x80 hits=0
SEEK2 min dt for h>=0x80: 0x800000/(32*0x0800=0x10000=65536)=128.000000 -> 128; observed dt 0x0000..0x0011
SEEK2 boundary: dt=127 h=0x007F; dt=128 h=0x0080
SEEK2 place-pre: hits=150; subject x0; non-subject SI 0x9AD2 x75 (method 3 object 0) 0x9B2C x75 (method 3 object 10)
SEEK3 speed +0x3A 0x2000=8192; subject step-h hits=150
SEEK3 dt counts: 0x0000=37 0x0001=43 0x0002=2 0x000C=9 0x000D=23 0x000E=14 0x000F=14 0x0010=3 0x0011=1 0x0012=2 0x0013=1 0x0014=1
SEEK3 (dt,DX,signed h) pairs: (0x0000,0x0000,0)=37 (0x0001,0x0004,4)=43 (0x0002,0x0008,8)=2 (0x000C,0x0030,48)=9 (0x000D,0x0034,52)=23 (0x000E,0x0038,56)=14 (0x000F,0x003C,60)=14 (0x0010,0x0040,64)=3 (0x0011,0x0044,68)=1 (0x0012,0x0048,72)=2 (0x0013,0x004C,76)=1 (0x0014,0x0050,80)=1
SEEK3 formula mismatches=0; |h|>=0x80 hits=0
SEEK3 min dt for h>=0x80: 0x800000/(32*0x2000=0x40000=262144)=32.000000 -> 32; observed dt 0x0000..0x0014
SEEK3 boundary: dt=31 h=0x007C; dt=32 h=0x0080
SEEK3 place-pre: hits=150; subject x0; non-subject SI 0x9AD2 x75 (method 3 object 0) 0x9B2C x75 (method 3 object 10)
SEEK4 speed +0x3A 0x7FFF=32767; subject step-h hits=150
SEEK4 dt counts: 0x0000=32 0x0001=44 0x0004=1 0x000C=5 0x000D=33 0x000E=19 0x000F=9 0x0010=6 0x0012=1
SEEK4 (dt,DX,signed h) pairs: (0x0000,0x0000,0)=32 (0x0001,0x000F,15)=44 (0x0004,0x003F,63)=1 (0x000C,0x00BF,191)=5 (0x000D,0x00CF,207)=33 (0x000E,0x00DF,223)=19 (0x000F,0x00EF,239)=9 (0x0010,0x00FF,255)=6 (0x0012,0x011F,287)=1
SEEK4 formula mismatches=0; |h|>=0x80 hits=73
SEEK4 min dt for h>=0x80: 0x800000/(32*0x7FFF=0xFFFE0=1048544)=8.000244 -> 9; observed dt 0x0000..0x0012
SEEK4 boundary: dt=8 h=0x007F; dt=9 h=0x008F
SEEK4 smallest observed fast hit: dt=0x000C h=0x00BF (191)
SEEK4 place-pre: hits=150; subject x0; non-subject SI 0x9AD2 x75 (method 3 object 0) 0x9B2C x75 (method 3 object 10)
Seek step-h formula check: 600 hits, 0 mismatches

== 3 clamp ==
CLAMPU place-pre: hits=150
  SI 0x9AD2 x50 method 3 object 0
  SI 0x9B2C x50 method 3 object 10
  SI 0x9B86 x50 method 4 object 10 subject
  subject SI 0x9B86 x50
CLAMPU DX:AX=0x000C:0x7FE0=0x000C7FE0 signed=819168; object Y=-229376; place-post Y=0
CLAMPU offset pitch=0x4000; delta=DX:AX-object Y=1048544; unclamped>=0=True; stored0=True
CLAMPU distinct subject DX:AX=[819168]; distinct object Y=[-229376]; distinct place-post Y=[0]
CLAMPD place-pre: hits=150
  SI 0x9AD2 x50 method 3 object 0
  SI 0x9B2C x50 method 3 object 10
  SI 0x9B86 x50 method 4 object 10 subject
  subject SI 0x9B86 x50
CLAMPD DX:AX=0xFFEC:0x8040=0xFFEC8040 signed=-1277888; object Y=-229376; place-post Y=-1277888
CLAMPD offset pitch=0xC000; delta=DX:AX-object Y=-1048512; unclamped>=0=False; stored0=False
CLAMPD distinct subject DX:AX=[-1277888]; distinct object Y=[-229376]; distinct place-post Y=[-1277888]

== 4 attach vs follow ==
ATTFLAT place-pre: hits=150
  SI 0x9AD2 x50 method 3 object 0
  SI 0x9B2C x50 method 3 object 10
  SI 0x9B86 x50 method 5 object 10 subject
  subject SI 0x9B86 x50
ATTFLAT place-pre rel raw=(0, 0, 1048448) float=(0.000000,0.000000,15.998047)
ATTFLAT object r/p/y=0x0000/0x0000/0x4000; subject r/p/y=0x0000/0x0000/0x4000
ATTFLAT DX:AX=0xFFFC:0x8000 target-Y=-229376 target-Y-delta=0 place-post-Y=-229376
ATTFLAT target raw=(0, 0, 1048448) float=(0.000000,0.000000,15.998047)
ATTFLAT attach probe: hits=100; table[3]=0x9B86 table[10]=0x9DFC
ATTPIT place-pre: hits=150
  SI 0x9AD2 x50 method 3 object 0
  SI 0x9B2C x50 method 3 object 10
  SI 0x9B86 x50 method 5 object 10 subject
  subject SI 0x9B86 x50
ATTPIT place-pre rel raw=(0, 0, 1048448) float=(0.000000,0.000000,15.998047)
ATTPIT object r/p/y=0x0000/0x2000/0x4000; subject r/p/y=0x0000/0x2000/0x4000
ATTPIT DX:AX=0xFFFC:0x8000 target-Y=-229376 target-Y-delta=0 place-post-Y=-229376
ATTPIT target raw=(0, 0, 1048448) float=(0.000000,0.000000,15.998047)
ATTPIT attach probe: hits=100; table[3]=0x9B86 table[10]=0x9DFC
ATTROL place-pre: hits=150
  SI 0x9AD2 x50 method 3 object 0
  SI 0x9B2C x50 method 3 object 10
  SI 0x9B86 x50 method 5 object 10 subject
  subject SI 0x9B86 x50
ATTROL place-pre rel raw=(0, 229376, 741344) float=(0.000000,3.500000,11.312012)
ATTROL object r/p/y=0x2000/0x0000/0x4000; subject r/p/y=0x2000/0x0000/0x4000
ATTROL DX:AX=0x0007:0xCFE0 target-Y=511968 target-Y-delta=741344 place-post-Y=0
ATTROL target raw=(0, 741344, 741344) float=(0.000000,11.312012,11.312012)
ATTROL attach probe: hits=100; table[3]=0x9B86 table[10]=0x9DFC
FOLPIT place-pre: hits=150
  SI 0x9AD2 x50 method 3 object 0
  SI 0x9B2C x50 method 3 object 10
  SI 0x9B86 x50 method 4 object 10 subject
  subject SI 0x9B86 x50
FOLPIT place-pre rel raw=(0, 229376, 741408) float=(0.000000,3.500000,11.312988)
FOLPIT object r/p/y=0x0000/0x2000/0x4000; subject r/p/y=0x0000/0x2000/0x4000
FOLPIT DX:AX=0x0007:0xD040 target-Y=512064 target-Y-delta=741440 place-post-Y=0
FOLPIT target raw=(0, 741440, 741408) float=(0.000000,11.313477,11.312988)
compare Attach pitch (ATTFLAT vs ATTPIT): equal=True
compare Attach roll (ATTFLAT vs ATTROL): equal=False
compare Follow pitch (FOLPIT vs ATTFLAT): equal=False
compare Follow pitch (FOLPIT vs ATTPIT): equal=False
```

**1. `dt`.**

The 150 Seek step hits have subject SI `0x9B86`; the 150 Seek place-pre hits are 75 at SI `0x9AD2` (method 3, object 0) and 75 at SI `0x9B2C` (method 3, object 10), with 0 at the subject, so a Seek subject has no place-pre hits.
At `step-h` the subject's `dt` takes the counts above: SEEK1 0x0000=31, 0x0001=48, 0x0002=1, 0x0004=1, 0x000C=4, 0x000D=29, 0x000E=24, 0x000F=7, 0x0010=3, 0x0011=2; SEEK2 0x0000=34, 0x0001=45, 0x0003=1, 0x000C=4, 0x000D=29, 0x000E=26, 0x000F=7, 0x0010=3, 0x0011=1; SEEK3 0x0000=37, 0x0001=43, 0x0002=2, 0x000C=9, 0x000D=23, 0x000E=14, 0x000F=14, 0x0010=3, 0x0011=1, 0x0012=2, 0x0013=1, 0x0014=1; SEEK4 0x0000=32, 0x0001=44, 0x0004=1, 0x000C=5, 0x000D=33, 0x000E=19, 0x000F=9, 0x0010=6, 0x0012=1.
The unbroken SEEK4 flight shows the `9206` counter rising from 0 to 763 in 15.946 wall seconds, `47.849` counts per wall second, while `920C` stays 0 and `922A` is 0 or 1 (`0x0000=47 0x0001=7` after the reset).
So the mover's `dt` is a small integer, not the change in `9206` across the 0.3 s poll, and the `0x8CE6` writer (which would set `920C` to the previous `9206`) did not advance `920C` after the reset.
The traces do not show which writer supplies the 0 or 1 or which two events it brackets; the 0 or 1 is consistent with a per-frame delta of a counter near 48 Hz.
With the probes armed the four Seek step probes ran to their 150-hit budget and `dt` reached 0x0014 (20) at SEEK3, against 0 or 1 with no probes armed; that breakpoints lengthen the frames is likely but not measured.

**2. Seek's fast path.**

The `(dt,DX,signed h)` pairs are quoted above for SEEK1–4.
The high word of `dt·32·speed` as a signed 32-bit product equals `DX` on 600 of 600 hits, with 0 mismatches.
SEEK4 (`speed 0x7FFF`) has 73 hits with `|h| >= 0x80`, from `dt=0x000C h=0x00BF` (191) up to `dt=0x0012 h=0x011F` (287).
SEEK1, SEEK2 and SEEK3 have 0 hits with `|h| >= 0x80` at their observed `dt` (at most 0x0011, 0x0011 and 0x0014).
The smallest integer `dt` that reaches `h >= 0x80` by the formula is 1024 at speed `0x0100` (1023 gives `h=0x007F`, 1024 gives `0x0080`), 128 at `0x0800` (127 gives `0x007F`, 128 gives `0x0080`), 32 at `0x2000` (31 gives `0x007C`, 32 gives `0x0080`) and 9 at `0x7FFF` (8 gives `0x007F`, 9 gives `0x008F`).

A fresh review found that `analyze.py` computes `dt·32` as an unbounded integer, but the code's `shl ax,5` keeps 16 bits, so `dt·32` reaches the sign bit at `dt` 1024 and `imul` reads `0x8000` as −0x8000: at speed `0x0100` and `dt` 1024 the code's `h` is `0xFF80` (−0x80), not the `0x0080` quoted above, and the fast path is taken either way, so the threshold of 1024 stands.
At the observed `dt` (at most 20) `dt·32` stays below `0x8000`, so the 600 matches are unaffected.

**3. The clamp.**

CLAMPU's subject has `DX:AX=0x000C7FE0` = 819168 (+12.5) against object Y −229376 (−3.5), and place-post stores 0, so the unclamped Y was at or above 0 and was stored as 0.
CLAMPD's subject has `DX:AX=0xFFEC8040` = −1277888 (−19.5) against the same object Y, and place-post stores −1277888.
So offset pitch `0x4000` places the prop toward +Y and `0xC000` toward −Y, and the clamp catches the +Y placement.
That fits [`set.md` § 3.1](../../../research/formats/auxiliary/set.md#31-prop-record-table-exact-64-byte-stride-0x40)'s `coord_y_fixed` row, which reads up as negative Y, but the traces hold no picture, so they do not show which way is up; the row stays `[Supported Inference]`.

**4. Attach against Follow.**

The six placed variants each had 50 subject `place-pre` hits; the `attach` probe's table confirmed the subject and object pointers (slot 3 `0x9B86`, slot 10 `0x9DFC`).
At `place-pre` X and Z of this tick are stored and Y is not, so the target is X and Z from the subject actor and Y from `DX:AX`: ATTFLAT `(0,0,1048448)` (16.0 along Z), ATTPIT `(0,0,1048448)`, ATTROL `(0,741344,741344)` (11.31, 11.31) and FOLPIT `(0,741440,741408)`.
The object's yaw is `0x4000` in every variant (BOMBING.SET's slot 10); its roll/pitch are 0/0, 0/`0x2000`, `0x2000`/0 and 0/`0x2000`, and the subject's roll/pitch/yaw equal the object's in each.
ATTROL's and FOLPIT's targets have Y +511968 and +512064 (+7.8) and place-post stores 0.
Reading these with section 7.1's handlers: the offset (pitch 0, yaw `0x4000`) is a quarter turn from the object's heading, on its pitch axis, so Attach's rotation by the object's matrix leaves it under pitch (ATTPIT equals ATTFLAT) and turns it 45° under roll `0x2000` (16 × sin 45° = 11.31); Follow adds the object's pitch to the offset pitch, which turns the same offset 45° (FOLPIT).
No flight set Follow with a level object or a rolled one, nor Attach with an offset off the pitch axis.
The issue's expectation that Attach turns with pitch and roll while Follow does not is not what this offset shows: Follow turned with the object's pitch, and Attach's pitch turning is not tested by an offset on the pitch axis.

**Ruled out**:

- *Follow ignores the object's pitch*: with offset pitch 0 a Follow that ignored it would target a point level with the object, but FOLPIT's pre-clamp target is 11.31 off in Y, the offset turned 45° by the object's pitch `0x2000`.

**Left open**:

- Whether Attach turns an offset off the object's pitch axis with its pitch.
- Whether Follow ignores the object's roll.
- Whether Seek's fast path moves along the previous tick's tail orientation, as `sets.md` § 7.1 reads; the step probe captures `dt`, `DX` and the actor, not the moved position.
- Which two events the `0x6942` writer's actor words bracket.

**Lives in**: [`sets.md` § 7.1](../../../research/stunt-exe/sets.md#71-the-prop-method-handlers) and [`set.md` § 3.1](../../../research/formats/auxiliary/set.md#31-prop-record-table-exact-64-byte-stride-0x40).
