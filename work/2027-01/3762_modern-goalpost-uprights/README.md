---
title: "fix(render): LOCATION's yellow goalposts turn dark in the modern look"
started: 2027-01-01
issue: 3762
outcome: "fixed on lavapipe: cel shading no longer draws a crease line on a strip up to 2 pixels wide (wider on views over 599 rows); the uprights keep their lit colour, darker than the original; RTX 4070 and patch3 untested"
---

# fix(render): LOCATION's yellow goalposts turn dark in the modern look

On a post or pole up to 2 pixels wide (wider on views over 599 rows), cel shading's crease line darkened the whole strip.
See [`journal.md`](journal.md).
