# MODMENU-VIPER-1: mod menu addresses, rows and control-port verbs

Owner: MODMENU-VIPER-1 (Sonnet 5.5). Branch `max/modmenu-5` (worktree `build-modmenu5`),
User ask (12-06): "maybe finish up the addresses for mod menu, mod menu improvements in general, viper has a lot of good work".
Source credit: viper-community/viper, commit 4d25e17d, GPL-3.0-or-later (same-build layout; our RVAs match its).
Nothing taken from its marketplace, signed-update or store parts. The address file is local and private: this note names lines, it does not dump them.

Labels: H_Lim = proven hardware limit, I_Lim = our implementation, U_Lim = we do not yet know. No H_Lim is claimed anywhere below.

## Labels of evidence
- MEASURED = checked against the game image by `tools-ab\check_addresses.py` (first bytes at the RVA).
- CODE = read from code or disassembly, not run.
- NOT LIVE = nothing in this note was run in a live game (I never launch the game).

## 1. Inventory: row -> needs -> state (before this task)

Checker before: 53 sites match, 0 bad (MEASURED). So no existing address failed its bytes.

| Page / row | Needs (address-file lines) | State before |
|---|---|---|
| Game: Teleport, waypoint teleport | `menu-waypoint` getter, position fields | works (getter now also verified by the checker) |
| Game: Camera / Follow / NoCine / Frame cap | switches, no address | works |
| Game: Time / Scale rows | clock HOUR global, TIME SCALE global (raw `image+0x...` data lines) | works (checker now also verifies both lie in `.data`) |
| Game: Skip cutscene | cutscene keys (READY) | **code missing** (no row, no verb) |
| Player: Refill health, Body armor item | wallet / item keys | works, no control-port verb |
| Player: God mode, Clear wanted, Never wanted | ped fields | works, no verb |
| Weapons: configured set, presets, Infinite ammo, Refill ammo | inventory keys | works, no verb |
| Vehicles: spawn (stock cheat), Repair, Flip | cheat key, vehicle fields | works, no verb |
| World: Weather | weather keys | works, no verb |
| World: Moving / Parked traffic | traffic keys | works, no verb |
| World: Pedestrian density | `ped_density_cap` | **address missing, code missing** |
| Per-type damage proofs (bullet, fire, explosion, fall) | symbol `ped_damage_proof` + index values | **code missing**, address entries missing |
| Infinite stamina | `ped_infinite_stamina`, flag object lookup, flag offset and mask | **code missing**, address entries missing |
| Control port | none of the gameplay rows had a verb | **verb missing** (only menu keys) |

Rows working before: every row of the Game, Player, Weapons, Vehicles and World pages that is listed "works" above, driven only by keyboard / pad / mouse.
The control port could not drive any gameplay row.

## 2. What was added

