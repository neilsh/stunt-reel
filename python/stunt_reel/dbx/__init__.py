"""Breakpoint plans on DOSBox-X's built-in debugger link (`mise run debug-x`).

`link` speaks the TCP protocol, `boot` stages and starts a film, `addr` translates image offsets
for either build, `watch` names the instruction behind a memory-breakpoint stop, `plan` parses
plans and `run` drives the hit loop. The package is repo-internal tooling in `stunt_reel`: it
decodes with iced-x86, a dev-group dependency (ADR 0058), reuses the package's `build_pairing`,
and forms the `dbx` tooling group (ADR 0061).
"""
