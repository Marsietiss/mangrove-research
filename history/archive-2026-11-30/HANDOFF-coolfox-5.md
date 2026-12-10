# HANDOFF: session 5, 2026-11-27 ~04:15

Rules: WORK\CLAUDE.md + memory (definite-improvements-only, scouts-read-only, dense-progress, no build waits). Log: WORKBOARD.md lines from 02:45.

## Ships
rtx5080/mem10 c4e952d3 pushed 04:3x (user: playable, stretch gone; full session 16.8 fps / 38.8 prep / 11 GPU - the 19.8 in the commit msg was an early partial sample). Local play: play-coolfox\Play-mem10.cmd (VICTORY_LATE_WAIT_LISTS=32 = the stretch fix).
SHIPPED: rtx5080/native = c4e952d3 (fast-forward from e8fbfc9e). Local Play-cfplay.cmd + victory-native.exe = mem10 (old: victory-native-e8fbfc9e.exe, Play-cfplay.cmd.bak-e8fbfc9e).

## Reverted
mem4-fast (scout-built: mimalloc, thin LTO, ABSENT_MS=told, DG #40, COLD_SKIP) -> wrong road texture / flicker. Files in play-coolfox\scout-retired-0305\.

## Build chain (all on native, user plays them via Play-*.cmd; main starts them with Start-Process)
- mem5n b39849dd (victory-mem5): DG #48 #47 #43 #49 + tay PLACED_PADDING (on). Same picture, ~17.2 fps world.
- mem6 d2f60a50 (victory-mem5): + Chezzuss PR #4, DexNom #123, 'texture blocks in brief' diag, POOL_FULLEST / IDLE_FROM_HELD (off). Finding: holes are not the VRAM problem; the sweep is blocked by ~97k idle textures held by slots (asks 3.6 GB, frees 30-144 MB). Lever: slot release refs (AVZ #332) = proposal.
- mem7 54a26c93 (victory-mem7, shared target for mem7-9): VICTORY_GUARD_TELLS_TEXTURES=1 (on in Play-mem7): late texture rewrites -35..-50 %, no fps cost; user: ground a bit better.
- mem8: CARD_FILL_CHECK / TAIL_ZERO / REMAKE (off). Check session: 4 stage-1 fills read early (240 B @0x992738280, 288 B @0x9927384f0, 3424 B @0x99276ed80, 32304 B @0x9939eaa00 = bone palette?), spikes at user's stretch / ground-light-gone moments. Tail = weak candidate.
- mem9 3ce867fb/4e8279b2: + AVZ #412 BC7 rotation fix (on; shirt blocks candidate) + CARD_FILL_CHECK=2 (exact) + CARD_FILLS_ON_CPU=1. RUNNING at handoff: Play-mem9-cpufills.cmd (04:12:43). Then Play-mem9-exact.cmd.

## CARD_STEPS table (user)
0 = no stretch, dark world + black light boxes, 11.9 fps; 1 = worst stretch, clean lights, 16.8; 2 (default) = some stretch, clean lights, 17.2.

## Open
- Stretch / night ground light by camera angle / near-black red van / head tone at start: stage-1 early fills (mem9 answers).
- Van window reflects daytime sky at night (reflection bug, separate).
- Shirt blocks at start: AVZ #412 in mem9; else sparse 6ad1eff1 (counsellor rainbow risk).
- Next batch queue: [Vice-Tay PR #101](https://github.com/TaynanGT/Vice-Tay/pull/101) (watch.rs unguard fast path). RT2b-run.ps1 ready, not queued (user).
- C: ~21 GB: no new target dirs.
