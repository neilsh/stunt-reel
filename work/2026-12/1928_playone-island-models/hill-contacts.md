# Hill and tunnel contacts (issue #1948)

What the map-contacts survey of 2026-12-06 (`map-contacts-full`, 417 films, kept out of the repo) says about the `hill` shapes of `data/open/shapes.csv`, which open models draw `solid`.

## Collision check

- 51 hill shapes are touched by some film: 37 with solid ticks (an actor box meets the game shape's own solids), 14 with only box ticks (inside the bounding box, never the solids).
- Box-only hills (0x0213, 0x02A5, 0x02A6, 0x03DA, 0x0401, 0x042A, 0x0443, 0x0445-0x0448, 0x05DE, 0x05E8, 0x05EE) are ones films fly or drive through the empty part of; as boxes they show actors inside rock.
  0x0213 (15 films) and 0x0448 (12) are the most used.
- Solid-tick hills are landed on or hit, which a box keeps.
- Follow-up: draw the box-only hills from their anchors or a lower box; not done here.

## TRAINTNL's mountain

- The train runs along `x` at z 7273 through 0x05E6 (between portals 0x05F1 and 0x05F2), at track level.
  0x05E6 had no `props.toml` row, so it drew as a solid catch-all box; it now draws as `tunnel:hill`, a ridge with the portals' bore along `x` (`yaw = 1`).
- The train's cars are under 1 m wide and 1.2 m tall; the bore is 4.8 m wide and 6 m tall, and TRAINTNL's plane (0x7F04, about 2 m span) flies through it at about 2 m.

## The 0x05E2 / 0x05E4 bore

- PART3 (community, Desperat) runs a train through 0x05E2 along `z`, at the shape's origin in `x` and about 10.6 m up on a 15 m mountain (`stuntreel film-slots`, ticks 8700-14600).
  RAID, DOGFIGHT and ACCIDENT also pass through or beside it.
- The ground-level bore guessed from pictures was wrong in height; `BORE` now spans 0.67-0.87 of the height (10-13 m), which also matches the game shape's portal in `shape-views`.
