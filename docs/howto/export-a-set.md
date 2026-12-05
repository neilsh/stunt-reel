# Export a set to glTF

`stuntreel set export-glb` writes a `.SET` as a binary glTF (`.glb`): the island plus one node per stored prop, named `slot_NN`.
The exporter does not create the output directory:

```bash
mkdir -p build/gltf_output
cargo run -p stunt-cli -- set export-glb <in.set> --res "<game>/RES" \
    --sidata "<data root>/corpus/siarchive/Developer/FreeFlight/SIDATA" --out build/gltf_output/set.glb
```

A prop record is in DOS axes, as a film slot is ([`set.md` § 3.8](../../research/formats/auxiliary/set.md#38-editor-to-world-coordinate-conversion-i1)), so each prop is placed and turned as a film actor is: its position maps as `(-x, -y, z)` and its roll, pitch and yaw go through the film path's rotation.
Its node's `extras` are its `set dump` object plus `stuntreel_slot`.
The scene's `extras.stuntreel_set` holds the header, the events and the source file's SHA-256.
A prop whose shape does not resolve from `--res` is an empty node and a warning; without `--sidata` there is no island.
To validate or render the file without a GPU, see [`check-a-glb-without-a-gpu.md`](check-a-glb-without-a-gpu.md).
