# ARCH2-DIVERGE-3 — a 4 KiB part diverged with no part marked written

Read-only diagnosis. Code: `build-codex-arch2-vf2` @ `601b701b2` (all file:line below are that tree).
Run: `rel045-dev2-check\cause-s5-arch2-canary\bvh-runs\20261204-082122-mangrove-series-s-play`.
Labels: **CODE** = read in source, **LOG** = in that run's `victory.log`/`env.txt`, **GUESS** = inference I cannot prove here.
Constants: `BLOCK = PAGE = 64 KiB`, `KERNEL_PAGE = 4 KiB`, `PARTS = 16`, `WHOLE = u16::MAX` (watch.rs:36-43).

## 0. What "clean" means here (so the two lines can be judged)

- The canary only judges a part when **two** observations agree: `observe()` is clean for it (`consumer.taken[part] == page.written[part]`, and `& !exposure(page)`, backing.rs:648-668), and `stable()` finds the same generation before and after the title read (backing.rs:670-677), and the copy is not landing/pending (shadow.rs:8569-8580). Byte difference on such a part = the model said "closed and taken" while bytes moved. **CODE**
- `exposure(page)` is the OR of every listed view's writable mask (backing.rs:255-257); `hot` in the log is `fallback || exposure(page) != 0` (backing.rs:364-372). So **`hot false` in both lines proves exposure(page) == 0 and no whole fallback** — a real fact, unlike the next item. **CODE**
- `mask 0x0000 live 0x0000` is **not evidence**: the `"backing"` canary site passes hardcoded `0, 0` (shadow.rs:8595-8597; printed at shadow.rs:16531). Ignore both fields.
- `[p0:fail]` is `GetWriteWatch` refusing the page (watch.rs:2964), i.e. **not MEM_WRITE_WATCH memory**; both blocks are `MEM_MAPPED` (`type 4` in `2/4`). So for these blocks the kernel can never corroborate a store, while it does for 73,082 parts of this run (`write-watch-set parts`, LOG). **CODE + LOG**

## 1. Q1 — both events, context, active writers

Line 233501 (06:22:58.562766Z, frame 45649/45650):
```
ARCH2 divergence backing block 0x191ccb0000 diverged 0x0001 mask 0x0000 live 0x0000 copy #3636 0x191ca30000+0x5ac5ac card true landing false pending false:
p0: 5 bytes differ, first 0x191ccb0004 last 0x191ccb001c,
copy 05000000010000000300000002000000  title 00000000010000000100000002000000
| guards: protected true PROTECTED true ARMING false open_parts 0x0000 whole false whole_history false
  foreign false kernel_writes_open 0 backing 0xd48+0x98a0000 views 8
  [0x1913210000 0x191ccb0000 0x19278d0000 0x1928190000 0x193b320000 0x19495b0000] hot false;
  write-watch bit now (no reset) [p0:fail]; windows protect/type by part [2/4 x16]
```
Line 240692 (06:23:55.558575Z, frame 46778/46779): same shape, block `0x191cca0000`, backing `0xd48+0x9890000`, `p0: 95 bytes differ, first 0x191cca0000 last 0x191cca00c4`, `copy f04400400903000011590000f6000000  title 705000602c030000f2440000e0000000`, `[p0:fail]`, `2/4 x16`, `hot false`.

- Same shadow: `copy #3636 0x191ca30000+0x5ac5ac` (5.9 MB, `card true`) in both (LOG). The two blocks are two **different** backing keys 64 KiB apart (`+0x9890000`, `+0x98a0000`), each listed at 8 views whose addresses differ by exactly 0x10000 between the two keys — a 128 KiB object aliased 8 times (GUESS on "object", CODE on the keys/views). views are printed `take(6)` (watch.rs:2972), so 2 views per key are hidden.
- Judged VA state at report time: read-only by our hand, still `MEM_MAPPED`, no open part, no kernel write open, not whole, not armed, not foreign (LOG). Writes cannot have come through *that* VA.
- Divergence rate: 2 among 1,034,438 samples, and 0 among the first 37,076 (LOG 233433/233485/233546/240733/251329). Both then healed by `arch2_fallback_whole` (shadow.rs:8598), which is why `whole-fallback 2` and no repeats (CODE+LOG).
- Writers active over the whole run: `writers [ours:12119 file:6810 pages:0 beside:0]` (LOG 251329), i.e. only (a) our own copies/landings and (b) kernel file reads. **No `pages` (DirectStorage/view) and no `beside` (own-view put) write happened at all**, so those paths are excluded for this run, not merely unobserved.
- Per-frame at both events: `ARCH2 lazy ... landed 0, dropped 0` (LOG 233499/233506/240691/240697) — no lazy landing ever made a guarded page writable; `kernel_writes_open 0` for the block (LOG, same line); `foreign false`.
- `VICTORY_ARCH2_TRACE` is unset in `env.txt`, so absence of `guard fault (open_part)` trace lines proves nothing; do not read it either way.

