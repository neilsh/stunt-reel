# Edit a set in Blender

The add-on in [`tools/blender-set/`](../../tools/blender-set/) opens a `.SET` in Blender, lets you move and turn its props, and saves it back.
It reads and writes nothing itself: import runs `stuntreel set export-glb` ([`export-a-set.md`](export-a-set.md)), and export runs `stuntreel set dump` and `stuntreel set apply`, so every byte it does not edit comes from the original file.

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
   The add-on dumps the source set again, writes into it only the fields you changed, and runs `stuntreel set apply` from the source file.

A prop's position is written only on the axes you moved (by more than 0.1 mm), and its roll, pitch and yaw only when you turned it, so a set saved untouched is byte-identical to its source.
A turned prop's angles are rounded to the game's 16-unit angle steps.
Deleting or adding objects does not add or remove props.

## Test

`tests/test_blender_set.py` tests the conversions in [`convert.py`](../../tools/blender-set/stunt_set/convert.py) without Blender; its round-trip test runs only when `blender` and `stuntreel` are on `PATH`.
