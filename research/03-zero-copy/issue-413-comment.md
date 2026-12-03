Zero-copy placement findings (measured, continuing this thread):

1. A pool the translation reads on the CPU must live in PC memory the card reads over the bus, not in CPU-mapped card memory. CPU reads of CPU-mapped VRAM crawl (~40 MB/s effective); one upload ring measured ~814 ms/frame in CPU-mapped card memory vs ~25 ms in PC memory. The card reads such a pool about once a frame, so the bus cost is small; the CPU read speed is what matters. (PCIe read bandwidth is a hardware limit.)

2. A host-opened pool has no write watch. A CPU-side refresh then copies everything it is asked for at each submission (~164 MB/frame of redundant copies measured) unless the card copies from the pool buffer instead. Removing the write watch needs a refresh-source plan.

3. The upload pool is a placeholder split into several pieces (the write-combined ring is one piece, already DMA-able as a GPU-read-only run). Host-opening the whole pool as one committed region is a substrate change, and the physical pages are shared/aliased across addresses, so sharing must be preserved.

4. The submitting thread's remaining cost is asking, not moving bytes: a large texture block spends ~10 ms/frame refreshing ~2 MB, and the title's own small copies ~8 ms for under 0.5 MB. Compare-first stores (skip a store that writes what is already there) measured ~34.6 vs 36.2 ms in 12 of 14 pairs.

All switch-gated and fail-closed. Matched-draws A/B at a fixed spot is the bar; us/draw alone drifts.