# GUARD-HOT-BYPASS review (read-only)

Diff: exp/guard-hot 4fce9302e..3bb330fd4, worktree `build-guard-hot`.
Author's claims checked: the `00:57 GUARD-HOT-BYPASS` board line (WORKBOARD.md:3325).
I did not write this code, ran no cargo and no game. Line numbers are from the worktree at
3bb330fd4 (the graph `src-fullarch-0daf2018b` predates the diff; I used it to find the
symbols, then read every line below in the worktree).

## Verdict

**RUN OK FOR AN EXPERIMENT WITH CANARY.**

I could not build a concrete lost title write in the default configuration (ARCH-2 off,
which is the lazy-3 arm). Every "was this written since" consumer is answered "yes" for a
bypassed block, and the transitions I attacked (hot, re-check, cool, cold->hot, leases,
aliases, re-check arm failure, frame gaps, concurrent askings) either report the block at
the next asking or cannot happen. The epoch caveat is bounded and does not lose a write
permanently.

Two conditions on the verdict:

1. **Read the fast-path counters before reading the frame time as the win.** Bypassing
   clears `PROTECTED` on the hot blocks, which disables two fast paths that the count run
   (=1) does not exercise. P1-1 below. If the guard-asking line shows kernel askings
   refused and asking time rising, the arm's ms number is not comparable with the count
   run's 50-51 ms.
2. **Canary on, stop rules:** any `VERFAST stale`, any B1 mismatch, any ARCH-2 canary
   divergence, or `probe_miss[guard] > 0` if PROT_LAZY-2's probe is in the same build.
   The canary that matters is the copy-vs-title look after a refresh
   (`VICTORY_REFRESH_CHECK=1`, shadow.rs:8847), which is exactly the "the guard said clean
   and the bytes differ" detector. A hot block is refreshed at every asking, so a
   systematic missed write shows here as a repeated difference, not as the one-off
   "arrived between the refresh and the look" it reports for a normal block.

If the experiment is meant to decide whether to keep the mechanism, fix P1-1 first or the
answer conflates mechanism and fast-path cost.

## Answers to the six questions

### 1. Consumers of write state: can a hot block look clean / unwritten / published?

I traced every reader. With the block bypassed, `Guards::clean` is never set for it
(Skip neither protects nor covers; the only arming is the re-check, which is not
"bypassed" and is reported anyway), `PUBLISHED` is never set (`publish`,
watch.rs:3130-3141, sets it only for `clean`/`held`, under the same lock that
`unguard` clears it), and the block is therefore always in `guard()`'s `written` list.

- `written_since_taken` (watch.rs:4793-4800): `!clean && !absent && !protected` = true. OK.
- `block_published` / `published` (watch.rs:3268-3283, 4774): false. OK; `land::taken()`
  (land.rs:617-620) therefore does not mark a copy up to date, the conservative side.
- `nothing_new` / `nothing_new_min` (watch.rs:2065-2147, shadow.rs:8457-8493): `published`
  false, so "known" is false; it can only answer "nothing new" from the journal, whose
  per-page write number is bumped at every asking (`note_found`, watch.rs:362-...). OK.
- `writes` / `writes_with` (watch.rs:1929-2056): the hot block is reported and noted at
  every asking. OK.
- Texture pass (texture.rs:1398-1450): `writes` returns the new ask number, so
  `unwritten` is false and the texture is taken again every asking; `tells_textures` is
  told at every Skip (watch.rs:5242-5244, after the lock, as the fault handler does). OK.
- `heap_twin` / `memory.rs` / `writes_now`: they go through `writes_with` -> `guard` and
  see the same "written". OK.
- ARCH-2 backing / parts / whole history: diverted before the decision (see Q4).
- `guarded(start,end)` (watch.rs:3262): **false** for a hot range, because `PROTECTED` is
  clear. This is correct for the lease restore (`lease_block_guarded` must be false: the
  watch no longer wants it read-only) and for the mod-menu write path (the memory is
  writable, so that check is not needed). It is a *behaviour* change in two places that
  use it only as a hint, see P2-6.

### 2. Transitions