## 2. Q2 — every path that changes guarded title bytes without a fault, and whether it bumps the generation

Under `ARCH2_PARTS=1` the per-part state is `Backing.written[16]` (backing.rs:13-23) bumped by `advance → invalidate → bump` (backing.rs:233-239, 216-231) and owed through `Consumer.taken` (backing.rs:556-579).

Told / faulting paths — all **bump** (so none can explain a clean-but-changed part):
| # | path | site | bump |
|---|---|---|---|
| A | CPU store through a registered guarded view → fault | `open_part` watch.rs:7519 | `backing::part_open` backing.rs:336-346 → `advance(mask)` — bump; also `invalidate` before the RW change (watch.rs:7552) |
| B | whole-block open (escalation, non-eligible fault) | `open_alone_note` watch.rs:6562, `settle_unlocked` 6854, `open_aliased_note` 7141, `unguard` 7443 | `backing::whole_open` backing.rs:280-293 → `advance(WHOLE)` — bump; `open_parts` dropped |
| C | unmap/remap, guard release | `unguard` watch.rs:7433-7489 | as B — bump |
| D | re-arm / cooldown close (`arch2_adaptive.close_mask`) | `backing::rearm` backing.rs:592-641 | `advance(closed)` per closed view (635) — bump for stores that landed while writable |
| E | ours: copy-back / landing (`copy_mapped` dst, told plain read) | `watch::writing` watch.rs:7603-7641 | opens → whole_open — bump; counted `W_OURS` (7631) |
| F | kernel file read (`ReadFile`/`fread`) | `watch::kernel_writing` watch.rs:7663-7701 | open → whole_open — bump; range held in `g.kernel` until `Drop` (7711-7715, no bump needed: `left_alone` watch.rs:3872-3874) |
| G | our write into title memory through our own view | `host::copy_mapped title_dst` host.rs:16313 → `backing::writer` backing.rs:384 | `Drop` → `written` (394-402) — bump **after** bytes land |
| H | our put through our own never-guarded view (beside) | `put_beside` watch.rs:2830-2892, `beside_parts` 2902-2930 | `backing::written` 2878 / 2913 — bump + per-view `open_parts` mask |
| I | shader bytes landed beside the guard | `landed_beside` watch.rs:4886-4904 | `backing::written` 4902 — bump |
| J | page/`DirectStorage` write through the runtime's view | `title_memory_written(pages=true)` watch.rs:7764-7788 | `backing::written` 7786 — bump. `pages=false` (a plain read finished) returns at 7782-7784: no title bytes of ours, no bump, by design |
| K | "the title wrote this part" diagnostic hook | `wrote` watch.rs:1941-1947 | `backing::written` — bump |

Not writers of title bytes: `memory::take` (memory.rs:687-707) only copies title → our arena and tells `watch::owner_wrote` for **our** page (700); `written_unseen` (watch.rs:2043) only tells the descriptor tracker; `holdpages`/`texgen` are bookkeeping.

No-bump ways bytes can still move in a guarded block (the complete list I could find):
- **N1. A store through a view of the same physical pages that this backing does not list.** The list is `inplace::arch2_views` (inplace.rs:660-679) over a registry keyed by **(section handle, byte offset)** (inplace.rs:367-378). `join` builds `exposed` only from that list (backing.rs:138-194). Any other view of the same physical page — another registry key, or a view we never registered — is writable, never faulted, and its store bumps *its* key's `written` only. Bytes change in the judged VA, generations say clean. **No bump — model-level hole, exactly the stated rule ("dirty follows the physical backing").**
- **N2. A non-CPU writer** (GPU/shader/DMA/driver) writing the section's pages. No CPU store, so no protection change and no fault; and `GetWriteWatch` cannot see it *and* cannot even be asked here (`[p0:fail]`, MEM_MAPPED). **No bump.**
- **N3. A mapping change that puts different physical pages behind a listed VA without the watch being told.** Would need an unhooked unmap/remap; would also leave the VA at the title's new protection, whereas the log shows all 16 parts still `2/4` (our read-only). Unlikely — LOG contradicts.
- **N4. A stale `g.protected` entry for an aliased view.** `join` sets a view's `exposed` to `0` purely from `g.protected`/`arming`/`busy` (backing.rs:174-178), never from a query, and `cover`'s alias protection returns early for ARCH-2-tracked views (watch.rs:6083-6085). I found no path that sets `protected` without a successful `VirtualProtect` (watch.rs:6122-6133, 6219-6220) and every open removes it, so this is an invariant to *assert*, not a known bug.

Also excluded for these blocks by CODE: the unlocked-open paths, which are the natural suspects when `GUARD_OUTSIDE=1`/`ALIAS_PROTECT_UNLOCKED=1` (both set in `env.txt`) — `open_alone_here` requires `!g.aliased.contains(block)` (watch.rs:6544-6546) and `note_sole` only marks `SOLE` for non-aliased blocks (6809-6818). Both diverged blocks are aliased, so every open of theirs took the guards' lock and bumped.

