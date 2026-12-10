# ARCH1-LEASE-CRASH-1: the all-sections crash, and a release that must never leave a page read-only

Worktree `build-arch1`, branch `exp/arch1-canonical`,
over `2a1859b7b` (ARCH1 per-view holder lookup) plus the uncommitted OWNED_RO
orphan-ownership patch. Run `20261204-044908`, exe `652a888e`.

## The run (MEASURED)

Config: `VICTORY_ARCH1_SECTION=all`, `VICTORY_ARCH1_LEASE=1`,
`VICTORY_UNIFIED_BACK=1`, `VICTORY_UNIFIED_KEEP_STORES=0`, lease ms 50, shop save.

- 3 sections imported and live: `sections_opened=3 heaps_live=3 heap_MiB=482`,
  `direct_MiB/frame=0.447`, `gpu_reads_issued=85` in the last frame.
- Lease bookkeeping clean up to the crash: `lease_stalls=0`, `broken_leases=0`,
  `orphan_protections=0`, `judged_samples=3`, `judged_divergences=0`,
  `failed_samples=0`, `lease_views_added=0`, `watch_opens_held=0`.
- Then, ~46 s in, still loading (`new card memory waited for until it is mapped`
  lines in the second before): exit `-1073741819` (0xC0000005),
  `write 0x456907f0: read-only`, the object at `0x456907e0` (`r12`), page
  `0x45690000`. First-chance then unhandled: no handler claimed it.

Contrast:
- `20261204-043901`, SECTION=first, same exe: clean, `sections_opened=1`,
  ~100 judged samples, 0 stalls / broken / orphans / divergences.
- `20261204-041513`, SECTION=first, pre-ownership exe: crash
  `write 0x21d11684: read-only` with `lease_stalls=22 broken_leases=22
  orphan_protections=16`. That was the lifetime bug the OWNED_RO patch fixed
  (protection outliving the view registration).

So the all-sections crash is NOT that bug: the orphan net never fired and no
lease stalled.

## What the counters prove about the faulting page

At the fault the page was committed `PAGE_READONLY` and our handler returned
"not ours":

- `lease_stalls=0` in the last frame: no title store ever faulted into a page
  the lease held. So the page was NOT in the lease's `prot` table when it
  faulted.
- With the OWNED_RO patch, a page we ever protected and did not yet restore is
  in `OWNED_RO`, and `resolve` would have rescued it (`is_owned`) and counted an
  orphan. It counted nothing. So the page was not in `OWNED_RO` either.

Two states produce exactly that, and both are visible in the new counters:

1. `lost_ro`: the page WAS leased, and at release its saved protection
   (`p.old`, the protection before the first lease) was `PAGE_READONLY` while no
   write-watch guard held the block any more. The old code restored `p.old`,
   i.e. put the page back read-only, and `clear_owned` gave up ownership. The
   page is then read-only, unowned, unguarded: the title's next store faults
   where nobody claims it. `p.old` can only be read-only there because the page
   was already read-only when the lease took it, and at release nothing holds
   that read-only any more: a transient protection of the write watch, a lazy
   landing window or an alias arming that failed (`settle_arming`'s
   `views_failed` path clears `PROTECTED` and leaves the page as
   `protect_alias` left it). The lease cannot tell which, and must not restore
   a read-only it did not want.
2. `unclaimed_ro`: the page was never leased by us at all, so the read-only came
   from another subsystem and the fault is not ours to resolve. The new
   diagnostic names the page (state, type, protect, region, `recent`, `owned`,
   `leased`, `guarded`, `cover_run`).

## The rule change (code)

`drop_pages` (shadow/arch1_lease.rs) restores WRITE ACCESS, not the saved value
blindly:

```
target = guarded                       -> PAGE_READONLY   (the write watch's)
       = opened || current_rw          -> PAGE_READWRITE  (an opening under the lease)
       = p.old == PAGE_READONLY        -> PAGE_READWRITE  (counted: lost_ro)
       = otherwise                     -> p.old
```

and ownership is cleared only when the protection change SUCCEEDED
(`restore_failed` counts the failures, and a failed restore keeps the page in
`OWNED_RO` so the orphan net can still rescue it).

Why read-only is never the right restore for the population we lease: a lease
only ever covers pages of a UB_LEFT whole-send card copy (the section import is
admitted only for `shadow.ub_left` runs, the GPU-RO class is refused). Those are
buffers the title WRITES and sends from its own memory; read-only at release is
never the title's intent, whatever transient machinery made it read-only at
acquire. Pages we never leased are untouched, so the user's rule stands: a
title page's own read-only is never converted to write access by us.

New per-frame counters on the ARCH1 SECTION line: `lost_ro`, `restore_failed`,
`unclaimed_ro`. Diagnostic lines: `ARCH1 LEASE unclaimed read-only write fault`
(names the page), `ARCH1 LEASE release could not change the page's protection`.

Tests: `a_release_never_leaves_a_page_read_only_with_no_guard_holding_it`
(MUST FAIL on the restore-to-saved rule), plus the existing guard-composition
test (`previous_protection_restored_exactly_a_guarded_page_stays_guarded`).

Classification: the release rule was an implementation defect, I_Lim. Whether
the pages that carried a transient read-only into a lease come from the write
watch, a lazy window or a failed alias arming is U_Lim until the next run's
`lost_ro` / `unclaimed_ro` counters say which.
## Second run with the diagnostics (20261204-052342, exe f23fb92d, SECTION=all, LEASE=1)

