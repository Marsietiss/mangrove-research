# Discovery timeline

Dates are the PC clock's, 2026. Taken from WORKBOARD lines, note headers and commit dates. Many board lines carry only a
time (some approximate, "22:3x", and not strictly in order), so trust commit hashes over minutes. D = demonstrated
(measured), H = design, code reading or hypothesis, N = negative result.

| when | what | kind | where |
|---|---|---|---|
| 11-26 19:14 | Write-combined title memory switches appear in the third-party line (50c15a145, readmet3xt-lab) | origin | git |
| 11-29 | Platform kit mining on frame time, freezes and tracking begins | H | history, research/09 |
| 11-30 ~05:00-06:30 | Card bytes change only in queue order; write-combined no-copy-back studied (a12a061a3) | H | MAX-ALIASCARD-*, MAX-WCNOBACK-1 |
| 11-30 12:54-13:58 | Contributor (lxcky77) zero-copy stage designs and branches | origin | refs/KEY-COMMITS.md |
| 11-30 13:56 | Stage 0 card probes: heaps on title pages through our view; GPU writes not seen by the write watch (a3d274ad5) | D | MAX-ZEROCOPY0 |
| 11-30 14:42 | `unified_back`: copy-back by memory class, ported from a third-party PR (8e609265c) | origin | MAX-UNIFIEDBACK-1 |
| 11-30 14:49 | Stage 0 results POSTED publicly (upstream discussion [#3952](https://github.com/trustno1-coder/VIctory-NVIDIA/discussions/3952)) | exposure | ACCESS-REGISTER.md |
| 11-30 16:36 | Batch 11 judged: -5.17 ms (-14.8 %) at matched draws | D | ledger, board |
| 11-30 evening | Upstream issue #4425 and discussion [#4515](https://github.com/trustno1-coder/VIctory-NVIDIA/discussions/4515) opened on the copy-back and zero-copy design | exposure | board |
| 12-01 00:00-04:00 | Gap-store costs, write-combined destination test, private-heap card tests | D | ZEROCOPY-GAP, ZEROCOPY-WC, ZEROCOPY-PRIVATE-CARD |
| 12-01 | Subsystem contracts reviewed (M8) | H | contracts/ |
| 12-01 18:07-18:36 | In-place store state model and gates (f186da0e3, 4edfb1651) | H | ZEROCOPY-W4A-* |
| 12-02 00:04 | Card test C1: store widths and same-byte race (c980b1ed0) | D | ZEROCOPY-C1 |
| 12-02 07:05 | **L0 direct reads live in a game**, run 20261202-070512 | D | board "07:1x MAX" |
| 12-02 07:43 | Card canaries: byte exact PASS, flight snapshot **FAIL** (c651a290e) | D / N | CARD-CANARY-1 |
| 12-02 08:2x-08:5x | PB-23 cause lead (frame pacing); epoch count; ring count run 085042; put-back lost-write mechanism confirmed in code | H / D | PB23-TITLE-SYNC-1, RING-PUTBACK-1 |
| 12-02 09:35 | Zero-copy contract PB-1..22 established (f3ba29f09) | H | contracts/ |
| 12-02 ~12:00 | H_Lim / I_Lim / U_Lim classification made a hard rule, after three declared "impossibilities" fell in one day | method | CONDUCTOR, board |
| 12-02 13:02-13:07 | GPU-read-only leaves; run-ahead count (32b6f0f8f, 7a0b755ef) | H | GPURO-FIX-REVIEW-1, PACE-COUNT-1 |
| 12-02 ~13:42-17:00 | Placement homes: mapped card memory size arm; onion in place (c620c3311, 4161445d4) | H | WC-BAR-SECOND-ARM-1, PLACE-* |
| 12-02 19:15-19:48 | PB-18 rewritten repeatedly: the epoch is bounded by the "told done" moment | H | repo history |
| 12-02 20:57-21:58 | Lean formalisation (315d5d3c9); owner's inspection finds F1..F8; contract becomes an ordering predicate | H / N | LEAN-* |
| 12-02 22:12 | Contributor commit keeps prepared L0 heaps alive through the consuming flight (c8ed98c73, Chezzuss) | origin | git |
| 12-02 22:25 | Verus verifies the L0 span gate in production (8c2ad1e) | D | L5-PB14-* |
| 12-03 03:41-06:10 | Intra-frame hazard; per-chunk write prevention; dual-view mechanism measured | D / H | history/repo-docs-4e2ba3e |
| 12-03 ~16:30-17:00 | Copy-back figures shown to be declaration accounting; "one canonical backing, many views" framing (run 162631); last docs push to the public branch (4e2ba3e, 16:28) | D / H | COPYBACK-WHY-1, COPYBACK-SRE-1 |
| 12-03 18:05-18:4x | Parked items re-labelled; architectural advancement directive | method | ARCH-PARKED-1, CONDUCTOR |
| 12-03 19:05 | Windows-in-BAR arm, run 190517 (one run) | D, provisional | board |
| 12-03 19:19-19:50 | ARCH-1 built, inert (run 192016), then tiny engagement (194715) | N | ARCH-1 |
| 12-03 19:28-19:35 | ARCH-2 built; engages; canary fails (run 192804) | N | ARCH-2 |
| 12-03 20:15-20:47 | ARCH-1 opens thousands of candidates, little traffic (201516) | N | ARCH-1 |
| 12-03 ~20:2x | **Privacy rule**: zero-copy research stays private | rule | board, CONDUCTOR |
| 12-03 ~21:00 | ARCH-2 divergences shown real by eye (run 201834); ARCH-1 bytes located (210324) | N / D | ARCH2-FIX-2-REVIEW |
| 12-03 ~21:1x-21:4x | **Coherence model**: dirty state follows physical backing; per-consumer generations; OPEN parts; fence-value lifetime; read-lease requirement | H | board |
| 12-03 21:23-22:05 | Generation implementation (262946d03, f46c3199f) | H | CODEX-ARCH2-EXPLODE-* |
| 12-03 21:30-22:17 | ARCH-1 FIX-4 per-run open (6bf276c59), stop at load, FIX-5 retirement path (56ccff1a4) | H | ARCH1-FIX-4-REVIEW, board |
| 12-03 ~22:1x-22:3x | Confidentiality sweep; push guard; this private remote created; public research branches preserved here and deleted from the public repo | rule | ACCESS-REGISTER.md |
| 12-03 ~22:2x-22:3x | ARCH-2 generation runs: 0.6 % divergence with canary (221000); canary off a net loss of about 26 ms (221247) | N | board |
| 12-03 ~22:2x | ARCH-1 FIX-5 run 221730: hot traffic is mapped views | D | board |
| 12-03 ~22:4x | Target set for an adaptive ARCH-2 strategy | H | board |
| 12-03 22:55 | ARCH-1 B1: section-backed heap imports (`4a7a9d50a`); stage-1 run 225957: 9.3-12.9 MiB/frame direct, 176/1084 unleased canary divergences, ~+4 GB WS | D / N | ARCH1-B1-1, evidence/runs/20261203-225957 |
| 12-03 23:48 | B1 read lease + commit-only-imported sections (`5d9b56142`); SEC_RESERVE creation | H | ARCH1-B1-LEASE-1 |
| 12-04 00:26 | ARCH-2 BATCH: one guards take per refresh range (`081003c0e`) | H | board |
| 12-04 ~00:3x | Lease-build runs 003459/003716: sections_opened=0; the file-mapping import refuses SEC_RESERVE-created sections even after commit (E_INVALIDARG) | N / D | ARCH1-LEASEFIX-1, evidence/runs |
| 12-04 ~01:1x | **ALIAS extra-buffer A/B: measured win** (user-relayed): CPU copies -2.2 ms, frame -0.8 ms, card unchanged; ~20 MB/frame of pool view copies no longer copied | D | board, ALIAS-EXTRABUF-AB-1 |
| 12-04 01:08 | LEASEFIX: address-API import on a committed whole view (`7dc3d010a`); protection under the section heap works | H / D | ARCH1-LEASEFIX-1 |
| 12-04 ~01:2x | Run 011645: import works (185 MiB), crash on a store into a leased page (handler chains; section pages not write-watched) | N | board, evidence/runs/20261204-011645 |
| 12-04 01:34 | Lease resume fix (`eab28613d`, CONTINUE_EXECUTION when writable after release) | H | board |
| 12-04 01:39 | ARCH2 VERFAST v1: lock-free per-Key version check (`44c883992`) | H | ARCH2-VERSION-FASTPATH-1 |
| 12-04 ~01:4x | Run 013632: lease works (6.17 MiB/frame, judged 9/0), then orphan-RO crash from overlapping leases | N / D | board, evidence/runs/20261204-013632 |
| 12-04 01:45 | Refcounted overlap protection + orphan net (`53b97effd`) | H | board |
| 12-04 ~01:5x | Overlap run 014635: direct ~6.4 MiB/frame, judged 68/4, stalls/broken/orphans 0; then a view-lookup crash | D / N | board, evidence/runs/20261204-014635 |
| 12-04 02:09 | Per-view lease lookup, handler order, view_mapped protection, host-write waits (`2a1859b7b`) | H | board |
| 12-04 02:16 | VERFAST review: RUN WITH CHANGES (still_closed ordering false at 3 sites; no correctness observer in any config) | H | ARCH2-VERFAST-REVIEW |
| 12-04 02:25 | Lease-lookup review: RUN WITH CHANGES (kernel file reads fail silently; 64-round fault chase) | H | ARCH1-LEASE-LOOKUP-REVIEW |
| 12-04 02:29 | VERFAST fix: still_closed always locks; canary keeps the fast path, 1-in-N re-check (`846c753e5`) | H | board |
| 12-04 02:53 | B1 lease follow-up: writer holds, one fault deadline, lock-independent fence query (`ca41eb564`, exp/codex-b1-lease) | H | CODEX-B1-LEASE-1 |
| 12-04 02:54 | VERFAST re-review: evaluator accepted 16 checks / 16 raced / 0 judged (vacuous pass) | N | CODEX-VERFAST-1 |
| 12-04 03:34 | B1 revision: publish deferred leases BEFORE recording copies; root cause of the 4/68 signature (`176eb3dc9`, exp/codex-b1-rev) | H / CODE | CODEX-B1-REV-1 |
| 12-04 03:40-03:46 | Gates clean (shadow 151/0; arch2 61/0); VERFAST correctness arm requires a positive judged count (`601b701b2`); mutation controls, byte-equivalence and a clean judged run still owed | H | board, SYNC-2026-12-04 |
| 12-04 08:15-08:34 | All-section arbiter runs 081502 and 082900 yielded clean judged gameplay. Run 083408 was the lease-off control | D | CODEX-PROT-OWNER-HANDBACK-1 |
| 12-04 08:50-09:11 | Lease linger was reverted after bypasses and no resolved speedup. The clean arbiter was committed as `611cbbe04`. The prompt timing diagnostic `ea55719cc` is staged with build and run pending | D / H | CODEX-PROT-OWNER-HANDBACK-1, CODEX-B1-PROMPT-TIMING-1 |
| 12-05 18:1x-19:1x | FULL-ARCH-1 integration branch exp/codex-full-arch built and run (exes 227760a2, f3026c0c); OWN_CPUS=auto found to cause the focus slowdown, launchers set to off (user sign-off) | D / H | CODEX-FULL-ARCH-2, evidence/runs/FULL-ARCH-2026-12-05 |
| 12-05 19:05 | DIRECT-NO-MIRROR run 190507: 24 MB/frame CPU copy removed, poison control PASS, frame time at parity with COPY | D | DIRECT-NO-MIRROR-1 |
| 12-05 19:10-19:3x | Alias refusal counters `95ed9599a`; heap twin sync timing `548b5bba0` handed back and merged (not yet run) | H | TWIN-SYNC-1 |
| 12-05 19:2x-20:2x | Twin + alias + 256 lists vs matched COPY: prep -5 ms, frame -0.7 ms (card ~75% busy); correctness arm (UNIFIED_BACK=0, LAZY_LAND=0) +3 ms at ~3500 draws; pace count: no early tokens, face stretch seen anyway (lead: landing put-back) | D | evidence/runs/FULL-ARCH-2026-12-05-evening.md |
