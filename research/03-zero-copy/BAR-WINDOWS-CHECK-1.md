# BAR-WINDOWS-CHECK-1: is VICTORY_WINDOWS_BAR_MB=3072 safe as one arm of the next timing A/B?

Review sub-agent (qwen) for MAX. Read-only: no cargo, no game, no commit, no code edit. Kit not quoted.
Code read at **build-texcam HEAD 0b51433a7** (the exe texcam2 we would A/B); every file:line below is that tree.
Sources used, in order: code graph (`graphify explain shadow.rs::window_mapped_for`, src-current snapshot c651a290e,
lines re-checked in the worktree), the contracts (`docs/contracts/` MEM/LD/CP), our run logs (named below), then grep
of WORKBOARD / MAX-* / SCOUT-INTEL / scout-applied. **Exa not used**: no web question here, the kit contracts + our
code + our logs answered everything (the one external item, the AMD T-pose bundle, is already in SCOUT-INTEL l.589).
Labels: **[C]** code (file:line), **[M]** measured from a named log of ours, **[S]** stated by another (source named),
**[E]** estimate (basis given).

## VERDICT: SAFE TO A/B (with the settings line in section 3)

The lever moves the windows' home from PC shared memory to CPU-mapped card memory (GPU_UPLOAD / Resizable BAR).
The windows are GPU-read-only copies the CPU only WRITES (refresh before submit); **no CPU read of a window's bytes
runs per frame** in the measured configuration, so the write-combined-VRAM read penalty (MEM-A26) is not paid.
It is contract-neutral (MEM-A29 / LD-A12 / CP-A23 kept), VRAM headroom at the shop front is ample, and it frees
~2.0-2.4 GB of host RAM. No CODE change is needed. The only conditions are RUN-CONFIG: observe the zero (name the
`victory_gpu::shadow` log target so `back_line` is seen, not vacuous), keep WC_BAR / WINDOWS_OWN off, and do not run
it on the substrate rig whose my-settings forces WC_BAR=3. ms expectation: neutral to a small win, not a loss.

---

## 1. What moves to BAR/VRAM, and every CPU READ of it

### What moves [C]
- `VICTORY_WINDOWS_BAR_MB` (launch var, default "0") shadow.rs:953. `window_mapped_most()` :966-971 = MB << 20.
- `window_mapped_for(size)` :978-998: if the cap is set, the card budget gate passes (:984-987, `used + size >
  budget/10*8` refuses, i.e. 80 % of the local budget), and the alive-byte cap `WINDOW_MAPPED_BYTES` (:989) has room,
  it calls `host.mapped_card_buffer(size, true)` :993.
- `host.mapped_card_buffer` host.rs:18382-18437: one `D3D12_HEAP_TYPE_GPU_UPLOAD` committed buffer, `ALLOW_UNORDERED_ACCESS`
  (written=true), `Map` once at creation (:18427). **One buffer, no separate CPU side, no card side.** Support is
  `mapped_card_memory_of` host.rs:219-232 = `D3D12_FEATURE_DATA_D3D12_OPTIONS16.GPUUploadHeapSupported` (a resizable BAR
  the system/driver offer), logged "card memory the CPU maps supported=...".
- Called from `loose()` shadow.rs:11590-11602: the window becomes `Shadow::new(buffer, data, gpu, ...)`, `window=true`,
  `mapped=true`, **`card=None`**. `data` is the WC VRAM mapping; `gpu` is the same buffer's GPU VA. So the GPU reads
  local VRAM instead of PC shared memory over PCIe.
- **Which windows**: the loose windows = copies of title memory OUTSIDE buffers (the title's private heap / page pool /
  sections asked through the write watch), `new_window` :11713. NOT title-buffer copies (those are `cards()` /
  `window_card_for`), NOT host texture copies (their own VRAM copies), NOT the WC_BAR copies (`wc_mapped_for` :2093,
  a different switch). The mapped branch :11590 is taken BEFORE `new_window` :11622, so a placed window is single-sided
  regardless of `WINDOWS_OWN`.
