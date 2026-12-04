# Runs cited in this archive

Excerpts: `<run id>.txt` here (selected lines only). Full logs stay on the owner's PC; each excerpt names its path.
"Establishes" is limited to what the notes support. One PC, one card, mostly one scene.

| run | build | establishes (DEMONSTRATED) | does not establish |
|---|---|---|---|
| [20261202-070512](20261202-070512.txt) | exe df08f665 | L0 direct reads live: one heap, 3.9 MB/frame direct, 19.9 fps | correctness (picture wrong); any speed gain (no A/B) |
| [20261202-085042](20261202-085042.txt) | 5fbeaad01 | epoch / ring count; 0.02-0.06 MB/frame put back from a GPU-read-only ring | the trim's gain (upper bounds only) |
| [20261202-095849](20261202-095849.txt) | "ready" configuration | the run's own frame figures | a zero-copy gain (direct send routed nothing; cross-run) |
| [20261202-170455](20261202-170455.txt) | onion-in-place arm (4161445d4 line) | frame figures of the arm | a per-draw gain (the compared launch was not matched in draws) |
| [20261203-162631](20261203-162631.txt) | copy-census build 604a25b00 | copy-back classification counters; about 28.8 MB/frame sent whole | its timing arm (void: idle camera swung, memory pressure) |
| [20261203-185018](20261203-185018.txt) | split baseline | 36.5 ms at 6877 draws, memory-pressured, provisional | a clean baseline |
| [20261203-190517](20261203-190517.txt) | BAR windows 3072 MB | 33.9-34.1 ms at 7292-7405 draws | a repeatable gain (one exploratory run) |
| [20261203-192016](20261203-192016.txt) | ARCH-1 6ca32e5f4 | inert: no direct runs | |
| [20261203-192804](20261203-192804.txt) | ARCH-2 11119e449 | engages; copies 40.8-42.1 against 62-66 MB; canary fails | correctness; speed |
| [20261203-194715](20261203-194715.txt) | ARCH-1 5586b39f0 | 0.12-0.13 MB/frame direct | a speed result (camera diverged) |
| [20261203-201516](20261203-201516.txt) | ARCH-1 5babc9abc | 3179 opens; canary 23 runs, 0 mismatched; 0.13 MB/frame direct | creditable frame time |
| [20261203-201834](20261203-201834.txt) | ARCH-2 ec692cc2f | divergences are real (visible geometry lines) | |
| [20261203-210324](20261203-210324.txt) | ARCH-1 89835ff77 | about 18 MB/frame sits in copies with no opened heap | |
| [20261203-214922](20261203-214922.txt) | ARCH-1 6bf276c59 | stop at load; no heap was open (warning was a false alarm) | |
| [20261203-221000](20261203-221000.txt) | ARCH-2 f46c3199f, canary on | 941 divergences in 153406 samples | correctness; frame time (canary cost) |
| [20261203-221247](20261203-221247.txt) | ARCH-2 f46c3199f, canary off | 57.6-68.6 ms against about 34 ms; fault cost | anything about correctness |
| [20261203-221730](20261203-221730.txt) | ARCH-1 56ccff1a4 | no failed or blocked frees; hot traffic is mapped views | a speed gain; completeness of retirement |
| [20261203-225957](20261203-225957.txt) | ARCH-1 B1 4a7a9d50a | GPU consumed section direct reads: 9.3-12.9 MiB/frame and 176/1084 unleased canary divergences (note tally; per-frame counters in the excerpt, last frame 13.3); ~+4 GB WS | correctness (unleased); creditable ms (canary on) |
| [20261204-003459](20261204-003459.txt) | B1-LEASE 5d9b56142 | sections_opened=0: the file-mapping import refuses SEC_RESERVE-created sections | lease behaviour (no import happened) |
| [20261204-003716](20261204-003716.txt) | B1-LEASE 5d9b56142 | the same refusal, three E_INVALIDARG warns (the 185 MiB handle cached per run) | lease behaviour |
| [20261204-011645](20261204-011645.txt) | LEASEFIX 7dc3d010a | address import works (185 MiB section, WS 18.1 GB); crash: a store into a leased page chains | lease correctness at scale |
| [20261204-013632](20261204-013632.txt) | lease-resume eab28613d | the lease works: 6.17 MiB/frame, judged 9/0, broken 0; then an orphan-RO crash (overlapping leases) | overlap safety |
| [20261204-014635](20261204-014635.txt) | lease-overlap 53b97effd | gameplay entry PASS; ~6 s: direct ~6.4 MiB/frame avg, judged 68/4 (board tally), stalls/broken/orphans 0; then a view-lookup crash | cleanliness of the 4 divergences; any ms gain |
