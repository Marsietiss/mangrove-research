# TREE-VANISH-2: foliage-vanish events in run 171544 against the cull count (analysis only: no run, no build, no code change)

Labels: MEASURED = recording / log, CODE = read in cullcount.rs, GUESS. Kit: SILENT (host-side cull bookkeeping). Exa not needed.
Sources: recording 20261201-171544-mangrove-series-s-play.mkv (74,973 frames, 60 fps, index = pts order), victory.log (10,770 cull lines).
Scripts and the 64x36 dump are in the session scratchpad only; images are in W\TREE-VANISH-2-img\.

## 1. Clock alignment (MEASURED)
rec time r (s) = log time - 15:15:48.884Z, i.e. log = 15:15:48.884Z + r.
- Five 5-second log stalls match five frozen spans in the recording; the picture resumes within +/-0.13 s of the prediction
  (rec 201.87 / 356.68 / 479.72 / 532.70 / 539.70 against 201.85 / 356.73 / 479.59 / 532.61 / 539.60).
- Fine fit: mean picture change at the recorded frame of each cull line, offset scanned -0.30..+0.30 s in 10 ms steps in 7 windows of 45-100 s:
  the peak is at +0.01 s in all seven (title ran 20-34 fps, a line every ~45 ms). Clock error about +/-20 ms.
- Limit: a picture change "at the same time as" a line cannot tell line k from k+-1..2 (near-equal spacing, display lag unknown).
  So the title-frame window around an event is +/-2 frames uncertain. I took lines -3..+4 around the nearest-in-time line and also looked at -5..+6.

## 2. Events (MEASURED)
Scan: every recorded frame at 64x36 gray; event = jump larger than max(0.3, 2.5 x local median of frame-to-frame change), returning to within 35% in 1-8 frames
(still-camera noise is 0.02-0.4). Looked at as images (tiles before / event frame / after): ev_195.400, ev_778.750, ev_849.233, ev_963.717, ev_965.717,
ev_973.750, ev_976.433, ev_155.750 (.jpg, in W\TREE-VANISH-2-img\).

| rec s | log time Z | rec frames | mean | where | verdict |
|---|---|---|---|---|---|
| 195.400 | 15:19:04.284 | 2 | 99 -> 108 | upper-left sky/trees (+58 per block) | FOLIAGE (palm fronds gone, trunks stay; image) |
| 195.767 | 15:19:04.651 | 2 | 100 -> 109 | same | foliage (scanner only) |
| 196.417 | 15:19:05.301 | 2 | 101 -> 110 | same | foliage (scanner only) |
| 196.717 | 15:19:05.601 | 2 | 101 -> 110 | same | foliage (scanner only); 0.6 s before the log stall at 15:19:06.25 |
| 778.750 | 15:28:47.634 | 2 | 46 -> 48 | top-left tree canopy (+20) | FOLIAGE, weak (image) |
| 849.233 | 15:29:58.117 | 3 | 84 -> 86 | mid-picture trees/bushes (+18) | FOLIAGE, weak (image) |
| 963.717 | 15:31:52.601 | 2 | 57 -> 63 | lower half grass/bushes (+17) | FOLIAGE (image); menu open, FG off |
| 965.717 | 15:31:54.601 | 2 | 57 -> 68 | trees + lower grass (+50) | FOLIAGE (image) |
| 973.750 | 15:32:02.634 | 4 | 57 -> 65 | trees (+40) | FOLIAGE (image); FG now on ("39 shown / 28 rendered") |
| 976.433 | 15:32:05.317 | 3 | 57 -> 65 | trees (+40) | FOLIAGE (image) |
| 155.750 | - | 6 | 29 -> 2 | whole picture | REJECTED: logo fade to black |

9 foliage events (the earlier 4 plus 5 more, 3 of them in the stall region or weak), 1 rejected. The camera moves for most of the run, so only still or slow scenes can show a weak
event: this is a floor, not a rate. Lowering the threshold to 0.15 in still scenes added nothing.

FG test (menu crop scan): the options screen changes at 963.53, 965.13, 970.13+970.50, 975.83, 976.25 s. Events lie +0.18 s (963.717), +0.58 s (965.717),
+3.2 s (973.750), +0.18 s (976.433) after a change: two at +0.18 s, one at +0.58 s, one none near. They do not begin at the FG on-switch (first one at 963.7 with FG off;
FG on shows at 973.75). 195-196 s (FG off, no menu) and 778/849 s (no menu) have events too. So FG is not the cause; menu activity may raise the odds (n=4, GUESS).

