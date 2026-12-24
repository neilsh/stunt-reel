---
title: "perf(render): cache painted SOD shape decodes instead of re-decoding every frame"
started: 2026-12-05
issue: 1790
outcome: "Weld map hashed with Fx and relit decodes cached by shape and pose; icount-suite down 0.50%, 0.80% and 0.86% outside the allocator, stores identical; the issue's 5-8% is out of the suite's reach (prepare is 1.6% of a 30-tick span)."
---

# perf(render): cache painted SOD shape decodes instead of re-decoding every frame