- **hot -> re-check arm.** `decide` notes `armed=(frame,seq)` and returns `Recheck`
  (hot.rs:488-499); the block joins the run and is armed by `guard_run` before `guard`
  returns (arming.finish, watch.rs:5271). A write that lands before the protection change
  is covered by this asking's copy (the copy reads after `arming.finish`); a write after
  it faults and `hot::written` (watch.rs:8352) clears `armed`. A write that is *in flight*
  through the page when it turns read-only faults and is opened normally. The re-check's
  own report also carries a new journal number and `epoch::invalidate`. No window found.
- **Arm failure at the re-check** (block not committed, `guard_hold` refused, leased):
  `protect_here` clears `PROTECTED` and leaves the block not clean
  (watch.rs:5898-5917), so the next asking reports it again and `decide` re-arms it. No
  loss; one asking of lag at most.
- **re-check -> cool.** `sweep` (hot.rs:404-454) cools only when `armed` is set and no
  write was observed after the arm (`last_seq <= seq`). A write observed just after the
  sweep cannot be missed: it is a fault (the block is read-only) and starts a fresh run;
  the asking reports it. The only cost is losing the hot status, not a write.
- **cold -> hot.** `written_at` is fed only by a real write fault into `PROTECTED`
  (watch.rs:8352-8354); N consecutive frames makes it hot. A block left writable has no
  fault, so it cannot "become" hot by silent writes; it is already hot.
- **Write in the cool window:** the block was armed at the re-check, so any write faults;
  no silent write can land while it is "just declared cool".
- **Landing / kernel writes after a re-check arm** do not bump `last_seq` (they do not
  fault), so `sweep` can cool a block a landing wrote after the arm. Harmless: the block
  is still armed, and the landing's journal note is what consumers take; the guard reports
  it too once `BESIDE` clears the clean bit for the asking (watch.rs:5086).

### 3. Leases

The bypass calls no protection function at all: it declines to arm. `prot::hold(Lease)`
still makes a hot block read-only and `prot::drop_holds` gives it back (test c drives the
real arbiter). No VirtualProtect from the bypass, inside or outside VP_STRIPE. No
bookkeeping mismatch: a hot block is `!protected`, `!clean`, `PROTECTED` clear, which is
exactly what the arbiter and `lease_block_guarded` see. `guard_open` is not called for a
skipped block, so `hot::cycle` cannot count a lease-driven opening as a guard cycle either.

Lock order: HOT is taken under GUARDS (`decide`, and `cycle` from `guard_open` ->
`unguard`), and GUARDS is never taken under HOT; HOT is a leaf, as is the epoch table
(guards -> table, then HOT released before `epoch::invalidate`). No inversion found.

### 4. Alias / landing / texture / ARCH-2 exclusions: real or claimed?

- **ARCH-2 backing / open parts / whole cooldown: real.** `guard` handles all three in
  earlier branches (watch.rs:5130-5139, 5155-5178, 5211-5222) with `continue`, so they are
  never decided. The `excluded` argument in `decide` (watch.rs:5229-5231, hot.rs:463-505)
  is effectively **dead code** at its only call site: all three conditions are already
  false there (whole_history and backing are earlier `if/else if`, and the only surviving
  case, an `open_parts` entry with mask/faults 0, does not occur in practice). No lost
  write; P2-2.
- **ARCH-2 `arch2_whole` is NOT excluded** although it is the "a writer class that does
  not fault" fallback. Reachable (a block in `arch2_whole` with no open parts reaches the
  decision). Not a lost write today (the block is reported whole every asking), but it is
  outside the fallback's stated rule. P2-3.
- **Aliases: real, by a different mechanism than the board line names.** The dangerous
  sequence would be: A hot/writable, B (another view of the page) armed and *clean*, a
  title write through A silent, B's copy stale. It cannot happen, because B can be marked
  clean only by `cover(B)` returning true, and `cover` -> `alias_note` re-arms A before
  returning (watch.rs:6817-6848, 5200-5209); A's own asking then finds it protected and
  `guarded_again` cools the bypass (watch.rs:5194-5199). I tried the reverse ordering
  (A's asking after B's) and the concurrent case; both end with A protected or A not
  clean, never with B clean and A writable. `guarded_again` is the right hook.
- **Texture: real.** Every Skip teardown tells the pass with no lock held, as the fault
  would; over-telling is safe (the pass re-reads).

### 5. Switch at 0 / 1