## 3. Q3 — most likely cause, smallest fix, must-fail test

**Ranked cause.** The evidence pins one thing exactly: no CPU store through a *listed* view and no told writer produced those bytes (LOG protections + `hot false` + writer counters), and the kernel could not arbitrate (`fail`). So the writer is outside the model. Within that, best supported first:

1. **GUESS (most likely): N1 — a store through a view of the same section pages that this backing key does not list.** Reasons: it needs no new hardware path; the alias set is a *registry* answer keyed by section handle + offset (inplace.rs:367-378), so two entries showing one physical page each own a separate `written` vector, and a store told to one is invisible to the other; `hot false` proves only that the *listed* views are closed; both blocks are `MEM_MAPPED` (section views, the only place aliasing exists) and the aliased population is where 2 of 1,034,438 samples failed while 0 failed in the write-watchable 73,082 parts. It also fits part-0-only (a small store near a page boundary, twice).
2. **GUESS (possible): N2 — a non-CPU write into the section's pages.** Fits all the same facts, and the data looks machine-produced (`...09030000` 777 → `...2c030000` 812 across copy/title), the object is a 128 KiB region shown at 8 VAs (a resource-view shape), and this tree has shader-write machinery for title memory (memory.rs:710-755). Against it: that tracker's own WARN at 06:22:54-06:22:58 names a different page (`0xb02530000`, LOG 233331-233379), and nothing here tells the backing about a GPU write.

Nothing in the log can separate 1 from 2, and that is a finding: the third `GetWriteWatch` state (`fail`) is treated as "no information" and the part is still judged.

**Smallest fix** (reuses an existing, tested mechanism; switch off by default; no new lock, no new protocol):
- In `join`, when a key's `Backing` is created (backing.rs:146-159), ask `VirtualQuery` for `block * BLOCK`; if `Type == MEM_MAPPED` and `GetWriteWatch` fails for the block, create it with `fallback: true`.
- That is all: `snapshot.dirty` is `WHOLE` when `fallback` (backing.rs:520-521), the block is read whole every take, it can never be answered clean from generations, and the canary cannot diverge on it. `arch2_fallback_whole` already does exactly this at runtime (shadow.rs:8598), so the behaviour is the one the run already used to heal both blocks.
- Switch: `VICTORY_ARCH2_SECTION_WHOLE=1`, default off → old path byte-identical.
- Cost is bounded to section-backed guarded blocks; the part path is kept everywhere the kernel can answer (73,082 write-watch-set parts vs 2 divergent in this run). If the part path must be kept on section views, the fix has to be the *design-rule* one instead: one `written[16]` per **physical page**, shared by every key that shows it, with every writer hook bumping it (N1), plus a told writer for N2.

**Must-fail unit test** (uses the existing harness: `backing::test_plant`/`test_no_seqlock` backing.rs:729-760, `inplace::views_held_for_test` inplace.rs:419):
1. `section_view_write_through_an_untracked_view_is_not_clean`: map one `SEC_COMMIT` section at two VAs, register only VA A, guard it, take a copy so `consumer.taken == written`, then store the same bytes through VA B (writable, unregistered) with **no** `backing::written`; assert `backing::observe(&lifetime, blockA).clean & part == 0`. Today it returns the part → test fails; with `fallback` on section backings it passes.
2. `two_keys_one_physical_page_share_generations` (the design-rule test): register both VAs, `backing::written` for key B, assert key A's part is not clean. Fails today (per-key vectors), passes with physical-page generations.
3. Regression guard: `private_memory_keeps_the_part_path` — a `MEM_WRITE_WATCH` block must still report dirty only for the parts its generation moved, so the fix cannot quietly turn the whole run into whole-block copies.

## 4. One-line answers

1. Two 4 KiB parts, 5 and 95 bytes, in one 5.9 MB shared copy `#3636`, on two 64 KiB section pages aliased 8× each, both `MEM_MAPPED` read-only with nothing open, exposure 0, `[p0:fail]`; only `ours`/`file` writers existed (`pages:0 beside:0`), no lazy landing.
2. Every told or faulting writer bumps (`backing::part_open`/`whole_open`/`written`, backing.rs:280/304/336) — the bump list is complete; the only no-bump routes are a store through a view the backing does not list (the registry is keyed by section+offset, inplace.rs:367-378) and a non-CPU writer, plus the `protected`-belief hole that `join` would inherit (backing.rs:174).
3. Most likely: an unlisted view of the same physical pages (GUESS, N1), possibly a GPU/DMA write (GUESS, N2) — indistinguishable here because `GetWriteWatch` fails on `MEM_MAPPED`. Smallest fix: `fallback: true` for section-backed backings at `join`, behind `VICTORY_ARCH2_SECTION_WHOLE=1`; test: a store through an unregistered second view must leave the part not clean.
