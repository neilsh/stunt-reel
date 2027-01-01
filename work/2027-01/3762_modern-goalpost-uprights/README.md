---
title: "fix(render): LOCATION's yellow goalposts turn dark in the modern look"
started: 2027-01-01
issue: 3762
outcome: "fixed on lavapipe: cel shading no longer draws a crease line on a strip up to 2 pixels wide (wider on views over 599 rows), and takes part of it off a strip under one and a half times that wide there; the uprights keep their lit colour, darker than the original; RTX 4070 and patch3 untested"
---

# fix(render): LOCATION's yellow goalposts turn dark in the modern look

On a post or pole up to 2 pixels wide (wider on views over 599 rows), cel shading's crease line darkened the whole strip.
On a view of 600 rows or more, a strip wider than that and under one and a half times it also loses part of its line.
See [`journal.md`](journal.md).
