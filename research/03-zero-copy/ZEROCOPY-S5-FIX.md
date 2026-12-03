# ZEROCOPY-S5-FIX: the S5 contract holes closed (S9 buildable for the stretch lane)

S5 fix agent, 2026-12-02. Branch `max/s5-fix` in `W\build-s5-fix`, off `max/w4a-s4` `0b5c54a0a`.
Commits: `282ad4522` (P1-A/P1-4 level gate), `7b633ceb0` (P1-1 store pass), `917555ee4` (P1-5 sentinel + P1-2 relay),
`0accda6e6` (P0-1 landing split + P1-3 ceiling), `de61e02b7` (P1-4 registry fix), `71341ab7a` (cleanup).
Behind the existing `VICTORY_INPLACE_PRIVATE` switch; no level that stores is reachable (`own::stores` answers
false at every launch choice); off = byte-identical. No game, no card run; the run G settings are prepared and
NOT run (MAX gate). Kit 10.0.26100.9661. Labels KIT / MEASURED / CODE / DESIGN / GUESS.

This closes the one P0 and the five P1 of `ZEROCOPY-S5-REFUTE-CONTRACT.md` (verdict `ZEROCOPY-S5-VERDICT.md`:
S5 is the STRETCH/contract lane; D1 is the copy-back frame-time lane). Nothing here claims a frame-time gain.

## The fixes, each with its test and its must-fail

| # | Hole (refute) | Fix (code) | Test / must-fail |
|---|---|---|---|
| **P0-1** | a dword the unit rule refuses (1 or 3 changed bytes, ~1/3 of changed dwords) landed nowhere once an in-place piece was left out of the eager flow: neither stored nor merged, value told anyway (LD-A2) | `host/inplace_land/landing.rs` (`Piece`, `Split`, `split`): **every piece stays in the eager flow** (`Policy::KeepAll`); the counter **"changed dword neither stored nor landed"** is the stop line; `own_wire::land_stores` strikes the block and stops the run if it is not 0 | `a_refused_dword_is_still_landed`; wire: `a_refused_dword_of_a_yes_piece_is_still_landed`. Must-fail: `a_piece_left_out_of_the_eager_flow_loses_its_refused_dwords_bad_variant` (`Policy::SkipAny`, the W4A-3 §3 step (4) shape) and the wire's `a_piece_left_out_of_the_eager_flow_raises_the_stop_line_bad_variant` (the real landing path raises the stop line) |
| **P1-1** | twin-exactness: with the twin from H a stale C byte looks like a shader write; nothing bounded it to the declared ranges, and no counter carried Z1-STORES §2f into S9 | `store.rs` shader: the record's 4th constant carries the phase (low 4 bits) **and the declared 4 KiB slices** (the count pass's own word, `own_count::with_slices`); `store`/`close` refuse a changed dword outside the declared slices and the close counts it into `sres::OUTSIDE` (slot 13) and keeps the twin's (H's) byte; `store::twin_source(level)` = **H where a level stores**, the card side below (W4A-3 N1, not the per-dword twin.Store of P2-1) | `warp_a_change_outside_the_declared_slices_is_not_stored_and_is_counted` (outside: not stored, twin kept, counted; control: all declared stores both, counts none); `the_twin_is_refilled_from_h_where_a_store_runs`; wire: `a_change_outside_the_declared_slices_strikes_the_block_and_stops` |
| **P1-2** | the close was once, after the whole telling loop: a title polling the fence could see a value whose ticket was still open and then wait in the free hook | `host.rs` `relay_land`: the tickets of the flight just handled **close inside the item loop**, at the next `Late::Run` — after its landing, its read-backs and its own `Late::Write`s — in a `LINE` section taken per flight; the after-loop close stays only for a last flight with no Run after it. **Not at a `Late::Signal`**: a published-split flight's writes are appended to the line after its Run, so a write of the flight just landed can still be ahead; closing before it would let a free hook release the block into that write (a write into freed memory), which is worse than the micro-wait the S4 order cost | model: `each_flight_closes_after_its_landing_and_before_its_values_are_told` (replaces `consumed_rises_after_the_telling`); must-fail `a_close_before_the_telling_lets_a_waiter_see_a_fence_not_set_yet_bad_variant` (`Flaw::ConsumedAtLanded`) |
| **P1-3** | the free hook's wait had a ceiling that only broke the wait: at `gates` a stuck relay left every title thread asleep (a freeze), and the low-water mark is global | `own_hook.rs`: a ceiling hit is counted, said (ERROR) and **ends the run** (`host::fail`) in a built run; a test binary counts it (`ceiling_fails`) | `the_hook_wait_at_gates_ends_at_the_ceiling_and_ends_the_run`; the unbounded shape is the existing `..._hangs_bad_variant` |
| **P1-4** | `partial` (the load-merge of a partly changed dword) was one bool away in the store pass; `gates` sat above `Store` in the level order (S4 review P1-A) | `own.rs`: `Level` is now `Off < Count < Loads < Gates < Store`; `own::stores(level)` is the one predicate every store gate asks; `level_of(3)` returns `Loads` (store not built); `perf::INPLACE_PARTIAL` lists `1` as its second choice but `refused_choice` refuses it at launch (falls back to 0 with the warning), in the control port and in the menu (LD-A16); `store.rs::store_form` refuses `partial` outside tests and `record_store` debug-asserts it | `gates_is_not_above_any_storing_level`; `the_partial_store_form_is_refused_at_launch_and_in_the_menu`; `the_store_form_is_the_unit_rule_at_a_storing_level_only` |
| **P1-5** | #4425: a part that opens `S_OK` can be **detached** (the card reads zero), so every store through it is lost and told (LD-A2) | `inplace::sentinel` (a read round trip: a non-zero title dword through the part on the card; nothing is written, LD-A16 untouched) + `place_part_checked`; `parts::place_open` runs it per part, refuses a failing part (`REFUSED_SENTINEL`, counted, ERROR, `parts::DETACHED`), and `supported::precondition` refuses the level while it stands. An all-zero part cannot be checked: counted (`PARTS_UNSENTINELED`) and admitted — all-zero memory is no evidence either way | `the_sentinel_refuses_a_detached_read`; `warp_a_part_reads_its_sentinel_through_the_card`; `a_detached_part_refuses_the_level` |

