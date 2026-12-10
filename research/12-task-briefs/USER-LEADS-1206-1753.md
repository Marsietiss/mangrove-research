# Eight leads pasted by the user, 2026-12-06 17:53 (verbatim; source not stated: treat as EXTERNAL, unverified descriptions of changes; no code came with them)

Group A: textures that change after upload (task STALE-TEX-1)
1. "Scan bounded slices of open, unmapped mip sources on a short independent cadence for late writes missed by fixed fingerprints. Cap additional reads at 1 MiB per frame and pause them under memory pressure."
2. "Filter dirty-page overlap before adding textures to the upload candidate set. Keep the final state checks and preserve active and displaced aliases."
3. "Add a fixture with 257 coarse candidates, two exact matches, and a source that crosses an index boundary."

Group B: texture read-back / copy-back ordering against the title's signal (task READBACK-MARK-1)
4. "Capture the submitting queue's last published texture write with the readback snapshot, then validate that watermark while holding the queue turn. An intervening writer triggers a retry before the title signal."
5. "Keep preparation failures attached to still-current writers so the signal cannot advance without their required copy-back."
6. "Cover empty and nonempty snapshots, unrelated queues, and current preparation failures."
7. "Invalidate prepared batches when an outstanding writer becomes active again or a failed batch releases its reservation."

Group C: mip footprints of the GPU texture copy / reverse tiling (task MIP-FOOTPRINT-1)
8. "Align each mip's Direct3D footprint query to 512 bytes. Use validated native block dimensions for the GPU copy and logical dimensions for reverse tiling. Keep the existing fence rejection and include the differing layout fields when preparation fails."

Our own evidence for group A (MEASURED 12-06): the warning "a texture picked by index changed after its upload with nothing to tell of it: uploaded again" fires 71-101 times per run (runs 164344, 165648, 170159, 173655), up to 30 slots, up to 572 frames after the upload: shaders read old texels in between.

SOURCE (user, 2026-12-06 ~18:52, verbatim): "soo the scan makes stale data not show? attribute that to XEL, NOT XCL XEL". So group A (leads 1-3, the scan) is credited to the XEL project. Groups B and C: source still not stated.
