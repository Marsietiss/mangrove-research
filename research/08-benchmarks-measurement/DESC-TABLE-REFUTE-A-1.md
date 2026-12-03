# DESC-TABLE-REFUTE-A-1: independent refute, lens (a) contract and data loss

Refuter, 2026-12-02. Documents only: no code, no cargo, no game, no network write, no
worktree edit. Baseline read: `build-l5-pb14` at `8c2ad1e` (clean tree). Design read:
`W\DESC-TABLE-HOOK-DESIGN-1.md` (841 lines). Contracts read: `W\docs\contracts\{CP,GX,WT,MEM,LD}.md`
and `zero-copy.md` (PB-1..22; PB-13 the only H_Lim; PB-18 amended). Also read:
`CONDUCTOR.md`, `CLAUDE.md`, `PROJECT.md`, `MAX-MORNING.md`, `WORKBOARD.md` tail,
`SUBMIT-DESCRIPTOR-REFUTE-B.md` (the source of the design's measured numbers).

Every `file:line` below was read in `build-l5-pb14` unless it names another tree. Labels:
CODE = read in the baseline; MEASURED = quoted from a named run; KIT = contract rule id;
I_Lim / U_Lim / H_Lim per the HARD rule. PB-13 stays the only H_Lim. Nothing here is
declared impossible.

---

## VERDICT: BUILD WITH CHANGES (count stage only; the live cache stays unbuilt)

The design's central finding is correct and I could not break it: bind-time translation is
NOT a pure function of table bytes. D1 (host view generation), D2 (bind context), D3 (list
epoch) and D4 (CBV data at submit) are each real in `8c2ad1e`, so a contents-only key is
invalid. The design's own recommendation, count only, is right for safety: stage 1 observes,
it does not change what is made, and its off-path is byte-identical.

But the count as specified cannot decide the go-bar it names, and the live cache has three
data-loss P0s that the design's "fails closed" wording does not close. The changes required
before code are in the count definitions (P0-4) and in the text (P0-1..P0-3); the changes
required before the live cache are larger. The verdict is therefore BUILD WITH CHANGES,
scoped to the count stage, not BUILD THE COUNT ONLY, because the count's `pure_reuse`
definition would measure the population the existing memo already serves (P0-4).

---

## 0. What I verified in the baseline (the central finding stands)

| Design claim | Baseline line read | Result |
|---|---|---|
| `State::tables` per stage, timed as `part::TABLES` | `draw.rs:2436`, `:2438` | MATCH |
| `table_entry` resolves `handle = table + offset*4`, reads `[u64;4]`, `same_known(list.epoch(), key)` | `draw.rs:4923`, `:4927-4931`, `:4940`, `:4944` | MATCH |
| `tables` memo key `(table, n, RecordHash)`, reader key, epoch gate | `draw.rs:5093-5106`, `:5113` | MATCH |
| Selected indices from root constants via `user_value` | `draw.rs:5062-5075` | MATCH |
| Span `n` from `max_dword` and `selected` | `draw.rs:5079` | MATCH |
| `fresh_tables` per list, cleared on release/reset | `draw.rs:816`, `:970`, `:1603-1617` | MATCH |
| CBV data copied at submit: `snapshot_placed_constants` / `scratch_held` / `defer_constants` | `draw.rs:5258`, `:5262`, `:5271` | MATCH |
| `view_at` refuses a stale generation: `*current == generation` | `descriptor.rs:1528-1538`, `:1533` | MATCH |
| `mirror` re-reads the record under the slot lock (CC1-CC4e) | `descriptor/host.rs:4119`, `:4155-4161` | MATCH |
| `HostList::epoch` bumps on `changed_something`, read via `epoch()` | `host.rs:12980-12991` | MATCH |
| `fresh_tables.clear()` per list and epoch-gated memo | `draw.rs:970`, `:5113` | MATCH |
| Lane's `settle(Ask::Lists)` waits each `Recording` | `queue/behind.rs:730-732`, `:750`, `:759` | MATCH |
| Ring hooks: `+0x4d9f450/+0x4e32460`, take `+0x5c280`, give-backs, writer `+0x325b4f0`, thread-local arrays | `ringhook.rs:30-33`, `:47-55` | MATCH |
| Exact-byte hook API (`hook_entry`, `redirect_call`, `patch_bytes`, `hook_entry_scan`, `PROLOGUE_MAX`, `after_stub`) | `victory-loader/src/callhook.rs:164,142,297,281,182,309` | MATCH, but callhook is `victory-loader`, not `victory-hle` (the design's sources line puts ringhook and callhook both under victory-hle) |
| `HEAP_HOOKS` (340 places) absent from this baseline | `grep` over `crates/` | MATCH: no `heap_hooks.rs`, no `descriptor_sites.rs`, no `heap_sites.rs` |
| Measured context: 42,337 calls / 123.9 ms pool; lane 39.3-40.4 of 39.7; title 0.0 ms room | `SUBMIT-DESCRIPTOR-REFUTE-B.md:124-127` | MATCH |

The rest of the design's line citations I sampled are accurate to within a line or two:
`prepsplit.rs:200/207/330/665`, `perf.rs:360/1816-1819`, `thin.rs:322/325`,
`readcensus.rs:1-60` and `:38-44`, `draw.rs:5187/5191/5275/5280`, `descriptor/host.rs:278/704/1295`.
The citation errors that matter are in P2-1.

**The central finding is confirmed.** I could not construct a counterexample to D1, D2, D3 or
D4, and each is visible in the code cited above. A cache keyed on table contents alone is
wrong. The design is also right that the surviving lever must be keyed on the full tuple and
validated at bind, and that it refines, not replaces, bind-time translation.

---

## P0 findings (data loss or decision-blocking; each must be answered in the text)

### P0-1. The design asserts both "no re-read" and "bind re-hashes"; only one is implementable

Sequence:
1. List A binds table T at content generation G. A cache entry is stored for
   `(backing, G, view tuple, reader, context)`.
2. The title rewrites T before list B at a writer site the census did not hook (one of the
   nine windows is absent, or the copy is done by a libc memcpy the nine windows do not
   cover; the design admits the coverage census is not clean).
3. No stamp fires. List B binds T. The cache lookup finds G still current, the view tuple
   still current, the reader equal.
4. The implemented path decides the outcome:
   - if it trusts the stamp and skips the read (design 0.2(i): "stamp so an unchanged table
     need not be re-read/re-hashed across lists"), the bind serves the G translation and the
     draw reads a stale descriptor: a STALE HIT, data loss;
   - if it re-reads and re-hashes at bind (design 8.2: "a content-hash re-check per cached
     bind"), the write is caught, the cache misses, and the read saving the stamp was
     supposed to buy is zero.

The design gives both readings in different sections, and its own must-fail C10 forces the
second: "a plain store to a cached table range from a writer the census missed MUST force a
re-read". Nothing else can force it. So either C10 is unimplementable (the stamp cannot see
the miss) or the prize claim is withdrawn.

Why the write watch does not automatically rescue it: `xmem.rs:185-191` sets
`MEM_WRITE_WATCH` only on an auto-addressed (`base == null`) non-placeholder reservation.
Whether the ring is watched therefore depends on how the title reserves it; the design does
not establish it, and the ring is the upload pool whose chunks are likely physical-page
mappings (placeholders cannot be watched, per the code comment). The design's "guards/watch
stay armed as the backstop" (section 11, BOOK-LIVE) is UNKNOWN for the ring, not established.

Smallest fix: state the safe branch as the only branch. A cache hit re-reads and re-hashes
the table span at bind, and the stamp buys only the view resolution and the make, not the
read. Withdraw the 0.2(i) read saving until section 4.3's coverage census is clean, and if
the watch does cover the ring, add the per-bind journal ask as the completeness detector
(`watch::ask_once` / the journal "written since asking N") instead of the stamp alone.
Must-fail: C10 as already named, plus `stamp_hit_without_reread_is_refused`.
Class: I_Lim (a complete detector exists) plus U_Lim (ring watch coverage unmeasured).

### P0-2. The stamp covers guest writers only; our own descriptor writes into table ranges are invisible to it

This is new and is not in the design's coverage census.

Sequence:
1. The title creates a view directly into a descriptor slot that lies inside a table range
   (the Create*View HLE writes our representation `[VIEW_TAG, i, generation]` into the
   caller's handle). The write is ours: `descriptor.rs:1488-1496` (`record`), called at
   `:1579, :1602, :1614, :1711, :1722, :1745, :1752`.
2. List A binds the table and caches the resolved view.
3. The title creates a different view over the same slot, or a view over a resource that
   reuses the index. Our HLE overwrites the record again. No guest builder runs, so a
   guest-writer stamp does not move.
4. List B binds the table. The cache key still names the old record generation and the old
   resolved view. The old view is served.

The design's section 4.3 enumerates guest writer RIPs and the 340 heap hooks. It never lists
our own `record()` writes, which are a writer class entirely under our control and entirely
invisible to a guest hook. This is the same shape as the "our own writes must be told to the
journal" rule that WT already has (WT-A9, WT-A22).

Smallest fix: every `descriptor::record()` into a range that the cache can serve bumps that
range's stamp (the layer owns this path, so no hook coverage problem), and section 4.3 counts
layer writes as writers. Must-fail: `layer_descriptor_write_forces_reread`.
Class: I_Lim.

### P0-3. On a cross-list hit the CBV data copy is not recorded; "the submit-time copy always runs" is false for the hit path

Sequence:
1. Table T holds a CBV entry. The title binds T in list A. The making loop reaches the CBV
   branch and calls `list.defer_constants(to, address, size, ...)` (`draw.rs:5271`), which
   records a deferred copy for list A. At A's submit the data is copied from the address.
2. List B binds T with the same record and the same address/size. A cross-list cache hit
   returns the made slot (or the resolved identities). If the hit path skips the making loop,
   it also skips the `defer_constants` call, so list B has no deferred copy for that CBV.
3. B submits. The constant data is never copied into B's upload slot. The draw reads whatever
   the recycled slot holds, or A's data if the slot is the same and was not recycled.

The design's S9 says "the cache never stores CBV data; the submit-time copy (defer_constants)
always runs". It always runs only if the hit path re-runs the CBV branch, and the existing
within-list memo hit path does not (`draw.rs:5107-5120` returns the made offsets and
continues). Also, the made slots are dynamic slots owned by the list (`draw.rs:817-820`,
released at `:970`), so a cross-list hit cannot reuse them at all; it must re-make them in B's
dynamic heap.

Smallest fix: the cache hit path for any table with `group.has_cbv` re-runs the CBV branch
(`snapshot_placed_constants` / `scratch_held` / `defer_constants`) and allocates fresh dynamic
slots; or such tables are excluded from the cross-list slot reuse and only their resolved
views are cached. Must-fail: `two_lists_same_cbv_table_second_data_copied` (same record, new
data between lists; the second draw must see the new data).
Class: I_Lim.

### P0-4. The count's `pure_reuse` uses `list.epoch()`, which is unique per list, so it cannot measure the cross-list population it is meant to decide

Sequence:
1. `HostList::epoch` is initialized from a global counter and bumped on `changed_something`;
   the code comment says "no two lists have the same" (`host.rs:2134-2136`, `next_epoch`
   at `:14351`).
2. The design defines `pure_reuse` as binds where "content, view generations, reader, epoch
   AND CBV data are all unchanged" (section 1.3) and `dep_epoch` as "content+reader match but
   `list.epoch()` moved" (same section).
3. Therefore every bind in a new list has a moved epoch. `pure_reuse` can only count re-binds
   inside one list, which is exactly the population `fresh_tables` already serves. The
   cross-list redundancy the design wants to measure is excluded by construction.
4. Go-bar (i) (`pure_reuse / total binds >= 0.5`) would then be met by the existing memo's
   hit rate, not by the new lever, and the count would justify a cache that cuts nothing new.

The design's M2 defines a "generation" without the list epoch (table VA, content hash,
resolved view-generation tuple), which is the right cross-list notion. M4's `pure_reuse`
contradicts it. The two measurements would disagree about the prize.

Smallest fix: define `pure_reuse_cross_list` from the M2 generation plus the reader and the
CBV data, ignoring the raw list epoch; report `dep_epoch` as a separate diagnostic and say
it is expected to fire on every cross-list bind. Must-fail (positive control): two lists
binding the same unchanged table with the same reader MUST raise `pure_reuse_cross_list >= 1`;
the same with a moved view generation MUST NOT.
Class: I_Lim (measurement definition).

---

## P1 findings (correctness risk or prize distortion; answer before the live cache)

### P1-1. The cache key omits the selected set, the root-constant values and the SRV/UAV kind

The design's key (5.1) is `(backing+generation, content hash, resolved view generations,
reader key, epoch context)`, and it quotes the memo's reader key
`(plan ptr, plan.direct.len(), STORES, TESTED_DEPTH.0)` (`draw.rs:5106`). That key does not
contain the root-constant values that produce `selected` (`draw.rs:5067-5072`), nor
`selected.is_empty()`, nor `group.has_uav`. The existing memo is safe only because its fast
path is gated by `once = ready_once() && selected.is_empty() && !group.has_uav`
(`draw.rs:5110-5113`); a computed-index bind bypasses the fast path and re-runs `readable`
for its selected entries (`:5126-5138`). A cross-list cache keyed on the reader tuple alone
would serve a translation made for `selected = {}` to a bind with a non-empty `selected`, or
serve a UAV table as an SRV table, skipping the residency call for the selected entry.

Sequence: same plan and table; list A binds with root constant picking index 5 (selected
empty in the memo sense, or a different set); list B binds with root constant picking index 7
while `n` is unchanged; the cache key matches, the hit skips `readable` for index 7, whose
texture was not refreshed for B, and B reads a stale texture. Smallest fix: add
`(selected empty flag, selected list or a hash of it, kind, has_uav)` to the key, and keep
the `selected.is_empty()` gate for any slot reuse. Must-fail:
`computed_index_bind_not_served_a_direct_bind_translation`.
Class: I_Lim.

### P1-2. S6's stated detector (PB-4 generation moves on chunk reuse) is not established; the ringbook events are off by default and the third site is unhooked

The design says ring reuse changes "the backing identity + generation (PB-4)". PB-1 identity
is `(section, section_generation, 64KiB page offset)`; a chunk give-back and take is an
allocator event. The physical pages are not necessarily unmapped or replaced, so
`section_generation` need not move. The only reliable detector is the ringbook event, and
`chunk_taken` / `chunk_given_back` return at once when the book is off (`ringbook.rs:298`,
`:350`, guarded by `if !on()`), and `VICTORY_RING_BOOK` defaults to `""` (`ringhook.rs:59`).
There is also no public query for a VA's chunk epoch (the `find_at` / `find_holding` helpers
are private).

Sequence: chunk C is given back and re-taken without a remap; `section_generation` is
unchanged; a cache entry keyed on the PB-1 identity still matches; only the book's take event
would invalidate it, and the book is off (or the third release site is unhooked). Stale hit.
Smallest fix: key on the ringbook chunk epoch (and require the book on for any cached table
in a chunk), or invalidate by event as the primary mechanism, and add the third release site
to the coverage census with a positive control. Must-fail as C3 already names, plus a test
with the book off that shows the cache refuses to serve ring tables.
Class: I_Lim plus U_Lim (third-site timing).

### P1-3. S3 (alias write) has no detector on the stamp path

The design says "any alias write stamps the canonical identity". The stamp is a builder hook
at a site and an address; a write through a second VA of the same physical page is a different
address and possibly a different RIP (the title writes many-address pages through scatter
views, per the project census in `MAX-MORNING.md`). The stub as described (5.3) records the
backing identity, but resolving a VA to the canonical identity needs the views registry, and
`SILENT for an alias the watch does not report; counted, fail closed` has no trigger when the
watch does not report.

Sequence: a descriptor page is mapped at VA A (the table) and VA B (a scatter view); the title
writes a record through B; the stamp at A's builder does not fire; a bind of the table at A
serves the old translation. Smallest fix: the stub resolves every store address through the
alias map to the canonical `(section, generation, offset)`, and the coverage census includes
the scatter writers; or the bind's journal ask (P0-1 fix) is the backstop. Must-fail C4 as
named, plus `alias_write_through_scatter_forces_reread`.
Class: I_Lim plus U_Lim.

### P1-4. The check-then-protect order is stated but not mechanised; who can write between the check and the use is not enumerated

The invariant (section 6) requires the bind to validate the generation "under the same
lock/order that makes the record read consistent". The design cites `mirror`'s lock, but the
new cache's validation is not the mirror: it reads a stamp and a view tuple, then serves a
cached value. The writers between the check and the serve are: any title recording thread
(WT-A1 allows a store at any moment; the mirror comment itself mentions five recording
threads), the builder on another thread, the lane thread's ring give-back/take, and the GPU
(a landing, invisible, S7). A store after the stamp read and before the serve that happens
before the submit call must be seen (CP-A25). The design names C11 but gives no seqlock or
double-check algorithm; "read stamp with Acquire, re-validate" is one check, not a closed
window.

Smallest fix: state the protocol: read the stamp after preparing the value, serve, then
re-read the stamp (or hold the slot lock across the validation and the serve), with the
writer's stamp store Release; name each writer class and which step excludes it. Must-fail
C11 as named, plus `write_between_stamp_and_serve_is_caught` with the write injected on
another thread.
Class: I_Lim.

### P1-5. The stamp is described as one leaked cell; multi-writer and lock-free identity resolution are not specified

The design says the stub records into "a leaked cell" and calls it lock-free. If one cell
serves a table range written by several builders (the nine windows include two fillers and
two table copiers), a later stamp can overwrite an earlier one and lose a generation; a stale
entry then looks current. Resolving the backing identity from a VA may need the views
registry lock, which would put a lock on the title's store path and strain WT-A1's "no wait"
reading, even if it is not a fault.

Sequence: builder X stamps generation 7 for table T; builder Y, on another thread, stamps
generation 8 as it writes the same range; X's completion overwrites the cell with 7; a bind
sees 7 and serves a translation that misses Y's write. Smallest fix: per-range monotonic
generation counters (or per-writer records with a completion join, like the ringhook's
thread-local arrays), and a lock-free precomputed backing identity (the range is fixed at
registration). Must-fail C12 as named, plus `two_builders_one_range_lose_no_generation`.
Class: I_Lim.

### P1-6. The cache value's "pre-made host descriptor slot indices" are not valid across lists for made-afresh tables

Dynamic slots are per list (`draw.rs:817-820`, released at `:970`). Only the `mirror` slots
(host heap slots at the title's index) persist across lists, and `mirror` already has its own
`quick` fast path keyed on the record (`descriptor/host.rs:4129-4152`). So the cross-list
cache's slot reuse is either the mirror path (already cached) or invalid. The remaining
cross-list saving is the view resolution and the hash, not the make. The design's 8.1
"skip the re-read + re-hash + re-resolve + re-make across lists" overclaims the re-make for
the tables that matter. Smallest fix: define the cache value as the resolved identities and
span only, re-make into the current list, and drop "slot indices" except for the mirror path.
Class: I_Lim (cost), relevant because the count's go-bar (ii) rests on it.

### P1-7. `dep_cbv` is described as "not a new read"; it is a read of the constant data

The design's M4 says `dep_cbv` is counted "via the existing deferred-constant path, not a new
read". The deferred path records a copy at submit; it does not retain the previous data for a
comparison across binds. To know whether the data changed, the count must hash or compare the
CBV range at bind, which is a read of title memory and can be large. This is inside the count
overhead the go-bar budgets at +0.5 ms (iv). Smallest fix: either accept the read and say it
is in the count budget, or count only the address/size changes and label the data part
UNKNOWN. Class: I_Lim (cost, U_Lim for the size).

---

## Per-path ruling on S1..S9

| Path | Ruling | The sequence that slips through | Smallest fix |
|---|---|---|---|
| S1 in-place rewrite | INSUFFICIENT as written | Unhooked writer (P0-1) or our own `record()` write (P0-2) leaves the stamp current; a stamp-trusting hit serves the old translation | Bind re-reads and re-hashes; or a complete detector (own-write stamping plus journal ask); withdraw the read-saving claim |
| S2 view/heap generation | SUFFICIENT, with the S1 caveat | If the bind re-validates `view_at` under the slot lock, a generation move is caught. The design says so; `mirror` already does this. Our own writes are still S1 | Keep the per-record re-validation; add the S1 detector |
| S3 alias / second view | INSUFFICIENT | A write through a scatter VA of the same page does not fire the builder stamp; the watch may not report it; "fail closed" has no trigger | Resolve store addresses to the canonical backing identity in the stub, and count the scatter writers; or journal ask at bind |
| S4 incremental build | INSUFFICIENT / UNKNOWN | The builder is partial; a table built across several copier calls has no single completion point. A per-call stamp publishes a partial table; a later bind trusts it if the completion did not restamp | Name the completion point per table (a function that copies the whole range), or refuse to cache tables not known to be built by one covered call; C8 as named |
| S5 partial bind | SUFFICIENT only while the bind re-reads | If the cache serves, a pre-call partial write after the stamp is missed. If the bind re-reads, this is exactly today's behaviour and not a new hazard | Keep the bind read (same as S1), or refuse to cache any table whose stamp is not "complete and current" and define how that is known |
| S6 ring reuse | INSUFFICIENT as stated | Chunk give-back/take without a remap leaves the PB-1 generation unchanged; the ringbook events are off by default; the third site is unhooked | Key on the ringbook chunk epoch with the book required on, or invalidate by event, and cover the third site |
| S7 GPU landing | SUFFICIENT by refusal, U_Lim on the class | A GPU landing into a backing misclassified as GPU-RO is invisible; PB-13 is H_Lim and the refusal is the right answer, but it depends on a trustworthy class map (MEM-A29/A30, PB-13 measured 0) | Keep the refusal; count declared landings per cached backing; C9 as named |
| S8 epoch / context move | INSUFFICIENT as keyed | The reader key omits the root constants/selected and the kind (P1-1); the raw list epoch can never match across lists (P0-4) | Key on `(selected empty flag, selected, kind, has_uav)` and the dependency tuple, not `list.epoch()` |
| S9 CBV data change | INSUFFICIENT on a cross-list hit | The `defer_constants` call is per list; a hit that skips the making loop records no copy for the new list (P0-3) | Re-run the CBV branch on every hit (or exclude CBV tables from slot reuse); C-suite test as named |

---

## P2 findings (citations and smaller issues)

### P2-1. Citation errors
- `callhook.rs` is `victory-loader/src/callhook.rs`, not `victory-hle` (the design's source
  list groups it with `ringhook.rs` under victory-hle). The line numbers are right.
- The content hash is at `draw.rs:5094-5098`; `draw.rs:5187` is the making loop over `0..n`.
  Both cover the whole span, so the claim is true, but the cited line is the wrong one for
  "content hash".
- `descriptor/host.rs:278` is the `made: Made` field (the record each slot was made from),
  not the `record_key` function, which is at `:704`. The design cites both as "record
  identity"; only one is the function.
- The design never cites the actual write sites of our representation (`descriptor.rs:1492-1494`,
  the `record()` function), which is where P0-2 lives.

### P2-2. Generation wrap
`GENERATIONS` is `(1 << 30) - 1` (`descriptor.rs:1126-1128`); a record's stale generation can
match a recreated view after 2^30 generations at the same index. Practically unreachable in
one session, but the key's view tuple inherits it. Label U_Lim; no fix needed now.

### P2-3. REGRESSED journals the stale serve after the fact
Section 11 says a canary or dependence move catches a stale serve and journals it. Journaling
does not prevent the title from having already displayed the wrong material. The design does
pair this with a sign-off gate ("one stale submission is COUNTED, a SILENT title-visible
deviation needing sign-off"), and C1 asserts expected material bytes, which is the right
canary. State plainly that a stale serve must be a fail-closed refusal, not a journaled mode;
the journal is an audit, not a control. Class: I_Lim.

### P2-4. "Within a list the existing memo already does this" understates D1
The memo's fast path (`draw.rs:5110-5120`) re-validates the epoch and the reader but not the
resolved view generations; `view_at` is not called. A view destroyed mid-list with unchanged
table bytes does not change the memo key, and `forget` does not bump a list epoch
(`descriptor.rs:1500-1523`). So the existing memo is a content+reader+epoch memo, not a
content+generation memo, and the new cache's per-bind view validation is new work, not an
extension. This is a latent existing risk (the console would keep the copied descriptor
too), not introduced by the design, but the design should not cite the memo as if it already
covered D1. Class: I_Lim.

---

## What I tried and could NOT break

- The central D1/D2/D3/D4 determination. I re-read `view_at` (`descriptor.rs:1528-1538`),
  `mirror` (`descriptor/host.rs:4119-4170`), the epoch gate (`draw.rs:5113`), the selected
  computation (`draw.rs:5062-5079`) and the CBV deferral (`draw.rs:5258-5271`). Every
  dependence the design names is real. A contents-only key is invalid; the design is right.
- The claim that `view_at` refuses a stale generation and that the same table bytes can
  resolve to nothing (or, on a wrap, to another view). Verified.
- The claim that the memo is per list and epoch gated. Verified (`draw.rs:970`,
  `:1603-1617`, `:5113`).
- The lane and pool numbers (run 190231). They match `SUBMIT-DESCRIPTOR-REFUTE-B.md:124-127`.
- The contract tags. CP-A25/A13/A2, PB-18, PB-4, PB-19, PB-13, GX-A10/A30/A31, WT-A1,
  MEM-A16 are cited to the right rules with the right tags. I could not find a mis-tag. In
  particular CP-A2 is correctly SILENT and PB-18 is correctly treated as not directly
  applying to a CPU memo while its "no unprotected gap" principle does.
- The L5 honesty. The design refuses to label anything L5 and states the obligation is
  unproven. I could not break that; the section is more honest than most.
- The PB-13 handling. The only H_Lim is correctly identified and handled by refusal, and
  the design correctly says the design limitation is I_Lim while the DMA fact is H_Lim.
- The count stage's off-path safety. The counters are read-only, behind
  `VICTORY_DESC_TABLE_COUNT` default off; nothing in stage 1 changes what is made. I could
  not find a data-loss path in the count itself.
- The must-fail control shapes (C1-C12). The shape is right (each claim has a must-fail and
  a positive counterpart). The problem is that several controls have no mechanism in the
  text (C10, C11), which is what P0-1, P1-4 and P1-6 say.
- The claim that the naive contents-only translate-once is invalid. I agree, and the design's
  kill sequence K1 is correctly classified I_Lim, not H_Lim.

I did not re-run anything (documents only), did not touch a worktree, and did not read every
one of the design's 841 lines against the code; the citations I did not re-check are the
sibling-note references (DESC-SITES-1, SUBMIT-DESCRIPTOR-*, INSTRUCTION-BOOK-*, RING-ROUTE-*)
and the `l0_span.rs` Verus material. Those do not change the findings above.

---

## Classification summary

- P0-1 stamp-trust vs re-read: I_Lim (a complete detector exists) plus U_Lim (ring watch
  coverage unmeasured). Not H_Lim.
- P0-2 our own descriptor writes: I_Lim.
- P0-3 CBV data on a cross-list hit: I_Lim.
- P0-4 count's `pure_reuse` epoch: I_Lim (measurement definition).
- S3 alias, S4 completion, S6 ring reuse: I_Lim plus U_Lim (coverage and timing unmeasured).
- S7 GPU landing: PB-13 is the one H_Lim; the cache's refusal is I_Lim and is the right
  handling.
- Generation wrap, CBV data size: U_Lim.
Nothing above is declared impossible. The live cache is parked on cost and coverage, not on a
hardware wall.

## Handback

Verdict: BUILD WITH CHANGES (count stage only). Required text changes before code: P0-4
(count definition), P0-1 (state the safe branch), P0-2 and P0-3 (coverage and CBV hit path)
plus the P1 key and ringbook items. The live cache stays unbuilt until the count's
`pure_reuse_cross_list` answers the go-bar and the coverage census is clean. Design file:
`W\DESC-TABLE-HOOK-DESIGN-1.md`; this refute: `W\DESC-TABLE-REFUTE-A-1.md`.