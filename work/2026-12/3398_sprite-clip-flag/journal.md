# Journal

## 2026-12-24: The sprite clip flag

**Question.**
Does skipping a sprite whose centre `PLAYONE`'s clip flag rejects remove the explosion that fills the view on `britain-bob1`, without costing a frame?

**Method.**
The rule is the one [`sod-animate.md` § 1](../../../research/playone-exe/sod-animate.md) reads at `0xA9E9` and `0x9D3A`.
One binary at `9cade5f` with the test behind [`switches/DBG_CLIP.diff`](switches/DBG_CLIP.diff) (0 is before, 1 is after), on lavapipe at 320x200:
`mise run batch-parity -- --films britain-bob1,britain-bob2 --stages render,score --rerun render --software-only`, once per value,
and `mise run sweep -- --var DBG_CLIP=0,1 --track evidence` over the reference films.
For the shapes that draw sprites: every chunk starting `0C 00` in the data root's `.ALL` archives, deduplicated by MD5, traced with `stuntreel sod-trace`; the bounding size is header bytes 2 and 3.

**Result.**

| `britain-bob1` page | Tick | `index_agreement` before | After |
|---|---|---|---|
| 197 | 2168 | 0.963 | 0.963 |
| 198 | 2180 | 0.122 | 0.948 |
| 199 | 2190 | 0.153 | 0.947 |
| 200 | 2202 | 0.909 | 0.909 |

Capture, before, after: [tick 2180](images/britain-bob1-2180-sprite.png), [tick 2190](images/britain-bob1-2190-sprite.png).
At those ticks the explosion of actor 5 sits 0.33 m in front of the eye plane, far right of and below the view ([the plan](https://github.com/neilsh/stunt-reel/issues/3398)), so a test of the depth alone does not remove it.

Community films ([`community-means.csv`](community-means.csv)), mean SSIM over scored frames:
`britain-bob1` 0.9393 to 0.9398 (2 frames change, both up), `britain-bob2` 0.9196 to 0.9199 (12 change, all up, 9 of them by more than 0.005).

The mean mask IoU falls on `britain-bob2`, 0.8962 to 0.8959, almost all of it at tick 7437 (0.976 to 0.578), where SSIM rises from 0.859 to 0.978 and `index_agreement` from 0.628 to 0.987.
The capture's background there is palette index 224, which the scorer counts as sky only by position, so the explosion we drew over it had counted as overlap.
`britain-bob1`'s mean IoU rises from 0.8341 to 0.8344.

Sprite shapes: 3,432 distinct shapes, 20 of which draw sprites, listed in [`sprite-shapes.csv`](sprite-shapes.csv); the lowest ratio of bounding size to largest sprite is 1.74 (`0x7E49`).

Reference films ([`sweeps/sprite-clip-flag.toml`](sweeps/sprite-clip-flag.toml)): all seven score the same, and the winner line is `winner: none adopts (best DBG_CLIP=1: no film rises)`.

The modern look, with `--explosions cels --smoke cels`, renders byte-identical stills at `britain-bob1` ticks 2168, 2179, 2190 and 2201.

**Verdict.**
Adopted on the `PLAYONE` rule and the community films, although the sweep's evidence track wants a reference film to rise and none moves; [`#3381`](../3381_straight-down-camera/journal.md) was adopted the same way.

**Lives in:** [`sod-animate.md` § 4](../../../research/playone-exe/sod-animate.md#4-rust-mapping).
