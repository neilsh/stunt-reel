---
title: "feat(core): write and edit films as text"
started: 2026-12-28
issue: 3752
outcome: "Films can be written as TOML scripts: stuntreel script check, build, export and list, with a JSON Schema and a how-to guide."
---

# feat(core): write and edit films as text

[`spec.md`](spec.md) is the design and [`plan.md`](plan.md) the five pull requests.

- [#3811](https://github.com/neilsh/stunt-reel/issues/3811): [ADR 0084](../../../docs/adr/0084-films-can-be-written-as-toml-scripts.md) and [the format page](../../../docs/film-script.md).
  The page holds the script rules only; the spec's building and export rules stay here until the code that follows them lands.
  0083 was left for [PR 3385](https://github.com/neilsh/stunt-reel/pull/3385), which adds an ADR of that number.
- [#3812](https://github.com/neilsh/stunt-reel/issues/3812): `crates/stunt-script` with `load` and `check`, and `stuntreel script check` and `script list`.
  For #3813: no rule limits a scene's `length`, so the compiler has to refuse one too long to write.
- [#3813](https://github.com/neilsh/stunt-reel/issues/3813): the compiler and `stuntreel script build`; [`journal.md`](journal.md) records the `interp` word order it settled.
  Calls made while building, beyond the spec: a film is refused past one hour; `bank` on a watching camera that is `on` an actor stays relative to that actor.
- [#3814](https://github.com/neilsh/stunt-reel/issues/3814): the exporter and `stuntreel script export`; [the format page](../../../docs/film-script.md#exporting) holds its rules and [`journal.md`](journal.md) what the corpus showed.
- [#3815](https://github.com/neilsh/stunt-reel/issues/3815): the JSON Schema (draft 7) and [the guide](../../../docs/howto/write-a-film-script.md).
