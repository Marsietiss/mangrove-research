# SECTION-HOLDER-2-REFUTE-A: contract and data loss (independent re-refute, 2026-12-02)

Documents only. No code, build, run, card test, commit, post, or subagent was made or used.

Target: `W\ZEROCOPY-SECTION-HOLDER-2.md` (820 lines), the revised one-home-per-physical-backing design, checked against
`W\ZEROCOPY-SECTION-HOLDER.md` and its REFUTE (P0-1..6). My lens, as briefed: contract correctness and data loss, not
cost and not whether the tests can run at all.

Base read: `W\build-substrate-wire`, branch `max/substrate-wire`, head **5e81405fd** (CODE below is that tree; paths are
relative to the worktree). Contracts read: `docs/contracts/MEM.md`, `LD.md`, `CP.md`, plus the WT/GX rules the design
cites; anchors `docs/anchors/LOCK_ORDER.md`, `CODEBASE_MAP.md` were opened, the lock file is generated and proves no
order. Labels: KIT = contracts (kit GDKX 10.0.26100.9661, our words); CODE = read in 5e81405fd; MEASURED = the tree's
own measured header or card test as recorded; THEIRS = procotos-art, relayed, unverified; DESIGN = the proposal;
GUESS = unproven.

**Exa is not connected in this session.** No web check of driver behaviour was made; the driver facts are the tree's
MEASURED header (`inplace.rs:9-36`) and the card-test notes. Nothing here is a console measurement.

---

## Verdict: BUILD THE COUNT ONLY (S0)

The count stage (S0) does not hold memory, and I found no title-byte path in it; it may be built as the design says,
with the conditions below. **No holding stage (S0a, S1 to S7) until A-P0-1, A-P0-2 and A-P0-3 are answered in the text
with the tests named here, and no held run until the user's WT-A1 sign-off (A-P1-1).** The design's own proposed order
already says count first; my findings make that permission conditional in three places the revision claims closed.

S9 (the backing heap) is gated further: the recommended route is the measured commit-leak route (A-P1-2), and L0 must
not read a held backing's section page (A-P2-6).

---

## P0 findings

### A-P0-1. A held backing's truth is not in the physical page, and the readers that cannot fault read the physical page. Design P0-3 is not answered.

The design keeps the truth in the owner's card buffer while held (DESIGN 1.4). The CPU aliases are PAGE_NOACCESS, so a
title CPU read faults and can be served. But two reader classes never fault:

1. **Our own by-notice readers.** The texture pass (and the descriptor/upload paths) read the title memory a texture
   was uploaded from with `host::read_into` -> `host::read` (CODE: `host.rs:15810-15812`, `15881-15896`). `read` calls
   `crate::lazy::land_range`, that is the LAZY lander only; a holder backing is not a lazy copy, and the read of a
   PAGE_NOACCESS page fails (`safecopy::copy` returns false, `ReadProcessMemory` fails). The callers then take the "not
   mapped" branch: `read_into(..).then_some(..)` at `descriptor/host.rs:1862`, `4705`, `6470`, and the queue's own
   comment "Looks in a row that found nothing to upload (its memory not mapped...)" (`descriptor/host.rs:1326-1328`).
   So the ahead note makes the slot DUE, and the serve then finds nothing to upload: the texture keeps its old texels.
   The design's I4 ("the texture pass reads through `read`, which lands first") is false for a holder backing in this
   tree. This is exactly LD-A1/KIT V7: the shader should sample S_n's bytes.
2. **GPU-side aliases of the physical page.** MEM-A22 (KIT): a page-mapping copy changes the GPU page tables only;
   the CPU tables and our views are untouched. The destination is a GPU VA whose page tables point at the same
   physical pages. The holder's PAGE_NOACCESS on the title's CPU view does not touch the GPU mapping. A shader reading
   through that destination reads the section page, which is stale while held. A placed texture over the backing is the
   same class: its texels are the section page. No note and no CPU fault can serve a GPU read; the page itself must
   hold the bytes.

