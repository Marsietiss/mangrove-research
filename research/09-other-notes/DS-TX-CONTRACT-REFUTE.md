# DS/TX CONTRACT REFUTE (independent; read-only: no build, no run, no edits)

Reviewer: MAX-agent (deepseek-v4.1-flash-1017), 2026-12-01, acting as the independent contract refuter the
author says has not read `docs/contracts/DS.md` and `docs/contracts/TX.md` (each section 7 says so).
Scope: DS.md (27 ids), TX.md (25 ids), the README seven-contract table and its five copy-up guarantees,
the WT-A21 retag, and the DSTORE-ORDER-1 row mapping.

Sources, in the order used:
- Kit graph MCP (`graphify-kit`): 3 calls. It resolved the start-order section, refused two of the citations
  named below (those headings do not exist), and surfaced no page on tile-mapping timing (TX-A7's silence).
- Kit 10.0.26100.9661 pages, read by the cited `page :: heading` (overview, white paper, compression,
  the DStorage reference pages, the D3D12/D3D12X tiled-resource, residency and SFS pages).
- Code graph (`graphify-code`): 2 symbols, to check two line references; the worktree files were read for
  every other line quoted here.
- Exa: not used. Nothing in the two drafts rests on a web claim; the brief names the kit as the authority.
- No build, no cargo, no game, no game lock. Nothing edited except this note and one workplace line.

## Verdict: FIX FIRST

No P0. The axioms themselves are unusually well grounded: every GUARANTEE row in both files has a page
sentence behind it (I could not find a single rule whose substance contradicts the kit), and the two
"dangerous direction" errors the brief asks about (a SILENT fact dressed as a GUARANTEE) were **not** found
for rule content. What is wrong is (a) one tag, (b) one line of the README's five-guarantee summary that
turns a SILENT row into a guarantee, and (c) a set of citation/wording/test defects. All are cheap text fixes;
none invalidates a rule.

## P0

None.

## P1

**P1-1 `DS-A5` (and DS.md section 7, README sections 6 and 7(d)): start order is not SILENT; the page states
the non-guarantee.**
- What DS.md says: tag SILENT; section 7: "DS-A5 is the owner of start order, and it is SILENT, not a negative
  guarantee on the title."
- Kit truth: `DSO :: [section redacted] 
  order, that the moment a request starts is **not promised at all**, and that the title must therefore not
  chain its pending requests. That is a stated negative
  guarantee, not an absence. (The same paragraph is the source of DS-A4.)
- This is the same defect the earlier independent refuter recorded as P2-5 of `DSTORE-ORDER-REFUTE-CONTRACT.md`
  (22:49, before DS.md was written at 23:21). DS.md was to "replace those citations with axiom ids"; it kept
  the wrong reading and asserts it against the refuter.
- Why it matters: README rule 3 says to tag by what the title may rely on; the title may rely on nothing here,
  which is LIMIT ("stated, consequence given"), not SILENT ("the documentation does not say"). The practical
  conclusion (a host choice, counted, not licensed) is the same either way, so the design is not changed.
- Smallest fix: retag `DS-A5` as L (stated negative guarantee) and strike the section-7 sentence; recount
  DS as 17/4/3/3 and the all-row as 86/29/28/52 (total 195 unchanged); README section 6 "nine SILENT rows of
  DS and TX" becomes eight and drops DS-A5 from "the rest". If the author refuses the retag, the minimum is
  to delete "not a negative guarantee" and say the freedom is stated, not guessed, in DS section 2 and README.

**P1-2 README section 7(d), five copy-up guarantees, item 2 ("the GPU reads at execution, so a pull later than
the submit call is console timing, bounded by CP-A25").**
- What is wrong: item 2 is presented as a console guarantee. Its own owning row, CP-A2, is tagged SILENT: no
  page gives the read moment as a rule. CP-A25 is a LIMIT on the title (writes final before the list executes),
  not a promise that the GPU reads at execution. The kit's description of execution-time fetches covers command
  packets, index data, indirect arguments, constants and wait words only (`CP-A2`'s citation); it says nothing
  about vertex/upload ranges, which are what a copy-up pull would read. The persistent-map paragraph does bound
  the title at "before the GPU executes", which is why a pull at execution is a fair reading - but it is a
  reading, and the README's own rule says a SILENT rule is not a licence.
- Smallest fix: move item 2 out of the "five guarantees" list into a "derived premise" line: "the read time is
  SILENT as a rule (CP-A2); writes are final by execution (CP-A25), which is the bound a pull must keep; the
  pull's timing is ours and is counted before it is switched on." Then the list holds four guarantees: LD-A1,
  TX-A1+LD-A23, DS-A10+DS-A3, TX-A10/A14/A3.

## P2 (each: what is wrong, kit truth, smallest fix)

| # | Rule / place | What is wrong | Kit truth (own words) | Fix |
|---|---|---|---|---|
| 1 | DS-A20, DS section 7, `contract_ds_20` | Calls the 32 MiB destination limit superseded and keeps only 1 GiB. | `REQ :: [section redacted] | State both branches, add the page-size condition, and add it to the test. |
| 2 | DS-A10 | "a compressed source must start on a 16-byte boundary" is too broad. | The 16-byte rule is on the **file offset** of a decompression request (`REQ :: [section redacted] ; no alignment is stated for a memory source. | Say "a compressed request's file offset". |
| 3 | DS-A1 citations | Cites `GETF :: [section redacted] ; `SetStagingBufferSize :: Remarks` (the "only when no queue or file exists" rule) is not cited. | Facts are on `DSO :: [section redacted] | Swap GETF/FACT for the SetStagingBufferSize page. |
| 4 | DS-A1, DS-A19 (headings) | Three citations are not headings on their pages; the kit graph refuses them (I tested two). `DSO :: [section redacted] ; `DSC :: [section redacted] ; `:: Memory pool requirements` is truncated. | The page headings are literal. | Cite exact headings. This also undercuts section 7's "every page re-opened by heading". |
| 5 | TX-A10, TX-A14 citations | CCRX is the **Xbox One family** page (its title and Requirements say so). | The Series page `ID3D12Device8::CreateCommittedResource2 :: Remarks` states both facts: the implicit heap is resident before the call returns and the resource's GPU VA mapping cannot be changed. `RES :: [section redacted] | Cite the Series page (and RES/EVICT as already done); README rule 4 requires the generation. |
| 6 | TX-A14 | "the only console way to change which memory a texture's address range shows is ..." - a union of two tools, not a statement. | The pages name tile mappings and page-mapping copies; none says "only". | "The pages name two ways; no third is stated." |
| 7 | TX-A23 | Cites MEM-A24 (page-mapping **flags**) for a fact A24 does not own, and the clause "does not touch a reserved resource's tiles" is not on MEM-A22. | MEM-A22 says the copy edits the GPU page tables only and leaves the CPU page tables alone. | Cite MEM-A22, mark the tile clause as derived. |
| 8 | TX-A2 | "the mip tail ... packed into one tile per slice". | The layout page says one **block-sized** tail at offset 0 for the 4 KB and 64 KB block modes; only the 64 KB mode makes that a 64 KB tile. The SFS usage page loads the tail as a unit in the 64 KB path. | "one block-sized tail (a 64 KB tile in the 64 KB modes)". |
| 9 | TX-A19 | "the flag that would skip the hazard wait" - the page only says the flag is unsupported and must not be used. | `TMF :: [section redacted] | Drop the gloss or mark it as our reading. |
| 10 | TX.md measured note and code map: `queue.rs:1301 copy_page_mappings` (twice) | The symbol is at **:1312** (graph and file agree; 1301 is inside its doc comment). README row 23 already says 1312. | - | Change both to 1312. |
| 11 | LD-A23 (cross-ref) | Still restates the layout half ("block size, microtiling, mip padding") that TX-A1 now owns, and does not cite TX-A1; README section 3 lists texture layout under TX. | One-fact-one-home (README section 1). | Add "see TX-A1" to LD-A23, or trim the restatement. |
| 12 | README section 3, TX owner row | TX-A4 appears twice (inside "TX-A3 to A6, A9, A19" and again). | - | Cosmetic. |
| 13 | README section 5 closing line: "TX.md adds none of its own" | TX section 4 marks A13 GAP, but section 3's A13 duty (answer from our records; never pass the host answer) is contradicted in shape today (the query is not hooked), like README row 18. A8's D3D12 query is unhooked too. | - | Name A13 (and A8's query) as violation-in-shape, or soften the sentence. |
| 14 | `contract_ds_24` | "never a negative or zero count of empty slots": zero is a lawful answer. | The queue is a fixed circular buffer; one slot can be the only free one (our code reports capacity-1-entries, so zero occurs). | "never negative; zero only when no slot is free". |
| 15 | `contract_ds_18` | "a flush added by us must fail the timing half" is not reliably falsifiable (a cache operation costs microseconds). | - | State the falsifier as a wrong-byte/stale read without the flush; keep timing as a measurement only. |
| 16 | `contract_tx_10` | "usable at creation with no make-resident from us" contradicts TX section 3 A10, which says our host copies do need a host make-resident. | - | Assert address stability and the host's own make-resident; keep the console rule as the row's claim. |
| 17 | DS-A1 code ref `F:280` | The symbol `set_staging_buffer_size` is at **L282** (graph and file agree; 280 is in its doc comment). Section 7's own check table repeats 280. | - | 282. (close 2024, execute 2030, QUEUE_VTABLE 2491 are right.) |
| 18 | DS-A27 | Says the runtime reads the request at **Submit** and the title must be final before Submit; the row it points to (CP-A25) says "[REDACTED: kit quote]". | The white paper's Memory section says the Submit call walks the page table at Submit, so "before Submit" is well founded for a virtual address - but it is a derivation. | Say it: "derived from the submit-time page-table walk (`DSP :: [section redacted] |

## The five copy-up guarantees, rule by rule

| # | As claimed in README 7(d) | Verified? | Status |
|---|---|---|---|
| 1 | One memory, one copy, GPU stores in place (LD-A1) | Yes. The graphics memory overview states one unified CPU/GPU virtual address space for graphics memory (KIT). "One copy, in place, no copy-back" is a derivation, and LD-A1 already says so. | KIT + marked DERIVED. Sound. |
| 2 | GPU reads at execution, bounded by CP-A25 | No, not as a guarantee. CP-A2 is SILENT for the rule; CP-A25 bounds the title's writes at execution; the execution-time fetch description covers only some data kinds. | DERIVED/SILENT presented as a guarantee. **P1-2.** |
| 3 | A CPU reader of a GPU-written texture sees the tiled bytes (TX-A1, LD-A23) | Yes for the layout (TX-A1 is KIT in every clause I checked); the "CPU reader sees it" half is derived from LD-A1 (one address space) plus the layout, not from the layout pages. | KIT + DERIVED. Sound; label it. |
| 4 | Storage writes straight into the destination; completion means every earlier request's data is there (DS-A10, DS-A3) | Yes, directly. The overview, white paper and compression pages say the hardware (with the decompression unit) writes into the title's buffer; FIFO completion is stated four times. | KIT. Sound. |
| 5 | Committed resources resident at creation; memory changes only via page/tile maps (TX-A10, A14, A3) | Yes for resident-at-creation and the fixed GPU VA (Series CreateCommittedResource2; RES/EVICT); yes for the mapping tools (UTM). "Only" and "a pull needs no residency step" are derived/host conclusions. | KIT core + DERIVED tail. Sound; fix citation and wording (P2-5/6). |

## DSTORE-ORDER-1 mapping check

| Design row | Mapped to | Correct? |
|---|---|---|
| DS-2 completion FIFO per queue | DS-A3 | Yes; DS-A3 is KIT (overview, white paper, queue remarks all say the same). |
| DS-3 priority classes and real-time | DS-A6, DS-A7 | Yes; both KIT (weights ~10x in bytes, idle share, real-time bypass with no heartbeat). |
| DS-4 bandwidth floor and ceiling | DS-A8 | Yes; the white paper calls the 2 GB/s / 250 ms figure both bounds. |
| DS-3a order between queues of one class | DS-A5 | Content yes, tag no: P1-1. The design's own DS-3a text already states the non-guarantee, so the project contradicts itself. |
| "[REDACTED: kit quote]" (design line 47) | DS-A4 (LIMIT) | Yes; KIT (`DSO :: [section redacted] |
| Design's DS-6 (where work runs), DS-9 (late data) | no id in DS.md | Acceptable: DS-A17 covers where work runs; "late data" has no page, so no axiom is right. DS.md does not map them, and should say so in one line. |

## What I verified and could not break

DS: A1 (default 32 MiB; the 0/16/20/24/28/32 set; taken at first factory use; change only with no queue or
file), A2, A3 (including "the entry's position, not the number of submissions, decides what a notification
covers"), A4, A6, A7, A8 (floor and ceiling; user-installable drive; the 4 KiB rounding and the extra 8 KiB
counted), A9 (capacity counts notifications; block; no deadlock with auto-submit), A10 (destination forms;
destination-size rules; no CPU in decryption/decompression/copy), A12 (tag mask; best effort; still completes
as success; wait for a later notification; enqueue-after-return not cancelled; undefined while running),
A13 (failure is complete; E_PENDING; first failure since the previous entry or fence; a fence cannot carry
the code; error event and record), A14 (IsComplete is GetHResult != E_PENDING; re-enqueue only after
completion; the status enqueue resets it; a fence's value is unchanged), A15 (auto- or manual-reset event),
A16 (shared read; both close forms block; reference-counted handle that does not close the storage file; no
Win32 writer at the same time), A17 (calling thread; last two cores; ~30 us submit), A19 (order zlib, BCPack,
swizzle; in place; no shrink), A21, A22 (the offsets really are 16-bit page offsets), A23 (matches the
Close page in all three parts: it ignores the reference count, it waits for every enqueued request, and it
completes nothing after it returns), A24 (all three
threshold wordings found: more than half, half, more than the free slots), A25 (no handle-lifetime statement).

TX: A1 (every clause: reversed mip order, mip 0 last, tail at offset 0, array of mip chains, five block
sizes, variable = 512 KB / 128 KB, block alignment, 256-byte alignment rules, volume slabs), A2 (64 KiB
pages, independence, any integer multiple; see P2-8 for the tail wording), A3 (every clause: no backing
store, tier gate, initial NULL, unordered mapping, first-to-last overwrite, sequential/single-tile/skip/NULL
ranges, equal tile counts, aliasing and initialisation), A4 (tier 2 zero/discard, feature level 12_0 implies
tier 2, tier 1 undefined), A5 (linear buffer side, per-tile swizzle, multi-mapped non-deterministic, packed
mips undefined), A6 (overlap as via a temporary; both regions inside), A8 (the query's outputs; heap sizing
from the allocation-info call - the facts sit in the page's Parameters, not Remarks), A9 (partial packed
mapping is vendor-specific and undefined), A10 (resident at creation, object set, ref-count, address and
descriptors kept), A11 (make-resident before the list executes, evict after - the page says it almost
verbatim), A12 (PC wording kept; silence honest), A13 (Series page exists; PC enum by reference), A15 (both
map types, atomic MIN/OR, 5.3 fixed, initial max/zero, power-of-two fraction, same dimensionality, R8_UINT,
linked descriptor, four hardware restrictions), A16 (the MinMip clamp, 8 slopes, 6 offsets, one mip, the
256B recommendation), A17 (encode/decode resolve either direction; write-only UAV; the sampled-texture
argument ignored on this GPU), A19 (no-hazard unsupported), A22 (1024-byte pitch, no 64 KB/4 MB rule,
16-byte constant buffers).

Code spot checks (file, and graph where noted): dstorage.rs close 2024, execute 2030, QUEUE_VTABLE 2491,
3812 lines; set_staging_buffer_size at 282, not 280; queue.rs copy_page_mappings at 1312, not 1301
(graph agrees); texture.rs Layout 163 / first_tail_mip 177 / mips 178; tiles.rs TILE 60, HEAP_TILES 64,
wanted() 78, UpdateTileMappings call 557; xg.rs tiling 470.

WT-A21 retag: correct and consistent - REF to DS-A3, the section 3 duty, code-map row and `contract_wt_21`
kept under the same id (README section 2 allows it), WT counts 7/2/3/14 = 26 match the README row.

README arithmetic: 34+26+25+27+31+27+25 = 195; 20+7+5+8+15+17+14 = 86; 9+2+2+2+7+3+3 = 28; 3+3+3+6+5+4+5 =
29; 2+14+15+11+4+3+3 = 52. Every G/L rule in DS and TX has a `contract_ds_/tx_` test row; the must-fail
design is generally good (notably `contract_tx_04` refusing to run below tier 2, `contract_ds_04` for
non-serialisation, `contract_ds_08` for a slow host). Defects are P2-14/15/16 only.

## Rules that are DERIVED or GUESS, not KIT

DERIVED (my reading of stated facts; each is sound but should be labelled where it is used):
- LD-A23's reader half (the layout half is KIT): "a CPU reader sees those bytes in that layout and nothing
  else" - from LD-A1 (one address space) + TX-A1 (layout). README guarantee 3.
- README guarantee 2, "the GPU reads at execution" - see P1-2.
- README guarantee 5's "only ... through page or tile mappings" and "a pull needs no residency step" - the
  tools are named, the exclusion of a third way is not; the pull conclusion is a host design conclusion.
- TX-A14's "only console way"; TX-A23's "does not touch a reserved resource's tiles"; TX-A19's hazard gloss;
  TX-A2's "one tile per slice"; DS-A27's "before Submit" (derived from the submit-time page-table walk).
- LD-A1's "one copy, in place, no copy-back" (LD.md marks it; KIT base is the unified address space).

GUESS (correctly tagged SILENT, each with a count or test named): DS-A5 (tag wrong, content right), DS-A18,
DS-A24, DS-A25, TX-A7, TX-A12, TX-A18, TX-A21, TX-A25. I found no SILENT row that the kit actually states,
and no GUARANTEE row whose substance the kit denies.

## What I did not check

- The must-fail tests were read, not run (no build allowed for this brief).
- The code map's other ~40 line references and all of TX's test line numbers were not re-read; I checked the
  ones above and the ones named in findings.
- Whether the title actually calls the D3D12 tiling query, the residency calls or the sampler-feedback entry
  points (TX Q2) is a run question; the contract's own Q2 says it is unmeasured.
- Host behaviour of a no-flush GPU read after a DirectStorage fence (DS-A18 / Q6): only a card test settles it.
- Exa: nothing to check (no web claim in either draft).
- Whether the 4 KiB/2 MiB page-size branch of the request limit matters to this title: not measured here.

## Handback

Verdict FIX FIRST. Two P1 (DS-A5 tag; README guarantee 2) and eighteen P2, all text. No rule's substance needs
to change; the copy-up line can proceed on guarantees 1, 3, 4 and 5 as written (with 2 demoted to a premise).
DS.md and TX.md section 7 ("no independent refuter has read this file") is now false and should be updated
when the fixes land.