0 and 1 change no guard behaviour: `bypass()` is false so `decide` returns `Normal`
immediately; `sweep` returns; `written`/`cycle` count only at 1. The only new work at 0
is two relaxed loads per asking (`frame::current` at watch.rs:4943 then `level` in
`sweep`), one load per fault (watch.rs:8352) and per opening (watch.rs:3788), and one per
frame line. The board's "one atomic load per asking/fault/opening" understates by one
(the frame load); nit only. Not byte-identical in cost, byte-identical in behaviour.

One real at-0 difference: `level()` reads the environment on first use, and the first
call can be inside the VEH (`hot::written` from `on_write`). `install()` deliberately
pre-reads other switches for exactly this reason (watch.rs:8552-8554). P2-4.

### 6. Tests: would they fail if the fix were wrong?

Yes for the five mutations claimed (skip treated as normal -> test (a) `writable` fails;
re-check never arms -> (b); bypass opens a leased page -> (c); switch ignored at 0/1 ->
(d); skip counter removed -> the counter test). The state-machine tests in hot.rs cover
roll/streak/window/gap.

Vacuity found:

- `hot_excluded` through the *real* guard is never exercised: the counter test calls
  `hot::excluded(block)` directly (watch.rs test at ~8800s), and the `decide`-side
  exclusion it also asserts is the dead path. A misplacement at watch.rs:5136/5161/5217
  would not be caught.
- `guarded_again` / `hot_cooled` via an aliased/covered block is not tested at all.
- `bypassing` (hot.rs:154, 547-556) is maintained but not printed by `line()`
  (hot.rs:579-596) and only read by tests, so it can drift unnoticed. `hot_blocks_now`
  conflates "left writable" with "awaiting a re-check".
- The count line has no witness that the observer is wired: with `HOT` never created,
  `line()` creates an empty `Counts` and prints zeros, which is exactly what "no events"
  looks like. The 003330 run had faults, so the observer was live there; the line itself
  cannot tell.

## Findings

### P1-1 (performance; can erase the win, unmeasured at N>=2)

