# FPS: performance guarantee (user, 2026-12-06). Our own rule, not a console contract: stricter than anything the kit states.

## FPS-A1: mandatory performance guarantee (verbatim)
- Mangrove SHALL achieve a sustained 60 FPS in representative gameplay.
- Frame time MUST NOT exceed 16.67 ms under the agreed benchmark conditions.
- Frame generation SHALL NOT count toward compliance.
- Rendering the ocean SHALL NOT constitute representative gameplay.

Must-fail test: launch the title in a densely populated urban environment. If sustained performance falls below 60 FPS, the
implementation is NON-COMPLIANT.
Limitation class: I_Lim (implementation deficiency; no hardware limit is proven).
Remediation (user): more agents.

## Status: BROKEN
| date | exe | conditions | result | verdict |
|---|---|---|---|---|
| 2026-12-06 | integration ca38679d9, FAST | helipad pose (tools-ab\pose-shop.json: downtown rooftop, ~5.15k draws), Series S mode, DLSS performance 1280x720 -> 1080p, no frame generation, 2x60 s | medians 30.5 / 30.2 ms (33 fps) | NON-COMPLIANT (1.8x over) |

## Conformance test (how a run is judged)
- Conditions: the agreed benchmark pose (today: helipad), FAST profile of the integration exe, frame generation off (the harness
  records framegen_asked = 0), pinned fly pose with the player at the spot, matched draws reported.
- Sustained = the median AND the 95th percentile of frame time over each 60 s phase are <= 16.67 ms (MAX's reading of "sustained" and
  "MUST NOT exceed"; a stricter reading, every frame, is the user's to choose).
- Must-fail: any phase above the bound = NON-COMPLIANT. Ocean / empty-scene poses never count.
- OPEN (to agree with the user): the must-fail test names a DENSELY POPULATED urban scene; the helipad is urban but a rooftop with few
  pedestrians and vehicles in view. A street-level pose with crowd and traffic should be added as the second benchmark condition
  before any compliance is claimed.
- Budget view (MEASURED 12-06, notes\current\NATIVE-RANK-1.md): card busy ~26 ms (translated compute ~12, translated graphics ~9, ours
  3.3, unattributed 1.7) and the card is also fed late by the CPU; both sides must fall under 16.67 ms.