## 3. Cull fields at the events (MEASURED)
10 windows (title frames -3..+4), each against 40 random cull lines of the same +/-10 s, events +/-8 frames left out.
Zero in all 10,770 lines, so they cannot tell good from bad frames: dropped (no reason ever), home missing, no copy, no view, off 4, "not asked" of the cull lists,
"no dispatch of any counted program".
Constant in good and bad frames: slots made null (2 per tree/prop dispatch), off 16 (tracks the dispatch count), left-out SHARE of refreshed+left-out bytes (0.78-0.96 everywhere).
Values outside the control range were only refresh bytes, group counts and view counts, which follow scene load (the 195-196 windows are a quieter scene than their controls, 976.433 refresh bytes 3-5% over): I do not read these as signal.
One window differs in kind, event 963.717 (direct count Tree / TreeImposter / Grass / Prop):
- f125023 @963.717: 2/2/1/3 ; f125024 @963.749: 1/1/absent/1 (grass cull missing, refresh asked 9 views against 31) ; f125025 @963.800: 3/3/2/5 ; f125026: 2/2/1/3.
That is the frame-split form ("1 direct then 3 direct"); it lies on the picture change. So 1 of 10 events has a split frame. Splits (tree direct count x3 or more from one title frame to the next)
occur 67 times in the run (about one per 19 s, for example at rec 951.1, 960.5, 968.9 with no event): a split without a vanish is the normal case (66 of 67), and 9 of 10 vanishes have no split.
Chance coincidence of one match in 10 events: roughly 0.1. The match is weak evidence either way.

## 4. What is NOT counted (so "no field differs" is limited)
- Only the Sig fields (CODE, cullcount.rs): direct, indirect, dropped + reason, home/missing/no copy/no view/off 16/off 4/null slots, count of views with left-out bytes.
  Bytes, groups and args are printed only on a line printed for another reason; carried (identical-Sig) frames have no byte data of their own.
