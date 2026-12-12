# Calibration of the `too-close` rubric (#2563)

Dated record (2026-12-12).
Plan § 5 asked for the 99 B1 ids graded at two commits; both runs used the rubric in `.claude/agents/sheet-grader.md` as of this PR, blind sheets, one general-purpose Opus grader each (`sheet-grader (general-purpose Opus)`).
The sheets hold game shapes, so they are not committed; only ids and counts are.

| Commit | Draws | ok | wrong-look | wrong-kind | too-close | unsure |
|---|---|---:|---:|---:|---:|---:|
| `9558627` (B1 templates) | 99 ids | 79 | 4 | 0 | 16 | 0 |
| `7f15e60^` (before B1: generators, Kenney, sand3d) | 99 ids | 33 | 49 | 9 | 3 | 5 |

`9558627` `too-close`: 0x4087 0x4010 0x404B 0x0260 0x400C 0x4038 0x06C4 0x06F3 0x040E 0x06E0 0x4007 0x405D 0x4093 0x4058 0x405A 0x3F4C.
Most are the game's own lettering (BIJOU, DEPOT, STOP N, A-OK, HOTEL, BSI, SIFC, PARK, TRASH), the rest same masses and colours; this is what the kind-based rows replace.

`7f15e60^` `too-close`: 0x06EA 0x06EE 0x06ED, three of the five sand3d rows B1 deleted for being measured off faces (plan § 5 expected all five; 0x062C and 0x405D graded other verdicts).
The other 96 ids grade as the #2272 rubric would (49 `wrong-look`, since most were plain boxes).

Reading: the rubric flags 16 of 99 in the copied state and only 3 in the pre-B1 state, all known copies, so it is not reworded.
It is a gate for the family PRs that follow; a `too-close` row is waived only by Neil's recorded answer (plan § 8 D6).
