# ZEROCOPY-XGDK-PATH: the kit's path for the W4A in-place store, and the minimal route with no WT-A1 sign-off

Design note, 2026-12-01 (MAX-agent). Kit 10.0.26100.9661. Read-only: no crate edit, no build, no cargo, no game, no card test. Every kit statement is our own paraphrase; page path and heading are given, no kit text is copied.

Labels: **KIT** (a page says it), **MEASURED** (our card test, log or code measurement), **CODE** (read in the worktree), **DERIVED** (from named KIT facts), **DESIGN** (ours, no contract behind it), **GUESS**, **EXA**.

Sources, in the order the rules require (section 7 lists them): graphify-kit (queries on GPU stores / write-combined / coherence / free / fence / write watch, then the pages by heading), graphify-code, graphify-notes, then ZEROCOPY-W4A-2 + -REFUTE, W4A-3 + -REFUTE, S3, S4, S4-REVIEW, PRIVATE-WIRING, KIT-MINE-2, MAX-ZEROCOPY0, PRIVATE-CARD, and `docs/contracts/`.

---

## 0. Verdict

1. **The contract path exists, and it is the console's own shape.** On the console there is one copy of graphics memory and a GPU store changes the title's bytes where they are; bytes it does not store keep the CPU's value (**KIT**: `[kit-ref:2ab7229e] :: [section redacted] ; LD-A1). W4A's store-into-the-title-heap is not an emulation trick; it is what the hardware does.
2. **Two things the design needs are NOT in the kit.** Whether a narrow GPU store changes only the bytes it names (LD-A14 SILENT) and what a byte holds when the CPU and the GPU both write it (LD-A15 SILENT). The first must be measured on the card (C1 + canary). The second is the user's 16:54 sign-off (given, same byte only). Neither is a licence to guess.
3. **The signed "byte-exact" store is buildable without an 8-bit store.** HLSL has no 8-bit store on this card, and a 16-bit store touched exactly its own two bytes in 9 runs (**MEASURED**, MAX-ZEROCOPY0). The form that stays inside the sign-off is: store only units whose **every** byte the card changed — a 4-byte unit, else a 2-byte unit, else the CPU landing. No unit ever contains a byte the card did not change, so every racing title write is a same-byte race. That is exactly the signed case.
4. **The build and the design disagree today, and neither is both built and signed.** `store.rs` implements the older 2d form: a partly changed dword is loaded, the card's changed bytes merged in, and one 32-bit store written (**CODE**, `host/inplace_land/store.rs` header, `partial`). With `partial` off only fully changed dwords are stored (mask `m == 0xFFFFFFFF`); with `partial` on it is a load-merge-store, which is outside the sign-off and breaks LD-A16 at the measured rate (1,305-3,945 title bytes lost per million). W4A-3 §2 describes a third form ("each through an R8_UINT typed view"), which no measured card path supports. **S9 should ship the `partial`-off form (fully changed 4-byte dwords) and add 2-byte units as a measured improvement; `partial` must be refused at any storing level.**
5. **WT-A1 is untouched by every step that stores.** No title store is guarded, faulted, locked or waited on. The waits the design adds sit on other title calls (free/decommit/protect/remap, kernel read, the null-event fence wait). For a title that keeps its own duties they are already satisfied before the call; only a title that breaks them can meet one. There the kit is silent (GX-A31, WT-A23, LD-A27), so a wait is our **stricter** rule, which CLAUDE.md allows without a sign-off. **S8/S9 need no WT-A1 sign-off.**
6. **The free hook's wait is a host limit, not a contract rule.** Windows refuses protect, decommit and release inside an open part (error 87) and D3D12 forbids releasing a resource the GPU may still use (**MEASURED**, PRIVATE-CARD row 4). The part must close before the title's free; a card store may still be in flight. That is why the wait exists. It is zero for a conforming title once the ticket closes **before** the fence value that covers it is told (section 3.4).

---

## 1. Contract map of the wave

Steps as built (S4) and as designed (W4A-3 §2-3). Standing: **kept** / **SILENT** (the kit says nothing; we guess or count) / **unproven** (a KIT statement the host must reproduce).

