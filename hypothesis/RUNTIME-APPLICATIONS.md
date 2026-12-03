# HYPOTHESIS: uses beyond this runtime

**Everything on this page is HYPOTHESIS.** Nothing here has been built, measured or compared with existing work.
No literature or prior-art search was done for it, so assume that parts are already known.

## The shape of the problem
One logical piece of memory has several representations (host pages, views, device copies, ring slots). Writers are
not all observable. Consumers read at different times. Copying everything always is correct and slow.

The model of 12-03: the physical backing owns per-part write generations; each consumer records the generation it
consumed; a part that may be written unobserved is OPEN and dirty for everyone until closed; mappings are only access
paths. A separate layer covers lifetime (fence values, retire then release) and content stability (read leases).

## Where it might apply (all untested)
- CPU/GPU programs over unified or host-visible device memory that today re-upload buffers defensively.
- Runtimes that run software written for a shared-memory machine on a machine with separate device memory
  (emulators, remoting, virtualised GPUs).
- Incremental upload in engines and data pipelines with many consumers of one large mutable source.
- Heterogeneous schedulers (CPU, GPU, accelerator, storage direct memory access) that need to know which consumer is
  stale without a global dirty bit that one consumer clears for all.
- Checkpointing or migration, as a consumer with its own generation record.

## What speaks against it, from our own measurements
- Write detection by page protection is expensive: on this PC it turned a saving of 305-458 MB/s into a loss of about
  26 ms a frame (run 20261203-221247). A general runtime would meet the same fault economics.
- Device writes do not set CPU dirty bits (PB-13, `H_Lim` on the measured path), so device writers must be told.
- Pages already opened to the device could not be re-protected (`I_Lim`), which limits stability guarantees.
- Redundant traffic is not recoverable time; no end-to-end gain from the model has been shown.

## What would have to be shown first
1. A workload outside this project where defensive copying costs measurable time.
2. A correct implementation there with zero divergence under a canary that can be shown to fail.
3. A net time win at matched work, including tracking costs.
