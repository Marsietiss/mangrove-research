# HANDOFF-FRIEND-3: NPC stretch at 64-256 lists in flight (for lxcky77, parallel track)

From the Max session, 2026-11-30 ~12:45 PC clock. Rig: RTX 5080 + Ryzen 9 9950X3D, 32 GB, Series S mode. Kit reference used: GDKX 10.0.26100.9661 (no kit text anywhere here).
Thanks for the overnight work: it is integrated (credited as lxcky77) and reviewed; see section 5.

**Goal:** ship cap 256 lists in flight (about 20% faster per draw than cap 32) without the NPC/car mesh stretch. Deadline pressure today: a 30 fps average. We are trying one fix family here (section 3); please work the alternatives in section 4 in parallel, in case ours fails.

## 1. What is decided (in game, the user's eye, stretch spot -2029.14, -5326.99, 5.98, clock 12)

| Setting | cap 64 | cap 256 | Speed |
|---|---|---|---|
| none | stretch | stretch (rarer than 64) | fast |
| `pass_frame=1` (once-per-frame passes keyed to the prepared frame) | stretch | | fast |
| `frame_throttle=flip` (title flip waits for its oldest presented frame to land) | stretch | | fast |
| **`frame_throttle=gate`** (title frame origin T waits until present T-1 has landed) | **clean** | **clean** | slow: = cap 32 per draw (~6.7 us vs ~5.8 us) |
| `CARD_ALL=1 WINDOWS_OWN=1` | worse | worse | fast |
| `PICKED_WRITES=1` | worse (even the player stretched) | | slow |
| refresh_from_writers 0/1/2, fill_on_card set, resend_split, stretch_fix 1/2, flight capture (256 MB, 0 overflow), present drain 2, RELAY_COPY=0 | stretch | | (judged 28-30 Nov) |
| present drain 1 (settle every flight before the next frame) | clean | | slow |

Also: a tester on another tree saw black forearm patches vanish with the full drain (59/150 -> 0), so black patches are probably the same family.

## 2. The probe result (today, the strongest lead)

Batch 9c, `VICTORY_THROTTLE_PROBE=1`, cap 256, per frame:
- 466 title CPU writes open a guarded (write-tracked) block;
- **83 hit a block that a flight of the PREVIOUS frame, still in the air, WRITES when it lands** (copy-back / landing of GPU results into title memory);
- 132 hit blocks that flight only reads; 0 hit older frames;
- hottest blocks: 0x47ff0000, 0x47780000, 0x477a0000, 0x47fc0000 (19 hits each per frame).

Reading: our landing of frame N's GPU results into title memory happens later than on the console (one memory there), and it overwrites bytes the title already wrote for frame N+1. `gate` hides it by waiting for every landing. (Note: the probe itself costs 20-50 ms a frame; keep it off for speed runs.)

## 3. What we are building now (Max)

On `exp/max-titlewins` (from batch 9c), two live switches, default 0:
- `title_wins` (VICTORY_TITLE_WINS): when an older frame's flight lands, bytes the title wrote after that flight was prepared keep the title's value (console order: later write wins). Must compare with the title's write stamps, not a lagging "before" reference (an earlier design review found that trap).
- `landing_yield` (VICTORY_LANDING_YIELD): a title write fault on a block an in-flight landing will write waits for that flight only (bounded 50 ms).
A reproducer test (stale landing over a newer title write) must fail on the old path first. Then the user judges at 256.

## 4. Please work in parallel on (pick any)

A. **Name the four hot blocks.** What are 0x47ff0000 / 0x47780000 / 0x477a0000 / 0x47fc0000 (allocation class, size, which title buffers; which shaders write them; is it skinning output / bone palettes / a GPU-written vertex stream the title also writes?). If they are GPU-produced and the title only writes them for the next frame, a per-range "card owns it, never copy back" rule may be the clean fix (we tried a broad version - WC_NO_BACK on big write-combined copies - only ~1% speed, no stretch verdict yet).
B. **A cheaper throttle than `gate`.** `gate` waits for the whole previous frame (origin held ~43 ms per frame). A wait only for the flights that write title memory (`frame_throttle=writer` / `writer_n` exist on our 9c branch, untested in game) or only for flights that write the hot blocks.
C. **Landing order.** Make a frame's landing complete before the title's next frame can CPU-write those blocks (fence-ordered landing per block) instead of waiting at the frame start.
D. **Independent check** of the probe's classification: are the 83 "previous frame writes it when it lands" really GPU writes into title memory (copy-back), or our own refresh/relay bookkeeping writes?

Rules we keep: every new behaviour behind a switch, default off = byte-identical; kit-first (what does the console do with one memory?); test that reproduces the problem on the old path first; judge by the user's eye at the stretch spot plus ms at matched draws (walk-sampled, clock 12).

## 5. Where things are (pushed to Chezzuss/VIctory, 30 Nov ~12:50: friend/max-batch9 3c72b69ef, friend/max-batch9-wave 971a439e4, friend/max-batch9c c136650bb, friend/max-parback 588ac940e, friend/max-texback b8da74eeb; titlewins follows when built)

| Branch | What |
|---|---|
| `exp/max-batch9` (3c72b69ef) | batch 8 + alias protect (#3760 port) + your Track A (credits lxcky77, trees unchanged) + submit_split/table_same |
| `exp/max-batch9-wave` (971a439e4) | your wave64 Track B (re-keys every shader translation: own cache dir) |
| `exp/max-batch9b` (aa56a2df6 = 9c) | + pass_frame, frame_throttle 0/flip/gate/writer/writer_n, THROTTLE_PROBE, OWN_CPUS, range_memo |
| `exp/max-titlewins` | in progress (section 3) |
| `exp/max-parback`, `exp/max-texback` | parallel copy-back merge, texback (going into 9d) |

Notes: MAX-THROTTLE-1.md, MAX-PASSFRAME-1.md, MAX-ALIASCARD-1/2.md, MAX-STRETCH-1.md (all in the user's work folder) have the full reasoning, file:line references and the refutes.

## 6. Performance status (for context)

Route (heavy spot + shop front + street, cap 256, batch 9b + OWN_CPUS, frame generation off): 35.0-35.3 ms = 28.3-28.6 fps, P95 ~38 ms. The frame: preparing ~21.6 ms (copies 10.5), copying back ~8.9 ms (the merge of shader-written ranges, land pool capped at 4 threads), card ~5.6 ms. 30 fps needs ~2 ms more.
