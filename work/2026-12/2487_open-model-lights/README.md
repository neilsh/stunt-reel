---
title: "Open-model meshes cannot mark a night-lit face or place a lamp"
started: 2026-12-12
issue: 2487
outcome: "Open-model meshes carry always-lit lamps drawn as OP_DOT quads, and 213/214 faces keep no true colour so they light at night; no generator emits lights yet (#2488 does)."
---

# Open-model meshes cannot mark a night-lit face or place a lamp

Sub-issue A of tracker #2485.

- [`journal.md`](journal.md): the stock shapes' dot colours behind `LAMP_ENTRIES`.
- [`dot_census.rs`](dot_census.rs), [`dot-census.txt`](dot-census.txt): the census and its output.

## Handoff to #2488

- A generator adds a lamp with `OpenModelMesh::lamps` (or `stunt_gen::Model::lamp`), in `LAMP_ENTRIES` (216-223) as a rule; paint night windows in `NIGHT_FACE_ENTRIES` (213/214) and check `is_night_face`.
- A lamp lying exactly on a prop's ground plane is baked with the ground triangles (`lies_flat` in `world/mesh.rs`); lift runway lamps a little above it.
