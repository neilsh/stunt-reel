## 2026-12-31: World-prop `REJ` replay on the town stand-in `0x06C8`

- **Question**: does replaying `PLAYONE`'s 16-bit `REJ` for world props remove the dotted row on `traintnl` without moving another film?
- **Method**: a temporary `DBG_WORLD_REJ_REPLAY` switch (`switches/DBG_WORLD_REJ_REPLAY.diff`), lavapipe.
  Evidence-backed track (`0xB41E`, `0x9567`, `0x220B..0x2270`), quoted before the sweep ran: `--track evidence --target traintnl:12-111`.
- **Result**: the switch adopts.
  Film means (baseline to candidate): `intro` 0.9705 to 0.9712, `land` 0.9754 to 0.9755, `traintnl` 0.9692 to 0.9697, `location` 0.9559 to 0.9561; `ctry`, `balloon` and `bomb` unchanged; no frame fell by more than 0.005.
  Worst target frame +0.0015 (`traintnl` 111).
  `intro` 18 and `location` 13 frames outside the target moved by more than 0.005, none downward.
  At tick 12 `traintnl`'s dotted row is gone and `land`'s town stays.
  Figures: [`sweeps/world-rej-replay.toml`](sweeps/world-rej-replay.toml); pictures (original, baseline, candidate): [23](images/traintnl-23-world-rej-replay.png), [67](images/traintnl-67-world-rej-replay.png), [111](images/traintnl-111-world-rej-replay.png).
  The switch covers the world replay only: the ground quad's tape steps also reach actors' gates, in both arms.
  The baseline arm's seven film means equal `main`'s pinned lavapipe scores to four decimals, so that moved no film mean.
  A temporary print of the replayed verdicts for `0x06C8` at tick 12 gave clear on `traintnl` and set on `land`: [`traintnl` 12](images/traintnl-12-world-rej-replay.png), [`land` 12](images/land-12-world-rej-replay.png).
- **Verdict**: adopted on the evidence-backed film-mean branch.
- **Lives in**: [`sod-vm-facing.md`](../../../research/playone-exe/sod-vm-facing.md#facing-flags-op_rej-and-op_ifvis).