| # | Step (code) | What it does | Rule | Standing | Kit page |
|---|---|---|---|---|---|
| 1 | take ticket `card_gather` → `CardTake.ticket` (host.rs ~8994) | one ticket per plan inside the submit call; reads the ranges the submission's shaders may write | **CP-A25** (write before submit is in the bytes that submission reads), **WT-A19**, **GX-A17** | kept; the twin must carry every title write before the submit | `[kit-ref:2e0f7eb3] :: [section redacted] ; `[kit-ref:d6fd3e6f] :: [section redacted] |
| 2 | record `card_record` (host.rs ~9551) | re-asks with what the plan holds; YES or NO | **CP-A25** (a list executed before close is not closed yet, **GX-A2**), **GX-A17** (a held list must re-ask) | kept | `[kit-ref:a0fa9fb2] :: [section redacted] |
| 3 | SENT (three senders) | the plan joins our line | **GX-A6** (SILENT: completion order on one queue), **GX-A20** (SILENT: no limit on lists in flight) | SILENT; our line order and the 32-list cap are DESIGN | no page (GX-A6/A20 record the silence) |
| 4 | landing head: FENCED / RAN / LANDED | the card ran the list; the store is already in T | **LD-A1** (the store is in place), **LD-A2** (a release's flushes happen before its fence value is stored), **LD-A3** (a bottom-of-pipe event alone promises nothing) | unproven on the host: the driver must flush before the value, as the console does | `[kit-ref:3f277511] :: [section redacted] ; L2 holds writes until then) |
| 5 | store pass (the card's stores) | writes changed bytes into T | **LD-A13** (a raw shader store writes 1-4 whole 32-bit words; typed stores carry smaller element formats), **LD-A14** (SILENT: which bytes a narrow store changes besides those it names), **LD-A15** (SILENT: a byte both sides write), **LD-A16** duty (never store a byte the card did not change over a title byte) | LD-A13 legal for a fully changed dword; LD-A14 measured; LD-A15 signed; LD-A16 kept only by the unit rule (section 2) | `[kit-ref:adc5a007] :: [section redacted] ; `[kit-ref:0238014e] :: [section redacted] |
| 6 | close `close_landed` (LINE section, after the telling) | raises the low-water mark; wakes hooks | **GX-A12** (the value is told only at the fence; a null-event wait returns only at the value) | kept; ordering refinement in 3.4 | `[kit-ref:c858d1b6] :: [section redacted] |
| 7 | free / decommit / protect / remap hook (E11) | waits for tickets, then the call goes | **MEM-A9** (free with VirtualFree), **MEM-A5** (state rules as on Windows), **MEM-A10** (GPU protections to VirtualProtect), **GX-A10** (the title fences before it releases a resource), **GX-A31** (SILENT: raw memory freed under GPU work), **WT-A14** (a mapping change and a concurrent access) | kept on the title's side; the wait is stricter than GX-A31's silence and forced by a host limit (section 3.3) | `[kit-ref:0c95a724] :: [section redacted] ; immediate, no first-touch); `[kit-ref:f1533fe9] :: [section redacted] |
| 8 | kernel read into a block (ReadFile / DirectStorage) | waits for tickets, then the read goes | **WT-A20** (the kernel writes the destination; the title sees no fault), **WT-A23** (SILENT: a DS destination before its completion), **LD-A27** (SILENT: kernel reads of GPU-written memory) | SILENT; our wait or our race count is a DESIGN choice | `[kit-ref:ab0d5992] :: [section redacted] |
| 9 | null-event give-up gate (GX-A12) | the title's own blocking wait must not end before the value | **GX-A12** GUARANTEE | today **broken** (the wait gives up); the gate is a fix, not an addition | same fence page as row 6 |
| 10 | witness + canary (A5, A6) | prove the card's bytes are in T and no CPU writer is credited | none (our bookkeeping); the write watch is a title feature we consume | **WT-A7** duty (our askings must not consume a title's bits; the title imports none — WT-M2) | `[kit-ref:e95bdd5d] :: [section redacted] |

**Where each claim stands, said plainly.**

- *KIT*: one address space, one copy, a GPU store lands in place and untouched bytes keep the CPU's value (LD-A1); a raw shader store's unit is 1-4 whole 32-bit words, and typed stores carry 8-, 16-, 8_8-, 16_16- and 32-bit element formats (LD-A13); a release's flush precedes its fence value (LD-A2); a null-event wait returns only at the value (GX-A12); the title must fence before it releases a resource (GX-A10); a title's free must succeed (MEM-A9); CPU reads of write-combined memory are legal (MEM-A26); several mappings of one page show the same bytes (MEM-A16); the write-watch is a title feature that PIX captures suspend (WT-A7).
- *SILENT, counted or signed*: byte-exactness of narrow stores (LD-A14); the value of a byte both sides write (LD-A15, signed); the moment the GPU reads a list (CP-A2); raw memory freed under GPU work (GX-A31); a DS destination before completion (WT-A23); kernel reads (LD-A27); what a query reveals about backing (MEM-A33).
- *GUESS, measured or to be measured*: that the PC driver flushes before the fence value (row 4); that a 4-byte and a 2-byte store change exactly their bytes (row 5); that a same-byte race ends on one of the two values.

---

## 2. The byte-exact same-byte store

### 2.1 Does the kit promise that a narrow GPU store leaves other bytes intact?

**No.** LD-A14 is SILENT, and what the pages do say is about other classes or other widths:

- The console's shader store unit is not only dwords: the typed-access intrinsics impose an element format on the store, and the formats include 8-bit, 16-bit, 8_8 and 16_16 (**KIT**, `[kit-ref:adc5a007] :: [section redacted] 
- For CPU-cached (encrypted) memory the kit says the opposite of byte-exactness: a write narrower than 16 bytes is a read-modify-write of the 16-byte block, and partial-line writes "cannot always be ensured", especially for cached memory (**KIT**, `[kit-ref:0238014e] :: [section redacted] ; `[kit-ref:2ab7229e] :: [section redacted] 
[REDACTED: kit text] write-combined memory nothing is said either way. Two facts fix which memory this is. The **console** class of every in-scope block is write-combined (MEASURED, count run 2; the title asks for 0x2404). The **host** pages today are plain read-write: our allocator drops the write-combine bit (CODE, `xmem.rs` `HOST_PROTECTION`), and the card test opened a faithful write-combined variant (0x404) beside the host's own (0x4). So the card test, not the console page, is the evidence for either class. The prior kit mining already judged "a CPU byte beside GPU-written bytes survives on the console" to be inference, not kit, and cut against it for anything that passed through a partly written L2 sector (`ZEROCOPY-KIT-MINE-2.md` §2b). The kit says nothing about a byte mask on the GPU's write-back.

So byte-exactness is a **card fact**, not a contract fact. It is measured by C1 (on a part of the title's class) and watched in every launch by the canary. This is not a hole in the design; it is the one duty LD-A14 places on the layer.

### 2.2 Is a same-byte race truly harmless?

It is harmless in one narrow, exact sense and not in any wider one.

| Case | What happens | Standing |
|---|---|---|
| The card changed byte b (its copy differs from the twin) and the title writes b with the **same** value | no observable change | fine |
| The card changed b and the title writes b with a **different** value in the window | the byte ends on one of the two values; the shader's may win for up to about a frame | **signed 16:54** (LD-A15 SILENT) |
| A 2-byte unit is stored where **only one** byte changed | the unchanged byte is written with the twin's value; if the title wrote it in the window, that title byte is lost | **NOT same-byte, NOT signed**; forbidden by the unit rule |
| A 4-byte unit is stored where **three** bytes changed | the fourth byte is written with the twin's value; a title byte there is lost | **NOT signed**; forbidden by the unit rule |
| Either race somehow produces a value neither side wrote | would be a third value | must never happen; host assumption (x86 byte stores are indivisible; PCIe carries byte enables), not kit |

The last row is the only genuinely host-side part of the same-byte argument: the kit gives no value for a byte both sides write (LD-A15 SILENT), so "one of the two, never a third" is our reading of the PC hardware. It is cheap to test (section 5, T4).

**The unit rule that follows.** A store unit may be issued only if **every byte in it was changed by the card** (its card copy differs from the twin). Then every byte a racing title write could hit is a same-byte race, inside the sign-off, and no byte the card did not change is ever written. Units: 4 bytes, else 2 bytes, else the CPU landing. This is stricter than "cover the changed bytes" and is what LD-A16 asks.

### 2.3 What the kit decides vs what the card must prove

| Question | Decided by |
|---|---|
| Is there one copy and does the GPU store in place? | **KIT** (LD-A1) |
| Does a byte the GPU never stores keep the CPU's value? | **KIT** (LD-A1) |
| Are the card's bytes visible to the CPU once the fence value is told? | **KIT on the console** (LD-A2, GX-A12); **host** on the PC — row 2 of the card test says card-to-CPU 0 dwords wrong, but that is one card and one driver |
| Does a 4-byte or 2-byte store change exactly those bytes? | **MEASURED** on an imported heap (16-bit: 9 runs, 0 neighbour bytes); still to be re-proven on the exact class the host opens |
| Can a lone changed byte be stored by itself? | **MEASURED no** (no 8-bit store in HLSL); a typed R8 store is untested |
| What does a same-byte race end on? | **not measured yet** (T4); the kit is silent, so "one of the two, never a third" is a host reading to be tested |
| Which bytes the card changed | our compare against the twin, on the card; correct only if the twin is exact (the design's precondition) |

---

## 3. The WT-A1 question, precisely

WT-A1 (GUARANTEE): a title thread may write memory it committed with a writable protection at any moment, with no fault, and no wait for any GPU activity. The kit's plain allocation and free behave as on desktop Windows (**KIT**, `[kit-ref:d132d0a4] :: [section redacted] 

### 3.1 What WT-A1 protects, and what W4A does to it

WT-A1 is about **stores**. W4A puts nothing on the title's store path: no guard is armed on an in-place block, no store takes a ticket, no store waits, and no store faults. **WT-A1 is kept by S8/S9 as designed.**

The design's waits are on other calls. They are listed here with what each is for:

| Wait | On which call | Why it exists | Required by the contract? | Sign-off needed? |
|---|---|---|---|---|
| free / decommit / protect / remap hook | the title's own memory call | so the part is closed before Windows sees the call (error 87 otherwise) and no card store is in flight when the part closes | **no** for a conforming title (its own fence came first, GX-A10); SILENT for raw memory (GX-A31); forced by a **host** limit | no — stricter than the contract, counted |
| kernel read (ReadFile / DirectStorage) | the title's read | so the kernel's write does not race a card store into the same bytes | **no**; SILENT (WT-A23, LD-A27) | no — stricter, counted |
| null-event give-up gate | the title's own blocking fence wait | the wait must not end before the value (today it does) | **yes** — GX-A12 is a GUARANTEE; the gate is conformance | no |
| G1 / G2 | our landing / compare | they strike or count, they do not wait | n/a | no |
| entry settle | the prep thread | line bookkeeping | n/a (not a title thread) | no |

### 3.2 Can the path avoid title-thread waits entirely?

**For a title that keeps its duties, yes — and the waits are then zero, not merely rare.** A title that frees a resource has fenced and waited before the call (GX-A10). When it sees the fence value, the card has run the flight; if our ticket for that flight closes **before** we store the value, the free hook finds nothing open and returns at once. The same holds for a remap and for a kernel read issued after the title's own fence. So the contract-conforming path has no wait at all in the normal case.

**For a title that breaks its duties, it cannot avoid one** — and the reason is a host limit, not a contract rule (3.3). That case is outside any promise anyway: GX-A31 is SILENT on raw memory freed under GPU work, and CP-A25 puts the duty on the title. Waiting there is our stricter rule, and CLAUDE.md allows a rule stricter than the contract without a sign-off — provided it is counted. The design already counts it (`hook waits`, longest, ceiling, mapping-held).

### 3.3 Why a wait exists at all: the host limit

The title's heap is opened as a card heap over its pages. Measured on this PC (PRIVATE-CARD row 4): inside an open part, `VirtualProtect` (read-only, no-access, guard), `VirtualFree` decommit and `VirtualFree` release of the whole allocation are **refused with error 87**; only a protection equal to the current one is accepted. And D3D12 forbids releasing a resource the GPU may still use.

So at a title free with a live ticket there are only three options:

1. **Wait for the ticket, then close the part, then forward the free.** Contract-legal (nothing bounds how long a free takes); zero for a conforming title (3.2). **This is the design.**
2. **Close the part and forward the free anyway.** The card's queued store targets a destroyed resource → device fault or a store into pages the OS has taken back. **Dies by HOST LIMIT.**
3. **Refuse the free while a ticket is open.** `VirtualFree` fails → **dies by CONTRACT** (MEM-A9: memory is freed with VirtualFree; WT-A1's "free behaves as on desktop Windows").

Option 2 is the "no title-thread waits at all" route, and it is the one that must not be taken. The wait is the price of the host's error 87, not of a contract rule.

### 3.4 Ordering refinement (S9): close the ticket before the value it covers is told

S4 closes the ticket in the `LINE` section after the whole telling loop. That is safe, but it leaves a window: a title polling `GetCompletedValue` (or woken by `SetEventOnCompletion`) could see the value and call free before the ticket closes, and the free hook would wait a few microseconds for a flight whose value it has already seen. Closing the ticket **after its own block's landing and before the values that cover it are told** removes the window and makes the free hook zero for every conforming title. For an in-place plan the landing is the card's own store (RAN); for an eager piece it is the merge. The S3 test `consumed_rises_after_the_telling` was written for the opposite order and would need re-arguing: its fear is a waiter passing before the telling, but the telling writes no bytes of the block (labels live in GPU-uncached memory and label-bearing blocks are barred). This is an ordering choice, not a rule change; it should be decided with a test, not silently.

### 3.5 If a wait is unavoidable, which rule does it break, and what ceiling?

- It breaks **none** of the five contracts. It is stricter than GX-A31's silence, and it is what MEM-A9 plus the host's error 87 force.
- **There is no safe ceiling.** A ceiling means either failing the free (MEM-A9 broken) or closing the part under a live store (device fault). The honest bound is the card's completion; a card that never completes is a hung GPU (GX-A16 names the hang as the GPU's own outcome). What a ceiling can safely do is **drain the level and keep the part open** — i.e. make the free slow, not failed — which is still an unbounded wait, just counted and without new risk. If the user asks for a number, that is the only shape that does not cost a contract rule.
- A hang on the title thread is a freeze, which the user hates; so the count that matters is **free/remap with an open ticket**, and run G must print it. Expected: 0.

### 3.6 What genuinely requires the user's WT-A1 sign-off

Only a design that puts a fault, a guard or a wait on a **title store**. Concretely: arming an in-place block read-only and emulating the store beside the guard (the `titlewrite` path), or making a title store take a ticket or a lock. W4A does neither. If a future stage proposes either, that is the sign-off — and it is a WT-A1 break, not an LD-A15 one.

---

## 4. The minimal compliant path

### 4.1 The store form (one paragraph)

Per dword of a block in scope, the pass has three outcomes, decided on the card from the card's copy against the twin:

1. **all four bytes differ from the twin** → one 32-bit store. Inside the sign-off (every byte written is a byte the card changed; a racing title write is same-byte). Legal by LD-A13 for a raw dword writer; the twin must be exact.
2. **exactly two bytes differ and they form an aligned 16-bit half** → one 16-bit store. Inside the sign-off for the same reason. The other half is untouched.
3. **anything else** (one or three changed bytes, two changed but not half-aligned) → **no card store**; the whole dword stays changed and lands by the CPU (today's eager merge, which is byte-exact).

There is **no 8-bit store** and **no load-merge-store**. `partial` (the 2d merge) must be refused at any storing level: it writes a byte the card did not change over a title byte (LD-A16), at 1.3-3.9 per 1,000 measured.

### 4.2 S8 — canary level, our own block only

| Step | What | Must-fail control | KIT or card |
|---|---|---|---|
| S8.1 | open a 2 MiB canary part with our own allocator, in no registry, at no title address | — | card: opens (PRIVATE-CARD row 1) |
| S8.2 | a canary plan takes a ticket, records, sends, and stores a pattern through the same pass/list/queue/fence | — | none (our memory) |
| S8.3 | the planner emits 4-byte units for fully changed dwords and 2-byte units for fully changed halves, nothing else | a planner that emits a 32-bit unit over a dword with one unchanged byte must be caught: the canary's neighbour byte changes | card: byte-exactness |
| S8.4 | the card's bytes are in T when the fence value is told | `nostore` (mask reported, nothing stored) and `cpu` (a plain memcpy of ours) must both credit 0 in the witness | card |
| S8.5 | the canary floor: 60 valid seconds, 100+ `rmw` plants caught on 50+ plans, 0 undone in real passes, real passes 5× the planted | a starved canary must be **VOID**, not "0 undone"; `rmw` and `wide` must be caught | card |

S8 changes nothing the title can see (our memory, our ticket). It needs no user sign-off. Its only job is to price and police the card.

### 4.3 S9 — one title block

Preconditions: C1 passed on a part of the title's class; run G clean (window 3+ = 0, would-waits under the bar, free-with-open-ticket = 0, kernel-read = 0 count, period ≥ 3); independent review of S3-S7; the S4 review's P1-A (enum order) fixed; the canary floor met at launch.

| Step | What | Must-fail control | KIT or card |
|---|---|---|---|
| S9.1 | pick the block with the most stored bytes (S1 count) | a block with a CPU write since the twin, or any kernel read ever, must be refused a MAY | CODE/contract (CP-A25, WT-A20) |
| S9.2 | MAY: class W4A, one holder, whole part compared, twin exact, `cpu_until ≤ consumed`, under 4 live | a block with a lazy/picked/label range gets a MAY | CODE |
| S9.3 | record: YES with room, one layer, no earlier NO open | a plan whose list may execute before close is recorded without re-asking | KIT (GX-A2) |
| S9.4 | store with the 4.1 form | a 3-changed-byte dword → no store; a 16-bit half with one changed byte → no store; `partial` on → refused at launch (test) | card (LD-A14) + contract (LD-A16) |
| S9.5 | close after the landing, before the values that cover it are told (3.4) | a ticket raised before its block's landing lets a hook free the block into a store | contract (GX-A12, LD-A2) |
| S9.6 | witness: 1,000+ credited dwords, `wrong` 0 | `cpu` and `nostore` credit 0; a store at a wrong offset is `wrong` | card |
| S9.7 | free/remap with a live ticket: wait, count, 0 expected | a free hook that does not wait must show error 87 or a device fault | host (PRIVATE-CARD row 4) |

### 4.4 What S9 buys and does not buy

A clean S9 says: the card stored bytes of one block in title memory, on one machine, in one scene, with no loss outside the signed window. It does **not** say: a frame-time gain, other cards or drivers, 256 lists, long play, or any memory class other than the two C1 opened.

---

## 5. What is still unproven, and the cheapest test

| # | Unproven | Why it matters | Cheapest test or count |
|---|---|---|---|
| T1 | a 32-bit and a 16-bit store change exactly their bytes **in the class the host actually opens** (plain read-write, 0x4) and in the faithful write-combined variant (0x404) | LD-A14 duty; the current evidence is an imported heap, and the host's class is not the console's | one C1 case per class (PRIVATE-CARD row 1 already opens 0x4, 0x404 and 0x4+watch parts); minutes, no game |
| T2 | a lone changed byte can be stored at all (a typed R8 store) | if yes, the `partial`-off CPU path shrinks | one C1 case; expected to fail or to be wider than a byte (MAX-ZEROCOPY0: no 8-bit store) |
| T3 | the card's store is CPU-visible when the fence value is told | the whole "told after landing" duty | one canary case: read T after the fence; row 2 (0 dwords wrong) is a strong prior, not this test |
| T4 | a same-byte race ends on one of the two values, never a third | the only host-side part of the same-byte argument | one card race test: a CPU thread and a shader store one byte; 9+ runs as MAX-ZEROCOPY0 did for neighbours |
| T5 | the share of changed dwords that the 4.1 rule sends to the CPU (1 or 3 changed bytes; 2 not half-aligned) | the prize; a third of changed dwords are partly changed, but the byte pattern is unknown | a histogram in S1's count (unit alignment per changed dword), run G or a count run |
| T6 | the rate the title writes a **different** value into a byte the card stores, inside the window | the signed loss rate (LD Q4 "would-blend") | run G, one line (`blend` / per million) |
| T7 | free / remap / protect with an open ticket | the only title-thread wait; 0 expected for a conforming title | run G: `hook waits`, longest, `mapping-held`, error 87 |
| T8 | a kernel read into a block with an open ticket | the only other title-thread wait | run G: count and ms |
| T9 | the window itself (25 ms / 1 token; 38 ms / 2 token stop) | it bounds the signed loss | run G: age histogram, window refusals |

---

## 6. Routes and how each dies

The user's rule (06:1x): zero copy is not killed by one Windows limit; each route records whether it died by **CONTRACT** or by **host limit**.

| Route | Death | Kind |
|---|---|---|
| Store in place, one copy (W4A) | — | **alive**; the console's own shape (LD-A1) |
| 4-byte / 2-byte stores of fully changed units | — | **alive**; inside the sign-off; the recommended form |
| One byte per changed byte (R8 typed store, W4A-3 §2 "exact") | HLSL on this card has no 8-bit store; a 16-bit store was the narrowest measured exact | **HOST LIMIT** (one card, one driver; a typed R8 store is the untested exception, T2) |
| Load-merge-store of a partly changed dword (`partial`, 2d) | writes a byte the card did not change over a title byte; 1.3-3.9 per 1,000 lost | **CONTRACT** (LD-A16 duty; LD-A1) |
| Whole-dword form writing unchanged neighbour bytes (`whole`) | same | **CONTRACT** (LD-A16) and outside the 16:54 sign-off |
| A veto word to cancel a queued pass | the card may read the word before the CPU writes it; nothing orders CPU→GPU without a fence or barrier | **CONTRACT** (GX-A4: no flush at submit; CP-A25; GX-A17) |
| Free/remap with no wait (close the part under a live store) | error 87 forces the part closed first; releasing a resource the GPU may use is a device fault | **HOST LIMIT** |
| Free/remap with the wait inside the mapping lock | the relay's texture read-back needs MAPPING read; the waiter holds it | **HOST LIMIT** (our lock order; S4 P1-A fixed by placement) |
| Refuse the title's free while a ticket is open | VirtualFree must work | **CONTRACT** (MEM-A9) |
| Guard the block read-only and emulate the title's store | the title's store would fault | **CONTRACT** (WT-A1) — the canonical route that needs the sign-off |

---

## 7. Sources, and what was not checked

Sources used, in order:

- **graphify-kit**: queries on GPU stores / write-combined / byte granularity, on free with GPU work pending and on fence completion; then the pages by heading — graphics memory overview (Introduction; New flags; Cached Garlic), the first-family memory-access paper (Memory coherence and access flags; Memory encryption and partial writes), the Scarlett sync overview (Cache coherency), the differences-from-PC page (General differences), XMemVirtualAlloc (Remarks), XMemMapPhysicalPages (Remarks), XMemGetWriteWatch (Remarks), SetEventOnCompletion (Remarks), the shader-compiler intrinsics (Typed memory access intrinsics; Global Load/Store), system-memory-working (VirtualAlloc/VirtualFree).
- **graphify-code**: the in-place store and landing path (`inplace::place_part`, `title_memory_view`, `relay_land`/`relay_card_back`, `title_memory_changed`, `texback::land`); the actual store pass read in `build-w4a-s4` (`host/inplace_land/store.rs`, `own_hook.rs`, `own_wire.rs`).
- **graphify-notes**: the zero-copy cluster; then KIT-MINE-2, MAX-ZEROCOPY0 and PRIVATE-CARD read in full where cited.
- Notes read in full: ZEROCOPY-W4A-2 + -REFUTE, W4A-3 + -REFUTE, S3, S4, S4-REVIEW, PRIVATE-WIRING (key sections), KIT-MINE-2 (§1-2), MAX-ZEROCOPY0 (§3-5), PRIVATE-CARD (rows 1-5). Contracts read in full: LD, WT, CP, GX, MEM, README.
- **Exa: not used.** Everything this note decides is either on a kit page or a code or card fact. The two web questions that would matter — whether a PC GPU's byte store into host memory is byte-masked, and whether a driver flushes before a fence value — are not answered by a page I could find, and the prior refutes already searched them; the card tests T1/T4 answer them better.

Not checked: real card behaviour beyond MAX-ZEROCOPY0's runs (16-bit exact, no 8-bit store, 0 wrong on coherence, 0 card stores named by the write watch); any card or driver other than the 5080 pair in the design's table; a memory class other than the two C1 opened; the title's real traffic (all rates are run G's to print); the store pass line by line (the S4 review and the S4 note own that); the S4 review's P1-A (level enum order) and P2 findings, which sit beside this note and do not change its contract map.