### Addresses (outside the repo: `mod-addresses.local.txt`, copy `.bak-1206` kept, `rel045-dev2-check\cause-b1-rev\` copy identical)
- `menu-symbol ped_infinite_stamina`, `menu-symbol ped_flag_object` (each with first bytes, MEASURED by the checker).
- `menu-value stamina_flag_offset`, `menu-value stamina_flag_mask` (CODE: read off the instructions of the title's own test; checked again at run time, see below).
- Checker now: 55 sites match, 0 bad. Checker extended (backup `.bak-1206`): verifies the waypoint getter and that the clock and scale globals are in `.data`.

### Ported from VIper (4d25e17d)
1. **Per-type damage proofs** (bullet, fire, explosion, fall): `Command::ToggleProof(Proof)`. Shares one protection record with God mode (`victory-core\teleport\protect.rs`) so turning one off never restores a slot another still needs. Saved previous values, restore on off, a replaced ped is never written, missing line -> refused and counted with the line named.
   - Row rendered "Unavailable" until the address file holds `menu-value proof_bullet|proof_fire|proof_explosion|proof_fall N` (the damage-type indices): **U_Lim**, see section 4.
2. **Infinite stamina** (ped config flag 540): saved state, restore only if we set it, re-applied every 30 frames, a replaced ped drops the state with no write. Self-verifying: after the write the title's own test must say yes, otherwise the write is put back and the request refused and counted.
3. **Skip cutscene** (not from VIper; the existing cutscene machinery): a Game page row and verb; refuses with "No skippable cutscene is playing." when none is.

Ordering of the port list: proofs, stamina, then the rest of the note's order. Run speed, config flags and the vehicle rows could not be ported (sites not found), see section 4.

### Menu improvements (look unchanged: same rows, same layout)
- Unavailable rows say why: "Unavailable  ·  X" with a detail line naming the missing lines (`why_unavailable`), refusals counted per feature (`done` / `refused` / `last_refusal`).
- Toggles show On / Off read from the title-thread state.
- Every new row is reachable by keyboard and pad (test), search / favourites / changed pages already existed and see the new rows through the same page list.
- Control port (GAME-SETTINGS-PORT-1 touches the same files, so these are additive new arms, "unknown cmd" text and `hello` left alone):
  - `{"cmd":"list_gameplay"}`: hooked, and per feature name, available, why, state, done, refused, last_refusal.
  - `{"cmd":"gameplay","name":"<verb>"[,"arg":..][,"wait_ms":1500]}`.
- Verbs: new: `skip_cutscene`, `proof_bullet`, `proof_fire`, `proof_explosion`, `proof_fall`, `infinite_stamina`. Existing rows now also have one: `heal`, `body_armor`, `god_mode`, `clear_wanted`, `never_wanted`, `give_weapons`, `infinite_ammo`, `refill_ammo`, `spawn_vehicle`, `repair_vehicle`, `flip_vehicle`, `weather`, `traffic`, `parked`.
- Default for everything new: off, acts only on a key press or control-port verb.

## 3. Rows working: before and after
- Before: all existing rows listed "works" above, 0 verbs, 0 rows with a stated reason.
- After (CODE; not live): the same rows plus Skip cutscene, Infinite stamina (both available once the file lines verify, which they do), 4 proof rows that are listed unavailable with a named reason until their index lines are added; every row has a verb.

## 4. Open sites (each with label and what would settle it)
| Item | Label | What would settle it |
|---|---|---|
| Damage-type indices for the 4 proofs | U_Lim | VIper's DamageType constants (fetching the source was out of scope here; no local copy under `W\ref`), or one live per-index test on the title thread. Rows and code are done: they light up as soon as `menu-value proof_bullet|proof_fire|proof_explosion|proof_fall N` lines are added and the checker passes. |
| Run speed (ped component 51 + 0x1C0) | U_Lim | The viper layout reference for the write, plus a live read of the speed field. Not found by signature. |
| SET_PED_CONFIG_FLAG, vehicle engine / boost / invincible / power | U_Lim | Signature search from the game image around the config and vehicle handling functions; no site found yet. |
| Freeze clock | I_Lim | The pause byte was not found: the title writes the clock through a pointer (0 RIP-relative stores out of 51 references). A hold-write route exists but would flood the journaled write path; a pause flag in the clock owner's object is the cheaper route. |
| Pedestrian density (`ped_density_cap`) | U_Lim | Candidate prologues were listed, none verified. Needs a first-bytes check on the density command. |
| Vehicle name catalog, weather extras | I_Lim | Catalog needs the user's decision on the cheat flag; weather extras need extra name hashes. |

## 5. Tests
See the end of this note ("Test result"). Targeted, each toggle with a must-fail control: `two_independent_records_would_keep_a_slot_at_zero` (protect.rs), the missing / failing-line refusal test (loader gameplay.rs), the bad-request and unavailable-refusal tests (gameplay_port.rs), the row tests (panel/tests/gameplay_rows.rs).

## 6. Not verified live
Everything that runs on the title thread: the stamina flag write and layout (self-checked at run time by the title's own test), the skip, the proofs, tick behaviour, the hook. Needs one eye or control-port run by whoever owns runs.

## Test result (13:39, via tools\lock, kind test, owner MODMENU-VIPER-1, exit 0; no check.py, no release exe)
Commit 78f9405dc on max/modmenu-5, queued on the merge train (switch: "mod menu rows (act on key press only)").
- victory-core (gameplay, protect): 16 passed, 0 failed.
- victory-gpu (modmenu): 78 passed, 0 failed, 1 ignored (the ignored one was not mine).
- victory-loader (teleport gameplay): 5 passed, 0 failed.
Must-fail cases: missing address -> refused and counted with the lines named (core + loader + gpu tests); off restores saved values and a god-off keeps a still-on proof (protect tests); a replaced ped is never written (protect test); `two_independent_records_would_keep_a_slot_at_zero` is the control that shows why one shared record is needed.
Infinite stamina has no unit test of its own: it needs the title's code. Its safeguards (title test after the write, put back and refuse if it disagrees, replaced ped drops the state with no write) are CODE only, not exercised.
