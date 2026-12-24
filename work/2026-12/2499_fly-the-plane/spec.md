# Fly a film's plane: spec

Issue [#2499](https://github.com/neilsh/stunt-reel/issues/2499), scope [ADR 0079](../../../docs/adr/0079-the-web-player-can-fly-a-films-plane.md).
Written against `379710b`.
This replaces the plan of 2026-12-13 on the issue, whose faults were the collision inputs and where the flown pose goes in.

## What the viewer gets

While a film plays, or is paused, the viewer presses **Fly the plane** or `t`.
The film's plane is theirs, from where it is, at the speed it was going, with the camera behind it.
The other actors, the sound and the seek bar carry on with the film, which loops as it always does.
Hitting the land or the water stops the plane in an explosion; `r` starts again from the takeover, and `t` or the button goes back to the film where it now is.

| Keys while flying | Does |
|---|---|
| `W` or `↑` / `S` or `↓` | nose down / nose up |
| `A` or `←` / `D` or `→` | bank left / bank right |
| `E` / `Q` | throttle up / down |
| `R` | start again from the takeover |
| `T` | back to the film |
| drag, wheel | look round the plane, move the camera in and out |

## Which plane

The lowest actor slot whose shape at the current tick is an aircraft, an id from `0x7F00` to `0x7FFF`.
If there is none, nothing changes and the page says "There is no plane to fly at this point in the film."
In 406 corpus films, sampled along their length by a throwaway script, 269 have an aircraft in slot 0 at some point and 304 have one in any slot.

The plane is flown as it looked at the takeover: its shape, state bits and joint angles are frozen, because a film may change its slot's shape at every shot (INTRO uses four) or remove the slot.
A slot that is the film's view camera, which the film draws only as a shadow, is drawn whole while flown.

## Speed at the takeover

The distance the same slot moved over the ten ticks before, over 0.2 s.
It is unknown, and taken as 30 m/s, when the slot was missing or had another shape ten ticks earlier, or when it comes out over 150 m/s, as at a cut that moves the plane.
A plane measured under 3 m/s with no ground within 1.5 m of it, such as one parked on a deck, also gets 30 m/s.
Over the 283 films where slot 0 moves at more than 3 m/s, its median speed while it does so runs from 6 m/s (5th percentile) through 28 m/s to 77 m/s (95th).

## Flight model

[`flight-model.rs`](flight-model.rs) is the model, with its numbers.
It is rewritten from the trial's and passes the plan's checks as numbers; nobody has steered it yet, so the handling numbers are the likeliest thing to change.
In words:

- The state is a position, an attitude, a speed and a throttle, stepped once per film tick (20 ms); pause and playback speed act on it as on the film.
- Half throttle holds the *cruise* speed, which is the takeover speed kept within 20 to 80 m/s; full throttle holds 1.6 times that and none 0.4 times. CTRY's plane, at 12 m/s, is slower than the floor, so it speeds up to 20 with the keys left alone. Climbing costs speed and diving gains it, up to twice cruise.
- The stick pitches at up to 1 rad/s and rolls at up to 1.5 rad/s, less when slow. Loops and rolls work.
- A banked plane turns at `g / speed` times the height of its left wing's direction, towards the low wing. In the same films the turn went to the low wing in 7,327 of 7,484 banked samples, at a median 0.71 of that rate (quartiles 0.47 and 1.14).
- With the roll keys up the wings come level, and with the pitch keys up the nose does. Upside down it stays as it is.
- Nose down held for long flies an outside loop, as nose up held flies a loop.
- Under 0.45 of cruise it stalls: it sinks and the nose drops until it has speed again.

Local +Z is the nose, +Y up and +X the left wing, which makes left wing up a right bank.

## Ground, water and crashing

The ground is the terrain triangle nearest the plane's height, the one its shadow falls on, or sea level where the terrain has none.
Every film in the web player plays on the kit's island, so there is one source of ground in all three Shapes and all looks.
Ground is water where the terrain has no triangle, or where its painted colour is one the shader treats as water.

- Touching land gently (sinking under 3 m/s, nearly upright, nose no lower than about 6° down) starts it rolling. Anything else, and any touch of water, is a crash.
- A plane within 1.5 m of the ground at the takeover, standing or moving level, starts rolling and can take off; a standing one has its throttle shut. It may be on "water": of about 80,000 aircraft samples within 1 m of the ground, some 7% had no terrain under them, and we have no collision with the ships and piers that may hold them up. Once it has flown, water crashes it.
- Rolling at 5 m/s or more into ground that rises at more than 1 in 2 crashes; slower, it takes a steeper rise.
- A crash draws the game-style explosion, 8 m across for 48 ticks, at the point it hit, and the plane stays there. A film's own `.ALL` may hold only some of the twelve explosion pictures (CTRY's has three); in the Classic look the nearest one it has is drawn, and with none the plane only stops.

Props, buildings, ships and other actors do not stop the plane.

## Where the flown pose goes in

`FilmScene` samples the film twice for a frame: at the tick, and a tick earlier for the shadow probe and moving solids.
The flown actor replaces its slot in both samples, or joins them if the slot is gone, before anything is computed from them; matrix, light, shadow, distance, sprites and solids then follow.
The trial did this with throwaway code, and its pictures in Classic and Modern were right.
Two things do not follow by themselves:

- The film's own impact dust for the flown slot comes from the timeline and must be left out.
- The film may fade to black or grey. A flown frame uses full brightness and saturation and keeps the film's day or night.

The frame is built from the chase camera, as a chosen film camera's is, so terrain order, distances and sprites are right for it.
Between ticks the drawn pose is interpolated.

## Chase camera

It has its own placing, since Orbit keeps a fixed heading and Free does not follow, but it reuses their drag and wheel.
It sits behind the plane by five times the shape's radius, kept within 5 to 40 m, and above by 0.3 of that, looks ahead of the nose, and follows with a 0.25 s lag.
It stays 0.8 m above the ground.
It does not roll with the plane.
Drag turns it round the plane and the wheel scales the distance by 0.4 to 4, also while paused.
Going back to the film restores the camera that was chosen.

## Scenery

A film's world keeps detailed scenery only near the film's own cameras.
Flown away from them, the woods and roads are missing: at one spot 2 km from CTRY's path its world has bare fields where the island has a wood.
The trial put that right with a second world, built as though cameras also stood on a 500 m grid, 100 m up, out to 6 km from the plane.

| CTRY, open models, native release build | Film's world | With the grid |
|---|---|---|
| Load, world included | 69 ms | 203 ms |
| Props placed | 636 | 23,624 |
| Vertices | 31k | 444k |
| Building one frame on the CPU | 0.06 ms | 0.35 ms |

At the Modern look's own 32 times detail the same grid gives 120,000 props and 6.0M vertices, so a flight uses Classic's detail in every look.
With Shapes set to the film's own `.ALL` there is nothing to add, since the archive holds the shapes its film saw; in the trial the grid even lost a stretch of road there. Those flights keep the film's world.

The flight's world is built at the takeover, replaces the film's between two frames, and is taken out again at the end.
Past 6 km the scenery is only the far shapes. At 30 m/s cruise a plane at full throttle covers under 3 km a minute; the fastest, at 128 m/s, leaves the grid after about 47 s of straight flight. That is accepted for this phase.

## Limits

- No recording, handling per aircraft, cockpit, instruments, prop collision, gamepad, mouse stick or touch controls.
- Pressing Fly pauses the picture while the world builds; the bar is 1.5 s on the owner's laptop.
- Nothing here changes a frame that is not flown.
