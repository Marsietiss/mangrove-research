# STRETCH-BACK-1: Larp's reader-driven copy-back for the blink and the stretch (2026-12-07)

## Answer first
- **Built (S2):** `VICTORY_STRETCH_BACK=0|count|1` (launch variable, default 0, which places no hook and leaves the old path byte for byte). It ports Larp's readback objects. Two detours, `gbuf_create_resource` and `tex_lock` (build b99f876b, bytes checked), find the buffers the title makes to read the card's results back, and every read or write lock on them.
  - `count` classifies each read lock as served, in air, STALE (left on the card) or quiet, and changes nothing.
  - `1` copies back, inside those objects only, whatever any rule would leave on the card (unified_back class rule, wc_no_back, gpu_owned). A lock waits for a copied-back flight still in the air (at most 20 ms).
  - Every other range is declared exactly as without the switch.
  - Branch `max/stretch-back` 0e7d3e78b, queued on the merge train (owner STRETCH-BACK-1).
- **Why ours stretches and Darner's does not (S1).** Darner's "full copy-back under RT" is not full. Its launcher keeps `DARNER_WC_NO_BACK=1` (big write-combined card copies stay on the card) under hardware RT, and its comment says copying write-combined memory back is what stretched skinned bodies, with or without RT (#214) (CODE + EXT). With `VICTORY_UNIFIED_BACK=0` we copy back everything, write-combined included, and `profile-reflect58` does not set `VICTORY_WC_NO_BACK` (CODE). So the step that stretches is **landing the shader writes of big write-combined copies back in title memory**. Our own runs show it:
  - 12-01 eye run: WC_NO_BACK=2 + UNIFIED_BACK=0 gave "stretch gone, flicker reduced not gone".
  - 11-30 ABAB: the stretch flipped with unified_back.
  - Both MEASURED (eye) on older builds.
  - Which sub-step inside that landing does it (refresh, merge under writes, torn fetch) is U_Lim.
- **The conflict the assigner must settle (S4(d) against the stretch).** Under S4(d), unknown readers keep the conservative path, which is full copy-back. Full copy-back of write-combined memory IS the stretch carrier. So the reader route alone can fix the blink only where it is carried by the title's readback objects. It cannot remove the stretch while unknown ranges stay on full copy-back (I_Lim: no identified-reader route covers the skinning outputs; U_Lim: we have not identified who reads them).
  - Options for the user: (i) keep `UNIFIED_BACK=1` (today's profile) and add `STRETCH_BACK=1`, so unknown ranges keep the profile's class rule, unchanged by this switch; or (ii) `UNIFIED_BACK=0` + `VICTORY_WC_NO_BACK=1` (Darner's configuration, a size/class skip, which breaks the conductor's reading of (d)) + `STRETCH_BACK=1`.
  - Recommended: (i) first, because the launch then also tells whether the blink is in the readback objects.
- **S3, the launch:** `Play-reflect58.cmd` + `VICTORY_STRETCH_BACK=1`. Watch the `title readback objects` line (below).

## Scope
| id | status | evidence / what is left |
|---|---|---|
| S1 | done | Step named: landing big write-combined card copies back (Darner keeps WC_NO_BACK=1 under RT for exactly this, #214; our 12-01 eye run with WC_NO_BACK=2 had no stretch). Readers listed below. Sub-step U_Lim. |
| S2 | done (code + module tests), eye open | `crates/victory-gpu/src/readers.rs`, `crates/victory-hle/src/readers_hook.rs`, hook in `Shadow::declare_gpu_writes`, landings in `host.rs`. Must-fail tests below. Whether the blink is carried by these objects is decided by the S3 launch (U_Lim until then). The stretch under (d): see the conflict above. |
| S3 | done | Launch and lines below (not run: agents never launch). |
| S4 | done (tests), (d) conflict raised | (a)-(d) each have a must-fail test (below). (d) as written by the conductor (unknown = full copy-back) conflicts with removing the stretch: assigner's decision. |

## S1 detail
Labels: MEASURED (log or eye), CODE (read in source), EXT (others' source or statements), GUESS.

**Ours at `UNIFIED_BACK=0`** (run 140725, set live 12:10:47Z; MEASURED, victory.log):
- 79.1 MB a frame landed (LAND-CHANGED);
- FETCH_CHECK flagged 29.5 suspects a frame;
- lists in the air peaked at 147.7 (most 210);
- `SHADOW_BACK=2` engaged (1.0 left = 1.0 forced, 64-66 KB).

**At `UNIFIED_BACK=1`:** about 47-55 GB a frame is declared "left on the card (wc)", and the line reads "read blocks none" although the file exists. The read-blocks guard is inert; its key presumably mismatches (GUESS).

**Darner** (e3dc83a; CODE):
- `unified_back()` is None under hardware RT;
- `wc_no_back` stays ON under RT since 12-02 (#214: WC copy-back stretched skin and clothes);
- launcher `DARNER_WC_NO_BACK=1`, MIN_KB=1024, LATE_WAIT_LISTS 256.

**Larp** (CODE, EXT): no general copy-back.
- Readback objects: buffers made with bind 0x80, the readback mark, their own memory, not a texture, in the write-combined or coherent heap. The title reads them 2-3 frames later through `tex_lock` mode 1, and Larp lands their declared writes behind the submission.
- Its texture route (water, region maps, readback items) does not touch this. Our textures are outside the class rule, and `texback.rs` handles water (CODE).

**Title CPU readers of card-written memory, and what the RT lighting depends on:**
- Readback objects (above): occlusion and visibility results the title uses to cull and pick. The RT lighting is fed by the title's choices, so it depends on them (GUESS: this is the blink's candidate carrier, tested by S3).
- RT instance rings the shaders rewrite in place (Larp's `gbuf_rtobj_create_instance_rings_q`). A whole-page send over shader writes left on the card is the second candidate (GUESS, U_Lim).
- Host RT reads vertices from draw card copies, instances from the copy path's copy, and transforms from title memory at submission (CODE).
- The shadow chain outputs (`shadow_back`) are already forced back. The blink persists with them (MEASURED, eye 12-07).

**Why `UNIFIED_BACK=1` blinks** (GUESS): it leaves far more on the card than WC_NO_BACK does: any copy piece of 1 KiB or more, windows and PC copies, the noncoherent class, and the 1.3 GB pool the title reads.

## S2: what was built
- `readers.rs`: Larp's rule (`readback_object`), the objects table, the admission line (creations = held + not readback by kind + refused by kind + unaccounted, which must be 0), `declared()` (counts copied back or left inside objects; at `1` returns the gaps to declare), `landed()` (told by `relay_land` after the flight's fence, and by the synchronous path), `read_locked` / `write_locked` (classify; wait at `1`), and the frame line.
- `shadow.rs` `declare_gpu_writes`: if the switch is on and the write touches an object, the rules run into a list, then the forced gaps are added. Otherwise the rules run directly (one load when off).
  - Side effect, harmless: `ub_left` may stay set on a copy whose only left piece was then forced back. That costs whole sends of up-to-date title memory, nothing else.
- `watch.rs`: objects are let go at the 4 free / unmap / remap sites, beside `shadow_back::let_go`.
- `readers_hook.rs`: the detours run the title's functions as they were (Larp replaces them). Our part is wrapped in `catch_unwind` and logs nothing inside. They are placed only when the switch is on and the hash and bytes match; otherwise the line says NOT TRIED / NOT ALL.

**Contracts:**

| step | rule | how |
|---|---|---|
| forcing the copy-back of left ranges inside objects | MEM-A26 (CPU reads of WC memory return the GPU's bytes); LD-A1 (one copy: a GPU store changes the title's bytes in place) | KEEPS both where a leave rule broke them |
| the title reads 2-3 frames later without a fence | LD-A20 | SILENT. Our wait makes our landing come before that read, which on the console holds at once |
| the wait respects the producer fence | LD-A2 | KEEPS: landing comes after the relay's fence, flight by flight, before the title is told |
| the identification itself | none | A TITLE rule (Larp's analysis), not a console rule. SILENT; it only copies back more and waits |
| the detours | none | Rewrite the first bytes of two title functions and call them as they were: SILENT, as heap_hooks and finals_hook |

## S4 and the tests (must-fail cases)
Module tests via tools\lock (MEASURED 14:5x-15:0x; logs W\locks\stretch-back-test-{gpu,hle,ub,mutant}.log):
- `cargo test -p victory-gpu --lib readers`: 12 passed, 0 failed (the 9 readers tests and 3 other tests whose names match).
- `cargo test -p victory-hle --lib readers_hook`: 2 passed.
- `cargo test -p victory-gpu --lib shadow::unified_back_tests`: 11 passed, including the 9 that were already there (no regression).
- Mutation run, to confirm the must-fail cases. With the hook in `declare_gpu_writes` removed and the wait in `write_locked` removed, three tests FAILED:
  - `readback_objects_get_what_the_card_wrote_with_the_switch` fails first at its positive control `the exposure is counted`, because without the hook nothing is counted.
  - `readback_route_keeps_aliases_writable_and_tracked` fails at `the first alias declares the whole object`.
  - `readers_write_lock_waits_for_the_flight_in_the_air` fails.
  - The source was restored afterwards and the tree is clean.
- Not run: mutants for (c) and (d); the mutation run covered only the hook and the (b) wait. The full check.py is the conductor's job, once per train.

**The stale read**, through the real `declare_gpu_writes`: `shadow::unified_back_tests::readback_objects_get_what_the_card_wrote_with_the_switch`.
- `count` leaves 0x11 (positive control, Left counted).
- `1` gives 0x22. MUST FAIL without the hook: it would give 0x11.
- (d) is also checked here: every range outside the object, and the noncoherent region beside it, is as off.

**(a) aliases:** `readback_route_keeps_aliases_writable_and_tracked`. Two copies of the same title memory both declare the object. Protection and classes are unchanged, and the memory stays CPU-writable. MUST FAIL if only one copy is routed, or if a protection or class changes.

**(b) newer CPU store:** `readers::tests::readers_write_lock_waits_for_the_flight_in_the_air`.
- `count` counts the store late.
- `1` waits for the landing first. MUST FAIL without the wait.

**(c) producer order:** `readers_read_waits_for_the_producing_flight`.
- Landing 7 does not release a read of submission 8's write; landing 8 does.
- With no landing told, the read is Unobserved, never Served.

**(d) unknown readers:** `readers_unknown_ranges_are_not_routed`. Also `readers_stale_in_count_served_in_route`: only the gap inside the object is forced.

**Observer and admission tests:**
- `readers_admission_line_accounts_for_every_creation`
- `readers_line_says_when_nothing_observes`
- `readers_rule_is_larps`
- `readers_off_does_nothing`
- hle: `readers_hook_refuses_another_build_or_other_bytes`
- hle: `readers_hook_reads_buffers_and_locks_as_the_title_lays_them_out`

## S3: the one launch (MAX launches; the game is the user's)
- **Exe:** the integration exe after the train with `max/stretch-back`.
- **Launcher:** `R\play-coolfox\Play-reflect58.cmd` (`profile-reflect58`: `UNIFIED_BACK=1`, `SHADOW_BACK=2`), plus `VICTORY_STRETCH_BACK=1` (a launch variable).

**What to watch, and when:**
1. **At start**, the console and log: `readers 2 of 2 placed (VICTORY_STRETCH_BACK=Route; ...)`. If it is `NOT placed`, the arm answers nothing: stop.
2. **First frame line after the load**, next to `shadow chain copy-back`, the line `title readback objects (VICTORY_STRETCH_BACK=1, ...)`:
   - `detours 2 of 2 placed`;
   - `creations seen N` with N > 0 and `unaccounted 0`;
   - `held > 0`.
   - If held is 0 with creations > 0, the class refusal (`refused ... class`) says why.
3. **Positive control, every line in play:** `left on the card X KB in Y writes (Y forced back ...)` with Y > 0. That is what `count` would show as STALE, so the exposure is real in this config.
4. **The answer:**
   - `STALE (left on the card) 0.00`;
   - `served + waited` close to `read locks on them` (reads > 0 a frame, otherwise NOT EXERCISED);
   - `in air` near 0;
   - write locks `not landed when the title stored 0.00`.
5. **The eye:** the user's "rays miss for one frame" blink in the spot where it showed today (after a minute of play).
   - Blink gone: the carrier was the readback objects.
   - Blink still there while the line reads STALE 0 and served > 0: the carrier is elsewhere (next: the RT instance rings, whole-page sends over left writes).
   - Stretch: with `UNIFIED_BACK=1` it was not seen today (MEASURED, eye). Do not switch live to 0 for it; that arm is the user's decision (conflict above).

**Optional second phase,** only if the user OKs (ii): live `VICTORY_UNIFIED_BACK=0` needs `VICTORY_WC_NO_BACK=1` at launch (a launch variable), so it is a separate launch, not a phase.

## Not checked
- No run (agents never launch). The blink carrier is not proven (U_Lim, see S3).
- Detour sites: the bytes are compared, not disassembled. Larp's table says nothing branches into the displaced bytes (U_Lim).
- The wait cost under load is not measured; it is a correctness arm (NO CAPTURE by the brief).
- The inert read-blocks guard (key mismatch) was seen, not fixed; outside this scope.

## Sources used
- **graphify-code:** shadow / declare_gpu_writes / unified_pieces / relay_land callers.
- **graphify-notes:** stretched triangles, unified back, UNIFIED_ALIAS, WC_NO_BACK verdicts.
- **Exa:** one search on D3D12 readback-heap hazards. EXT: `Map` does not synchronize, a readback must wait for the producer's fence, and N-buffered readback rings read old frames without waiting. That matches the title's 2-3 frame readback and (c).
- **Kit:** through `docs/contracts` (MEM-A26, LD-A1, LD-A2, LD-A20), kit 10.0.26100.9661. The contract text was read; the raw kit pages were not opened, because the contracts already state these rules with their kit sources.

## STRETCH-FIX-1 (2026-12-07 16:1x): STRETCH-REVIEW-1's four P1 fixed
- Branch `max/stretch-fix` = this branch (0e7d3e78b) + ONE commit 1a5a3995d; queued on the merge train 16:14 (owner STRETCH-FIX-1, `VICTORY_STRETCH_BACK=0|count|1`, launch, default 0). Merges clean into integration 84fefc132. Full note: `notes\current\STRETCH-FIX-1.md`.
- P1-A: the wait number is stamped at submission (`Shadow::writing` -> `readers::writing`, after `preparing(N)`), not at translation. P1-B: `readers::landed` is called only after the bytes are in title memory (`relay_landing`, `hand_back_told`; sync path and settle-without-relay included). P1-C: every read before the landing waits (`LANDED < back` alone). P1-D: an object goes on any allocating creation over it and on the title's `gbuf_release_parts` (third detour, Larp's, credited). P2-1 Release/Acquire on `LANDED` fixed; P2-3 fixed; P2-4 (ii) and P2-5 counted on the line; P2-2 and P2-4 (i) I_Lim (reasons in the note).
- MEASURED (tools\lock, 16:07-16:11): victory-gpu 23 passed, victory-hle 2 passed; 14 of 14 mutants killed, including the reviewer's two defect mutants (`number`, `hostorder`) and the 7 behaviour mutants.
- Lines MAX reads at `=1` (one `title readback objects (VICTORY_STRETCH_BACK=1, ...)` line per interval):
  - `detours 3 of 3 placed` (else every zero is NO OBSERVER);
  - `unaccounted 0 (must be 0)`; `refused [... overlap 0, full 0]`;
  - `L let go (A by a creation over them, B by a release of their memory in X releases seen)`: X > 0 over a long run, held bounded;
  - `left on the card 0 KB` inside objects; `STALE` 0; `unobserved` 0 after the first landing; `in air` ~0 (= reads that hit the 20 ms limit);
  - write locks: `not landed when the title stored` 0;
  - cost: `lock waits for a landing N a frame, M ms a frame waited, A ms each on average, longest L ms` (L near 20 = the limit hit);
  - `landed through submission S` rising.