- **CPU-side views**: the title never maps a window. A window is OUR copy at OUR VA; the title reads/writes its own
  memory and the write watch refreshes the copy. So there is no title CPU read "through a view" of a window. [C]
- Alive bytes are accounted both ways: `WINDOW_MAPPED_BYTES.fetch_sub` on drop :5240-5241, so the cap counts live
  windows, not cumulative. Reported in `live_span_bytes` :652-656 and `card_stats` out[8] :685-687 (the
  `buffer_mirror_span_mib` of the residency pressure line). [C]

### Every CPU READ of window bytes (`self.data`), and whether a mapped window reaches it [C]
| site | reads | reachable for a mapped window (card=None, GPU-RO)? |
|---|---|---|
| `take_now` word_runs/changed_runs compare :8549-8551 | `self.data` (held) vs title | **NO** - entered only when `self.card.as_ref().filter(...)` is Some (:8516); a window has card=None, so it falls to `copy_as` :8524 |
| `copy_now_one` :8641-8655 | `copy_mapped(dest=self.data, src=title)` | **WRITE only** (the upcheck read-back :8642 needs card.is_some()) |
| `copy_judged` (refresh classify) :8706-8711 | would keep old bytes aside | **NO read** - :8707 `if self.home || self.wc_bar_uav || self.mapped` writes and marks `Unjudged`, skipping the read-back at :8715 |
| `writing` snapshot :6939 / :6962 | `self.data` -> snapshot | only if a shader write is DECLARED for the window; none are (back_line=0, below) |
| `copy_back`/`differing` :7008 | `self.data` vs snapshot | only shader-written copies; none |
| `relay_merge` :7104 | `self.data` -> now | card=None + a `before` snapshot; only shader-written; none |
| `land_back` :9568 | `self.data` -> title | card=None + `before`; only shader-written; none |
| `merge_under_writes` stretch_route :7943 | `self.data` old | only under declared shader writes + stretch_route; none |
| `same_as_reference` :7431 | `self.data` | **NO** for a window - the card.is_some() branch :7427 reads self.data; a window (card=None) uses the `before` snapshot :7435, and returns None early :7414 with no declared range |
| `stale_against_title` :7345 | `self.data` | `VICTORY_REPLAN_COUNT` only (OFF in the A/B) |
| `refresh_check` :8245 | `self.data` | `VICTORY_REFRESH_CHECK` only (OFF) |
| `cpu_side` :9340 | `self.data` | `#[cfg(test)]` only |
| texture hash turn texture.rs:1504-1524 | the texture's TITLE-memory backing | **NO** - reads title memory into the host texture copy, not a loose window |
| `refresh_from_writers` host.rs:5547-5555 (`CardRef`) | card-to-card `CopyBufferRegion` | **NO** - "a copy on the card"; a mapped window has card=None, so it is neither writer nor destination |

**The dominant per-frame path (the refresh) is WRITE-only into the WC mapping.** Every READ path needs either a card
side (windows have none) or a declared shader write (windows get none). The refresh-classify path explicitly refuses
to read a mapped window back (:8707). [C]

### Per-frame CPU window reads, from logs [M]
- The counter is `back_line` shadow.rs:4161-4178 (`BACK_CLASS` :4155): "shader writes looked for on the CPU per frame:
  X MB compared in N ranges of windows outside buffers (Y MB snapshotted), ... title buffers' copies ...". It counts
  exactly the CPU snapshot/compare of card=None copies, windows split out (index 0/2 vs 1/3, :6911).
- **substrate run 20261202-171436** (`rel045-dev2-check\substrate\bvh-runs\...`, shadow target LIVE): every frame line
  reads **"0.0 MB compared in 0 ranges of windows outside buffers (0.0 MB snapshotted)"**, while title-buffer copies
  show non-zero (0.0-0.1 MB in 4-24 ranges). The observer is ARMED (buffer copies fire on the same code path) and
  windows read a true zero. Config there: unified_back=0, WC_BAR=3, WC_NO_BACK=2 MIN_KB=256, L0_DMA=1,
  refresh_from_writers=1. [M]
