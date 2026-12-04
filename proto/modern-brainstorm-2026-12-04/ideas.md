# Modern look: next ideas (brainstorm, 2026-12-04)

Ranked by how much a short clip gains for the cost.
A–E were prototyped in the shader behind `STUNT_PROTO` bits (`prototype-STUNT_PROTO.diff`, on main 8590c8e; not for merge) and each has a before/after sheet here; "now" is the modern look with every extra on (`--grade --vignette --bloom --detail --sun-shadows`).
Already done or filed and not repeated: #1472–#1479, #1693, #1698–#1701, #1715, #1717–#1719, #1738, #1741, #1748–#1750. AO stays parked and motion blur skipped.

| # | Idea | What changes on screen | Cost | Risk |
|---|---|---|---|---|
| A | Clouds and cloud shadows | A drifting cumulus layer at 1,500 m in the sky (fades into the horizon haze); its shadows drift over hills, sea and town | Medium: shader only, sky pass plus one lookup in the lit path; drift on the film tick, so stills stay deterministic | Busy skies if overdone; a film's own `OP_PERFDISK` cloud puffs could double up; needs a flag |
| B | Aerial perspective | Far hills, town and sea turn blue-grey with distance (thinner high up, warmer toward the sun) before the existing fog takes them to the horizon colour | Small: the fog function, also used by sprites and particles | Washes out mid-ground colour if too strong; must keep the seamless horizon |
| C | Windows on building walls | Grey vertical scenery walls above the ground floor get a world-space window grid with sky reflections; small cells fade to a mean so far walls do not shimmer | Medium | Rule misfires on grey walls that are not buildings (hangars, tunnel portals, piers); conservative colour/facing rule, no per-shape table |
| D | Water everywhere | Ripples and glint on rivers and lakes (any flat blue-family surface), plus a Fresnel sky reflection so water lightens toward the horizon | Small: extends #1475's ocean branch | Blue flat roofs or props read as water |
| E | Ground surface materials | `--detail`'s grain replaced by patterns chosen by colour family (no per-shape table): grass gets broad yellow-green/blue-green patches, clumps and speckle; sand and dirt get warped wind ripples and dune shading; grey tarmac and concrete get aggregate and stains; hill slopes get strata and mottling (`ground-materials-*.jpg`, `STUNT_PROTO` bit 64; an earlier brightness-only version is bit 32) | Small to medium: extends `--detail` | Sand ripples can read too strong; mottled grass can look like camouflage; lighting the pattern as relief (bit 128) adds almost nothing under these films' high sun |
| F | Rotor and propeller blur | A spinning arm becomes a translucent blurred disc instead of a stepping blade | Medium: find the arm by the branch word `0x12` selects (#1739), no per-shape table | Discs on parts that are not rotors |
| G | Dust and debris | Dust puffs where wheels touch down or a vehicle skids or crashes, reusing #1747's particles and solids | Large: contact detection from the trajectories | Puffs where nothing touched |
| H | Finishes on by default | `--grade`, `--vignette`, `--bloom`, `--detail` (and maybe `--sun-shadows`) default on, with `--no-*` flags | Small | A decision more than work; sun shadows cost about 30% frame time |
| I | Filmic tone mapping | A stronger sun against the fill with a soft highlight roll-off, in place of today's cap at the palette colour | Medium | Shifts every colour away from the palette |

A further step for E, not prototyped: CC0 photo textures (grass, sand, tarmac, rock) tinted to the palette colour and tiled without visible repeats (stochastic tiling), picked by the same colour-family rule. More realistic, but it needs a texture pipeline and licence notes, and may clash with the flat low-poly models.
