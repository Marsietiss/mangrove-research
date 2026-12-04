# Files in research/02-backing-aliasing-allocation

Listing only (title = first heading of the note). Evidence status is summed up per topic in the root README;
inside each note its own labels apply (KIT / MEASURED / CODE / EXA / GUESS; H_Lim / I_Lim / U_Lim).

| file | source last changed | title | redactions |
|---|---|---|---|
| [ALIAS-EXTRABUF-AB-1.md](ALIAS-EXTRABUF-AB-1.md) | 2026-12-04 04:18 | ALIAS extra-buffer A/B: pool view copies served without copying (measured win, 2026-12-04) | - |
| [ARENA-HOLE-1.md](ARENA-HOLE-1.md) | 2026-12-01 11:34 | ARENA-HOLE-1: item 11 of NOOP-REVIEW-1 (by-address arenas and the front pass, BASE tree) | - |
| [CONTRIBUTOR-MEMORY-REUSE-1.md](CONTRIBUTOR-MEMORY-REUSE-1.md) | 2026-12-02 21:29 | CONTRIBUTOR-MEMORY-REUSE-1: independent hardware corroboration of the ordering defect (2026-12-02 22:1x) | - |
| [COPYUP-SECTION-1.md](COPYUP-SECTION-1.md) | 2026-12-01 08:50 | COPYUP-SECTION-1: copying up section memory the write watch cannot answer for (Opus, 2026-12-01, documents only) | - |
| [COPYUP-SECTION-REFUTE-1.md](COPYUP-SECTION-REFUTE-1.md) | 2026-12-01 09:08 | Refute 1 of COPYUP-SECTION-1.md (sampled blocks), saved by MAX from the agent's hand-back (2026-12-01 ~09:09) | - |
| [HEAP-PROBE-BUILD-1.md](HEAP-PROBE-BUILD-1.md) | 2026-12-03 04:24 | HEAP-PROBE-BUILD-1: the synthetic heap-type probe, built and run (2026-12-03) | - |
| [HEAP-PROBE-FIX-1.md](HEAP-PROBE-FIX-1.md) | 2026-12-03 04:24 | HEAP-PROBE-FIX-1: repair of the heap-type probe instrument and its overclaiming notes (2026-12-03) | - |
| [HEAP-PROBE-REVIEW-1.md](HEAP-PROBE-REVIEW-1.md) | 2026-12-03 03:35 | HEAP-PROBE-REVIEW-1: independent review of the heap-type probe and its result (2026-12-03) | - |
| [INJECT-FIX-1.md](INJECT-FIX-1.md) | 2026-12-03 09:43 | INJECT-FIX-1: the injector review's two P1s and the cheap P2s, closed (count arm only) | - |
| [INJECT-REVIEW-1.md](INJECT-REVIEW-1.md) | 2026-12-03 07:06 | INJECT-REVIEW-1: independent diff review of the count injector (gates A2) | - |
| [MAX-ALIASCARD-1.md](MAX-ALIASCARD-1.md) | 2026-11-30 06:21 | MAX-ALIASCARD-1: one home for GPU-written bytes (design B, `VICTORY_ALIAS_ON_CARD`) (2026-11-30) | kit-path=10,personal=1 |
| [MAX-ALIASCARD-2.md](MAX-ALIASCARD-2.md) | 2026-11-30 08:21 | MAX-ALIASCARD-2: redesign after the refute. Card bytes change only in queue order (`VICTORY_QUEUE_STORES`) (2026-11-30) | kit-path=5,personal=1 |
| [MAX-LOWPRIVATE-1.md](MAX-LOWPRIVATE-1.md) | 2026-11-30 14:28 | MAX-LOWPRIVATE-1: the 32-bit graphics reservation through write-watched private memory (`VICTORY_LOW_PRIVATE_WATCH`) (2026-11-30) | kit-path=5,personal=1 |
| [MAX-MEMORY-1.md](MAX-MEMORY-1.md) | 2026-11-30 02:00 | MAX session memory census (part 1: census) | kit-text=1,kit-path=4 |
| [MEM-REDUCE-1.md](MEM-REDUCE-1.md) | 2026-12-03 15:07 | MEM-REDUCE-1: where the host RAM goes, what can cut it, and what zero copy does for it (2026-12-03) | - |
| [MEMFAULTS-1.md](MEMFAULTS-1.md) | 2026-12-01 11:46 | MEMFAULTS-1: where the soft page faults come from, and what to do about them | - |
| [PERSISTENT-VIEWS-1.md](PERSISTENT-VIEWS-1.md) | 2026-12-02 00:12 | PERSISTENT-VIEWS-1: keep views mapped, never map/unmap — scoping against the MEM rules (12-02, read-only) | kit-heading=8 |
| [POOL-COUNT-BUILD-1.md](POOL-COUNT-BUILD-1.md) | 2026-12-02 19:35 | POOL-COUNT-BUILD-1: the upload pool census, stage 1 (count only) | - |
| [POOL-COUNT-FIX-1.md](POOL-COUNT-FIX-1.md) | 2026-12-02 20:09 | POOL-COUNT-FIX-1: the stage-1 pool census, review findings fixed | - |
| [POOL-COUNT-REVIEW-1.md](POOL-COUNT-REVIEW-1.md) | 2026-12-02 19:43 | POOL-COUNT-REVIEW-1: independent review of the upload pool census, stage 1 | - |
| [POOL-GATE-FIX-1.md](POOL-GATE-FIX-1.md) | 2026-12-02 20:45 | POOL-GATE-FIX-1: the pool census reservation gate recognizes the real upload pool | - |
| [PORT1-RECONCILED-DESIGN-1.md](PORT1-RECONCILED-DESIGN-1.md) | 2026-12-03 03:14 | PORT1-RECONCILED-DESIGN-1: the direct-read host pool built into our tree, every OP-9 protection carried | - |
| [PORT1-RECONCILED-DESIGN-2.md](PORT1-RECONCILED-DESIGN-2.md) | 2026-12-03 03:46 | PORT1-RECONCILED-DESIGN-2: the direct-read host pool, REVISION answering PORT1-REFUTE-1 | - |
| [PORT1-RECONCILED-DESIGN-3.md](PORT1-RECONCILED-DESIGN-3.md) | 2026-12-03 04:34 | PORT1-RECONCILED-DESIGN-3: the direct-read host pool, REVISION 3 answering PORT1-REFUTE-2 on the write-prevention route | kit-text=2 |
| [PORT1-RECONCILED-DESIGN-4.md](PORT1-RECONCILED-DESIGN-4.md) | 2026-12-03 04:57 | PORT1-RECONCILED-DESIGN-4: the direct-read host pool, REVISION 4 answering PORT1-REFUTE-3 under the REACHABILITY AND VACUOUS-ZERO standard | - |
| [PORT1-RECONCILED-DESIGN-5.md](PORT1-RECONCILED-DESIGN-5.md) | 2026-12-03 05:20 | PORT1-RECONCILED-DESIGN-5: the direct-read host pool, REVISION 5 answering PORT1-REFUTE-4 (time-of-write observation, one key, our own writes) | - |
| [PORT1-REFUTE-1.md](PORT1-REFUTE-1.md) | 2026-12-03 03:29 | PORT1-REFUTE-1: independent refute of the reconciled Port 1 direct-read host pool | - |
| [PORT1-REFUTE-2.md](PORT1-REFUTE-2.md) | 2026-12-03 04:00 | PORT1-REFUTE-2: independent RE-REFUTE of the reconciled Port 1 design, revision 2 | - |
| [PORT1-REFUTE-3.md](PORT1-REFUTE-3.md) | 2026-12-03 04:45 | PORT1-REFUTE-3: independent RE-REFUTE (round 3) of the Port 1 design, revision 3 | - |
| [PORT1-REFUTE-4.md](PORT1-REFUTE-4.md) | 2026-12-03 05:09 | PORT1-REFUTE-4: independent re-refute of PORT1-RECONCILED-DESIGN-4 (round 4) | - |
| [SECTION-HOLDER-2-REFUTE-A.md](SECTION-HOLDER-2-REFUTE-A.md) | 2026-12-02 05:05 | SECTION-HOLDER-2-REFUTE-A: contract and data loss (independent re-refute, 2026-12-02) | - |
| [SECTION-HOLDER-2-REFUTE-B.md](SECTION-HOLDER-2-REFUTE-B.md) | 2026-12-02 05:03 | SECTION-HOLDER-2-REFUTE-B: cost, evidence, and whether the tests can fail | - |
| [SECTION-MB-1.md](SECTION-MB-1.md) | 2026-12-01 18:52 | SECTION-MB-1: VICTORY_SECTION_MB (physical pages in sections of n MiB), 12-01 | - |
| [SECTION-MB-REVIEW-1.md](SECTION-MB-REVIEW-1.md) | 2026-12-01 19:09 | SECTION-MB-REVIEW-1 (independent, read-only), 12-01 | - |
| [TITLE-RAISE-2-REVIEW.md](TITLE-RAISE-2-REVIEW.md) | 2026-12-01 18:16 | TITLE-RAISE-2-REVIEW (independent, read-only; 2026-12-01 ~18:20) | - |
| [TITLE-RAISE-2.md](TITLE-RAISE-2.md) | 2026-12-01 17:51 | TITLE-RAISE-2: `VICTORY_TITLE_RAISE=2` (2026-12-01) | - |
| [TITLE-RAISE-3-REVIEW.md](TITLE-RAISE-3-REVIEW.md) | 2026-12-01 18:52 | TITLE-RAISE-3-REVIEW (independent, read-only; 2026-12-01 ~19:10) | - |
| [TITLE-RAISE-3.md](TITLE-RAISE-3.md) | 2026-12-01 18:49 | TITLE-RAISE-3 (2026-12-01 ~18:50) | - |
| [ZEROCOPY-PRIVATE-CARD.md](ZEROCOPY-PRIVATE-CARD.md) | 2026-12-01 02:18 | ZEROCOPY-PRIVATE-CARD: private title memory opened in place, on the card (P1, 2026-12-01) | - |
| [ZEROCOPY-PRIVATE-WIRING.md](ZEROCOPY-PRIVATE-WIRING.md) | 2026-12-01 05:41 | ZEROCOPY-PRIVATE-WIRING: the store pass lands into the title's private allocation, opened in place (design, 2026-12-01) | kit-quote=1,kit-path=3 |
| [ZEROCOPY-PRIVATE.md](ZEROCOPY-PRIVATE.md) | 2026-12-01 00:13 | ZEROCOPY-PRIVATE: bring the title's non-view memory into in-place landing (design, 2026-11-30) | personal=1 |
| [ZEROCOPY-SECTION-HOLDER-2.md](ZEROCOPY-SECTION-HOLDER-2.md) | 2026-12-02 04:54 | ZEROCOPY-SECTION-HOLDER-2: one home per physical backing (revision, 2026-12-02) | personal=1 |
| [ZEROCOPY-SECTION-HOLDER.md](ZEROCOPY-SECTION-HOLDER.md) | 2026-12-01 03:24 | ZEROCOPY-SECTION-HOLDER: how the 41 % stops being copied back (2026-12-01) | - |
