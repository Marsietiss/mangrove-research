# ZEROCOPY-C1: narrow GPU stores on the memory class the host opens (card test, 2026-12-02)

Card test C1 (ZEROCOPY-XGDK-PATH section 5, T1/T2/T4). Read-only for the title: no game was launched, nothing here changes a store path. This is the card evidence those three unproven items asked for.

- **Branch:** `max/c1-card` in `W\build-c1-card`, off `max/w4a-s4` `0b5c54a0a`.
- **Code:** `crates/victory-gpu/src/host/inplace_land/c1_card.rs` (new) and two lines in `inplace_land.rs` (`#[cfg(test)] mod c1_card;`). Tests only.
- **Card:** RTX 5080, Windows 11 26200, Ryzen 9 9950X3D. Every run had `no victory.exe running` (the harness refuses otherwise). Shaders compiled by the SDK's `dxc.exe` (Windows Kits 10.0.26100.0) for `cs_6_2` with 16-bit types; the 32-bit store also runs on the same kernel.
- **Memory classes:** made exactly as `xmem.rs` makes the title's heaps, then opened as a part (`OpenExistingHeapFromAddress1` + a placed buffer, `inplace::place_part`):
  - `0x4` — `MEM_WRITE_WATCH`, `PAGE_READWRITE`: what the host opens today (`Var::Host`);
  - `0x404` — the same with `PAGE_WRITECOMBINE`: the faithful write-combined variant (`Var::HostWc`).
  The protection in the table was read back with `VirtualQuery`, not assumed.
- **Labels:** MEASURED = these runs. The contract framing (LD-A13/A14/A16, LD-A1) is ZEROCOPY-XGDK-PATH.md; this file is the card fact.

## How to run

```text
cargo test -p victory-gpu --lib host::inplace_land::c1_card::card_c1_t1 -- --ignored --nocapture --test-threads=1
cargo test -p victory-gpu --lib host::inplace_land::c1_card::card_c1_t2 -- --ignored --nocapture --test-threads=1
cargo test -p victory-gpu --lib host::inplace_land::c1_card::card_c1_t4 -- --ignored --nocapture --test-threads=1
```

Through the lock: `python -I tools/lock.py run --kind test --owner c1-card -- cargo test ...`. Raw output: `W\zerocopy-c1-logs\card.txt`.

## T1: a 32-bit and a 16-bit store change exactly their own bytes

Each round covers 512 sites, one 64-byte line apart, in a 2 MiB part filled with sentinel `0x5A`; the site's old value is the bitwise inverse of the new one, so the store is known to have changed it. After the fence every byte of the part is read back: bytes inside the named unit must equal the store's, every byte outside must keep the sentinel. **12 rounds** per form per class.

| class | protection | store | rounds | target bytes | target wrong | neighbour bytes | neighbour changed |
|---|---|---|---|---|---|---|---|
| host's | 0x4 | 32-bit raw `Store` | 12 | 24,576 | **0** | 25,141,248 | **0** |
| host's | 0x4 | 16-bit raw `Store<uint16_t>` | 12 | 12,288 | **0** | 25,153,536 | **0** |
| host's | 0x4 | 16-bit typed `R16_UINT` view | 12 | 12,288 | **0** | 25,153,536 | **0** |
| write-combined | 0x404 | 32-bit raw `Store` | 12 | 24,576 | **0** | 25,141,248 | **0** |
| write-combined | 0x404 | 16-bit raw `Store<uint16_t>` | 12 | 12,288 | **0** | 25,153,536 | **0** |
| write-combined | 0x404 | 16-bit typed `R16_UINT` view | 12 | 12,288 | **0** | 25,153,536 | **0** |

**Neighbour-byte corruption: 0 on both classes, for both widths, both 16-bit forms.** This is the host-class re-proof ZEROCOPY-XGDK-PATH T1 asked for; the prior MAX-ZEROCOPY0 evidence was an imported pagefile heap.

### Must-fail controls (the check must be able to fail)

| class | control | neighbour bytes changed |
|---|---|---|
| 0x4 | a 32-bit store where a 16-bit one was due | 1,024 (caught) |
| 0x4 | a 64-bit store where a 32-bit one was due | 2,048 (caught) |
| 0x404 | a 32-bit store where a 16-bit one was due | 1,024 (caught) |
| 0x404 | a 64-bit store where a 32-bit one was due | 2,048 (caught) |

A store that touches a neighbour is caught every time, so the zero above is a measurement, not a blind check.

## T2: is there an 8-bit store? (the truth)

- **`RWByteAddressBuffer.Store<uint8_t>`: REFUSED by dxc** — `use of undeclared identifier 'uint8_t'`. HLSL on this toolchain has no 8-bit scalar type.
- **`RWBuffer<uint8_t>` (a typed R8 view): REFUSED by dxc** — the same `uint8_t` error. `-enable-16bit-types` gives 16-bit types only; `-enable-8bit-types` is not a dxc argument here.
- **The device does report `R8_UINT` typed UAV store = true and `R16_UINT` = true** (feature query). The capability exists at the API level, but **there is no shader type to write it**, so a typed R8 store cannot be issued.
- **On the card, the narrowest store is 16-bit.** Aimed at a site where only one byte should change (the *lone changed byte* case of the unit rule), it writes the neighbour too: 4,589 of 4,608 target bytes' neighbours changed on `0x4` and 4,581 of 4,608 on `0x404`, over **9 rounds** each. The neighbour check catches it.