The settings file is read only when `MANGROVE_SETTINGS_FILE` is set (the launcher window sets
it; a by-hand `Play-mangrove.cmd` does not). Runs 20261204-051545 and 20261204-052259 launched
without it and ran the default config (no sections, no lease): valid runs, wrong experiment.
`play-coolfox/Play-b1.cmd` now always names the file.

With the file really read: `sections_opened=3 heaps_live=3 heap_MiB=482`,
`direct_MiB/frame=9.479`, 110 direct reads a frame, `judged_divergences=0`, `lost_ro=0`,
`restore_failed=0`, `unclaimed_ro=4` per frame, then
`write 0xe320086: read-only` (0xC0000005). Also: 75 `ORPHAN protection` recoveries and 2
`BYPASSED` leases (samples FAILED) in ~2 minutes.

The new diagnostic named the faulting page every time:

    state=COMMIT(0x1000) kind=MAPPED(0x40000) protect=READONLY(2)
    guarded=true cover_run=true leased=false owned=false

So: a section-view page the WRITE WATCH claims (not a leased page, not an owned page), left
read-only, on which no handler resumes the store. My handler chains to the watch, correctly.

## Split (MEASURED): the lease is the trigger

Same config, `VICTORY_ARCH1_LEASE=0`, run 20261204-052705: `sections_opened=3`, 3 heaps,
482 MiB, `direct_MiB/frame=10.427`, in world for ~2 minutes, `unclaimed_ro=0`,
`orphan_protections=0`, no crash (stopped, exit 0). So the section import and the write watch
alone are fine; the crash needs the lease's read-only on those pages.

## Root cause (CODE): the outside-the-lock opening never asks the lease

`map_decouple=3` and `alias_protect_unlocked=1` are on in this config. A lone write fault on a
guarded block is then opened in two steps: `open_alone_note` (under the guards' lock: removes
the guard notes, claims `OPENING`) and `open_alone_finish` (outside the lock: sets
PAGE_READWRITE, then clears `PROTECTED`). `unguard`, the locked path, consults
`arch1_lease::watch_opens_held` and defers the change to the lease; `open_alone_note` and
`open_aliased_note` never did. Sequence with a lease:

1. lease protects page P (read-only, OWNED, HELD[P]=false);
2. a store faults; the watch opens P alone: notes removed, `OPENING` claimed;
3. `open_alone_finish` sets P writable outside the lock; `PROTECTED` still set;
4. the lease releases and, holding the guards' lock, sees `PROTECTED` set (guarded) and no
   opening note -> restores READ-ONLY, clears ownership;
5. `open_alone_finish` clears `PROTECTED`; the store the handler retried faults again: not
   leased, not owned, guard gone -> no handler claims it -> 0xC0000005 write read-only.

The 2 `BYPASSED` leases are the same step 3 seen from the lease side (its protection removed
under it).

## Fix (CODE, in this worktree)

- `watch::open_alone_note` and `watch::open_aliased_note` refuse a block a lease holds
  (`arch1_lease::watch_opens_held`): a leased page is opened only through `unguard`, under the
  lock, which defers it to the last release.
- `watch::open_alone_finish` composes with a lease taken while the opening was under way: it
  sets the page back read-only and marks it held, instead of leaving it writable under the
  lease.
- `watch::lease_block_opening` (new, lock-free `OPENING` read) and `arch1_lease::drop_pages`:
  an opening under way wants the page writable, so the release never restores read-only there;
  a read-only restore whose protection change fails keeps the page owned for the orphan net.

Classification: I_Lim (three implementation gaps in the lease/guard composition). The split is
MEASURED; the fix is CODE until the next lease-on run.

## Baseline for the arbiter (run 20261204-055009, exe e42a4c1e, untouched lease-on config)

Purpose (user's choice): the number the arbiter must beat. No code change; launcher defaults
for the protection switches; SECTION=all, LEASE=1, UNIFIED_BACK=1, KEEP_STORES=0.

- World entry 05:51:03 local (4506 draws/frame). First unclaimed fault 05:50:56 (log
  03:50:56, log clock = local - 2 h), last log line 05:51:08, exit -1073741819 at 05:51:18.
- **Crash 10-15 s after world entry.** VCRUNTIME140 write 0xd904920 read-only, then
  victory-image+0x557a54e write 0xd9086c0 read-only.
- At crash: `sections_opened=3 heaps_live=3 heap_MiB=482 direct_MiB/frame=8.458`,
  `lease_stalls=0 broken_leases=0 judged_samples=3 judged_divergences=0 failed_samples=0
  orphan_protections=0 bypassed_leases=0 lost_ro=0 unclaimed_ro=1/frame`. Cumulative in the
  log: 16 unclaimed faults, 25 orphan recoveries, 5 bypassed leases.
- Memory at crash: 16854 MB private, 17244 MB working set, **792 MB physical free**.
- The 16 unclaimed faults: all `kind=MAPPED` section views, `owned=false`, `leased=false`;
  14 with `protect=READONLY` and `guarded=true`, 2 with `protect=READWRITE` and
  `guarded=false` at one page (0xEB6_xxxx) at +0x320 and +0x3c0: a CRT copy walking into the
  same page repeatedly, the second flavour being the "writable when the logger looked" case.
  One of them is a 4 KiB region (`region=4096`), the granularity hole.

So the arbiter's acceptance is concrete: with the lease on and 3 sections, the run must get
past 15 s in world without a single unclaimed read-only fault, and ideally 0 `unclaimed_ro`,
0 orphans and 0 bypassed over a multi-minute window.
