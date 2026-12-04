# B1 prompt timing

`ea55719cc` on `exp/codex-b1-prompt-timing` uses the clean `611cbbe04` arbiter baseline. `VICTORY_L0_PROMPT_TIMING=1` is a launch-time diagnostic and defaults off. It requires `VICTORY_L0_PROMPT=1` with the prompt canary off.

The diagnostic places GPU timestamps around the copies in the existing direct-queue list, reads them only after that slot's fence completes, and reports the measured copy interval separately from the calibrated estimate of CPU submission to the first GPU timestamp. Missing, reversed, or inconsistent timestamps are excluded and counted. A line with zero samples says no observation. The timestamp resolve adds GPU work, so use those numbers for attribution and a separate diagnostic-off run for frame timing.

The independent review rejected the interrupted copy-queue draft for launch. A fence at the global direct-queue tail preserves that queue's existing backlog. The draft also lacks a proof that all direct submissions are ordered across the pair of fence calls, and its post-enqueue error path allows consumers to proceed without a proven dependency. Any later copy-queue implementation must keep existing work in order, protect the destination from earlier direct users, and prove completion before releasing later direct consumers and reusing the allocator. Local contracts GX-A1, GX-A9, GX-A10 and GX-A12 apply.

Rust formatting parsed the three changed files and `git diff --check` passed. The interval calculation has a unit test in the branch. Cargo and gameplay were held because C: had about 12 GB free against the standing 20 GB floor. No timing data was collected with this diagnostic.