`watch.rs:4943-4971` and `1971`/`1995`. A bypassed block has `PROTECTED` clear, so
`guard()`'s `known` fast path (`PROTECTED.any(first,first+1) || g.protected.contains ||
g.absent.contains`) is false for a range whose first block is hot, and `is_view()` is
asked instead. `writes_with`'s `refused` (=`guarded && light() && PROTECTED.any`) is also
false, so `kernel_written` (GetWriteWatch, which fails for mapped view memory) is called
before the guards are consulted. Sequence: frame N, the first block of the 174 MB heap
range is one of the blocks the count run saw written since load (`top_streak` grows
~20/s), that block is hot; each of the ~16 askings of the range per frame then pays one
VirtualQuery region walk (the guard's own comment, watch.rs:4945-4950, puts this at
0.6 ms for 174 MB) and one refused GetWriteWatch, where the base pays none. That is the
same order as, and can exceed, the ~230 skipped cycles. The =1 count run cannot see it
(it leaves every block armed).

Smallest fix: treat a bypassed block as known in the `known` test (a lock-free hot bit,
or consult the hot table once per asking), and let `writes_with` skip the kernel ask for
a range whose first block is hot. Then read the asking line (kernel askings refused,
asking ns) in the N arm.

### P2-2 (counters / exclusion honesty)

`decide`'s `excluded` parameter is unreachable at its only call site (above). The three
"excluded" sites instead count and clear `bypassing` but leave the run in `hot`, so
`hot_blocks_now` keeps a block ARCH-2 now owns, the re-check for it never runs, and
`hot_cooled` never accounts it. Smallest fix: have `hot::excluded` also remove the run and
count `cooled`, or delete the argument and the decide-side branch and say the earlier
branches own it.

### P2-3 (`arch2_whole` not excluded)

`watch.rs:5229-5230`: add `g.arch2_whole.contains(&block)`. A block the canary already
caught losing a non-faulting writer's bytes should not be left writable by the bypass.

### P2-4 (env read inside the VEH)

`hot.rs:64-77` and `97-114`, first reached from the fault handler (watch.rs:8352-8354,
3788-3790). Pre-read `VICTORY_GUARD_HOT` / `VICTORY_GUARD_HOT_RECHECK` in `install()`
beside `wtaudit::on()` (watch.rs:8552-8554). With the switch off this happens once per
process, but it is the pattern the code deliberately avoids.

### P2-5 (stale hot entries)

Nothing clears the hot table on `title_memory_remapped` / `title_memory_unmapping` /
`unguard`. A block that is unmapped while hot is never cooled (`sweep` cools only runs
with `armed` set, and a Skip leaves `armed` None), so `hot_blocks_now` leaks upwards; an
address reused for new memory inherits "hot" and is bypassed immediately (before the N
frames of evidence), and while hot it is reported written at every asking, so this is
extra copying, not a lost write. Fix: forget runs for blocks on `remap_invalidate`/
`title_memory_changed`, and cool a run with no `armed` and no asking for a full re-check
window.

### P2-6 (Shadow.watched flips for an all-hot shadow)

`shadow.rs:8823-8824`: `watch::guarded()` is false for a range whose blocks are all hot, so
`watched` becomes 1 instead of GUARDED. Consequences: `asked_ahead` (shadow.rs:6712-6715)
becomes true, so the submission asks GetWriteWatch ahead for view memory the kernel will
refuse; and the ARCH-2 pre-submit recheck (shadow.rs:8926) is skipped for that shadow when
ARCH-2 is on. Perf, and ARCH-2 only for the recheck; no lost write found (a shadow with an
open-part block always has a `PROTECTED` block, so it stays GUARDED).

### P2-7 (lock cost in bypass mode)

`decide` is called for every re-armable reported block, not only hot ones, and takes the
global `HOT` mutex plus `roll` each time (hot.rs:467-471). In bypass mode that is one
global lock take per reported written block per asking (~500 a frame, more across threads
asking in parallel), where count mode returns after one atomic load. Unmeasured. Fix: a
lock-free "is any of this block's hot" bitset read before the mutex, or a per-thread
cache. Also print `bypassing` in the line.

### P2-8 (test gaps)

Add a must-fail test that drives `hot_excluded` through `guard` (an ARCH-2 block that is
hot, with arch2 forced on) and one that drives `guarded_again` (a hot block covered by
another asking). Also state in the line or the note what a zero on the hot counters means:
`line()` creates the table itself, so zeros are "no events since start", never proof the
observer was wired.

## What I tried and could not break

- A write through another view of a hot block while the other view is clean (the strongest
  candidate): closed by `cover`/`alias_note` re-arming every view before clean, and by
  `guarded_again`; both orderings and the concurrent case end with the block protected or
  not clean.
- A lease on a hot block; the lease release composing with a page the watch no longer
  guards; opening a leased page behind the arbiter. Not reachable: the bypass changes no
  protection.
- A re-check whose arm fails or is refused (not committed, leased, backing-managed).
  Reported and re-armed at the next asking.
- A write in the re-check window, before or after the protection change, and in flight
  through it. Faults and is counted; or is before the arm and inside the copy.
- A write just after a cool. Faults; fresh run; reported.
- Frame jumps/gaps, concurrent askings in one frame (LAST_SWEPT), the hot table read from
  the meter thread (only its own lock).
- ARCH-2 backing/parts/whole cooldown: diverted before the decision.
- `VICTORY_FILL_TITLE=1` (off by default): `written_since_taken` is true by construction
  for a bypassed block without a timestamp of the last write, so that arm would skip a
  flight wait for every hot block. Worth a sentence in the write-up; the switch is off and
  the mechanism's premise ("the title wrote it since the flight was given it") is only
  approximated for a hot block.

## Epoch caveat (not a finding)

The board says "the epoch snapshot is dropped at every report". It is (`epoch::invalidate`
at Skip/Recheck/guarded_again, watch.rs:5195/5241/5248), but "every report" is not "every
write": a take that reuses the open submission's snapshot between two askings can serve
bytes from before a silent write to a hot block. That matches the design's unit
("another consumer may reuse the snapshot while nothing tracked wrote the block"), except
that a bypassed write is deliberately untracked, and the write is owed by the next asking
because the block is reported at every asking. No permanent loss, but the module comment
"a tracked write ... drops the snapshot at once" no longer holds for hot blocks; the
write-up should say so. If the epoch is ever made production, bypassed blocks should be
poisoned for the rest of the epoch (a `Slot::Cold` entry), not merely invalidated.

## Not checked

No cargo, no tests run (read-only brief), no game. The perf judgement in P1-1 is from the
guard's own comment and the count run's numbers, not from a measurement of the N arm.