# Edit a set in Blender

The add-on in [`tools/blender-set/`](../../tools/blender-set/) opens a `.SET` in Blender, lets you move and turn its props, and saves it back.
It reads and writes no `.SET` bytes itself: import runs `stuntreel set export-glb` ([`export-a-set.md`](export-a-set.md)), and export runs `stuntreel set dump` and `stuntreel set apply`, so every byte it does not edit comes from the original file.

## Install

```bash
mise run blender-set-zip
```

In Blender (4.2 or later), Edit > Preferences > Add-ons > Install from Disk, pick `build/stunt_set.zip` and enable "Stunt Island set (.SET)".
In its preferences set the `stuntreel` executable, the game's `RES` directory and, to see the island, its `SIDATA` directory.

## Edit

1. File > Import > Stunt Island set (.SET), and pick the set.
   Each prop is an object named `slot_NN`; one whose shape does not resolve is an empty.
   The scene remembers the source file's path.
2. Move or rotate the prop objects.
   Each prop's other fields are custom properties on its object, and the header is in the scene's `stuntreel_set` custom property; edit them there.
3. File > Export > Stunt Island set (.SET), and pick the output file.
   The add-on dumps the source set again, puts each prop object's transform and custom properties into that dump, and runs `stuntreel set apply` from the source file, which writes only the fields that differ.

Import stores each prop object's transform in its `_stuntreel_import` custom property; export writes a prop's position only on the axes you moved from it (by more than 0.1 mm), and its roll, pitch and yaw only when you turned it, so a set saved untouched, its events included, is byte-identical to its source.
An object without that property, from an import by an older add-on, is compared with its source record instead, within the larger of 0.1 mm and 8·2⁻²³ times each coordinate's size (about 1 cm at 10 km), the single-precision rounding it picks up.
A turned prop's angles are rounded to the game's 16-unit angle steps.
Deleting or adding objects does not add or remove props.

## Edit the events

The 3D viewport's sidebar (N) has a **Stunt Set** tab listing the set's events, filled at import.
A scene imported by an add-on older than the panel has an empty list, and export leaves its events as the source set has them; import the set again to edit them.
Add or remove events there, up to 64; export writes the list in order, so removing one renumbers the events after it, and an `event #N has happened` test does not follow.
For the active event, set One Shot, the IF condition, two AND qualifiers and eight THEN actions, each from a dropdown, with the operands that clause takes under it: objects by slot, times in seconds (at most 655.34 s, the longest time the game prints right), speeds in mph, the time of day as minutes after midnight, finish results and `change` properties by name.
The vocabulary comes from `stuntreel set vocab --json`, which import runs; it is the one table of the types and operands in [`set-events.md`](../../research/formats/auxiliary/set-events.md), in [`set_vocab.rs`](../../crates/stunt-core/src/set_vocab.rs).
A code outside it shows as `raw N` and is kept.

The panel stores each event's raw fields, so a value you do not touch is written back as it was, except IF `+4`, which the panel does not show and which stays with the event's position in the list when an earlier event is removed (0 in every retail record); and one you edit is stored at the nearest step of its field (1/50 s for times).
Changing a clause's type sets its operand bytes to 0; what the original editor does there was not read.
A `change` value is a raw 32-bit integer, shown with its value in the property's units beside it.
Sounds are numbers.

## Test

A cloud session installs Ubuntu's Blender 4.0 through [`.claude/cloud-setup.sh`](../../.claude/cloud-setup.sh), so `blender -b --python <script>` runs there; the add-on imported, exported and round-tripped retail and community sets byte for byte on it, although the add-on's stated minimum is 4.2.
For the sidebar, run `LIBGL_ALWAYS_SOFTWARE=1 xvfb-run -a blender` and capture the display with ImageMagick's `import -window root`.

`tests/test_blender_set.py` tests the conversions in [`convert.py`](../../tools/blender-set/stunt_set/convert.py) and the rule logic in [`rules.py`](../../tools/blender-set/stunt_set/rules.py) without Blender; its round-trip test runs only when `blender` and `stuntreel` are on `PATH`.