- **VACUOUS-ZERO WARNING (CONDUCTOR reachability standard):** in the two release-config runs closest to the A/B
  (cause-off 20261203-124021 and texcam 20261203-170200, both unified_back=1) the **`victory_gpu::shadow` target is
  FILTERED** (0 shadow lines in either log). So `back_line` and the window audit are ABSENT there = **no observation,
  not zero events**. The zero is established by (a) the code above and (b) the armed substrate observation, and it is
  monotonic: unified_back=1 leaves MORE on the card than unified_back=0, so window CPU compares can only be <= the
  substrate zero. **But the A/B arm MUST name the shadow target so the zero is OBSERVED in the actual unified_back=1
  config** (section 3). Do not read the release logs' silence as proof. [C]+[M]

### Could it LOSE ms? [C]+[M]+[E]
- CPU reads = 0, so the slow WC-VRAM READ penalty is not paid. The CPU still WRITES the refresh bytes into WC VRAM
  over PCIe instead of cached PC shared memory; write-combined streaming writes are efficient, and the code's own
  capture note says "filling them costs the CPU what it did" (:960-962): card lists 29 -> 26 ms, frame 36 -> 32 ms. [C]
- Our own run: **WINDOWS_BAR_MB=4096 on dev.20, one sample, heavy spot on foot: 48.45 ms @6286 draws vs baselines
  47.0 @6916 / 49.55 @7216 = NEUTRAL** (WORKBOARD l.909). [M]
