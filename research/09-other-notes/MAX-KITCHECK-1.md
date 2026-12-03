# MAX-KITCHECK-1: kit check of the fixes headed to 0.3.1

Read-only. Written 2026-11-30 about 03:20 PC clock. No code edits, no cargo, no game, no kit binaries run.
- **Kit:** GDKX **10.0.26100.9661 (2026.10)**, text unpack `[kit-dir:52e6d8ab]` (INDEX.txt and FILES.txt read first).
- **Paths:**
  - `DOCS` = `...\full\[kit-docs-root]/`.
  - `H` = `[kit-dir]`. It is byte-identical to `[kit-dir]` (the DLSS note's `INC`); `cmp` shows no difference.
- **Method:** I opened every kit path that the eight notes cite, all 40 doc pages and every header range, and tried to refute each claim. Then I read our code at the cited place, on the commit each note names and again on `exp/max-batch4` (9464a134c). batch4 contains a65226be0, 1dc0374fa, a03641cf8, 9409af90e, 26625ebff and 35490bfe5.
- **Wording:** everything below is in my own words. Where the kit is silent, I say so.
- **Verdicts:** confirmed / partly / refuted / not in kit.

## 0. Go / no-go for 0.3.1 (kit-wise)
| Fix | Commit | Kit verdict | Kit-wise | Notes |
|---|---|---|---|---|
| **Level 3** (`map_decouple=3` default: no protection change under the guards' lock on the write-fault path) | a65226be0 | The kit has no guard faults. The contract it must keep (aliases see the same bytes at once) is kept. | **GO** | It only affects unaliased blocks. Aliased and arming blocks keep the locked path, which is the safe side. |
| **title_raise** (P2, default 0) | 26625ebff | The code exists only on our side. The title's chosen priority is given back. | **GO as shipped (off)** | It is not a 0.3.1 default (WORKBOARD 01:32). |
| P1 (`VICTORY_TITLE_PRIORITIES` unset) | none | The kit gives no reason either way. | not for 0.3.1 | Its frame-time cost is unmeasured, and it is a launch-time setting. |
| **Gate level 3** (load hold) | a03641cf8 (+ gate3b, uncommitted) | The kit backs a stall over a skipped draw, and the limits it gives are all respected. | **GO kit-wise; release NO-GO until gate3b is shown in game** | batch4 launch 1 (WORKBOARD 02:57) did not hold at world entry. |
| **Sampler fix** (`VICTORY_SAMPLER_FIRST=1`) | 1dc0374fa (+9464a134c) | It makes the host pipeline a function of its description, as the kit's model is. | **GO** | GOOD in game twice (02:46, 03:01). One small code caveat in §3.5. |
| **DLSS SR** (opt-in, `VICTORY_DLSS=1`) | batch4 DLSS picks | The kit has no upscaler interface. DLSS replaces a library the title ships, not a console API. | **GO as opt-in** | The user's verdict at 03:10 was good. No NVIDIA DLLs in the zip. |
| BADSTATE findings | none (analysis) | Mostly confirmed. One latent contract bug: the PSO table slot. | no 0.3.1 change | Don't move slot 0x58 until a title call shows what it is (§3.7). |

## 1. Console contract per topic (question 1)
1. **Memory and aliasing (level 3):**
   - The same physical pages may be mapped at several addresses, all with the same caching attributes. A write through one mapping is seen through the others at once (the kit's own example writes through one view and compares through the other). Source: `DOCS [kit-ref:e9704767]`, Remarks and example.
   - The console's only write tracking is `XMemGetWriteWatch`, a Win32-style dirty-page query with no fault visible to the title (`DOCS [kit-ref:e95bdd5d]`).
   - **The kit is silent on guard pages or protection-change faults** (grep for PAGE_GUARD and VirtualProtect in the docs finds only allocation-protection tables). Our guards are a host artefact.
2. **Threads:**
   - Physical core 8 belongs to the System VM. The title has 7 cores. OS work runs only on the last two title cores, the other cores are the title's alone, and on Series the title gets all of core 7. On the shared cores, title threads follow plain Windows affinity and priority rules (`DOCS [kit-ref:5f6922a1]`, "Core indexing", lines ~381-418).
   - The kit defines no other scheduler. The only mention of priority inversion is a bug to find (`DOCS [kit-ref:01422ba1]` ~119-120). No header in 261000 defines `THREAD_PRIORITY_*` (grep gives 0).
3. **Pipeline availability (gate):**
   - Pipeline creation returns a usable object. A shader recompile at run time happens inside the call and is reported as a success code (`DOCS [kit-ref:8bb7b6a7]`, Return value; the same code with the same meaning is in `H` ~31052-31054).
   - A run-time recompile makes the game pause (`DOCS [kit-ref:8de7445a]` ~93).
   - **Silent:** any "not ready yet" state, or any draw that is skipped.
4. **Time limits (gate):**
   - A GDK title has no activation or hang time-out. The suspend handler has 1 s (`DOCS [kit-ref:1736f258]`, table ~663-673).
   - Certification fails a non-interactive pause or static screen over 20 s. It also fails a loading screen over 2 min without progress, or over 3 min with progress (`DOCS [kit-ref:57e160f5]` ~87-91). `DOCS [kit-ref:e30333c4]` ~39-47 rates a 10-20 s pause as Minor and over 20 s as Critical.
   - The queue flag that would turn off the GPU time-out is ignored on Xbox, and **no number is given** (`DOCS [kit-ref:a4b6ec18]` ~42).
5. **Samplers and root signatures:**
   - A console sampler descriptor is 16 opaque bytes that describe the sampler to the GPU (`H` 12858-12861, 13068-13077, 22585-22593; `DOCS [kit-ref:c1743d73]`, Remarks).
   - Static samplers are part of the root signature description (`H` 16712-16734, 16796-16802).
   - **Silent:** any device-wide sampler numbering.
6. **Upscalers (DLSS):**
   - The kit has **no upscaler interface**. There is no ffx/fsr/fidelityfx header in FILES.txt, and grep for DirectSR or DLSS finds 0 files.
   - FSR is advice and samples only. It takes the place of TAA and needs a per-frame jitter and motion vectors (`DOCS [kit-ref:382200ae]` ~120-160).
   - The only console-side upscale is the display-plane scaler (`H` 680-688 and 17520-17601; `DOCS [kit-ref:80ad49f6]` 63).
   - Which renderer the title picks (renderer 7 on Series S only) is **not in the kit**. It is the title's own code.
7. **Pipeline object lifecycle (BADSTATE):**
   - Beyond its description, a PSO carries an inline hardware packet, compute-only SetOptionX, PatchShadersX and getters (`H` 18235-18377).
   - Launch parameters are command-list state for each dispatch (`H` 12990-13015, 27750).
   - Serializing is offline only, and a deserialized PSO cannot be serialized again. Deserialize never compiles, but may refuse an old blob (`DOCS [kit-ref:33ee46ec]` ~55-69, `..._deserializecomputepipelinestatex.md` ~63; `DOCS [kit-ref:f1533fe9]` ~97-98).

## 2. Claims, one by one
### 2.1 MAX-HOLDER-2 + MAX-LEVEL3-1 (level 3)
| Claim | Kit path | Verdict | Comment |
|---|---|---|---|
| "Kit not needed: the console has no guard faults" | [kit-ref:e95bdd5d]; doc grep for PAGE_GUARD and VirtualProtect | **confirmed** (kit silent) | The console's write tracking is a query with no fault (§1.1). |
| Writes must not be lost, and aliased views must agree | [kit-ref:e9704767], Remarks and example | **confirmed** (the kit's alias rule) | Level 3 keeps aliased blocks on the locked `unguard` path, where every alias is made writable before the first one is written. This honours the rule. |
| (No other kit claims; the rest is log and code) | none | not in kit | none |

### 2.2 MAX-GDKX-THREADS-1 + MAX-GDKX-PLAN-1
| Claim | Kit path | Verdict | Comment |
|---|---|---|---|
| K1: 7 title cores; OS work on the last two; title-only cores; Series gives the title all of core 7; SMT map | [kit-ref:5f6922a1] ~381-418, ~431-433 | **confirmed** | The "ambiguity" is not real. The SMT map (`<T×8><T×4 O O X X>`) and the non-SMT map agree, as the second reader said. |
| 7 cores = 100 % (14.28 % per core) | `DOCS [kit-ref:d27ccba6]` ~89-91 | **confirmed** | none |
| SMT is fixed in the config for the whole run; +0.2 GHz with it off | same overview ~431-433 | **confirmed** | none |
| K2: plain Windows priority and affinity rules on shared cores; no other scale | same, note under the core map ~418; `DOCS [kit-ref:95696425]` ~118-121 | **confirmed** | "No other scheduler" is the kit being silent (grep). |
| Floating threads; titles pin critical threads | `DOCS [kit-ref:d506fe2e]` | **partly** | Floating by default and its harm: stated. Pinning as a rule: implied only. |
| Idle cores: change affinities or add work | [kit-ref:d27ccba6] ~63-68 | **confirmed** | none |
| GameInput worker above normal | `DOCS [kit-ref:6c0bce95]` l.18 | **confirmed** | none |
| Party audio threads are high priority and real-time, with settable affinity | `[kit-dir]` ~1210-1223 | **confirmed** | none |
| DirectStorage work on the last two cores; SetCpuAffinity | `DOCS [kit-ref:b64c0f08]` ~276; `DOCS [kit-ref:fdb6fa2b]` | **confirmed** | Also on that page: most work runs in the calling title thread. Relevant to P3 later. |
| Time-sensitive = a TLS bit plus an assert, no scheduling effect | `DOCS [kit-ref:7dd9c4b9]` ~12-30; `DOCS [kit-ref:ae3c3eb5]` | **confirmed** | It also emits an ETW event. Still no scheduling effect. |
| Inversion appears only as a bug; no inheritance or boost | [kit-ref:01422ba1] ~119-120; grep: 4 hits, none a rule | **confirmed** | none |
| Constrained mode means fewer resources, no numbers | `DOCS [kit-ref:b7b95da2]` l.56 | **confirmed** | none |
| No priority constants in kit headers | grep 261000 `*.h` | **confirmed** | none |
| PLAN: cached CPU views may alias only the cached pool | [kit-ref:e9704767], Remarks | **partly** | The kit says all mappings must have **identical** caching attributes. "Cached pool" is our reading. Only item #5, not 0.3.1. |
| PLAN: the kit is silent on streaming stores into cached-noncoherent memory | `DOCS [kit-ref:2ab7229e]` ~80-100 (flush and sync rules only) | **confirmed** | The only other hit is the intrinsics table. |

### 2.3 MAX-GATE3-1
| Claim | Kit path | Verdict | Comment |
|---|---|---|---|
| Creation returns a finished object; a run-time recompile happens inside the call and returns a success code | [kit-ref:8bb7b6a7], Return value; `H` ~31052-31054 | **confirmed** | That page is labelled Xbox One family. The Series header carries the same code with the same meaning. "The title never sees not-ready" holds because the kit is silent: there is no such state. |
| On the console a run-time compile pauses the game | [kit-ref:8de7445a] ~93 | **confirmed** | none |
| "It never skips the draw" | same | **partly** | Not stated. It follows from the call returning only a usable object. |
| Serialized PSOs make run-time building cheap; titles create at load and use at the first draw | [kit-ref:f1533fe9] ~28, ~80-100 | **partly** | The first half is stated. "Titles are written for…" is inference. |
| The GPU time-out flag is ignored on Xbox, so a time-out exists that the title cannot change, with no number | [kit-ref:a4b6ec18] ~42 (Xbox One family page; the flag is also at `H` 12335) | **partly** | "Ignored" and "no number" are stated. That a time-out exists is inference. |
| A hang is GPU work that does not finish, and ends in a hang dump | `DOCS [kit-ref:8ec8c0d4]` ~17-19; `DOCS [kit-ref:60e83ae6]` ~13, ~325; `[kit-ref:2e32fbb1]`, `..._reportgpuhangx.md` | **confirmed** | ReportGpuHangX is deprecated on Series in favour of HaltX. |
| GDK has no activation or hang time-out; suspend 1 s | [kit-ref:1736f258] ~663-673 | **confirmed** | none |
| WaitFrameEventX: a time-out gives S_FALSE (not an error); device-removed only on a GPU hang or a suspend | `DOCS [kit-ref:f03dc5b6]`, Return value | **confirmed** | Our `frame.rs:29` returns S_FALSE on a time-out and honours TOKEN_ON_TIMEOUT. |
| DirectStorage has no request time-out | grep of `DOCS [kit-dir:a01514bb]` and `[kit-dir:ceb396ca]` | **confirmed** (silent) | none |
| Certification: 20 s static screen; 2 / 3 min loading screens | [kit-ref:57e160f5] ~87-91; [kit-ref:e30333c4] ~39-47 | **confirmed** | XR001 already calls a 10-20 s pause **Minor**, so the 20 s cut is the Critical edge, not a free zone. |
| The 30 s title watchdog | none | not in kit | Correctly labelled as our finding. |
| Code comment `make.rs` ~2485: "The kit sets no GPU or hang time-out for a GDK title" | as above | **refuted (wording)** | The hang half is right. For the GPU, the kit says the off switch is ignored, not that no time-out exists. This is a comment-only fix. Behaviour is unaffected, since the wait is on the CPU with no GPU work outstanding. |

### 2.4 MAX-SAMPLER-1
| Claim | Kit path | Verdict | Comment |
|---|---|---|---|
| A sampler descriptor is 16 bytes and holds the sampler's state | `H` 12858-12861, 13068-13077, 22585-22593; `DOCS [kit-ref:501d506b]`; createsamplerx.md, Remarks | **partly** | 16 opaque bytes that fully describe it to the GPU: stated. But Series heaps carry a border-colour table (below), so a custom border colour may live in the heap, not in the 16 bytes. The kit does not say. |
| CreateSamplerX spells out every field | `H` 16286-16312 | **confirmed** | none |
| Static samplers are part of the root signature description | `H` 16712-16734, 16796-16802 | **confirmed** | none |
| A root signature has a hardware form that the title can read (GetComputeDescriptorX) | `H` 13636-13656; `DOCS [kit-ref:e4c73d89]` | **partly** | The getter exists. The doc page is "TBD" throughout, so "hardware form" is inference. |
| One border-colour table per sampler heap | `H` 18456-18507; `DOCS [kit-ref:56651555]` | **partly** | A per-heap getter returning a handle: stated. The doc is "TBD", so its meaning is not in the kit. |
| 2,032 live static samplers | `H` 11966 | **confirmed** | It is the PC D3D12 constant carried in the header. |
| Conclusion: sampler numbering per process is a host artefact | none (silence) | **not in kit** (consistent) | The kit has no sampler index or table that a shader names. The fix makes host state a function of the description, which is the kit's model. |

### 2.5 MAX-DLSS-1
| Claim | Kit path | Verdict | Comment |
|---|---|---|---|
| No upscaler, TAA, FSR, DirectSR or DLSS interface in any header | FILES.txt; grep of the whole unpack | **confirmed** | "upscal" in headers = present-plane filters only (`H` 680-688, 17520-17601). The video flag is at `[kit-ref:48d3d0de]` 373. "fidelityfx" appears only in 6 docs. |
| FSR 2 replaces TAA and needs jitter and MVs; costs on S; don't upscale to 4K on S | [kit-ref:382200ae] ~120-160 | **confirmed** | none |
| FSR hides VRS squares on S | same ~180-186; [kit-ref:43b0400f] ~432 | **confirmed** | none |
| ATG FSR 2.2.1 saves about 0.2 ms; upscale below 4K; async passes; FSR3 sample | `DOCS [kit-ref:43b0400f]` ~506-526 | **confirmed** | none |
| FSR4 ML sample | `DOCS [kit-ref:30b1eb98]` ~85-89 | **confirmed** | none |
| Samples list | `DOCS [kit-ref:103f9f34]` ~94-157 | **confirmed** | none |
| TAA with VRS: pixel-centre offsets, coarse jitter | tips ~430; `DOCS [kit-ref:c694dc7e]` ~734 | **confirmed** | none |
| Scaler: 1:16 up, 4:1 down; default Lanczos-6 | [kit-ref:80ad49f6] 63; `DOCS [kit-ref:ddbd1a56]` | **confirmed** | The enum page is labelled Xbox One family. |
| Dynamic resolution advice | `DOCS [kit-ref:51d021ec]` ~466-482 | **confirmed** | It is an Xbox One-era doc. |
| Renderer 7 only on Series S; FSR4 from a title DLL | none | **not in kit** | It is the title's code, shown by our log only. |

### 2.6 MAX-GDKX-BADSTATE-1
| Claim | Kit path | Verdict | Comment |
|---|---|---|---|
| The PSO packet is 8 dwords at object +0x10; IsWave32 = Dword[4] bit 0x100000 | `H` 18344-18377; IUnknown layout `H` 145-152 | **confirmed** | The header calls the packet 6 dwords, padded to 8. |
| The inline SetPipelineState copies 7 dwords and sets pso_wave32; the dispatch carries the W32 bit | `H` 19614-19635, ~19492 | **confirmed** | none |
| SetOptionX: compute only, 4 types; exists for ray tracing; used by XDXR | `H` 18276-18285; `DOCS [kit-ref:e430791a]`; `[kit-ref:66325c13]` | **confirmed** | "[REDACTED: kit quote]" is stated only for the private-scratch type. |
| GetInformationX, PatchShadersX, getters | `H` 18235-18338 | **confirmed** | none |
| Table slots: 0x58 = GetInformationX, 0x60 = SetOptionX | `H` 13336, 13437, 17852 (3+4+1+0 entries before GetCachedBlob at 0x40) | **confirmed** | Ours puts `set_option` at 0x58 (`pipeline.rs:1244`, batch4). This is a latent bug (§3.7). |
| Derived PSOs and Xbox PSO flags | `H` 13696-13708, 14037-14078, 22346, 22398 | **confirmed** | none |
| Launch parameters per dispatch: 7/9/16-bit fields, WGP mode, indirect form | `H` 12990-13015, 17230, 27750; `DOCS [kit-ref:0c2e264b]` | **confirmed** | none |
| Serializing is offline only; a deserialized PSO cannot be re-serialized; Deserialize never compiles; an old blob may be refused | serialize/deserialize pages ~55-69 / ~61-63; differences-from-pc ~97-98 | **confirmed** | The short answer's "a runtime PSO cannot be serialized again" is loose: the kit says a *deserialized* one. **Partly** for that line only. |
| A run-time SetOptionX can never be inside a shipped blob | none | **not in kit** | Sound inference. |
| The only run-time cache is GetCachedBlob; there is a shader-cache session | `H` 18295-18311; `DOCS [kit-ref:d3d711a4]` (exists) | **confirmed** | none |

## 3. Our code vs the notes
1. **Level 3** (`build-max-level3` a65226be0, `crates\victory-gpu\src\watch.rs`). The line numbers moved from the notes' 3b20f0cdd values (4731/4732 → 4889).
   - `on_write` 4889: `alone = (guard_lock_split() || level >= 3) && open_alone_here(..)`.
   - `open_alone_here` 3902: protected, not aliased, not arming.
   - `open_alone_note` 3908: clears protected, clean and PUBLISHED, and sets OPENING under the lock.
   - `drop(g)`, then `open_alone_finish` 3919: VirtualProtect, `keep_ahead`, then PROTECTED and OPENING cleared.
   - `wait_opening` 3850 / `_sleeping` 3878: 64 spins, yields until 20 ms, then 0.2 ms sleeps, noted as `Lock::Opening`.
   - **Matches the note.**
2. **Threads** (3b20f0cdd and batch4):
   - The `kernel.rs` shim (OnceLock, -15..-2 → -1) and `xmem.rs` `lift_thread` (lifts only -2..-1): **confirmed**.
   - `title_raise.rs` (26625ebff): default off. It raises only threads the shim left below normal, only at the outermost entry, and gives back the value the shim last gave. A title call made meanwhile is kept for the end. It is exactly what THREADS-1 check asked for. **Confirmed.**
3. **Gate 3** (a03641cf8, `pipeline\make.rs`):
   - `hold_cfg_from` 2524-2530: 60 s (1-600), 20 s (1-25), tail 2 s, 500 lookups, 1 s, gap 250 ms, rest 1 s.
   - `wait_hold` 2788: blends go to level 2, and the wait is bounded by `until`.
   - **Matches the note.**
   - **But in game the load detection missed world entry** (WORKBOARD 02:57). gate3b has an uncommitted `make.rs` change.
4. **Frame wait:** `frame.rs:29` returns S_FALSE on a time-out and handles TOKEN_ON_TIMEOUT, as the kit's WaitFrameEventX does.
5. **Sampler fix** (1dc0374fa):
   - `host.rs:1388-1391`: `record::from_env`, then `pipeline::device_made` before Streamline (1450).
   - `samplers.rs`: `MOST = 1_900`, marks `samplers-v3` / `-v3-strict`, default 1.
   - The remaining direct `CreateSampler` calls are the list's own, the replay tool and the record hook.
   - **Confirmed.**
   - **Caveat (code, not kit):** `save()` (`samplers.rs:437-442`) does not create the cache folder. That is the 02:43 WARN on a fresh cache. It fails safe: a lost list means a mark mismatch, so the library is discarded, not loaded BAD. A `create_dir_all` before the write would close it.
6. **DLSS** (batch4):
   - `streamline.rs` (2,413 lines; 2,251 in batch3).
   - `VICTORY_DLSS` is opt-in (`streamline.rs:104`).
   - `verify_signature` is at 495.
   - The zero-jitter count is in the DLSS line.
   - `upscale_fallback.rs` is present, with its root signature routed through the sampler list (9464a134c).
   - `fidelityfx.rs` interposes the five FFX imports.
   - **Confirmed.**
7. **BADSTATE** (batch3/batch4):
   - `pipeline.rs:1013`: the packet is `[0; 8]`.
   - `device.rs:359-379`: `unknown_pipeline<0x1c8|0x218>` writes null and fails. A failed Deserialize is a documented outcome that the title must handle, so this stays inside the contract.
   - `pipeline.rs:1244`: `set_option` sits at slot 0x58, where the kit puts **GetInformationX**, and 0x60 is empty. The title does not call either in L1/L2, so this is not a 0.3.1 issue. Fix it only once a call shows its arguments (a GetInformationX call passes an out blob pointer as its 4th argument).

## 4. Small items to fold in (none blocks 0.3.1 kit-wise)
- **make.rs** comment ~2485: say "the kit gives no hang time-out for GDK; the GPU time-out cannot be turned off and has no number given". The wait is on the CPU, so the reasoning still holds.
- **samplers.rs** `save()`: create the folder first.
- **Gate**: the 20 s stall bound sits at the Critical edge of XR001, and 10-20 s is already Minor. Keep `stalls_cut` and the longest stall in the hold line, as built.
- **pipeline.rs** slot 0x58/0x60: record it as a latent contract bug. Not for 0.3.1.
