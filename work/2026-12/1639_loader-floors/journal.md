# Journal: The vertex loaders' floors and the props' column lean

## 2026-12-02: The column lean on `main` after #1587

- **Question**: how far props and actors still lean a column left of the capture once #1587 draws each shape with its expected floors ([`prop-shape-loss.md` § 5](../../../research/parity/drawing/prop-shape-loss.md#5-a-column-lean-on-props-and-actors-left-by-the-camera-blend) quotes `fad9ca3`, before it).
- **Method**: `main` `33c2e1d`, cloud lavapipe; `mise run parity -- --films bomb,ctry,location` (SSIM 0.9658, 0.9722, 0.9480, each `expected/lavapipe.toml`'s to seven places), then #1563's [`frame_bias.py`](../1563_prop-edge-columns/frame_bias.py) per film for props and actors, summed by #1577's [`fbsum.py`](../1577_column-lean-offset/fbsum.py) ([`raw/lean-main.txt`](raw/lean-main.txt)).
- **Result**: prop edges whose capture edge lies a column left outnumber those a column right 1.52, 2.54 and 1.59 to 1 on `bomb`, `ctry` and `location` (1.61, 2.69, 1.70 on `fad9ca3`), actor edges 1.76, 1.85 and 1.40 (1.94, 2.02, 2.13); 86%, 76% and 77% of prop edges are in place.
- **Verdict**: control.
  The lean is smaller than on `fad9ca3` but still left on every film and layer.
- **Lives in**: [`prop-shape-loss.md` § 5](../../../research/parity/drawing/prop-shape-loss.md#5-a-column-lean-on-props-and-actors-left-by-the-camera-blend).

## 2026-12-02: How the vertex loaders round

- **Question**: how `OP_VECTORS`, the `OP_IPG` cube and quads and `OP_TAP` round the registers they load, which #1587's `SodVertex::floor_bias` counts from 0 ([`sod-vm.md` § Vector Accumulator](../../../research/playone-exe/sod-vm.md#vector-accumulator)).
- **Method**: `mise run re-tool -- disasm` on the unpacked load image (`mise run unlzexe`) over `0x9C51..0x9CDD` (`OP_VECTORS`), `0xB275..0xB41E` (cube), `0xB41E..0xB4B5` (ground quad, type 2), `0xB4B5..0xB54C` (vertical quad, type 8) and `0xAD88..0xADF8` (`OP_TAP`).
- **Result**:
  - `OP_VECTORS` multiplies each stream word by a Q15 row of `0x808A` (`imul`), sums the three 32-bit products exactly (`add`/`adc`), keeps the high word `DX` and shifts it right arithmetically by `work:0x806F` (`sar dx, cl` at `0x9C7C`, `0x9CA3`, `0x9CCA`): the register word is `floor(Σ / 2^(16+s))`, about half a unit below the exact value.
  - The cube pushes the nine 32-bit products, then for corners 0..3 sums three exactly, keeps the high word and `sar`s it (`0xB2E7` and the eleven like it), stores it and stores its negation as the opposite corner (`neg ax` at `0xB2EA`, `mov [di+46h], ax`; `[di+16h]` for corners 2 and 3): corners 4..7 are `−floor(·)`, a ceiling of their own exact value.
  - The ground quad keeps each product's high word apart (`mov si, dx` at `0xB435`), takes their difference for corner 0 and their sum for corner 1 (`sub si, dx` at `0xB43F`, `add ax, dx` at `0xB44D`), `sar`s each and stores corners 2 and 3 as their negations; the vertical quad stores the sum as corner 0 and the difference as corner 3, and their negations as corners 2 and 1.
    Two separate floors then `sar` leave a sum about `(1 + 2^−s) / 2` units low and a difference about `(1 − 2^−s) / 2`.
  - `OP_TAP` shifts its cached 32-bit point right by `16 − work:0x806E` (`shr ax, cl` over the low word plus `shl dx` of the high, `0xADBC..0xADC2`: a floor) and subtracts the floored origin `0x8084..0x8088`, so its register is `floor(A) − floor(O)`, about 0 units off on average, as the decoder counts it; the origin's own half unit is `ORIGIN_FLOOR`.
- **Verdict**: `[Established]`, static, for the instructions; the expected sizes assume the dropped fraction is spread evenly.
  A loaded point carries about +0.5 unit (left, up and nearer), a negated corner about −0.5: over a cube or a quad, when all its corners are drawn, the corners' terms tend to cancel, so a net lean is expected mainly from `OP_VECTORS` points (the quads' `2^−s` asymmetry aside).
  In `BOMB.ALL` 7 of its 207 shapes run `OP_VECTORS` (`stuntreel sod-trace` of each).
- **Lives in**: [`sod-vm.md` § Vector Accumulator](../../../research/playone-exe/sod-vm.md#vector-accumulator).

## 2026-12-02: The loaders' rule reproduces 98% of BOMB's traced scenery draws

- **Question**: does the static rounding rule give `PLAYONE`'s loaded registers, and with them how many of `BOMB`'s traced scenery draws does the integer replay reproduce (#1587's, which seeded loaded registers from the trace and skipped shapes with no `PUTV`, reproduced 16% of the draws in this window and a later one)?
- **Method**: #1587's plan [`prop-registers.toml`](../../../tools/dosbox-x/plans/prop-registers.toml) re-run in the cloud on Patch #3 (`mise run dosbox-x-build`, then `mise run debug-x -- --plan <copy> --film <dir>/BOMB.FLM --build patch3`, the pinned `BOMB.ALL` beside it), film ticks 200 to 300: 887 `SP_LEAF` and 1,694 stand-in draws.
  [`loader_floors.py`](loader_floors.py) extends #1587's [`prop_floors.py`](../1587_rounded-midpoints/prop_floors.py): it computes the `OP_VECTORS` and `OP_IPG` cube and quad registers from the stream (`stuntreel sod-trace` per chunk), the traced draw matrix `0x808A` and shift `0x806F` by [the static rule](#2026-12-02-how-the-vertex-loaders-round), seeds only `OP_TAP`'s registers from the trace, replays the vector ops, and checks every written register the trace holds (registers 0 to 159 and the scratch registers); the exact replay drops every floor and adds the fitted exact origin, as `prop_floors.py` does.
- **Result** ([`raw/bomb-200-300.txt`](raw/bomb-200-300.txt)):
  - 2,536 of the 2,581 scenery draws (98%) are reproduced in every checked register word, among them all 7,138 computed and 7,138 negated corner registers and 22,527 `PUTV` registers; the other 45 write no register the trace holds.
    No `OP_VECTORS` register was written in the window, so that handler's rule is untested live.
  - Against the exact points, `PLAYONE`'s sit a mean 0.026 columns left and 0.021 rows up over 24,217 on-screen points: computed corners 0.033 and 0.025, negated corners 0.006 and 0.003, `PUTV` points 0.031 and 0.025.
    In whole pixels its point lies a column left of the exact one on 756 and right on 16, a row up on 260 and down on none.
  - The fire station 1650 (`0x672`) leans most again, 0.088 columns and 0.067 rows over 915 points.
- **Verdict**: `[Bounded Observation]`, one window of one film: the loaders round as read, and the integer replay now reproduces nearly every scenery draw of the window.
  With the loaders included, the floors still move `BOMB`'s props a few hundredths of a pixel left and up, and the negated corners' half unit the other way nearly cancels their origin's (computed corners 0.033 columns left, negated 0.006), so on this window the floors are a few hundredths of a pixel against the roughly 0.1 px that balances the lean.
- **Lives in**: [`sod-vm.md` § Vector Accumulator](../../../research/playone-exe/sod-vm.md#vector-accumulator).

## 2026-12-02: Each vertex drawn with its loader's floor

- **Question**: does counting the loaders' floors in `SodVertex::floor_bias` (half a unit for each `OP_VECTORS` point and each computed cube or quad corner, minus half for each corner stored as a negation, 0 for `OP_TAP`) raise the films, and does it take the column lean away?
- **Method**: switch [`DBG_LOADER_FLOOR`](switches/DBG_LOADER_FLOOR.diff) (a gain on that half unit, 0 off) on `main` `33c2e1d`, cloud lavapipe; the quads' `2^−s` term is left out, since the decoder does not know `work:0x806F`.
  `mise run sweep -- --var DBG_LOADER_FLOOR=0,1 --track evidence --record work/2026-12/1639_loader-floors --topic 'loader floors' --target bomb:233-420 --target location:4335-4467 --target ctry:430-771 --images work/2026-12/1639_loader-floors/images`.
  Then the term without the switch (`966658d`), `mise run parity` and the lean measured as in [the first entry](#2026-12-02-the-column-lean-on-main-after-1587) ([`raw/lean-loader-floors.txt`](raw/lean-loader-floors.txt)).
- **Result** ([`sweeps/loader-floors.toml`](sweeps/loader-floors.toml)):
  - Mean SSIM 0.9586 to 0.9589: `ctry` 0.9722 to 0.9726, `intro` 0.9569 to 0.9580, `traintnl` 0.9605 to 0.9610, `land` and `location` +0.0001, `bomb` unchanged, `balloon` 0.9444 to 0.9441.
  - Targets: SSIM +0.0004, index agreement +0.0002 pooled; worst target frame `ctry` 496 -0.0022.
  - 16 frames fall by more than 0.005, 6 of them `balloon`'s, the worst `balloon` 606 -0.0143 ([`images/balloon-606-loader-floors-guard.png`](images/balloon-606-loader-floors-guard.png)): the near balloon's edges a pixel to either side.
  - The sweep's winner line: `winner: DBG_LOADER_FLOOR=1 adopts (evidence, film means; target idx +0.0002 attribution; worst target frame -0.0022 ctry:496; 16 frames down >0.005, listed)`.
  - The lean stays: props 1.51, 2.55 and 1.60 to 1 on `bomb`, `ctry` and `location` (1.52, 2.54, 1.59 before), actors 1.99, 1.79 and 1.47 (1.76, 1.85, 1.40).
- **Verdict**: adopted on the evidence-backed track, `[Supported Inference]` for the expected sizes; negative as the column lean.
  As the static read predicts, a cube's or quad's corners move half a unit each way, so the loaders add no net lean except on `OP_VECTORS` shapes, 7 of `BOMB.ALL`'s 207.
- **Lives in**: [`sod-vm.md` § Vector Accumulator](../../../research/playone-exe/sod-vm.md#vector-accumulator), [`prop-shape-loss.md` § Ruled out](../../../research/parity/drawing/prop-shape-loss.md#ruled-out).