- Left-out bytes are summed over the views' ranges (whole-heap UAV declares the 174 MB heap written, TREE-VANISH-1), ~90% in every frame: this cannot show whether the LIST's bytes were left out.
- Nothing from the card after the cull: group counts and indirect args are title-memory values at record time (maybe last frame's), not what the card wrote.
- No wave64 pairing, no barrier/ordering, no ring/list contents, no root-descriptor views, no ExecuteIndirect window records.
- Alignment +/-2 title frames; recording scanned at 64x36 (small foliage below the floor is missed).

## 5. TREE-VANISH-1 causes against this data
1. (5a) refresh left out under in-flight writes: 40% -> 25%. Not shown, not excluded; the left-out share is the same ~0.9 in every frame, event windows inside the control range; the counter cannot see the list's own range.
2. Cull dispatch not run / absent for a frame: 15% -> 25%. dropped = 0 over the whole log, but 963.717 sits on a half-frame (grass cull absent, other programs 1 of 2-3 dispatches). 1 of 10 only.
3. List view null / off 16 / home missing: 15% -> 5%. Home missing, no copy, no view, off 4 are 0 in the entire run; nulls constant; off 16 only follows the dispatch count; no event window differs.
4. Card-side hazards between cull output and indirect args (5b/5c/5d): 20% -> 35%, by elimination only: everything the host sees agrees between event and normal frames for 9 of 10 events. Not measured.
5. Wave64 pairing wrong: 10% -> 10%, not counted.
Excluded by this run: a dropped dispatch, a null / off-4 / missing list, FG as the trigger.
Summary: for 9 of 10 events no cull-count field differs from the neighbouring frames; one event shows the split artefact, which occurs 66 more times without a vanish.

## 6. The single next counter
Read back the card's own result of the cull: copy the CS_DrawBatch indirect argument buffers (and the cull output counts) after the cull dispatch into a 3-slot readback ring mapped 2 frames late;
log per frame the sum of instance counts per dispatch and a line whenever any batch is all zero or under half of the frame before. Full args in a vanish frame = the draw side lost it (cause 4);
empty args = the cull read a bad input (1/2/3/5). Cost: one CopyBufferRegion of a few KB to ~50 KB per frame plus a UAV -> COPY_SOURCE barrier on those buffers; < 0.05 ms CPU, no GPU wait with the delay.
Needs a build (list.rs / draw.rs near execute_indirect) and a run that catches an event (0.2-0.5 a minute here: a 10 min run gives about 2-5). Zero-code addition for the same run: VICTORY_DROP_REASONS=1; recorder on to re-derive the offset from stalls.

## 7. Addendum: cuts and events in four recordings (coordinator's question; MEASURED unless marked)
Method: cut = a picture step of at least 30 (mean abs change on the 64x36 picture) that stays (the picture 8 recorded frames later is still 15+ away); steps less than 20 recorded frames apart form one cut group.
Game frame = one picture step (the recordings show 10-13 title fps in 175347 and 164350/165247: a step every 4-7 recorded frames; diff 0.0 between). Run 175347 was read from a copy of the still-growing file (23,518 frames = 392 s; birth 17:53:55.458 local).
Clock for 175347: rec r = log - 15:53:55.458Z + 0.044 s (picture-step hits at the line times 37% against 14% chance, peak sharp over +/-0.01 s; still +/-1 line of display lag).

| run | cut groups | per minute | events given / found | nearest earlier cut group to each event |
|---|---|---|---|---|
| 175347 | 56 | 8.6 | 211.30, 249.25 | 211.17 (+8 rec frames = 2 game frames after the cut step), 249.08 (+10 rec = 2 game frames) |
| 171544 | 43 | 2.1 | 9 foliage events (this file, section 2) | 2.2 / 2.6 / 3.2 / 3.5 s (the four at 195-196), 67.8 s, 37.3 s, 58.8 / 60.8 / 68.9 / 71.5 s: none within 2 s |
| 164350 | 31 | 3.7 | 130.75, 131.10, 166.30, 248.43, 257.35 | 14.0 s, 14.4 s, 4.0 s, 11.4 s, 20.3 s (166.30 and 257.35 are inside runs of fast camera steps; 257.35 is itself a 47-step jump) |
| 165247 | 55 | 3.0 | 159.82 | 5.0 s |
Reading: only the two 175347 events follow a cut closely, and both at the SAME distance: the second game frame after the big step (steps at -13 / -8 / -3 / +2 / +7 recorded frames for 211.3,
-15 / -10 / -5 / +2 / +7 for 249.25; cut = the 46.5 resp. 53.2 step; event = the small 2.9/4.7 step, return = the next step 2.2/4.1). Images: W\TREE-VANISH-2-img\run175347_211.3.jpg and run175347_249.25.jpg (six tiles = the six steps; tile 4 = the frame with the island/tree vegetation gone, tile 5 normal).
In the other 14 events (171544, 164350, 165247) there is NO cut 2-8 frames before: nearest 2.2 s to 20 s. So "N frames after a cut" holds for 2 of 16 events only. 175347: 2 events in 56 cut groups. Why not more: unknown. The whole-picture gone-and-back detector finds none of them after cuts (camera still moving) so the other 54 groups are NOT checked, only "not reported by eye". Earlier events are not cut-related.

Cull lines at the cut (175347, log frame numbers, +/-1 line):
- 211.3: step -13 = f37273, cut step -8 = f37274 (line at rec 211.159), -3 = f37275 or none, event +2 = f37276 (line 211.331), return +7 = f37277 (211.422).
  Program set: f37273 T,G,P (TI absent), f37274 T,G,P,DB (TI absent), f37275 T,TI,G,P,DB (TI back), f37276 TI present.
- 249.25: cut step -10 = f37670 (line 249.097), -5 = f37671; TI absent in f37668-f37671; TI back in f37672 (line 249.319, +4), event at +2 = f37672 (+/-1), return f37673 (249.371).
=> in both events the vanish frame is the first or second frame in which CS_Tree_BatchCull_ImposterOnly (89d08e56) runs again after being absent for 2-4 frames after the cut.
Over the whole 175347 log: TI absent in 94 of 2509 lines (3.7%), 67 absent-to-present transitions. In lines 0..+4 after a cut: TI absent 23.5% (n=243) against 2.0% far from cuts (n=1880);
CS_DrawBatch absent 7.8% against 1.5%; tree dispatch count 2.9 against 2.4; left-out bytes 12.8 against 8.2 GB; tree groups[0] 74 against 196; refresh bytes 824 against 893 MB (no change); null slots follow the dispatch count (2.9 against 2.4);
dropped, home missing, no copy, no view, off 4 still 0 everywhere in this log (2509 lines). 12 of 50 mapped cuts have TI absent at the cut line, 14 of 50 get TI back within +1..+4 lines: 2 of those 12-14 are the known events, 0 of the 36+ others are known events.
So the batch list IS different after a cut (TI missing, fewer groups, more left-out), but this also happens at 10-12 cuts without a reported vanish: a necessary-looking, not sufficient, condition (GUESS: needs a per-cut look at the pictures).
For 164350 and 165247 there is no cull count (older build): no log side.
What is not counted (adds to section 4): the title's reason for skipping the imposter cull (host counts what is recorded, not what the title chose not to record); camera-cut time in the title; the order of cull / copy-back / visibility read.

Mechanism candidates if the answer is "second game frame after a cut" (GUESS; 2 events only, so not "always"):
1. Read-back latency of visibility (the most direct fit, 2 frames): the title reads the GPU-written visibility / occlusion result from memory 1-2 frames late; our copy-back of card-written pages (the HUD's "copy-back" 4.9-8.3 ms) lands those bytes in title memory. At a cut the late result belongs to the old view, and the imposter list for the new view starts one frame later. Code places: card/copy-back landing (unified_back, wc_no_back, shadow.rs update/update_around, TREE-VANISH-1 5a/5c), draw.rs "window" for execute_indirect (5760-5830).
2. Temporal occlusion data from the previous view (hi-z of last frame): after a cut it wrongly culls the new view for one frame; this would also explain TI missing first. Lives in title shaders; host code only if the previous frame's depth/hi-z twin is stale: depth twin copies (host.rs depth twins, 'twin copies per frame').
3. List built from the old frame's camera: title CPU builds the batch lists from the camera of frame N-1 or N-2 (its job record is read 1-2 frames after the camera moved); host-side effect only through the list's refresh (shadow.rs refresh under in-flight writes, 5a). 
None of these is shown. To decide: the readback counter of section 6, plus one line per frame for the camera matrix (title frame vs the matrix the cull's constants hold) on a cut.

## 8. Addendum 2: "look away and back", not a cut (user's words for run 175347). Section 7 called the swing a cut: that wording is withdrawn.
Method (MEASURED, 64x36 gray, game frame = one picture step, steps = frames with change > 0.3): top-band brightness (rows 0-7, columns 24-63) gives the view: horizon about 135-142, look-down 70-72 (211.3) resp. horizon 81 / down 51 (249.25).
A gone-and-back detector on picture triples (step in >= 1.2, step out >= 1.2, the picture after the return closer to the one before than either step, steps < 14 recorded frames apart) finds exactly 2 candidates in the 392 s of 175347
(211.333 and 249.283, 2995 steps), so in this run the two events are the only ones the picture can show. It also finds 159.817 in 165247 and the 195/778/849/963/973/976 s events of 171544 (so it works on the known ones).
Log clock for 175347: log = 15:53:55.502Z + rec s (section 7).

(1) Distance from "trees back in view" to the vanish frame
| event | down view began | down view length | first horizon step | steps (game frames) to the vanish | recorded frames / ms | frame time on the overlay |
|---|---|---|---|---|---|---|
| 175347 211.333 | 210.28 s (step -102) | 19 game frames (1.5 s) | -8 (top band 77 -> 142, one half-swing at -13) | 2 (-8, -3, then +2) | 10 / 167 ms | 85.6 ms (12 fps) -> 2 x 85.6 = 171 ms |
| 175347 249.283 | 248.5 s (steps -47..-15) | 5 game frames (0.5 s, after a fast swing down at -52..-31) | -10 (51 -> 81) | 2 (-10, -5, then +2) | 12 / 200 ms | 102.9 ms (10 fps) -> 206 ms |
Both: first horizon frame, one more sharp horizon frame, then the vanish frame, then the trees back: N = 2 game frames after the first horizon frame (the user's "2-3 sharp frames" agrees if the blurred half-swing frame is counted as the first).
Look-up swings in 175347 (top band +25 within 2 steps): 36 (some in groups). Followed by a vanish within 8 steps: 2. So 34 swings without a vanish are the control; their down-view lengths are 4-247 game frames
(events: 20 and 4; no-vanish swings of 4, 5, 5, 6, 6 frames exist, e.g. rec 253.38, 220.0, 281.48, 257.18, 57.42). So the look-down length does NOT decide it.
Other recordings: no look-up swing precedes the events at a fixed distance. Time from the end of the last big swing run to the event: 164350: 130.75 s = 46 s, 131.10 = 6 game frames (0.32 s), 166.30 = 6 (0.55 s, inside a 21-step swing run), 248.43 = 18, 257.35 = 39;
165247 159.82 = 51 s; 171544: 15 / 28 / 50 / 61 (the four at 195-196 on one swing end), 161, 120, 248, 283, 27, 39 steps. These are the strong whole-picture flashes (steps of 17-47 on entry and exit) and the still-menu events: other things, not shown to be this one.
Distance is therefore constant (2 frames) in the two 175347 events only; "always N after a look-away" is shown by n=2 events against 34 swings that did not do it.

(2) Frames, milliseconds or lists?
- Frames: 2 and 2. Milliseconds: 167 and 200 (ratio 1.20) = the ratio of the two overlay frame times (102.9 / 85.6 = 1.20): the delay follows the game's frame time, so it is constant in FRAMES, not in ms (n=2).
- Lists: the overlay line "lists n / 256" is a once-per-second sample (frame time, prepare, RAM change in the same tick), so it cannot be read per frame: 0 before and 97 after one tick in 211.3 (the tick fell between recorded step -3 and +2), 0 throughout in 249.25. The host line "lists in the air peak" per second: 211.3 = 110.8 (most 135), 249.25 = 104.0 (most 114); 15:58:00-15:58:01 (7 s earlier, no event) peaks 131 and 147 (most 167 and 193). Both events sit at about 104-111 in flight: too alike to separate "N frames" from "N lists" (a lists-based delay would give about the same N here). To tell, the delay must be measured at a clearly different lists-in-flight (see 4).

(3) Look-down length: 19 and 5 game frames (above); event distance 2 in both: no dependence on it, which weakens "a late result from the look-down view whose age grows with how long we looked down"; it fits a fixed pipeline depth.

(4) The hypothesis and what else fits (all GUESS; none shown)
H1 (to break): a late result of the look-down view ("not visible") is applied N frames after the trees are back; a late landing into title memory would do it; delay follows lists in flight.
 For: N = 2 in both events; the vanish is one frame (the result of one view); trees back one frame later (the next result is from a horizon view).
 Against: the delay did not vary with the look-down length; lists in flight were nearly equal, so lists are not shown to matter; the count of the cull inputs (section 3) never showed a null / missing / left-out change at an event window, and the late-landing copy-back is already counted (left-out bytes 0.9 share always).
H2 stale previous-frame depth (hi-z / depth twin from the frame 1-2 before, reprojected): culls trees that were behind the deck in the look-down view; would show on the first horizon frame (-8) more than at +2 unless the depth is 2 frames old. Our code graph has no occlusion code (query "occlusion hiz depth pyramid" returned depth twins and title_raise only): the title's own shader.
H3 the title's own late visibility: the title's CPU reads its visibility mask 2 frames late (own pipeline, console behaviour); host-silent, shows as N = 2 independent of lists and of host timing. Nothing in our code makes it N=2 (it would follow the title's frame ring).
H4 a card-side hazard on the cull output (TREE-VANISH-1 4): no distance rule needed; here 2 of 36 swings.
Separating measurements:
 a. Card args read back after the cull (section 6): empty/low args on the vanish frame with a normal list = the cull's input (H1/H2/H3 title side); full args and no trees = draw side (H4).
 b. Move lists in flight on purpose (e.g. VICTORY_PRESENT_DRAIN=1, or the frame throttle) and repeat the look-down/horizon move 10 times: N constant in frames = title pipeline (H3/H2); N following lists = our late landing (H1).
 c. For H3 vs H2: log the frame stamp the title writes next to its visibility result (title memory read at record time, as args are now) and the age of the hi-z/depth twin bound to the cull: a stamp 2 frames old on the vanish frame names the source.
 d. Zero code: VICTORY_POP_WATCH=<from>-<to> with VICTORY_POP_FOLDER (popwatch.rs: every presented frame read back, compared with neighbours, blips and lone blocks counted and saved) around a repeated look-down/up move catches the events without a recorder and puts them in the log with a title frame number.

What each source gave: notes graph (graphify, docs/graph/notes): 'occlusion' returned only the switch names VICTORY_OCCLUSION / VICTORY_REAL_OCCLUSION (no code or result behind them in the files I grepped); 'visibility readback' returned VICTORY_READBACK(_POOL) and the in-flight readback notes (WORKBOARD 15:11, 15:34), nothing on a vegetation result; 'late landing' returned latency.rs and the bury-thread port (not related); 'pop in' returned popwatch.rs (above, usable as measurement d). Code graph (src-current) on occlusion / hi-z: nothing (title-side). Kit and Exa not used (host-side question).