Concrete sequence (DESIGN + CODE): S_n writes P through owner A; P is held. S_n's fence is reached; the holder notes
every alias ahead (DESIGN P0-3). S_{n+1}, told of S_n's fence, draws: (a) a texture whose source is P at X2 is due and
served from title memory, read fails, old texels stay; or (b) a shader reads a page-mapping destination D whose page
tables show P, and gets the bytes from before S_n. On the console both read S_n's bytes (LD-A1). The title is told the
fence, so this is not LD-A3's stale-by-own-fault case.

Smallest fix: the holder's writer-completion path must LAND the backing into the section page before any by-notice or
GPU-side alias is served, or eligibility must refuse any backing with a placed slot or a page-mapping destination
(extend R4 to both; the design's fallback names only placed slots and `memory.rs`). A land on completion defeats the
hold for those backings by design; that is the honest cost. The named test must go through the upload/sample path, not
assert the note: as written, `a_texture_at_a_second_alias_of_a_held_backing_shows_the_new_bytes` cannot go green,
because with the note the serve still reads a closed page. Its positive control (suppress the note) and its fix (give
the note) differ only in a journal entry, not in what the texture shows; the test is blind to the failure it claims to
catch.

Contract rows affected: MEM-A22 ("KEPT, no new deviation" is wrong for a held backing), LD-A1, CP-A25 ("KEPT for the
holder" is too strong until this class is served or refused).

### A-P0-2. A remap of the owner's address: the text keeps the backing record, but does not retire or re-anchor the owner, so the owner's card buffer can become the new backing's bytes. Design 1.4 / P1-6 does not answer this.

The design says a remap of the owner's address bumps `backing.epoch` and "the backing record survives" (DESIGN P0-4
fix 1, P1-6), while the name of the owner is `(copy id, resource, generation)` and the owner's anchor is its title
address. Nothing in the text says the owner copy is retired, re-anchored to another alias's copy, or that the backing
is landed and demoted when its anchor address is remapped.

Concrete sequence: hold P with owner A at X1. The title fences and remaps X1 to Q (a different physical page; MEM-A14
says the mapping is replaced and the reservation stays). `mapping_changed` bumps the epoch; the record survives with A
still the owner at X1. The title now uses its buffer at X1 for Q, legally. A's refresh at X1 reads Q and puts Q's bytes
into the same card buffer the holder treats as P's truth. A later fault at X2 (P's page) lands Q's bytes into P. The
title reads Q's bytes for P at X2. This is a MEM-A14/A16 and CP-A25 loss produced by our bookkeeping, not the title's
race: after the remap, X2's physical page still holds P's bytes on the console.

The design's P0-4(b) sequence keeps the port's `mapping_changed` landing, so the intended behaviour may be a land, but
P1-6's wording ("the record survives") and the test `a_remap_of_the_owners_address_still_tells_the_other_aliases`
assert only that the notes reach X2..Xn; neither states what happens to the owner's anchor. The revision therefore
leaves two implementations, one corrupting.

