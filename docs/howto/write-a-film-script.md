# Write a film script

This makes a short film from a TOML script, looks at it, and changes it.
The rules of the script are in [the film script format](../film-script.md), and no copy of the game is needed.
Run the commands from the checkout.

```bash
mise run public-assets -- fetch   # the kit island, for stills that show the scenery
mkdir -p build/scratch/barn
```

## 1. Describe the film

Say what happens, when, and what each camera sees, before writing anything.
The example here is "Barn run":

* a Sopwith Camel dives at a tow truck for eight seconds;
* one camera chases the plane, and from 3 s another watches the truck from beside it;
* the plane fires from 3.5 s, and the truck blows up at 5.5 s.

## 2. Find the models and sounds

```bash
cargo run --release -p stunt-cli -- script list models
cargo run --release -p stunt-cli -- script list sounds
```

Search the output for a word, such as `Camel` or `Explosion`, and copy the name and the id into `cast` or `sounds`.

The sizes printed with the models matter.
The aircraft and truck here are smaller than life: the Camel is 2.8 m wide and 2 m long.
A camera a few metres from it fills the view as intended, and one 100 m away sees a speck.

## 3. Write the script

```bash
cp tests/fixtures/film_script_barn_run.toml build/scratch/barn/barn.toml
```

[The example](../../tests/fixtures/film_script_barn_run.toml) is the finished script; read it from the top:

* `places` and the scene's `origin` put its positions near one spot, so they stay small numbers;
* `marks` names the moment of the hit, which the gun, the explosion, the sound and the truck's `leave` all use;
* `cuts` says which camera is on from when;
* the plane flies a `path` of `[t, east, north, up]` rows, and the truck stands `at` a point;
* the chase camera has `follow` and `watch`, so it needs no positions of its own.

A TOML editor that reads JSON Schema completes and checks the script when its first line names [the schema](../../crates/stunt-script/schema/film-script.schema.json), by a path from the script's folder.
Taplo, which VS Code's Even Better TOML uses, and Tombi both read this line:

```toml
#:schema ../../../crates/stunt-script/schema/film-script.schema.json
```

The schema knows the fields and their types.
`script check` also knows the values, names and times, so run it whatever the editor says.

## 4. Check and build

```bash
cargo run --release -p stunt-cli -- script check build/scratch/barn/barn.toml
cargo run --release -p stunt-cli -- script build build/scratch/barn/barn.toml -o build/scratch/barn/barn.flm
```

Both print one warning for this script, that the `wide` camera watches the truck after it has left.
It is meant: the camera holds its aim on the explosion.
An error says where it is, by line or by scene and field, and nothing is written.

## 5. Look at it

Stills at chosen ticks, at 50 ticks a second, so these are 2 s, 4 s and 6 s:

```bash
cargo run --release -p stunt-cli -- build/scratch/barn/barn.flm --look modern --at-ticks 100,200,300 --out-dir build/scratch/barn/stills
```

The whole film as a video:

```bash
cargo run --release -p stunt-cli -- build/scratch/barn/barn.flm --look modern --headless --video build/scratch/barn/barn.mp4
```

The video is silent, because the sounds are the game's: add `--game <folder>` to hear them.
Without the kit, add `--open-models`, which draws the film on a plainer island.
[Render a film](render-a-film.md) has the other ways to watch it.

## 6. Change it

Move the hit a second later by changing the one mark:

```toml
marks = { hit = 6.5 }
```

The last bullet, the explosion, the bang and the truck's departure all move with it.
This example's path rows are written in seconds, so they do not move with the mark: to change when the plane arrives, edit its rows.
Build again, then render tick 300 again: the truck is still there.

```bash
cargo run --release -p stunt-cli -- script build build/scratch/barn/barn.toml -o build/scratch/barn/barn.flm
cargo run --release -p stunt-cli -- build/scratch/barn/barn.flm --look modern --at-ticks 300 --out-dir build/scratch/barn/stills
```

## Start from an existing film

```bash
cargo run --release -p stunt-cli -- script export build/scratch/barn/barn.flm -o build/scratch/barn/exported.toml
```

`script export` writes a script from a film ([what it keeps, and what it refuses](../film-script.md#exporting)).
A script exported from a game or community film is that film's content, so do not commit or publish it.
