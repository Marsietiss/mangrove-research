# ARCH2-EXPLODE review (independent, 2026-12-03 21:45)

Diff `7f8478c02..262946d03`, worktree `build-arch2`. No game, no cargo, no code edit.
**Verdict: RUN WITH CHANGES.** Do not run `262946d03` as it is. The core generation model is right. One lost-write path
remains, the canary would give false and blind answers, and the cost paths can eat the prize.
Everything below is CODE (read, not run). All findings are **I_Lim**. Repository check and build: not run (also not by the author).

`bk` = `watch/backing.rs`, `w` = `watch.rs`, `s` = `shadow.rs`.

## P0

**P0-1. A re-arm uses a stale view list, so a newly mapped view stays writable and unseen** (CP-A25, MEM-A16).
- `views_mapped` (w:7588) returns early if no view of the bytes is `PROTECTED`, so nothing registers the new view.
- `snapshot` does not call `resolve` for a tracked block (bk:277-281). `consumed` (bk:321-384) re-arms only the views in
  `page.exposed`. The old `cover` path looked the views up after setting `PROTECTED`; this path does not.
- Sequence: `writing(one)`, `writing(two)` (both whole-open) -> title maps view `three` -> take through `one` closes
  `one` and `two` -> store through `three`: no fault, no bump -> next take sees dirty 0. Lost until some other open of
  `one`/`two` happens to call `resolve`. The same applies if the mapping races a re-arm.
- Smallest fix: in `consumed`, call `resolve(&mut g, block)` again **after** the `protect_here` loop. A new view enters
  as WHOLE exposed, and any later mapping sees `PROTECTED`.
- Must-fail: exactly that sequence, rest 0, bench switches; the copy through `one` must hold the byte stored via `three`.

## P1