Smallest fix: state that a remap or unmap of ANY alias of a held backing lands the card bytes into the section page and
demotes the backing before the mapping is replaced (the port's `mapping_changed`, now keyed by backing), or re-anchors
the owner to a copy at another alias and tears down the old anchor's use for this backing. Test: hold P at X1..X3,
remap X1 to Q, read P at X2 (must be P's bytes), then refresh the old copy at X1 and prove Q's bytes never reach P.
Cost: the title remaps constantly (the -1 option-C census: 18,357 title physical-page view addresses, 82 page-mapping
copies; an older census, not re-counted here), so land-on-remap demotes often; count it (R9 exists, but the rule is
missing).

### A-P0-3. P0-2's fence order covers one landing path; every title-memory write path must be holder-aware, and I3 as written latches the holder off on the owner's own landings.

The design's P0-2 fix puts the backing check and fence order in `land::piece_at` (DESIGN P0-2 item 3/4) and mentions
`copy_mapped`/`write_mapped`. In this tree the landing writes title memory from several places:

- `land::piece_at` -> `safecopy::merge`, through `inplace::beside` when available (`land.rs:704-817`; CODE).
- `Shadow::relay_merge` (PC-memory copies): `host::read_into`, `merge_piece`, `put_changed` (`shadow.rs:5906-5955`).
- `Shadow::card_merge_relay` (card-memory copies, the `merged_after` branch): `host::read_into`, `merge_piece`,
  `put_changed` (`shadow.rs:7741-7791`; callers `host.rs:10277`, `shadow.rs:8543`, `8751`).
- `merge_under_writes`' own `put_changed` (`shadow.rs:5858`), reached from a refresh.
- `Shadow::land_card` -> `land::piece` (`shadow.rs:7887-7946`), the normal card-copy landing.

The title-address writes happen to fail safe on a held page (`read_into` returns false, the merge returns 0), but that
is the accidental safety, not a rule: it also means those landings are silently dropped, with no `settled` advance and
no ahead note (they are not "the holder's own landing"). `piece_at` is the opposite: for a section view `beside` is
Some (our unguarded whole-section view), so `land_card` lands the owner's flight THROUGH `beside` while the backing is
held. That is precisely the design's stop row "a landing through our view meets a held backing (I3): release lands,
counted, off for the run". The owner's normal write-through-A landings therefore latch the holder off in normal
operation, unless the text changes the rule. If the implementer instead allows the write, then the fence order must be
applied on that path too, and the text has not said so.

Smallest fix: one `holder::landing(copy, at, len)` guard called by `land::piece_at`, `relay_merge`, `card_merge_relay`,
`merge_under_writes` and `land_card`, with an explicit held rule: the owner's own piece does not write title memory; it
advances `settled` and emits the P0-3 ahead note; another copy's piece takes the fence order; a piece that cannot be
attributed (no copy, no backing) lands and latches. One must-fail test per path: a held backing's owner flight lands
(fence reached) and a later touch sees its bytes, without the holder turning off; and an older piece through each path
never ends on top of a newer one. This becomes data loss, not just a latch, if any path is allowed to write without the
fence comparison.

---

## P1 findings

### A-P1-1. WT-A1 is tagged GUARANTEE, not SILENT; the hold's fault and synchronous read-back is a deviation, and the contract map calls it KEPT.

WT.md:19 tags WT-A1 GUARANTEE: a title thread may write its own committed memory at any moment, with no fault and no
wait for GPU activity. The design's row says "SILENT (host tracking), STRICTER than kit; counted". A guard fault plus a
handler that reads back the card on the title's thread is not stricter; it is the deviation the contract forbids, made
invisible by the handler. The design's own text admits the wait ("bounded to a read-back"). This is the WT-A1 sign-off
gate already recorded in the handoff ("WT-A1 needs the user's sign-off"), and the contract map hides it. Fix: retag the
row GUARANTEE-deviated (host artefact), count faults and read-backs (R7 does), and make S1+ conditional on the user's
sign-off. Test: the touch-latency count R7 with the bar already stated, plus a test that a title store on a held alias
never waits for a running writer (V5).

### A-P1-2. Heap option 1 is the measured 239 MB commit-leak route, and the text recommends it as "clean".

MEASURED (inplace.rs:242-258): a heap opened on the section itself (`OpenExistingHeapFromFileMapping`, `by_view=0`)
left 239 MB of system commit after the process ended on this PC (driver 616.56); a heap on a view left none. The
design's option 1 is "SEC_COMMIT pool + file-mapping heap", i.e. the section itself, and it calls that "the clean
backing import". The leak-free route on a SEC_COMMIT section is the default `section_by_view` path: `MapViewOfFile`
plus `OpenExistingHeapFromAddress` (`inplace.rs:273-304`), which is an ADDRESS heap, so error 87 and the sibling-view
alias-protect question (the design's own GUESS) apply. The two are not interchangeable, and the design conflates them.
Fix: recommend option 1 only with the leak named and a post-fix measurement, or recommend SEC_COMMIT + by_view (address
heap) and gate it on the sibling-view card test; state which error-87 constraint S9 accepts. Also: making the section
SEC_COMMIT needs the second change site, `title_memory_section(handle, size, on_wine())` (`xmem.rs:1051`), else the
census `committed` flag still says false.

### A-P1-3. `Shadow::landed_ahead` is a no-op for the owner.

CODE (`shadow.rs:8055-8058`): `landed_ahead` returns false unless `self.lazy.load(..) >= 2`; the design's P0-3 fix says
"the owner is noted up to date via `landed_ahead` (it holds exactly the card's bytes)". A normal owner copy is not a
lazy copy, so the note does nothing; the owner's next refresh re-takes the block. Not loss (the owner's refresh leaves
held blocks alone, and a landing updates title memory), but the design cites a mechanism that does not apply. Fix: a
holder form of the up-to-date mark (`Shadow::landed`'s `copied` update without the write), or state that the owner is
noted with `landed`; test: the owner's next refresh does not re-take a block the holder already holds.

### A-P1-4. Scope: the eligibility line says "(or private run)", but a private backing has no `beside` view and the private class is W4A's.

DESIGN 6.1 step 2 admits "a section page (or private run)"; 5.2 discusses private backing runs and address heaps; 9
and the note's own scope say the private write-combined allocation is the substrate/W4A route. For a private run,
`inplace::beside` is None (`cover_in` requires a section view, `inplace.rs:667-697`), so `piece_at` writes the title's
address; a held private page is PAGE_NOACCESS and our own landing would fault. Fix: scope the holder to SECTION backing
pages only (the 41% row), remove "(or private run)" from eligibility, and move section 5.2's private-run heap to the
W4A note.

### A-P1-5. The use hook "at bind" must be per-submission, not per-translation.

A cached/replayed list does not re-bind its copies. The tree's equivalent (deferred refresh) re-runs each execution
(`Host::run_deferred` loops the deferred steps per submit, CP.md 4.1/4.2). If the holder's use hook is attached where a
list is translated, a closed list re-executed after a hold is registered no use and B's draw reads its stale card
buffer. Fix: state that the use hook hangs on the per-submission deferred pass (or the Execute-time descriptor commit),
and add a test where one closed list is executed twice with a hold in between.

### A-P1-6. Level 2's refusal must land and demote at submit, before the lists.

DESIGN P0-4 fix 4 says "Refused -> the hold is refused for that backing". It does not say when. If B's card copy is
refused at bind, the backing is still held and closed when B's lists are queued; B's draw reads B's stale card buffer.
Fix: on refusal, land the backing and demote it in the submission prelude before any list is sent; test: a refused
follow leaves B's draw reading the owner's bytes in that submission (not B's old buffer).

### A-P1-7. S0's probe is a title-visible protection change, and P0-1 does not apply to it.

The probe (1 in 16, the shadow rule) closes a real title address; a title touch faults. S0 is therefore not "no
title-visible change"; it is the same WT-A1 deviation, briefly. The original refute allowed it, so this is a
declaration/counter condition, not a stop. Conversely, P0-1's pre-write hook is not needed for the probe: count mode
holds no truth elsewhere, and a DirectStorage fill writes through the section's own window (`xmem.rs:667-702`,
`dstorage.rs:2413`), which the title's probe-closed view does not block; the probe's bytes are the stream's, which is
what the title will read. Fix: say both plainly and count the probe's faults (our faults must not feed the latch, as the
design already says).

---

## P2 findings

1. **`copied.pages` is per 64 KiB, not per 4 KiB.** `Shadow::landed` (CODE `shadow.rs:8025-8037`) indexes `copied.pages`
   by `block - start/PAGE` with `watch::PAGE = 64 KiB` (`watch.rs:36`); `CopiedState::new(pages)` is sized per 64 KiB
   page (`shadow.rs:27-61`, `5384`). The P0-6 wording "every 4 KiB page of the 64 KiB block" is the wrong unit; the
   substance (the whole page was taken at or after the last note) is right.
2. **`Shadow::landed` mutates when used as a predicate.** It sets `*at = max(*at, now)` when held. Using it at decide
   time advances the owner's take epoch; harmless if the landing happened, but name it or add a read-only form.
3. **`kernel_gate` needs a drop guard.** The design clears it in `pages_written`; `into_pages` can return early or the
   fill can fail between the hook and the notice (`dstorage.rs:2411-2419`, `2431-2449`). A stuck gate bars closing for
   the rest of the run. Clear it in a guard owned by the fill.
4. **A writer landing during a DS fill.** An in-flight writer submitted after the hold can land while `kernel_gate` is
   set. If the title did not wait that fence, it is the title's race (CP-A25); say so, or bar the landing while the
   gate is set. Do not leave it implicit.
5. **Option 3 (committed-part address heap) is not the substrate's current path for section views.**
   `private_whole` requires `MEM_PRIVATE` (`inplace.rs:732-742`); a section view is `MEM_MAPPED`, so `place_part`
   refuses it. Option 3 needs a new MEM_MAPPED-plus-committed check; say so or drop it.
6. **L0 over a held backing reads the stale section page.** Section 5.5 says L0 copies from the backing heap to the card
   buffer; while held, the section page is known stale. S9 must land or refuse held backings before an L0 DMA from the
   section heap.
7. **"SEC_COMMIT is contract-aligned (MEM-A1)" is an overreach.** MEM-A1 governs `XMemVirtualAlloc` commits, not the
   host section behind the physical-page pool. SEC_COMMIT is a host choice (a defensible one); the contract does not
   require it.
8. **`views_of_section` skips pages shown in more than `MANY_VIEWS` (64) addresses** (`inplace.rs:550-579`). The 64 cap
   is therefore a data-visibility cap, not only a cost cap; say so where eligibility sets "<= 64 aliases".
9. **LD-A16 is cited for "title wins";** it is a REF to CP-A2/A25/GX-A17. Title-wins is our own rule (CP-A14/LD-A15
   duties). Citation only.

---

## The named must-fail tests, against the refuter's questions

| Design test | Would it pass if the claim were false? | Blind spot / missing control |
|---|---|---|
| P0-1 `a_directstorage_write_to_a_held_backing_keeps_the_new_bytes_at_every_alias` | Yes: removing the pre-fill landing puts the card's older bytes back. Positive control named and sound. | Only the `page_window` path; add the buffered `write_physical` path (`dstorage.rs:2431-2439`). A fill that never calls `pages_written` leaves `kernel_gate` set: add. |
| P0-2 `a_released_copys_flight_at_another_alias_refuses_the_hold` | Yes: dropping released copies at Release lets the hold pass. Sound. | None on the refusal itself. |
| P0-2 `an_older_piece_never_lands_over_a_newer_held_one` | Yes, for `piece_at`. | Blind to `relay_merge` / `card_merge_relay` / `merge_under_writes`; a per-path variant is needed (A-P0-3). |
| P0-3 `a_texture_at_a_second_alias_of_a_held_backing_shows_the_new_bytes` | **No as written**: the note does not put bytes in the page and the serve reads a closed page (`read_into` false). The control and the fix both leave old texels; the test cannot go red for the named reason. | Replace with an end-to-end fetch through the texture queue (or assert the land), and add the GPU page-mapping-destination variant (A-P0-1). |
| P0-4 `a_published_clean_second_copy_gets_the_card_bytes_in_the_same_submission` | Yes, if it truly runs through the batch. | Also run it for a list executed twice (A-P1-5). |
| P0-4 `a_remap_of_the_owners_address_still_tells_the_other_aliases` | Yes for the note. | It does not test the owner's anchor or Q's bytes (A-P0-2); add that assertion. |
| P0-4 `a_bind_of_a_copy_over_a_held_backing_is_seen_even_when_nothing_new` | Yes. | Same replay gap (A-P1-5). |
| P0-5 `a_title_map_during_arming_is_not_left_open_over_a_held_backing` | Yes, with two threads. | It does not cover the window between `MapViewOfFile` and `title_memory_view`/`views_mapped` (`xmem.rs` map -> `title_memory_view`, `inplace.rs:432-447`); the design keeps that as P2, but it is a title-write-then-land-overwrite path; land before the map. |
| P0-5 `a_backing_shown_twice_inside_one_buffer_is_refused_at_every_level` | Yes. | None. |
| P0-6 `a_cut_refresh_does_not_hold_a_block_the_owner_did_not_fully_take` | Yes, both for refusal and for take-at-arm. | Fix the 4 KiB wording (P2-1); the test's second arm (read another 4 KiB) is the real control, keep it. |
| P1-8 `a_copy_that_received_a_card_copy_does_not_land_older_bytes_at_its_next_compare` | Yes, if it drives the actual compare. | Ensure it goes through `relay_merge`/`card_merge_relay`, not a stand-in. |

So one P0 test is blind (P0-3), two are path-incomplete (P0-2 older-piece, P0-4 remap), and one P0's ordering claim
(the `MapViewOfFile` window) is not tested at all.

---

## What I tried and could not break

- **The identity tables.** `inplace::Views.pages` (section, 64 KiB offset) -> addresses is exact (`inplace.rs:361-386`),
  `views_of_section` resolves aliases from it, `pages_of` from the address, `shown_elsewhere` is capped at MANY_VIEWS.
  The (section, offset) key matches MEM-A16 and MEM-A17 (one cache mode per page, so one section's pages are one
  backing class). A read through one alias and a write through another are the same page here; the holder's close of
  every CPU alias is the right CPU-side rule for that. I found no alias the runtime reports that `Views.pages` misses.
- **P0-1's core.** `into_pages` fills before `pages_written` (CODE `dstorage.rs:2413-2419`), and `pages_written` is
  after the fill (`xmem.rs:1361-1374`). A landing on that notice would merge card bytes over the stream. The pre-write
  landing plus the `kernel_gate` closing bar does prevent that for a writer whose fence the title waited; the
  `lowprivate::Gate` is a read guard shared, so the hook under it does not deadlock against a private mapping
  (`lowprivate.rs:136-142`). A title that does not wait is its own CP-A25 race.
- **P0-2's in_flight premise.** `unregister` removes the buffer with no wait (`shadow.rs:9271-9274`), the Shadow lives
  on in flights; the release sequence in the design is real. Refusing the hold while any copy, live or released, has a
  declared write in the air is the right conservative rule.
- **P0-6.** `Shadow::landed` is exactly the whole-block test (`*at != 0 && *at >= before && block_published(block)`);
  the cut-refresh hole is real and no CPU check sees it.
- **P0-4's remap hole.** `elsewhere` is address-keyed and `view_guard()`-gated (`watch.rs:1520-1527`); after a remap of
  the owner's address the old address's page set is gone, so the note misses X2..Xn. The design's fix (backing-keyed
  enumeration) is the right shape.
- **P0-5's base.** `ondemand.rs` is absent in this tree; re-deriving on `max/substrate-wire` is the right base. The
  current `beside_page` `[usize; 8]` limit (`inplace.rs:703-725`), the `VIEWS` write lock (`inplace.rs:392-394`), and
  the guards' kernel mark (`watch.rs:6102-6145`) are the mechanisms the re-derivation needs, and they exist.
- **The heap facts.** SEC_RESERVE on Windows (`xmem.rs:1024-1035`); the file-mapping heap refuses it and maps the
  section, not a view (`inplace.rs:22-27`); tile mappings into such a heap remove the device (`inplace.rs:31-32`); the
  239 MB commit leak on the section itself (`inplace.rs:242-250`). Option D is dead as stated.
- **The lock order (partial).** In the landing, arm, fault and note paths I read I found no cycle among VIEWS, the
  journal/epochs, the guards' stripe and the pending/flight locks; `elsewhere` releases VIEWS before `writing` takes
  the stripe. This is not a proof; see not-checked.

## What was not checked (honest)

- No build, run, card test or `check.py` (documents only). Every CODE statement is a read of 5e81405fd.
- Lock-order acyclicity of the new backing-record lock: I only path-read the landing, arm, fault and note paths. The
  design's own open item stands; MAX-MORNING item 7.
- The exact serve path of every texture kind when due (I confirmed `read_into` at the queue and descriptor sites and
  the "not mapped" branch; I did not trace every kind's upload).
- How often a shader reads a page-mapping destination or a placed texture over a backing that would be held: the 82
  page-mapping addresses and the alias census are from older probes, not re-counted here.
- `memory.rs` by-address arena readers (the design's own not-checked).
- Cross-queue order for the level-3 card copy (copy queue reading the direct queue's writes): GUESS, S5's card test.
- Whether a released copy's flights are common (R2).
- The native epoch/generation/fence/run-import patch: THEIRS, unverified; section 10's questions are still open.
- Exa not connected: no web check of driver behaviour.
- The design's `host.rs` line numbers and `Views`/`land`/`xmem` line numbers I spot-checked are exact (nothing_new
  sites 14900/14907/14925/15106/15414/15481/15642; Notes::ahead 636; landed_beside 3843; Sections 643; runs 1173;
  page_window 1291; pages_written 1361; into_pages 2405). I did not re-read every one of the 820 lines.

## Contract map: rows I would change

| Row | Now | Change |
|---|---|---|
| WT-A1 | SILENT, "stricter", KEPT | GUARANTEE-deviated (fault + read-back on the title thread); count and take the user's sign-off before any held run (A-P1-1). |
| MEM-A22 | KEPT, "no new deviation" | NOT KEPT while a held backing has a page-mapping destination: the GPU-side alias reads the stale section page; refuse or land (A-P0-1). |
| CP-A25 | KEPT for the holder | Conditional: hold only if A-P0-1 and A-P0-2 are answered; the texture/by-notice class and the owner-remap class both lose the title's bytes today. |
| AL-1 / MEM-A16, AL-3 / MEM-A14 | KEPT | Conditional on the owner-anchor rule (A-P0-2) and the CPU-alias map-before-register window (P2). |
| MEM-A1 / A6 | "SEC_COMMIT pool is contract-aligned" | Not an axiom requirement; a host choice. Keep the no-zero claim (KEPT). |
| LD-A1 (one copy, in place) | KEPT | The card-buffer truth is a legal layer fiction only while every reader is served; the GPU-side alias is not (A-P0-1). |
| MEM-7, LD-A2/A3/A7/A8/A11/A14/A15/A27, WT-A9/A14/A20/A22/A26, GX-A10/A31, DS-A27 | as written | No change found in the paths I read, subject to the not-checked list. |

## Sources used

`docs/contracts/MEM.md` (A1, A6, A14, A16, A22, A26, A33, A34), `LD.md` (A1, A2, A3, A7, A8, A15, A16, A27),
`CP.md` (A2, A20, A25), `WT.md` (A1, A9, A14, A20, A26), `GX.md` (A10, A31); CODE in `build-substrate-wire` 5e81405fd:
`inplace.rs` (header 9-36, From/open 215-235, open_section 273-304, Views 361-386, title_memory_view 432-447,
views_gone 452-481, shown_elsewhere 512-531, pages_of 535-545, views_of_section 550-579, beside 667-697, beside_page
703-725, private_whole 732-742), `land.rs` (Notes 586-596, ahead 636-646, flush 649-677, piece/piece_at 687-817),
`shadow.rs` (CopiedState 27-61, note 126-180, relay_merge 5906-5955, merge_under_writes put 5858, card_merge_relay
7741-7792, land_card 7887-7946, land_back 7992-8012, landed 8025-8038, landed_ahead 8055-8071, BUFFERS 9187-9274,
others_hold 9291-9304), `watch.rs` (elsewhere 1520-1527, landed_beside 3843-3877, block_published 3935-3937,
kernel_will_write/kernel_writing 6080-6145), `host.rs` (nothing_new 14892-15642, read/read_into 15796-15897,
card_merge_relay call 10277), `descriptor/host.rs` (remapped 1142-1172, texture queue 1316-1345, due pass 2500-2563,
read sites 1862/4705/6470), `victory-hle/modules/xmem.rs` (Section 643-703, section creation 1010-1057, runs 1169-1194,
write_physical 1219-1253, page_window 1286-1311, shown_at 1320-1352, pages_written 1354-1374),
`victory-hle/modules/dstorage.rs` (into_pages 2404-2460). Notes read: ZEROCOPY-SECTION-HOLDER.md (design and REFUTE in
full), ZEROCOPY-SECTION-HOLDER-2.md (full), PROJECT.md, CLAUDE.md, AGENTS.md, CONDUCTOR.md, MAX-MORNING.md, WORKBOARD
tail (03:3x-04:5x). **Graphs:** `graphify-code` query (snapshot `docs/graph/src-current`, stale for fox-all) on the
landing paths: `card_merge_relay` neighbours confirm it calls `read_into`, `merge_piece`, `put_changed` (so the P0-2
coverage gap is not a mis-read of one file), and `relay_land`/`relay_card_back`/`card_gather`/`card_done` are the
landing entry points; `graphify-kit` query plus `get_section` on `XMemMapPhysicalPages` confirm MEM-A16/A17 in the
page's own words (multiple mappings, identical bytes, identical cache attributes; the example's `memcmp` through both
addresses). `graphify-notes` was queried on the topic (it returns the design file's own sections, the private-wiring
section 7 and the older zero-copy notes; nothing in it contradicts or adds to the findings below). Every graph hit was
re-read in the 5e81405fd worktree before it was used; the code graph is a snapshot of an older line.