## Contract map (rule -> what S5 does -> standing -> test)

| Rule | What S5 does | Standing | Test |
|---|---|---|---|
| **LD-A1** (a GPU store lands in place; untouched bytes keep the CPU's value) | the unit rule stores only fully changed dwords; every other dword stays for the CPU landing | kept; a same-byte race only (LD-A15, signed 12-01) | `a_refused_dword_is_still_landed`, `warp_a_change_outside_the_declared_slices_is_not_stored_and_is_counted` |
| **LD-A2** (the value is told only after its bytes are in T) | a changed dword is stored **or** in a piece the eager flow lands; "neither stored nor landed" is a stop line; a changed dword outside the declared slices is a stop line (no store, no tell) | kept by construction; the counter is the witness | P0-1 and P1-1 tests above |
| **LD-A16** (never a byte the card did not change over a title byte) | the unit rule (every byte changed); outside the declared slices nothing is stored; `partial` refused at launch | kept (the 16:54 sign-off's unit rule) | P1-1, P1-4 tests |
| **CP-A25** (a write finished before the submit is in the bytes that submission reads) | unchanged; the ticket is made inside the submit as in S4 | kept | S4 tests (not touched) |
| **GX-A12** (told after landing; a null wait ends only at the value) | the ticket closes per flight, after its landing and its own writes (at the next Run), so the window S4 left is down to one flight's processing; a value may be told before the close in a split batch (a micro-wait, never a loss — see P1-2); no store level has a ceiling | kept | `each_flight_closes_after_its_landing_and_before_its_values_are_told` |
| **WT-A1** (no title store waits or faults) | untouched: nothing of this stage is on a title store path; the waits are on free/remap/protect (as S4) and now end (fail) at a ceiling | untouched | S4 tests + `the_hook_wait_at_gates_ends_at_the_ceiling_and_ends_the_run` |
| LD-A18 / MEM-A9 / GX-A31 (free while the card may store) | as S4: the hook waits at the head of the call; a ceiling hit now ends the run instead of freezing | ours stricter, counted | as S4 |

Not exercised: any real card store of a title block (no level stores; S6/S9).

## What is NOT built (and what S9 still needs)

- **S6 wiring**: the store plan is still recorded by nothing (store.rs is unwired); the landing's eager flow does not
  yet receive `landing::Split::eager` (the pieces it must land). The pieces are in place and tested.
- **S9**: `canary` / `one` / `eight` levels, the witness, the canary floor, run G, and the user's WT-A1 answer for
  the title-thread waits at a storing level (unchanged from S4). `supported::TABLE` is still empty (C1's row is owed).
- **The 2-byte unit** (ZEROCOPY-XGDK-PATH §4.1 outcome 2) is **not** built: C1 proved a 16-bit store is byte-exact,
  but the store pass compiles with FXC `cs_5_1`, which cannot emit 16-bit stores (P2-3: dxc / SM 6.2). Until then the
  form is the 4-byte unit else CPU — the `partial`-off form the refute says S9 may ship first.
- **Where the refute's P2 stand**: P2-1 (per-dword twin update) is moot under the refill from H (`twin_source`).
  P2-2 stands as said: the CPU fallback is value-exact with a few-ns load-to-store window (the eager
  `safecopy::merge` blends the title's current bytes); nothing here measures it. P2-4: `alloc_with_base` goes
  through the same hook `pre → close`, so the P1-3 ceiling covers it; `error_87` retries at most 8 times with a
  1 ms sleep (bounded, unchanged). P2-5 (the ticket-less plans) is S4's, unchanged. P2-6: C1 ran on private
  `VirtualAlloc2` memory (the store's class); the imported pagefile heap was not re-tested. P2-7: the non-relay
  `settle` path still closes at `card_done` (S4's P2-A), unchanged — every storing level requires the relay
  (`supported::precondition`).

## Switch table

| switch | kind | values | default | this branch |
|---|---|---|---|---|
| `VICTORY_INPLACE_PRIVATE` | launch (taken once) | `0`, `count`, `loads`, `store`, `gates`, `canary`, `one`, `eight` | `0` | unchanged values; `store` now resolves to **Loads** (not built), `gates` unchanged (tickets + gates, stores nothing — now with the new stop-line counters); `own::stores(level)` is false at every reachable level |
| `VICTORY_INPLACE_LAND` | launch | `0`, `count`, `alt` | `0` | unchanged |
| `VICTORY_INPLACE_PARTIAL` | **new**, launch only | `0`, `1` | `0` | `1` is listed but **refused** (`refused_choice`): at launch the value falls back to 0 with the warning; the control port and the menu refuse it (LD-A16) |
| `VICTORY_LATE`, `VICTORY_RELAY`, `VICTORY_RELAY_COPY`, `VICTORY_LATE_WAIT_LISTS` | launch | as before | as before | not changed; run G's settings name them |

Off = byte-identical: with `VICTORY_INPLACE_PRIVATE` at `0`/`count`/`loads`, `own_wire::tickets()` is `None`, every new
join returns at once, the twin source is the card's side (as the count), and the only new work on any path is the
`parts::DETACHED` read in `own_precondition` (one atomic load per 5 s line).

## Run G (prepared, NOT run: MAX gate)

`tools-ab\exp-s5-g-count.json`: 32 lists, shop front, clock 12, 3 x 60 s, **count only** —
`VICTORY_INPLACE_PRIVATE=gates`, `VICTORY_INPLACE_LAND=count`, `VICTORY_LATE=1`, `VICTORY_RELAY=1`,
`VICTORY_RELAY_COPY=1`, `WC_NO_BACK=0`, `UNIFIED_BACK=0`, recorder on. No exe exists yet (MAX builds one exe per
batch). Pre-registered stop lines (S4 review P1-B) are in the file's notes: VOID if `canary precondition` is not
`all met` or `made` is 0; STOP on a ceiling hit, a mapping-held wait, an `inplace ERROR`, `open` not back to 0 after
world entry, hook waits > 1 ms/frame over 120 s, or one hook wait > 50 ms after world entry. The line to read:
`inplace tickets (gates, nothing stored): ...` including `store landing: changed dwords neither stored nor landed 0
(stop line), outside the declared slices 0 (twin not exact), pieces eager ...`.

## Checks

Full, on the final head `71341ab7a` (`python -I tools/check.py build-s5-fix --base 0b5c54a0a`), quoted:

```text
- 00:54 CHECK build-s5-fix 71341ab7a vs base 0b5c54a0a: shadow 87/0; inplace 299/3 (3 known); menu 153/0; replan 1/0; NO NEW FAILURES; log check-logs\20261202-005011-build-s5-fix.log
```

(The first run at `0accda6e6` had one new failure, `perf::tests::the_registry_names_every_switch_once_with_its_
old_behaviour_first` — the registry rule "a live switch is a choice among two or more" forbade a one-choice
`VICTORY_INPLACE_PARTIAL`; fixed in `de61e02b7` as a listed-but-refused choice, and the full check rerun above.)

Targeted first, through `tools\lock.py run --kind test --owner s5-fix` (all on this branch, all green):

| filter | result |
|---|---|
| `own_state::` | 60 passed, 0 failed |
| `own_wire::` | 36 passed, 0 failed |
| `landing::` | 4 passed, 0 failed |
| `supported::` | 12 passed, 0 failed |
| `own::tests::` | 19 passed, 0 failed |
| `store::tests::` | 19 passed, 0 failed, 3 ignored (the card-gated ones) |
| `sentinel` | 4 passed, 0 failed |
| `the_partial_store_form` | 1 passed, 0 failed |
| menu group (`switches:: host::modmenu perf::`) after the `de61e02b7` fix | 153 passed, 0 failed |

The three `inplace` group known failures (the `bfed02242` card-test variant builders that look for the old
`uint unused;`) are unchanged and still matched by `tools/check-groups.json`.

## Sources, and what was not checked

- **graphify-code** (src-current, ~59 lines behind this tree): BFS on the landing/ticket cluster (`relay_land`,
  `card_done`, `landed_ticket`, `relay_hand_back`) to place the close and the landing paths, then the lines were
  read in the worktree. **graphify-kit**: the partial-writes / memory-access paper (LD-A14's page) — nothing new
  on byte stores (SILENT, C1 decides). **graphify-notes**: used by the refute (Z1-STORES §2f, W4A-3 §3) and read
  in full here too. **Exa: not used** — every decision is a code, card or contract fact; there is no web question.
- Not checked: real card behaviour (no card run); the S6 wiring (not built); the 2-byte unit's cost (not built);
  whether `relay_worker` can die silently (P1-3's freeze shape, not proven either way — the ceiling now bounds it).