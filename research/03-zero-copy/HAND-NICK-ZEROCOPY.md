# Hand-off: zero-copy substrate is live but not biting — scope question

For procotos-art. Evidence-led, our labels: MEASURED = from our runs on this PC; CODE = read in our tree;
GUESS = unproven. Sanitized: no kit text, no local paths, no titles. Ideas-only, ask away.

## The rig and the goal
A D3D12 translation layer runs a console title on a PC (RTX 5080, Ryzen 9 9950X3D, 32 GB,
Series S mode). The chase: stop the CPU shuttling bytes between title memory and the card.
Let the GPU DMA straight from the title's memory (upload) and store straight into it (copy-back).
Copy-back today is ~13-25 ms/frame (~25 MB); copy-up asking ~3 ms + uploads ~42-46 MB/frame.

## What we built (all switch-gated, off = byte-identical)
1. **Private write-watched substrate** (`LOW_PRIVATE_WATCH`): the title's 32-bit graphics
   reservation (~185 MiB, low 4 GB) is a placeholder; each mapping into it becomes
   `MEM_RESERVE|MEM_COMMIT|MEM_REPLACE_PLACEHOLDER|MEM_WRITE_WATCH` (kernel write-watch, not
   page-protection guards) **only if no page is shown at any other address**; bytes copied in;
   any later alias / scatter / page-mapping-copy / partial-remap falls back to section views
   (bytes copied out, run read-only for the moment so no title write is lost). Contract: one
   memory per physical page at every address that shows it (console AL-1/AL-3); private memory
   is one copy per address, so it is only legal where nothing else shows the page.
2. **L0 DMA** (`LOW_L0_DMA`): for a big card copy, `OpenExistingHeapFromAddress1` opens a D3D12
   heap on the title memory itself; dirty runs >= 512 B go `CopyBufferRegion` straight from that
   heap to the card buffer (no CPU copy into upload memory). Gate: the range must pass
   `private_whole` = `VirtualQuery` shows `MEM_COMMIT`, `MEM_PRIVATE`, `PAGE_READWRITE`, one
   region covering the whole range.
3. **WC_BAR=3**: a whole write-combined buffer that no shader writes (no UAV) gets one placed
   copy in `D3D12_HEAP_TYPE_GPU_UPLOAD` that the CPU maps; refreshes write changed pages into it.
   Gate: `write_combined(start,end)` (the range lies in a registered write-combined region) and
   no UAV. Independent of the substrate.

## MEASURED problem (live run, all switches on)
The substrate IS active:
`write watch over the 32-bit private runs per frame: 146.9 askings run by run, 4.56 ms in them,
3857 MB walked; 3748 4KiB pages named: 1289 landed by us, 2459 the title's`.
But both consumers do nothing:
`L0_DMA per frame: 0.0 MB in 0 runs; a heap opened on 0 card copies; title memory under write
guards is not private memory committed whole and is not opened`.
`WC_BAR: 0 of them placed 0 MB`.
So we pay ~4.5 ms/frame asking (~3.9 GB walked) for zero DMA benefit. Net loss. Free RAM ~789 MB.

## CODE root cause — scope mismatch
- **L0** is tried in `copied_buffer` only for the BIG copies (`card_for(size)`, size over the
  card-copy threshold). Their title memory is the **copy-back heap / section pages** (the ~1.3 GB
  private heap and the section pages the title maps at 3-60+ addresses), NOT the 32-bit graphics
  reservation. Those are section-backed (`MEM_MAPPED`) and page-guarded, so `private_whole`
  refuses. The substrate makes the *graphics reservation* private; L0 targets *other memory*.
- **WC_BAR** needs registered write-combined regions; 0 copies qualify (the graphics reservation
  is write-BACK on our host — we ignore the console cache bits for the CPU). So WC_BAR's target
  memory is neither the substrate's region nor detected as write-combined here.
- The 174 MB heap copy also spans 3 private runs + a placeholder hole; one `GetWriteWatch` across
  allocations is refused, so even within the substrate that copy stays refused (only single-run
  copies could open).

## The question for procotos-art
The substrate works but watches the wrong memory for these consumers. To make zero-copy bite:
1. Is the 32-bit graphics reservation simply the wrong target for the upload DMA? The big card
   copies map the copy-back heap / section pages. Should the substrate cover THAT memory instead?
2. If yes: the section pages are mapped at 3-60+ addresses (heavy aliasing). Private memory there
   would fall back to views constantly (the alias rule), and the write-watch asking walks the whole
   range per submission (~3.5 us/MB under load; ~16 ms/frame if a 174 MB copy is re-read every
   submission). How do you get a private, write-watched, committed-whole region for the copy-back
   memory WITHOUT the alias fallback storm and the asking cost eating the DMA gain?
3. GPU DMA writes name 0 pages to the kernel write-watch (our card test), so zero-copy landings
   must be declared to tracking. Is there a better substrate (e.g. a single committed-whole private
   pool the title's graphics allocations land in, one home per byte) that avoids per-mapping
   aliasing entirely?
4. WC_BAR placing 0: are the title's write-combined buffers not being registered as WC regions on
   our host, or are there genuinely no whole-WC no-UAV buffers in this scene?

## Constraints we hold
- Console contract: one memory per physical page at every address; map/unmap/remap/alias correct;
  commits not zeroed (a page shows whatever the physical page holds).
- Asking cost is the parked reason: a clean guarded block costs nothing until written; a watched
  one costs a walk every submission. The DMA saving must beat that.
- This is the UPLOAD half. The copy-back in-place store (card stores into title memory) is a
  separate route, still gated.

Our notes if useful: MAX-LOWPRIVATE-1 (substrate design + card test), SUBSTRATE-WIRE-1 (the port),
FOX-ZEROCOPY-1 (the L0/WC_BAR consumer). Happy to share counts/logs. What would you try?