- [Vice-Tay PR #278](https://github.com/TaynanGT/Vice-Tay/pull/278) (4070 Ti SUPER 16 GB, 55 min, 0 crashes): RAM 20.5 -> 14.7 GB, free 0.7 -> 3.6 GB, **same rendered
  FPS**, local VRAM 7.6 -> 11.0 GB (SCOUT-INTEL l.298, scout-applied 2026-11-27_1855 l.35). [S]
- The GPU side WINS: it reads windows from local VRAM instead of PC shared memory over PCIe on every draw. Net
  expectation **neutral to a small win, not a loss**. The ~2.4 GB RAM freed also relieves the pressure that spoiled
  today's runs (fewer soft faults / less trimming), an indirect ms help. [E]

## 2. Correctness

- **Stale data / the [trustno1 #481](https://github.com/trustno1-coder/VIctory-NVIDIA/issues/481) class (SCOUT-INTEL l.27):** that bug is `VICTORY_WC_BAR=1` placing small WC
  buffers in BAR while `wc_no_back` skips their copy-back, so small-exposure readbacks go stale (~1450 draws/f drop).
  It does NOT apply to WINDOWS_BAR: windows are GPU-read-only, **have no copy-back to skip** (no shader write declared,
  back_line=0), and the refresh writes them WHOLE before submit (`copy_now_one` :8655 copies the full range). There is
  no size cutoff and no partial exposure. The #481 lesson is honoured by construction, not by a MIN_KB gate. [C]
  (Note: `wc_strict_refusal` :6674 and `wc_card_only` :6715 both refuse windows/mapped with `Refused::Kind`, so the
  wc_no_back machinery never tries to keep a window's writes on the card.)
- **unified_back=1 / keep_stores=0:** windows classify GPU-RO; `leaves(ReadOnly, GPU_RO)=true` (memclass.rs:499-505) ->
  left on the card, no snapshot/compare/landing. `floor_takes` memclass.rs:487-495 sets `bar = copy.mapped &&
  !copy.window`, i.e. it EXCLUDES windows (the doc comment "a mapped window ... always" is NOT what the code does -
  a comment/code discrepancy, harmless here because windows are GPU-RO and left anyway). keep_stores=0 means
  `changes_only` is not forced, so the window refresh stays whole. The texcam/cause-off unified line confirms gpu-ro
  311 MB declared, all left; the copied-back classes (wc small/alias, coherent, cpu-only) are CARD copies, not windows
  (back_line window=0). [C]+[M]
- **refresh_from_writers=1:** card-to-card only (`CardRef` host.rs:5547, "a copy on the card"); a mapped window has
  card=None, so it is never a writer or destination. The measured line (cause-off: 13.4 refreshes, 383.6 KB in 31.6
  card copies) is all card copies. No interaction. [C]+[M]
- **texture_gen:** the hash turn reads the guarded texture's TITLE-memory backing (texture.rs:1504-1524) and bumps
  generations on our title-memory writes (host.rs:16321-16323). It does not read a loose window's CPU mapping. Textures
  have their own host copies (VRAM), not windows. No interaction; texture_gen=1/check is safe beside WINDOWS_BAR. [C]
- **CPU-write -> GPU-read visibility:** the same `mapped_card_buffer` mechanism WC_BAR uses; the card canary proved
  CPU store into the GPU_UPLOAD mapping reaches the card (0/1048576 differ) and a card write read back through the
  mapping is coherent (WORKBOARD l.2688). Ordering is the existing submit path's, unchanged for windows. [M]
- **Contract:** GPU-read-only memory keeps MEM-A29 (G) / LD-A12 (REF) / CP-A23 (REF): a conforming title has no GPU
  store there, so it never needs landing; the CPU writes title bytes before submit exactly as today. The home moves
  from PC shared to GPU_UPLOAD VRAM - a host implementation choice, SILENT in the contract, no title-visible behaviour
  change (the title reads its own memory, never the window). PB-18 status unchanged (windows_own=0 pre-existing). No
  new SILENT rule touched. [C]

## 3. Does it need other switches? Exact settings line

No code change. The BAR arm = the A/B control settings PLUS the lever, with observation on and the confounders off:

```
# BAR arm (control = same line WITHOUT VICTORY_WINDOWS_BAR_MB, i.e. =0)
VICTORY_WINDOWS_BAR_MB=3072
VICTORY_UNIFIED_BACK=1
VICTORY_UNIFIED_KEEP_STORES=0
VICTORY_REFRESH_FROM_WRITERS=1
VICTORY_PREP_SPLIT=1
VICTORY_CARD_BUFFERS_MIN_KB=64
# 256 lists, shop front -2029.14,-5326.99,5.98 heading 0, clock 12:00 (as the s2/s4 recipes)
# OBSERVE the zero (else it is vacuous in this config): name the shadow target in my-settings/log whitelist
#   -> back_line "0 ranges of windows" must be SEEN; also watch card's own / shared / buffer_mirror_span_mib
# KEEP OFF (isolate the lever, avoid the substrate confound):
VICTORY_WC_BAR=0            # the texcam tree HAS WC_BAR code; do NOT let a rig my-settings force =3
VICTORY_WINDOWS_OWN=0       # default; mapped branch already precedes the two-sided path
VICTORY_READ_CENSUS=0       # per-read census overhead would perturb a TIMING arm
VICTORY_REPLAN_COUNT=0      # its stale_against_title :7345 reads self.data
VICTORY_REFRESH_CHECK=0     # its :8245 reads self.data
```
- **GPU upload heaps must be supported** (ReBAR/SAM on): confirmed "GPU upload heaps yes" in cause-off 124021 [M].
  On a card without it (the AMD tester, upload_heaps=false) the lever silently places nothing (TESTER-AMD-OOM,
  WORKBOARD l.1675) - not our 5080.
- **Rig trap:** the substrate rig's my-settings.txt is all-on (WC_BAR=3, L0_DMA=1) and overrides ab.py (MAX-MORNING
  08:3x TRAP). Run the BAR arm on the cause-texcheck / cause-off rig, NOT substrate, or move my-settings aside.
- **Both arms** should name the shadow target so logging overhead is matched and the window-read zero is observed in
  each. Optionally `VICTORY_WINDOW_AUDIT=1` for the placement counts (Made::Mapped, winaudit.rs:39/278).
- Picture gate: recorder KEEP, user eye for T-poses / black textures / missing buildings (the un-bisected AMD bundle
  report, section 5). Hard picture goals (skinning faces, RT flicker) still apply.

## 4. VRAM budget on the 16 GB card [M]+[E]

- **Cause-off 20261203-124021 steady in-world (256 lists, unified_back=1, the A/B-like config), "memory limits" line:**
  card's own **5616 of 15209 MB**; shared with the card 4585 of 15058 MB; **GPU upload heaps yes**; process 18737 MB
  private, 467 MB physical free. [M]
- Windows alive ~2812 MB (MEM-REDUCE row 4, substrate 001312). Cap 3072 >= 2812 -> essentially ALL windows place. [M]+[E]
- 80 % gate (:984-987) = 15209/10*8 = **12160 MB**. Headroom from 5616 = **6544 MB >> 3072**. After placement:
  card's own ~5616 + 2812 = **8428 of 15209 MB (55 %)**, well under the gate. Shared falls ~2812 -> ~1773 MB;
  host RAM freed ~2.0-2.4 GB resident (85 % of 2812, MEM-REDUCE L2). [E]
- **Caveat - heavier scenes place partially:** the texcam S3 ROUTE run 170200 showed card's own 9803 of a 13235 MB
  budget at a residency change -> 80 % gate 10584, headroom only ~781 MB, so most windows would REFUSE there. The A/B
  is at the STILL shop front (low VRAM), so headroom is ample; but the lever is scene-dependent and partial placement
  is graceful (a refused window just stays in PC RAM, :987 returns None, no correctness effect). The fluxer 4080 SUPER
  "WINDOWS_BAR rejected on this card model" (MEM-REDUCE archive l.136) is this gate at Series X 4K, not a 5080 limit. [M]+[C]
- The reported budget varies (13235 vs 15209); the gate uses the live budget at window creation, which is early when
  in-use is low, so windows place freely up to the cap. [C]

## 5. Residual risks / watch items (not blockers)

1. **T-poses / black textures / missing buildings** reported by PastiiJay/klbf-lab beta-amd v12 with the BUNDLE
   {LIST_HOLD, WINDOWS_BAR_MB, PORT_CONSTANTS, SOFT_VIEWS, SAMPLERS_MADE, TABLE_NAMED_ONLY, QUEUE_MARKS} on, clean off,
   **being bisected, never isolated to WINDOWS_BAR** (SCOUT-INTEL l.589, scout-applied 2026-11-27_1225 l.24). On AMD
   with SAM off WINDOWS_BAR places nothing, so the bundle's picture break is likely another switch. Our dev.20 run and
   Vice-Tay's 55-min 4070 Ti S run were clean. Not substantiated for WINDOWS_BAR alone on NVIDIA; the user's eye on the
   A/B is the gate. [S]
2. **Observation, not silence:** the release-config logs filter shadow, so the window-read zero MUST be re-observed in
   the A/B config (name the target). A green "0 ranges" with the target filtered would be a vacuous zero. [C]+[M]
3. **Partial placement** at high-VRAM scenes (section 4) - less RAM freed, not a fault. [C]
4. The `floor_takes` doc/code discrepancy (memclass.rs:486 vs :489) is cosmetic for windows (GPU-RO, left anyway);
   flag it for the memclass owner, do not "fix" it as part of this A/B. [C]

## What was NOT checked
- No run of WINDOWS_BAR on the CURRENT texcam line (the only our-line sample is dev.20, board 909; the substrate
  back_line zero is unified_back=0, not the exact A/B config). The A/B itself is the first observation at unified_back=1.
- No card canary re-run for windows specifically (the WC_BAR canary, board 2688, covers the same mapped-buffer mechanism).
- The exact per-frame window WRITE volume (MB) was not pulled from a log; the ms-neutral expectation rests on the
  capture note (:960-962), the dev.20 neutral sample and Vice-Tay's same-fps report, not on a measured write-bandwidth bound.
- Kit text not quoted; the contract ids are from our own docs/contracts (kit 10.0.26100.9661 derived).
