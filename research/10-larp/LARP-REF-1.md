# LARP-REF-1: Larp's own build on this PC, the number behind "Larp level" (MAX, 2026-12-07 08:17-08:24)

Run: `W\ref\larp-run` (a copy of the user's packaged Larp v1.1.12; `max-run.ps1`, scripted pad input `max-input.txt` = A through the menus, then the left stick forward from 240 s), Series X, frame cap 60, its saved settings (DLSS, preset M; output size the title's own). Log `W\ref\larp-run\logs\max-ref.log.err`, memory samples every 10 s `max-ref-mem.txt` (process counters; card = nvidia-smi total used). One launch. Picture `LARP-REF-0822-1.png` (opening cutscene, clean).

MEASURED (Larp's frame line, 5 s windows):
| | Larp v1.1.12 | ours, exe 49ff6133f (runs 080627 / 081201) |
|---|---|---|
| start scene, ~6,250-7,000 draws | 23.9-28.7 ms | 37-45 ms at 6,500-7,600 draws |
| 11,000-11,900 draws | 26.0-33.4 ms | not run at that draw count today |
| preparing | 2.7-7.1 ms | 26-28 ms |
| copies to the card | 0.0 ms, 0.3-0.4 MB a frame | ~10 ms, 31-39 MB a frame |
| copying back | 0.0 ms, 0.0 MB | ~3 ms, 0.6-0.7 MB |
| process private / working set | 21.1-21.9 GB / 11.0-11.5 GB, flat over 4 min | 28.9 GB / 17-21 GB |
| physical memory free | 4.4-5.5 GB | 1.2-1.4 GB |
| card memory used (all processes) | 10.7-11.0 GB | card's own 11.7 GB of 14.0 (our counter) |
| slow windows while loading / moving | 81, 252, 67, 56, 48, 468, 67, 76 ms (8 of ~55 windows) | 75 ms once in 2 min (081201); 130-200 ms after minutes of driving (073029) |

What it says: Larp is not at 60 either here (24-29 ms), but its submitting side prepares a frame in 3-7 ms where ours takes 26-28, and it copies ~0.4 MB a frame where we copy ~35 MB and copy back. Why (its memory model) is not read yet: LARP-FORKS-SCOUT-1 S2 (notified 08:22). Limits: one launch; different draw counts; Larp's scene began in the opening cutscene; our numbers come from runs with PREP_SPLIT=2 on (instrument); no profiler capture of either.
