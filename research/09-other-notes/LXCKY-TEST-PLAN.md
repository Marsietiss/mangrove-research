# lxcky77's changes: our own tests (user, 12-01: "we test that ourselves, next big task")

> Credit: the results and the work this note reports are by **lxcky77** (GitHub handle). Remarks below that call them private or not to be published were withdrawn by the owner on 2026-12-10.

their numbers and their branch are never published or quoted outside this PC; credit lxcky77.
Rule for every row: port behind a switch (off = identical), independent review, then run. Two launches per arm, alternating, draws matched, env.txt read after every run (my-settings.txt beats ab.py launch values), shop front and heavy spot, 32 and 256 lists. A single launch or one spot closes nothing. Both spots must agree before a verdict. A change that wins is confirmed stacked with the others (effects cancel).

| # | Change | Port | Review | Tests | State |
|---|---|---|---|---|---|
| 1 | SKIP_VIEW_ASK | in tree (live) | none needed (exists) | exp-skipview (batch 5) | queued |
| 2 | WATCH_SKIP_CARD + hardening 11bf67a07 | max/skip-card (agent) | after port | exp-skipcard, -heavy, -256 | port running |
| 3 | ASK_FINE | max/lx-ro-askfine (agent) | after port | exp-askfine, -heavy | port started |
| 4 | RO_DIRECT hardened (RT off) | same branch | after port | exp-rodirect, -heavy | port started |
| 5 | WINDOWS_BAR_MB 1536 / 4096 | in tree | the user's word first (T-pose risk at 16 GB; board 909 neutral) | one alternating pair | waits for the user |
| 6 | all winners together | after 1-4 | after 1-4 | stacked A/B | later |

What each test must be able to lose: the same-value reset (a title store of the value the card already changed must reach the next submission, CP-A25 / LD-A1), a title store in a card-owned block, a kernel / DirectStorage write in a card-owned block, a fault during a landing, a deep queue. Counters printed: faults a frame and ms, bytes asked / punched, cool-downs.
Their numbers to compare with, all single launches on an RTX 4090 + Series X + RT (do not use as our target): heavy outdoors 94.0 -> 87.0 ms prep -8.8; steady interior 56.8 -> 55.4 ms.
Stop: a change that costs more than 1 ms at either spot, changes pixels in any counted way, or fails its must-fail test; a win smaller than the two-launch spread is "not shown".
