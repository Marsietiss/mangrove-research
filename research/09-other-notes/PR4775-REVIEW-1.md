# PR4775-REVIEW-1: upstream #4775 against our head fix (WC_NO_BACK=2)

Opus, 2026-12-01, paper only (no build, cargo, game, post, edit in a worktree). Subject: [trustno1-coder/VIctory-NVIDIA #4775](https://github.com/trustno1-coder/VIctory-NVIDIA/issues/4775), henriazz10, head 6a4de50f8 (open, unmerged; no review comments). Labels CODE / KIT / MEASURED / [A] author claim / GUESS.
D: = the saved diff (line numbers of d.diff). W: = build-wcnb\crates\victory-gpu\src (head checked: 4d97b1b0d). U: = build-up4526 (upstream 99558945d, an older base of the same file: the PR's own base is not on disk). S: = build-s0 (1f606af3c). "log" = greps by me of the three value-2 logs (wcnb256, wcnb256-kb256, wcnb256-world) and the S0 log 20261201-074327.
ff-done.txt appeared at 09:27:08; before that only file reads and small greps were used. Python was used once, after ff-done, to patch this file. `gh` was used once, read-only, for the PR text. One Exa query, generic words.

## Verdict: COUNT ONLY, and the first count needs no build
#4775 protects ONE of our loss classes (B3: another host copy at the same VIRTUAL address reads a left byte). It does nothing for the class our only cause count shows (title-written pages sent up whole). Nothing in hand shows that B3 is the remaining flicker, nothing rules it out. Our exe ad223dcc already holds a stricter form of the same rule behind a live switch that was never run (section 6). Run that before any port.

## 1. What it does, and ours
**#4775 (CODE).** It is three separate rules, not one:
| switch | where it acts | rule |
|---|---|---|
| `UNIFIED_ALIAS_RANGE=1` (their launcher default, D:12) | only while `VICTORY_UNIFIED_BACK` is set (D:446) | a piece the class / WC rule would leave is cut: bytes under another LIVE copy's span, or ever seen under two copies (`EVER_ALIASED`), are declared (copied back); the rest is left (D:359-383, 315-354). A window counts with its asked hull only, unless it was asked without a size (D:292-310) |
| `UNIFIED_ALIAS_STRICT=1` | same place; wins over RANGE (D:110) | whole piece back if any byte is aliased; drops the 1 MiB owner limit of `UNIFIED_ALIAS` |
| `WC_NO_BACK_ALIAS_SAFE=1` (**not** in their launcher list) | the plain `WC_NO_BACK=1` path (D:674, 723) | whole declared range back if any byte is aliased. **This is the only part that meets our configuration (UNIFIED_BACK=0); it has no sub-ranges** |

Two further changes: the launcher set turns on UNIFIED_BACK `wc,coherent,cpu-only,unknown`, WC_PIECES=1, PC-memory copies, **floor 1 KiB** (D:12-17), so it leaves far MORE on the card than .03 did; and a left range is told to the batched-indirect log (`note_batch_write`, D:657, 705; U:host.rs 12413). That log does not exist in our tree (grep: no `batch_writes`), so it is not a fix we miss.

**Ours (CODE).** `wc_upstream_keeps` (W:shadow.rs 5041): card copy, at least 256 KiB, whole in one write-combined region, no ray tracing. It never asks about other copies. `others_hold` is asked only to COUNT (`wc_strict_refusal`, 5070).
- Value 1 refuses shared copies and is spoiled by later ones. JUDGED: stretched at 256 lists, 23 MB a frame still lands late (board 02:45-02:46).
- **Near-equivalent already in the tree:** `unified_alias` (W:shadow.rs 5236-5250, memclass.rs 448). `1` = [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838)'s rule (owners under 1 MiB). `2` = any copy, AND memory shown at another address through views, a busy table counts as yes. It acts on whole pieces, live copies only, whole windows, no history. It is **not looked at under value 2** (`gpu_writes` 5013-5027: unified_back off returns None). `2` was planned as a heal test (MAX-UNIFIEDBACK-1 :96, :186, :265, :339); I found no board line where it ran.
- What the diff has and we do not: history across re-creation, hull bounds for windows, byte-exact split, late-hit counter.
- What ours has and the diff does not: views.

JUDGED, do not re-propose: unified_back=1 with floor 1 KiB, WC_PIECES=2, alias 1 at 256 lists: shop front clean and -5.17 ms (board 1586, 1605), faces stretched in close-ups (board 1656, 1699). #4775's launcher set belongs to that family; its alias rule is new, its floor is the judged one. SKIP WC_NO_BACK_PC / WC_PIECES (board 1915) also stands.

## 2. Holes: who else can read the left bytes
| Reader / event | #4775 | Evidence |
|---|---|---|
| Title CPU read of unaliased left bytes | **open, not counted** | CODE: nothing lands, no trap |
| Kernel read, DirectStorage source | **open, not counted** | CODE: no hook in the diff |
| Placed texture, or render target memory, over left bytes | **open** | CODE U:8985 `for_each_overlapping` walks title buffers and windows only |
| Views: the same physical page at another address | **open** | CODE: compares virtual addresses only. MEASURED: 8 of our 113 left copies are in that class (world log) |
| Indirect args / constants read through the SAME copy | fine | same buffer on the card |
| ... read through another buffer copy | fixed once seen | declared, so refresh and writer tracking work again |
| A copy made LATER ("late hit") | **counted only.** Its first fill takes old title bytes; later writes of the range come back. A range written once stays wrong for good | CODE D:388-420 |
| Window's `asked` grows | later writes fixed; bytes left before the growth = late hit, counted | CODE D:819-826, 834-843 |
| Copy let go and made again | remembered for FUTURE writes; the let-go copy's own left bytes are lost, not counted (the owner is gone, so no `card_left` to see) | CODE D:400-412 |
| Window taken over by a grown one | old copy leaves `LOOSE`, slots may still read it; not found as a reader | CODE D:885-925 (takeover in `grown`), U:6120 `forward` (writes only) |
| Same-value title store after a card write | unchanged: whole page goes up (kept), taking card neighbours with it | CODE U:4452 comment |
| **Title store on a page whose other bytes were left (mixed page, our B2)** | **open**: the whole page still goes up from stale title memory | same |
| Free / re-use of the address | history cut when a length is given; kept when not (only over-copies) | CODE D:37-60 |
| More than 32 windows starting below | a long window can be missed | CODE U:8985 `.take(32)` |
| `EVER_ALIASED` bounds | two atomics, not a pair: a reader can miss a just-added range for an instant | CODE D:207-230; P2 |

**New finding, P1 (CODE, reachability GUESS): the byte split makes mixed pages itself.** The alias may be 0x20 bytes (our logs show 0x10-0x1910 copies inside the same heap). Those bytes land, the rest of the same 4 KiB page stays only on the card, title memory is stale there.
Sequence: left copy L writes page p whole; alias A covers 0x20 bytes of p; the landing notes p as written; a later take of p by L finds p written and, where it is not judged an echo, sends p WHOLE: L's other 4,064 card bytes are overwritten with old title bytes. `take_landed_in` compares first and skips equal pages (W:shadow.rs 6642-6705), but only with the landing bit set and the CPU side equal. MEASURED: S0 still saw 0.5-1.0 MB a frame of "own echo" SENT in eager mode (harmless there because title memory is complete; harmful under a split). A third copy's landing in p, or a title store in p, does the same with no compare.
Smallest fix: round each alias range OUT to 4 KiB (64 KiB for guarded memory) before the split (the RANGE declared, not a store: the landing still writes only the bytes the card changed). Their five unit tests check only that the two halves partition the range; none would fail here.

## 3. Contract map (kit 10.0.26100.9661, rule ids of docs/contracts)
| Rule | Value 2 today | #4775 rule | Change |
|---|---|---|---|
| LD-A1 one copy, unstored bytes survive | BROKEN (B2-B5) | BROKEN; kept for GPU readers through live same-address copies; new sub-page break above | narrower break, plus one new form |
| MEM-A26 / LD-A11 title CPU reads return the bytes | **BROKEN** | **BROKEN** for all unaliased bytes; aliased bytes kept as by-product | not answered |
| CP-A25 every title store before the submit reaches the card | kept (whole page) except windows (`changes_only`) | same; a late landing in an aliased range can put an older card byte over a newer title store (our stretch class) | possible regression, unproven |
| LD-A15 same byte both write in flight | SILENT | SILENT | none |
| LD-A16 / CP-A2 | REF | same | none |
| LD-A23 texture over the bytes | BROKEN (B3) | BROKEN (textures not looked at) | none |
| LD-A27 kernel reads | SILENT (our own duty) | not kept | none |
| WT-A1 title stores never wait or fault | kept | kept (no trap) | none |
| WT-A20 kernel writes | B2 | same | none |
| LD-A14 narrow writers | SILENT; whole pages take back neighbours | same | none |
| MEM-A9 decommit, GX-A10 re-use | kept | history cut on free only when a length is given | none visible to the title |
**Closer or only different?** The byte sets nest only where the rules are laid on the SAME leave set: alias rule on our value-2 set = strictly fewer left bytes = closer. The PR as shipped (1 KiB floor, PC copies, pieces of mixed copies) leaves MORE than we do, so as shipped it is different, not closer. Neither form keeps MEM-A26 or LD-A11, and no amount of alias tracking can.

## 4. Could it be the remaining flicker?
Candidates: title-mixed pages (B2), same-address second readers (B3, #4775's case), B4, let-go copies (B5), views.
- **For B3 (MEASURED, weak):** our counter says 13 of 113 left copies (world, 479 MB) were "shared" at their first skip, 4 of 110 (kb256), 4 of 66 (1 MiB); plus 8 / 13 / 7 "views". Two limits: the label is also given to lazy copies (W:shadow.rs 5079; LAZY_LAND was 1 in these runs), and it is asked once, so later sharers are not in it. Upper bound by copies; no bytes, no reads.
- **Against B3 (MEASURED, weak):** in every copy-all log I looked at (S0, ffast, c0, copyup, E1) the pairs "copy X read under copy Y's write" have writers below 256 KiB, except one family of 465 KB (0x71b00, seen 1-9 times a log); in the kb256 run writers of that size (0x71ac0) and of 793 KB (0xc1ab0) are still DECLARED, so they are not left copies. No pair has a writer that value 2 at 256 KiB skips. Limits: top-4 list, only writers still in the air.
- **Denied (MEASURED): B4 with a window as the left copy.** All 113 (and 110, 66) left copies are "0 kind": a window would be counted "kind" first (W:shadow.rs 5073). So the 4 MiB windows of the pair list are never themselves left copies. This closes the open point in WCNB-CONTRACT.md B4 ("that the reader is itself a SKIPPED copy is not printed") against B4, and it also means #4775's `asked` hulls matter for us only on the reader side.
- **Against #4775 as the cure (MEASURED, one scene, shop front):** S0 at 256 KiB: sent up over would-be-left copies 5.9 MB a frame = title same-value 3.7 + title changed 1.1 + own echo 1.0 + other copy 0.001 + kernel 0.05. About 80 % is B2, which #4775 leaves alone. But S0 is blind to B3: its `reader` hook fires only when a copy is CREATED over a block that already landed (S:wccount.rs 719, S:shadow.rs 4960), never on a refresh by an existing copy; and 41 GB were taken during missed try-locks. "other copy 0.001" does NOT mean "no other reader".
- What would support B3 (no run): nothing further in existing logs; they do not record refreshes of a reader over a left range. What would deny it: none either. **Honest answer: undecided; B2 better supported by bytes, not by the world scene (REFUTE-2 section 3).**

## 5. Their numbers
- 9.5-35.8 GB a frame is against THEIR own whole-piece decision (their STRICT setting), not against any release and not against us. [A]
- It is declared bytes (`CLASS_BYTES` / `ALIASED_BACK`, the same range declared hundreds of times a frame): no PCIe link moves 35 GB a frame. CODE. Our own line has the same unit: 16-122 GB "not copied back" a frame. So "about 30 MB a frame" is not comparable with our 25 MB of real copy-back, and is not a moved-bytes figure.
- -11.8 % is submit-thread preparation, whole bundle (UNIFIED_BACK + floor 1 KiB + PC copies + RANGE) against v2026.11.30.03 with its 1 MiB rule; 2 alternated runs each, one route, one 5080, about 63-72 ms (16 fps). It does not isolate the alias rule, which can only ADD work to a leave set. [A]
- Not shown: frame time, a run of the same set with RANGE off, any flicker measure, 256 lists, title reads, kernel reads. "late hits 0" is bench only; in real play up to 24 in a second at loads and fades, judged by looking at recordings. [A]
- **For us, milliseconds (GUESS):** our toggle: on 31.6-34.1 ms, off about 44 ms. Adding alias copy-back to our leave set costs 0 to +3 ms (the aliased part of at most 13-21 copies comes back at 256 lists), keeping most of the 10-13 ms. It can also bring back stretches (the late-landing class) in exactly those bytes. No speed gain is to be expected; the gain of the PR comes from the 1 KiB floor, which is judged here.

## 6. Cheapest next step
**Step A, no build (one eye run, exe ad223dcc or later, 256 lists).** Our own rule 2 laid on the same leave set as value 2 at 256 KiB:
`VICTORY_WC_NO_BACK=0  VICTORY_UNIFIED_BACK=1  VICTORY_UNIFIED_BACK_CLASSES=all  VICTORY_WC_PIECES=0  VICTORY_WC_NO_BACK_MIN_BYTES=262144  VICTORY_UNIFIED_KEEP_STORES=0  VICTORY_UNIFIED_READ_BLOCKS=` (empty) `, VICTORY_UNIFIED_ALIAS=0`, then `unified_alias` flipped 0 <-> 2 live.
CODE check: with classes `all` only the floor can leave a piece (memclass.rs `leaves`), pieces 0 = card copy, at least 256 KiB, whole WC (`floor_takes`) = value 2's test, except that it uses the recorded protections instead of the one WC region, so a copy with a GPU-read-only commit in it stays eager. `0` must therefore look like value 2 did (positive control: the user sees the flicker and no stretch; the line "left on the card" must be thousands of MB declared). If `0` does not flicker, the setting is not the same leave set: stop, the test is void.
Watch out: the wcnb256-world launcher sets UNIFIED_BACK=0, UNIFIED_READ_BLOCKS=<file> and UNIFIED_ALIAS=1 itself (its env.txt), so those lines must be changed in a COPY of that run folder; VICTORY_BVH_BUILDER must not be 1 (memclass.rs `held_off` would keep unified_back at 0 and void the run; it is not set in that env). Check the log's "unified memory per frame (unified_back=1 ...)" line before judging anything.
Reads: flicker by the user's eye in the scene that flickers; the line "copied back as another copy holds them X MB" (declared MB, not moved).
- `2` stops the flicker and 0 brings it back: B3 (or views) is it. Then port (below).
- `2` flickers the same: live aliases and views are NOT it; #4775's live part cannot help; only its history / late-hit part is left, so SKIP. B2 stays.
- `2` stretches: late landing in aliased bytes; that is the cost of this family.
This is a switch run, not a count: `2` copies back MORE than `0`, never less, so it only moves toward the contract, but it is not "no change" to what the title gets. Recorder on; sample at 10 frames a second (board 02:46 rule).

**Step B, only if A says B3: COUNT without change (or for the question S0 could not ask).** In build-s0 or build-wcnb, launch-only, off = one load:
- at the skip (W:shadow.rs 5064) note (copy id, range) in a leaf table; at a refresh of ANOTHER copy (W `refresh` -> the take) over those bytes, count stale-read bytes and refreshes, by reader kind (buffer / window / view / texture / Step::Copy source), and whether the reader had taken that page AFTER the left write (then fresh).
- Positive control in the same run: the same counter on declared writes must reproduce the "refreshes under other copies' writes" line (about 10 a frame in the world log, 27 in the last lines of kb256).
- Must fail: L writes, R refreshes = 1; L refreshes its own = 0; R overlaps but never refreshes = 0; the same test with the owner check removed must count L.
- Stop bar: at 256 KiB, world and drive: stale-read refreshes under 1 a second while the control is at least 5 a frame = SKIP; at 1 a frame or more = port. Also STOP if the aliased bytes rounded to 4 KiB exceed 5 MB of REAL landed bytes a frame (a fifth of eager).

**Step C, the port, only after A or B, credit henriazz10 ([trustno1-coder/VIctory-NVIDIA #4775](https://github.com/trustno1-coder/VIctory-NVIDIA/issues/4775)) in commit and CREDITS.md.** Re-implement, not copied: (1) `VICTORY_WC_ALIAS_BACK=1`, launch-only, only with value 2, off = byte-identical (test: the off-path oracle of value 2's table test unchanged); (2) at the skip, alias ranges = others' live spans (our `others_hold` as an enumerator, windows by asked hull when sized, `shown_bytes` for views, the arena and placed textures too), **rounded out to 4 KiB**, plus a history set cut on free and remap; (3) the part of the write under it goes to `defer_gpu_write`, the rest is left; (4) a late-hit counter. It does NOT touch title reads. Tests that must fail first: `a_second_copy_reads_a_left_byte_after_the_write` (fails without 3); `a_split_never_leaves_card_bytes_in_a_page_that_lands` (fails with the byte-exact split of the PR); `a_view_at_another_address_is_an_alias` (fails with the PR's rule); `a_range_written_once_then_read_by_a_later_copy` (fails today and stays open: the PR only counts it). Independent review before a run.
Not ported: STRICT, the 1 KiB floor, PC copies, WC_PIECES, their launcher defaults.

## 7. Sources, per source
- Code graph (src-ondemand): `gpu_writes`, `others_hold` (callers `wc_card_only`, `unified_shared`, `others_hold_any`), `declared_writes` (callers `submit`, `joinable`) found; lines drift about 50 from build-wcnb, bodies read in the trees. `refresh_from_writers` / `peek_overlapping` of the upstream tree are no nodes of it.
- Kit graph: only the general graphics-memory overview (one CPU/GPU address space), plus generic memory pages; nothing about another mapping reading a left byte. The rules used are our contract files' (MEM-A26, LD-A1, LD-A11, LD-A15, LD-A23, LD-A27, CP-A25, WT-A1); no kit text copied.
- Exa (one query, untrusted): an emulator write-up gives each page to a single buffer to avoid overlap, and says that when the CPU writes an unrelated part of a page the GPU-modified neighbours are trashed and left for later: the same class as B2. Another: overlap needs to know who changed the bytes. No numbers for our case.
- Notes graph: gave node names only (wcnoback.rs, VICTORY_WC_NO_BACK); the content came from WORKBOARD / MAX-UNIFIEDBACK-1 by grep.

## 8. Not checked
The PR's own base (6a4de50f8 was read as a diff only; upstream functions from an older tree), whether `forward` in their tree feeds the owner check, Step A itself (no run), the real bytes of any aliased range, MAX-ALIASCARD-1 / -2 in full (their topic is stores into card copies, board 1354-1380, not this), and the section heap.
