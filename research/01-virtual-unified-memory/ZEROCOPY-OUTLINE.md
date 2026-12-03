# Zero-copy: outline and expected gains (MAX, 30 Nov ~13:15)

Status: **outline before the design run finishes.** The kit-first design and its independent refute are running (`MAX-ZEROCOPY-1.md` when done). Numbers below are estimates from today's measurements, not results. They will be replaced by the design's numbers.


## UPDATE 13:25 - the design and its refute are in (MAX-ZEROCOPY-1.md): verdict BUILD, starting with stage 0

What changed against the outline above:
- **The card reading game memory directly is a measured LOSS here**, so that part is dropped: with in-place constants the 5080's card wait went 38 -> 119 ms; reads from imported heaps measured 18-39x slower; an older in-place try lost on a 5090. Textures, descriptors, indirect arguments and hot read data stay copied in the card's own memory.
- **Zero-copy becomes "land in place" and "pull in place"**: shaders keep using the fast card copy, but (a) the GPU itself merges its changed bytes straight into the game's pages before the flight's fence ("land in place") instead of us copying them back later on the CPU, and (b) the copy engine pulls dirty CPU-written blocks straight from the game's pages ("pull in place"). Bytes cross PCIe once per frame, which is cheap.
- **Stage 1 = land in place for card copies** (the four hot stretch blocks are in this class, most likely the game's 32-bit dynamic constant heap). Copying back today is ~9 ms (fetch 2.8, merge 4.9, guard opens 1.1); stage 1 should cut it to ~1-3 ms.
- **Realistic gain (refute): stage 1 about -3 to -5 ms** (not -6: ~30% of pieces may not be openable, and fetch waits become waits for the GPU pass). Stage 2 (pull in place) about -5 ms more of preparing. So: stage 1 ~31-32 fps on the route, stage 1+2 ~35-37 fps (estimates).
- **Stretch:** fixed by the title-wins rule, not by zero-copy itself. The rule must be judged first on the CPU path (batch 9e, your eye), then moved into the GPU merge.
- **Top risk (refute):** the GPU merge writes whole dwords while the title can store single bytes into the same dword at the same moment; fix = merge each dword with an atomic compare-and-swap and retry. Stage 0 must prove that atomics work on heaps opened on the game's pages on driver 616.56, and that the game's own views of those pages can still be protected, unmapped and remapped.
- **Effort:** stage 0 (probe tests + naming the hot blocks) ~half a day; stage 1 3-4 days; stage 2 3-5 days. Not something for today's deadline - today's lever stays the route stack.

## The idea in one paragraph (original outline)

On the console the CPU and the GPU share one memory: the GPU reads the game's buffers where the game wrote them, and the GPU's writes are simply there for the CPU afterwards. We emulate that with two copies: every frame we copy changed game memory to the card (copies), and we copy the GPU's results back into game memory (copying back / landing). Zero-copy lets the card read (and, where safe, write) the game's own memory pages directly for chosen kinds of memory, the way the console does. For those kinds, the copy, the copy-back, most write tracking and the late-landing race all disappear.

## Where a frame goes today (cap 256, RTX 5080 + 9950X3D, route ~35-39 ms)

| Part | ms | What zero-copy does to it |
|---|---|---|
| Copies (game memory to card copies, ~55-60 MB a frame) | 10-12 | removed for zero-copy kinds |
| Copying back (GPU results into game memory) | ~9 | removed for zero-copy kinds (nothing to land) |
| Rest of preparing (recording lists, tables, refresh bookkeeping) | ~11 | partly: less tracking and refresh work |
| Card | 2-6 | goes UP somewhat: the GPU reads system memory over PCIe instead of its own memory |
| Present, pacing | ~2 | unchanged |

## How (staged)

1. **Map the game's pages as GPU heaps.** Open D3D12 heaps directly on the game's own memory (a view of the section that backs it: the "heap on a section view" piece from the #3650 port and the in-place probe already exist), place buffers on them at the game's addresses, keep them resident.
2. **Stage 1, small and safe:** CPU-written, GPU-read buffers the game rewrites every frame: constants, bone/skinning palettes, per-frame vertex streams, and the four hot blocks the stretch probe found (0x47ff0000, 0x47780000, 0x477a0000, 0x47fc0000). Behind a live switch `zero_copy` (default off).
3. **Stage 2:** GPU-written buffers the game reads back (removes copying back for them).
4. **Stays copied:** textures (tiling/swizzle differs from the PC card's layout), memory the GPU hits randomly and hard (bandwidth-bound), anything the kit or our tests show is unsafe.

## Expected improvements if it works (estimates)

| Stage | Frame time | fps on the route (now ~28.5) | Stretch |
|---|---|---|---|
| Stage 1 (per-frame CPU-written buffers + the hot blocks) | about -3 to -6 ms | about 31-33 | gone for those blocks (no late landing possible) - likely the whole stretch, since the probe's hits are there |
| Stage 1 + 2 (also GPU-written buffers) | about -8 to -12 ms | about 37-43 | gone by construction |
| Weaker CPUs (6-8 cores) | larger relative gain: copies and copy-back scale with CPU speed, card reads do not | | |

Also expected: the stretch fix no longer needs a frame wait, so 256 lists can be the default at full speed; less memory (no second copy of those buffers); fewer guard-lock waits and freezes risk (less write tracking).

## What could make it fail or shrink the gain

- **PCIe read cost:** the card reading system memory is slower than its own memory. Fine for data read once per frame; bad for data shaders read many times. Stage 1 picks the once-read kinds; the card time is measured per stage.
- **D3D12 / driver rules:** heaps on existing user memory must be 64 KiB aligned, stay mapped, and keep their caching type (write-combined vs cached); some game allocations may not fit.
- **Aliases and remaps:** pages the game maps at several addresses, or remaps between frames, need care (the remap destinations are GPU-only on the console, which helps).
- **Write tracking assumptions:** code that assumes a second copy exists must be skipped for zero-copy ranges.

## How we will judge it

Route (heavy spot + shop front + street, walk-sampled, cap 256): mean ms, P95, samples over 50 ms; the frame line's copies MB and copying-back ms; card ms; and the user's eye at the stretch spot with `zero_copy` 0/1 live.
