---
title: "Open models: track far versions and draw them with the near shape's recipe"
started: 2026-12-22
issue: 2918
outcome: "#2929, #2930, #2931 and #2933 landed the table, the test and the far rows; the ids still unmatched are #3070."
---

# Open models: track far versions and draw them with the near shape's recipe

Does each far stand-in draw as the same object as the shapes it replaces?
The [plan on #2918](https://github.com/neilsh/stunt-reel/issues/2918#issuecomment-7935796465) splits the work: #2929 added the table and the test ([journal](journal.md)), then #2930, #2931 and #2933 fix the rows.
#2933 also looked once at the 172 group stand-ins the test passes; what it saw is listed in #3070.
The ids still to fix are in [`data/open/rules/far-twins/`](../../../data/open/rules/far-twins/README.md).