**Consequence for the design:** ZEROCOPY-XGDK-PATH §4.1 stands unchanged — 4-byte unit, else 2-byte unit, else the CPU landing. There is **no R8 byte store**, so the `max/c1-exact` branch's "exact pass" (which emits `RWBuffer<uint>` against an `R8_UINT` descriptor, a type/format mismatch) cannot be the store form; a lone changed byte must go to the CPU.

## T4: a same-byte race ends on one of the two values, never a third

A CPU thread stores `A = 0x3A` into the low byte of a 16-bit unit while a shader stores `B0 = 0xC5`, `B1 = 0x2D` into the same unit. The CPU never touches the high byte. Three orders, **9 rounds each** (2,048 sites a round):

| class | order | rounds | site-races | on A | on B | third | sentinel | high byte wrong | neighbour changed |
|---|---|---|---|---|---|---|---|---|---|
| 0x4 | GPU last (no CPU after) | 9 | 18,432 | 0 | 18,432 | **0** | 0 | 0 | 0 |
| 0x4 | CPU last | 9 | 18,432 | 18,432 | 0 | **0** | 0 | 0 | 0 |
| 0x4 | genuine overlap | 9 | 18,432 | 4,096 | 14,336 | **0** | 0 | 0 | 0 |
| 0x404 | GPU last | 9 | 18,432 | 0 | 18,432 | **0** | 0 | 0 | 0 |
| 0x404 | CPU last | 9 | 18,432 | 18,432 | 0 | **0** | 0 | 0 | 0 |
| 0x404 | genuine overlap | 9 | 18,432 | 4,096 | 14,336 | **0** | 0 | 0 | 0 |

- **The raced byte is always `A` or `B0`, never a third value, on both classes**: 0 third and 0 sentinel among the 18,432 genuine-race bytes a class (55,296 scanned across the three orders).
- **The overlap is a real race, not CPU-last in disguise.** The shader's store moment is spread per site by a spin (`k = (i & 63) * 200,000`; the dispatch takes ~127 ms), and a stopper ends the CPU loop *inside* that spread (30/60/90/120 ms). The result is a mix: 4,096 sites ended on the CPU's value, 14,336 on the shader's — both present, so both writers were racing the same bytes.
- **Both end points are pinned separately:** GPU last leaves every byte on `B0`/`B1`; CPU last leaves every byte on `A`. So the read path sees each writer, and the overlap cannot be a lost race.

### Must-fail controls (the third-value check must be able to fail)

| class | control | third values seen |
|---|---|---|
| 0x4 | shader writes a constant `0x55` that neither side wrote | 2,048 (caught) |
| 0x4 | load-merge-store blends the current byte with `B` (a `partial`-style RMW) | 2,048 (caught) |
| 0x404 | shader writes a constant `0x55` that neither side wrote | 2,048 (caught) |
| 0x404 | load-merge-store blends the current byte with `B` | 2,048 (caught) |

The load-merge control is the `partial` form the design forbids: it reads the current byte and writes a blend, producing a value neither side wrote, and the check catches every one. So "0 third" is a measurement, not a blind check.

## Verdict for S9 (one title block, in-place store)

On this card and driver, on the exact memory class the host opens and its write-combined variant:

1. **A 32-bit store and a 16-bit store are byte-exact** (0 neighbour bytes changed in 50+ million checked), so the §4.1 unit rule is host-safe for both classes.
2. **There is no 8-bit store**; a lone changed byte has no exact card path and must go to the CPU. Any design or branch that assumes an `R8` byte store must be corrected.
3. **A same-byte race ends on one of the two values, never a third** (0 third in 18,432 genuine-race bytes a class, 55,296 scanned across the three orders, both classes, with the detector proven able to fail), so the 16:55 sign-off's "same byte only" case is satisfied on these two classes.

**What this does not say:** one card (RTX 5080) and one driver; private `VirtualAlloc2` memory only (the imported pagefile heap of MAX-ZEROCOPY0, and any console class, are not re-tested here); 9–12 rounds, idle, no game; no claim about a title memory class other than these two, and no frame-time claim.

## Sources

- **graphify-code:** queried the `inplace_land` / `inplace::place_part` / `Rig` / card-dispatch path before reading files; the harness reuses `private::{Alloc, Var, open_part, card_rig}` and `rig::Rig` unchanged.
- **Kit:** the contract framing is in ZEROCOPY-XGDK-PATH.md (LD-A13/A14/A16). The kit is silent on byte-exactness (LD-A14), which is why this is a card fact.
- **Exa: not used.** This is a card measurement; no web page decides it.
- **Notes read:** ZEROCOPY-XGDK-PATH (§2, §4.1, §5 T1/T2/T4), ZEROCOPY-PRIVATE-CARD, MAX-ZEROCOPY0, `max/c1-exact` `c1.rs` (its R8 pass is what T2 corrects).

## Checks

`python -I tools/check.py build-c1-card --base 0b5c54a0a --groups inplace` (the group's path list does not cover `host/inplace_land`, so it is named). Result, quoted from the tool:

```text
- 00:05 CHECK build-c1-card c980b1ed0 vs base 0b5c54a0a: inplace 287/3 (3 known); NO NEW FAILURES; log check-logs\20261202-000526-build-c1-card.log
```

The three known failures are the card-test variant builders the board already records (the `unused` -> `phase` rename), failing the same way on the base.