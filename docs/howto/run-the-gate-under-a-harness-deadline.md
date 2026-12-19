# Run the gate under a harness deadline

For a capped synchronous call, run the scoped half for what the branch touches instead of the full gate:

```bash
mise run check-docs   # a docs change
mise run check-py     # a Python change
mise run check-rust   # a Rust change
```

A branch that touches both Rust and Python needs both halves.

A scoped run is the route intended for a 600 s-capped call, such as DeepSeek Harness's synchronous cap ([Timeouts](../harness/deepseek.md#timeouts)).
It is not a guarantee that a scoped run finishes under a cap: a cold or contended run can still exceed it.

For a full `mise run check`, use the harness's documented long-running or background path where one is documented.
Where no verified long-running path is documented for a harness, the scoped command is the default route.

On local Windows, run one gate at a time, and set `STUNT_GPU_SHARDS=1`, under contention or GPU watchdog trouble.
The documented default stays 3 shards ([GPU tests](../quality-gate.md#gpu-tests)), unchanged by that advice.

Why the gate's own step limit does not protect a run from the harness: [Gate duration and harness timeouts](../quality-gate.md#gate-duration-and-harness-timeouts).
