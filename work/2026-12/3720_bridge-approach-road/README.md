---
title: "fix(stunt-gen): carry the road onto the suspension bridge deck"
started: 2026-12-27
issue: 3720
outcome: "The corner of 0x044C-E beside the deck end is a concrete approach block with a road on it."
---

# fix(stunt-gen): carry the road onto the suspension bridge deck

## 2026-12-27

`0x044D` (and its far twins `0x044C`, `0x044E`) stands beside the suspension bridge's deck end.
Its corner there now holds an approach block and road instead of a grass knoll, placed by eye from renders.
`LOCATION.FLM` tick 6480, `--look modern`, open models:

![before and after](images/location-6480-joint.png)

`open-model-score` totals are the same before and after: recall 98.8% (43720/44233), actor_in_rock 3, missed_solid 4.
