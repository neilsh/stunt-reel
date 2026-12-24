# Journal: the canopy's end walls on BALLOON 749

## 2026-12-03: REJ's own rounding cannot pass the end walls' face

- **Question**: does `REJ` (`0x9567`) pass the face that gates the paraglider canopy's end walls (`0x7F08`'s ordinals 161 to 170) at `balloon` 749 because its integer arithmetic rounds the sign of a dot product about 1.4 degrees off edge-on, where our float test `n · (b − eye) < 0` fails ([#1703](https://github.com/neilsh/stunt-reel/issues/1703))?
- **Method**:
  - Read `REJ` and its normal routine statically (`mise run re-tool -- disasm 0x9567 0x95C0`, `0xB621 0xB70A`): `0xB621` takes `u = a − b`, `v = c − b` from the registers (keeping `u_z`, `v_y`, `u_y`, `v_z`, `u_x`, `v_x` in `work:0x41AA..0x41B4`), forms the three 32-bit components of `u × v`, finds the largest magnitude, shifts all three right by one more than the bit length of its high word (the byte table at image `0xB70A` holds bit length plus one), so the normal fits 15 bits, and returns them in `BX`, `SI`, `AX`; `0x9567` sums `n_i · (b_i + o_i)` in 32 bits and sets the flag from the sign.
  - A scratch switch ([`switches/DBG_REJ_INT.diff`](switches/DBG_REJ_INT.diff), on `main` `e977a74`) evaluates that arithmetic on registers modelled as the floored model points taken through the view in the lens's register unit (`2^(s − 15)` m, times `2^c / zoom` across the screen and `2^c` along depth, #1682), the object origin floored the same way; value 2 logs both tests, `DBG_REJ_DUMP` logs the decoded polygons, `REJ` faces and registers.
  - `mise run frame -- --film balloon --ticks 749 --crop 150,40,245,130 --scale 4 --software-only` on the canonical lavapipe.
- **Result**:
  - The capture draws the grey column at the canopy's right edge and ours does not ([`images/balloon-749-capture-vs-ours.png`](images/balloon-749-capture-vs-ours.png): capture | ours, crop 150,40 to 245,130, four times).
  - Ordinals 161 to 165 are gated by flag 149 (registers 29, 30, 31), and 166 to 170, the right edge where the capture draws the grey column, by flag 150 (registers 52, 53, 54).
  - Our float test hides both (cosines 0.0193 and 0.0151 between the normal and the eye ray), and so does the integer arithmetic on the modelled registers: dot `+12311` for flag 149 and `+5917` for flag 150.
  - Flag 150's modelled registers are `a (161, 156, −53)`, `b (160, 156, −58)`, `c (160, 125, −60)`, origin `(196, −3, 1411)`, from the unfloored `a (161.52, 156.03, −52.22)`, `b (160.58, 156.03, −57.33)`, `c (160.24, 125.84, −59.19)`.
    Taking every floor of each of the six edge components (`u_x` 0 or 1, `u_y` −1 to 1, `u_z` 5 or 6, `v_x` −1 or 0, `v_y` −31 or −30, `v_z` −2 or −1) and `b + o` within a unit, with `x` as low as 344 for the capture's column 225, the smallest dot is `+3812`: none of the 2,592 combinations flips it ([`floor_scan.py`](floor_scan.py)).
  - Only a coarser unit could: with each register offset by a random sub-unit amount, a unit 1.5 times as long flips the sign on 37% of 20,000 draws and twice as long on 46%; #1682 measured the unit live on this shot, so that is not the case.
- **Verdict**: ruled out (`[Supported Inference]`, the registers modelled, one frame): `REJ`'s own rounding of floored model points does not pass flag 150; the integer gate of the plan, on such registers, would draw nothing more.
  The next entry reads the flags live.
- **Lives in**: [`sod-vm-facing.md`](../../../research/playone-exe/sod-vm-facing.md) Ruled out.

## 2026-12-03: the canopy's vector program sets the walls' facing flag

- **Question**: does `PLAYONE` set flag 150 at this shot, and from which registers?
- **Method**: plan [`canopy-rej.toml`](../../../tools/dosbox-x/plans/canopy-rej.toml) on `BALLOON.FLM` with its pinned `BALLOON.ALL` (`captures/vault-balloon/archives`), Patch #3 (handlers at `0x885E` and `0x88A9`, `0xD09` below the unpatched ones as for `REJ2D`), DOSBox-X 2026.10.01 built in this cloud container, armed at film tick 740.
  It breaks at each `REJ` entry (operands, the register table `work:0x4450` for registers 0 to 199, `work:0x806E..0x809D`) and at each face's sign test `0x95B2` (`DX:AX` the dot product, `DI` the flag's address).
  The full trace (not committed) holds no `REJ` hit before film tick 760 and was stopped by a 900 s timeout at film tick 785; [`raw/canopy-rej-trace.jsonl`](raw/canopy-rej-trace.jsonl) keeps the canopy's `REJ` entries and flags 149 and 150, and [`raw/canopy-rej-registers.json`](raw/canopy-rej-registers.json) registers 42 to 60 beside ours.
  [`canopy_registers.py`](canopy_registers.py) replays the shape's vector program (`stuntreel sod-trace --archive BALLOON.ALL --shape 0x7F08`, the 485 ops before its `REJ`: `GETV`, `PUTV`, `ADDV`, `SUBV`, `NEGV`, `SHLV`, `SHRV`, `INTV`) from the traced cube corners, registers 0 to 7, once in integers (`INTV` floored, `SHRV` an arithmetic shift) and once unrounded, and recomputes `REJ`.
- **Result**:
  - Six canopy draws were caught, at film ticks 760, 765, 769, 774, 778 and 783.
    On every one flag 150 is set (dot `−31440` to `−33456`) and flag 149 clear (`+55872` to `+57888`): `PLAYONE` draws the right wall's section and not the left's, as the capture shows.
  - Flag 150's registers are `a (170, 170, −38)`, `b (167, 170, −44)`, `c (166, 138, −46)` with origin `(187, −3, 1407)` at tick 760; `REJ`'s arithmetic of the first entry on them gives the handler's dot on all six draws.
    The draw matrix (`0x808A`: `0, 745, −22101; −22115, 0, 0; 0, 4092, 138`) tilts the canopy 1.93 degrees, as ours does, but the wall's edge `a − b` leans 3 units across the screen over 6 in depth, where ours at 749 leans 0.93 over 5.11; our registers for these points are the same at 749, 760, 765 and 774 (only the origin moves), so the difference is not the ticks'.
  - The integer replay gives all 154 registers the program writes in that table, on every draw.
    The unrounded replay is up to 12.4 units off them and gives flag 150 a dot of `+26625` at tick 760: the face is hidden without the floors.
- **Verdict**: found (`[Bounded Observation]`, one shape, six draws, Patch #3): `PLAYONE` passes the walls' face because the canopy's points are the floored results of its vector program (`SHRV` and `INTV` of view-space registers in the 5.4× lens's coarse unit), which lean the trailing wall toward the eye; `REJ` is exact on them.
  Our decoder runs that program on model-space floats and moves each vertex by its expected floors (`SodVertex::floor_bias`), which cannot reproduce a facing sign that depends on the floors of one frame.
  Drawing the walls needs the vector program replayed in register units per draw, for the `REJ` triples at least, and then their paint over the top faces' edge column (with every gate passed, depth order draws only rows 100 to 122, #1690): filed as [#1707](https://github.com/neilsh/stunt-reel/issues/1707).
  No renderer change here, so no sweep.
- **Lives in**: [`balloon-mask-iou.md`](../../../research/parity/film-scenes/balloon-mask-iou.md), the canopy's grey edge; [`sod-vm.md`](../../../research/playone-exe/sod-vm.md), the vector accumulator.