1. **Canary false divergences on shared pages.** `update_backing` passes `taken` (a subset of the *requested* parts) to
   `arch2_canary` (s:8378), which compares all 16 parts (s:8597+). A sub-block asking with an owed, unrequested part is
   counted as a divergence. `eff` adds only legacy `open_parts` (s:8616), empty for shared blocks, so a store through
   another view during the take counts too. Each one sets the sticky whole fallback. "Flat divergences" can fail on
   correct code, and the savings go with it.
   Fix: after reading the title bytes, take the backing's state and judge only parts that are PROTECTED and
   consumed == gen (the model's own "clean"). Count the rest as unjudged.
2. **Canary is blind to the dangerous case.** `dirty == 0` breaks with `taken == 0` and nothing is compared (s:8357-8377).
   P0-1 and any missed bump are exactly "dirty 0". The zero is no observation (CONDUCTOR rule).
   Fix: sample dirty-0 asks too (PROTECTED, caught-up parts must equal title memory), with a planted must-fire.
3. **Shared blocks are never clean for every non-backing consumer.** `guard` skips them (w:5243) and `consumed` removes
   `clean` after protecting (bk:369-377). So every legacy `writes()` asking reports them WHOLE with a new note: textures
   (`texture.rs:1440/1486`) re-read. `update_backing` also never marks `copied.pages`, so `page_is_stale` keeps
   answering stale under shader-write ranges (`stale_under_writes` / `merge_under_writes`, possibly flight settles).
   Not a lost write; possibly large cost. Share of title memory affected: U_Lim.
   Fix: let the journal be one more consumer (clean after its report when nothing is exposed; every bump clears
   `clean`/`PUBLISHED` on all views of the key), and mark `copied.pages` for wholly taken pages.
4. **Pages can stay OPEN for good.**
   - Sub-range ask: `wanted |= requested` includes edge parts (bk:295), but `taken` advances only if the ask covers the
     whole part within the buffer (bk:344). A draw asking 256 bytes mid-part never consumes it. Re-arm (bk:348-355) is
     blocked forever, and `known` stays false (full take each time).
   - Dormant copy: one live `Shadow` that does not ask again also blocks re-arm for all.
   - Then every other copy re-reads the exposed parts on every asking (after a whole open: 64 KiB). Worse than baseline.
   - Fix: `wanted` only for fully covered parts. For dormant copies, drop the all-caught-up precondition: correctness
     comes from the close bump, not from waiting. This changes a stated point of the user's model, so it needs their word.
   - Must-fail: a sub-part ask, and a second idle copy; `writable(view)` must become false after rest.
5. **Hot-path cost (question 6).**
   - `nothing_new`, `nothing_new_snap` and `update_free` each call `inplace::shared_blocks` (s:8243/8283/8323): views
     lock, one BTree lookup per 64 KiB of the range, a Vec. This is paid by unshared ranges too.
   - A shared block loses the lock-free skip: at least one guards-lock take per asking even when clean, three when dirty.
     `copied` is held across the take, and `take_all`'s threads are not used.
   - `snapshot`/`consumed` are O(consumers x parts) + O(views); `resolve` is O(views) with a `phys_of` Vec clone on every
     fault and open. There is no `MANY_VIEWS` (64) cap, so a widely mapped page also costs O(views) `VirtualProtect` per
     re-arm under the lock.
   - Every re-arm copies twice: take, protect + bump, `changed()` -> take again (s:8355-8373). Protecting and bumping
     **before** the snapshot gives one copy with the same guarantee.
   - Fix: cap or decline widely mapped pages; re-arm before snapshot; count shared-block askings, bytes, re-arms and us.

## P2
- `forget` hands the lone survivor to `unguard` even if we never protected it (w:8419); filter on `protected`.
- Legacy retake (`arch2_legacy_refresh_again`) turns a whole-opened page's mask into WHOLE, so the canary skips it
  without counting a skip.
- No counter shows how many backing records exist or how often `update_backing` runs. Add one (reachability).
- The single-view "store during rest, second asking still reports" test was removed; the new single-view test stores once.

## The questions
1. **Model.** Per-part generation, bumped by fault (w:7325), told writer (bk:188) and whole open (bk:166): yes, for
   registered views (P0-1). Per-copy consumed cursor, no shared clean bit: yes. Snapshot before the read and consumed =
   that snapshot: yes (s:8357-8368, bk:345). OPEN dirty for every consumer: yes (exposed union, bk:~300-312). Close bump
   **after** the protection takes effect: yes (`protect_here`, then `advance(closed)` under the same hold, bk:369-384).
   Re-arm only when all caught up: yes, literally (P1-4). Views as access paths only: partly (P0-1). Can one copy's take
   clear another's pending write: **no**. Concurrent CPU write vs GPU read: not claimed.
2. **P0 A-D.** For registered views closed by construction: A (shared blocks skip `guard`'s cover; `alias_note` /
   `protect_alias` refuse), B (whole opens bump the shared record; stale `open_parts` dropped; mask captured per block,
   only while protected), C (shared blocks never use the own-view re-arm), D (`open_parts` kept; fallback is a flag).
   P0-1 is a remaining C-like hole. Whole-race reclassification: **gone** (classifier and counter removed); mismatches
   count as divergences (but see P1-1 and the P2 skip).
3. **Bench path.** `resolve` (bk:114) links all views from `inplace::phys_of` into one record, created lazily. The sites
   (guard skip, `open_part` -> `part_open`, the whole opens, `Shadow::update` -> `update_free` -> `update_backing`) gate
   only on `arch2::on()` and are reachable with GUARD_OUTSIDE=1, ALIAS_PROTECT_UNLOCKED=1, decouple 3. Not observed in a run.
4. **Must-fail tests** (bench switches set thread-locally; rest 10 s). Red replay on the base: **not run**; below is my reading.

| test (w:) | real path | on 7f8478c02 |
|---|---|---|
| repeat store via other view (15387) | `Shadow::update` | should fail (A) |
| whole open seen from other view (15404) | `Shadow::update` | should fail (B) |
| two copies / one backing (15421) | `Shadow::update` | **likely passes**; also passes with a shared cursor, because the part stays open. Not must-fail. Close the page before b's take |
| store during take (15438) | backing API only | no such API (compile error is not a red). Catches "consumed = current" |
| open, take, unfaulted store, re-protect (15461) | backing API only | same. Catches a missing close bump; its last assert reads title memory, so proves nothing |

   Missing: P0-1, sub-range canary, sub-part / idle-copy re-arm, D with a really open part.
5. **Off.** Every new site I read is gated on `arch2::on()`; behaviour with `PARTS=0` unchanged. **Locks:** new nesting
   `copied` -> guards (`update_backing`, legacy retake); I found no guards -> `copied` path. The canary releases `pending`
   first. guards -> views existed already. `wrote` / `landed_beside` / `put_beside` / `writer` add guards takes; I found no
   caller holding guards or the journal. Not an exhaustive proof.
6. See P1-3, P1-4, P1-5. Whether the 18-22 MB/frame survives: **U_Lim** until shared vs unshared bytes are counted.

## Before the run (smallest)
P0-1, P1-1, P1-2, P1-4 (sub-range part at least), each with its must-fail; a real two-copy test; counters from the P2 list.
Fix or count P1-3 and P1-5 in the same build, then `tools\check.py` and a build. Judge ms only after the eye check.

## Sources
graphify-code first (`explain` on `writing`, `unguard`, `update_free`, `guard`; its snapshot predates ARCH-2, so lines
are from the worktree). Run 201834 `env.txt` and log tail read. graphify-kit / GDKX: not queried (host bookkeeping; rule
ids from the ARCH-2 notes). graphify-notes: not queried (WORKBOARD tail and grep used). Exa: nothing external to settle.
