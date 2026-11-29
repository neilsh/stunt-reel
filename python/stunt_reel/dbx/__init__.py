"""Breakpoint plans on DOSBox-X's built-in debugger link (`mise run debug-x`).

`link` speaks the TCP protocol, `boot` stages and starts a film, `addr` translates image offsets
for either build, `watch` names the instruction behind a memory-breakpoint stop, `plan` parses
plans and `run` drives the hit loop. The package is repo-internal tooling in `stunt_reel`: it
decodes with iced-x86 and reuses `build_pairing`, both dev-group dependencies (ADR 0058), and
forms the `dbx` tooling group (ADR 0061).
"""
