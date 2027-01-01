# Journal: ZLINETO marks lit with their face (#3918)

## 2027-01-01: a line that only touches a face's bounds is not on it

- **Question**: whether the host rule of the [issue's plan](https://github.com/neilsh/stunt-reel/issues/3918) (the line in the face's plane, their bounds overlapping) lights only marks.
- **Method**: `main` `182119f` against the change, Ubuntu 24.04 lavapipe, 320x200, `--software-only --look modern`; the seven reference films at every 100th tick from 50 to 7950.
- **Result**: under the overlap rule, `LOCATION`'s pier legs at tick 4150, which hang below the deck and lie in the plane of its side face, drew nearly black where the capture shows them lighter than the deck's side.
  Requiring the face's bounds to hold both ends of the line leaves them as they were.
- **Verdict**: confirmed on that frame; the decoder requires both ends within the face's bounds.
- **Lives in**: [`docs/modern-look.md`](../../../docs/modern-look.md#lighting-and-fog).

## 2027-01-01: lines on world props stay lit too

- **Question**: the [plan review on the issue](https://github.com/neilsh/stunt-reel/issues/3918) left open whether lines on world props look better lit, or only actors' should be (its Option B).
- **Method**: as above, with each changed crop beside its capture.
- **Result**: on a building's wall at `LOCATION` tick 2949 the capture draws its window lines a little darker than the wall; before, they were bright dashes on a dark wall, and after, they are a little darker than the wall, and faint.
  Window lines at ticks 3653 and 4545 and the window frames of `TRAINTNL`'s train also dim.
- **Verdict**: kept its Option A, lines on actors and on world props.
- **Lives in**: [`docs/modern-look.md`](../../../docs/modern-look.md#lighting-and-fog).

## 2027-01-01: the reported frames

![ufoact2-part02b tick 1696: original, before, after](images/ufoact2-part02b-1696-hull.png)

- **Result**: the panel and door outlines on the hull draw clearly darker than the hull, as the capture has them.
  The "27" beside the door is lit with its wall, so it is dimmer than before.
  Mode 13h's `frames`, `layers`, `palettes` and `shapes` dumps are byte-identical at this frame, `amcrisis-ac` 10847 and `egalloc-egalloc6` 3137.

![amcrisis-ac tick 10901: original, before, after](images/amcrisis-ac-10901-face.png)

- **Result**: the nose and mouth lines draw darker than the face, as the capture has them; before, they were lighter.
  The picture is at tick 10901, the captured frame nearest 10847.

## 2027-01-01: the third example, the control renders and the diagnostic look

- **Question**: whether `egalloc-egalloc6` 3137's mouth line, which the triage comment names, is the same fault; whether the change shows without cel shading, as the issue asks; and whether any other look moves.
- **Method**: as above at the three reported ticks, `--look modern --no-cel` and `--look diagnostic`; review at `f77477f` found the diagnostic look shading lit lines like their face, fixed here before these renders.
- **Result**: at `egalloc-egalloc6` 3137 the mouth and brow lines drew lighter than the face before and darker than it after, faintly.
  Under `--no-cel` the lines of all three frames darken as under cel shading (895, 67 and 84 pixels change).
  The diagnostic renders of the three frames are pixel-identical to `182119f`'s.
- **Verdict**: confirmed: the same fault, and only the modern look moves.
- **Lives in**: [`docs/modern-look.md`](../../../docs/modern-look.md#lighting-and-fog).
