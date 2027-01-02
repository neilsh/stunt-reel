---
title: "fix(render): the sea band at the horizon is missing in the modern look at BOZ-END3 22001"
started: 2027-01-02
issue: 3862
outcome: "The modern look draws the far sea band to PLAYONE's horizon line."
---

# fix(render): the sea band at the horizon is missing in the modern look at BOZ-END3 22001

## What was wrong

Two things, each seen on lavapipe at `boz-end3` 22001 (`[Bounded Observation]`, 2026-12-31 and 2027-01-02, trials at `0975ad3` and `170a2c0`):

- The fog took the ocean mesh to the horizon colour.
  With the fog off a strip of sea came back.
- Above that strip the gap remained.
  The eye's true horizon is at row 157 and the ocean mesh's 32 km edge shows near rows 165 to 172, while the original's sea starts at row 151: PLAYONE's sky fills with index `0xD0` below its last band edge, 1.02 degrees up ([`sky.rs`](../../../crates/stunt-render/src/sky.rs)), which the modern sky did not draw.

At `bomb` 3400 the true horizon is row 69 and land reaches it, while the original's sea spans rows 65 to 70, so filling only below the true horizon (the reviewed plan's wording) would have left no band there.
The fill therefore follows PLAYONE's edge.

## Pictures

Original, modern before (`170a2c0`), modern after, software renderer.

![boz-end3 22001](images/boz-end3-22001-sea-band.png)
![bomb 3400](images/bomb-3400-sea-band.png)
![amcrisis-ac 10847](images/amcrisis-ac-10847-sea-band.png)

## Left as is

By day our band is lighter than the original's: it keeps a quarter of the horizon colour (`FAR_SEA_KEEP`).
At `bomb` 1871 a pale line of reflected sky on the ocean mesh shows between the band and the land.
