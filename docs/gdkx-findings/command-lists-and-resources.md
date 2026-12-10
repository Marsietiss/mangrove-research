# Command lists, descriptors, views, mesh/indirect and XG

Kit 10.0.26100.9661. Path key and status words: see [README.md](README.md). Our own wording throughout. This file holds the findings that do not fit the eight main topics.


## Command-list state

### CL-1. A new graphics pipeline resets the quad sample mask
- Claim: the console's 64-bit sample mask gives 16 sample bits to each of the four pixels of a 2x2 quad and overrides the pipeline's mask. Binding a new graphics pipeline puts the pipeline's own mask back; the kit says nothing about compute pipelines resetting it.
- Kit: `[kit-ref:a166f269]`.
- Status: **Used** (dev.13 onward; a graphics bind clears the override, a compute bind keeps it, unit-tested). Its link to foliage flicker is **Unverified**; the title's own TAA path removed that flicker in practice. The title uses a checkerboard mask (two of four quad pixels on).

### CL-2. Clear-UAV calls were missing
- Claim: the integer and float clear-UAV list methods sit right after the render-target clear in the list table.
- Kit: `[kit-ref:bde48fb1]` (list method order).
- Status: **Used** (dev.17, including the thin path). **Refuted** as the foliage-flicker cause (still flickered with clears working).

### CL-3. Hardware VRS calls are ignored, so VRS squares cannot be ours
- Claim: the shading-rate list calls are console state with a PC twin.
- Kit: `[kit-ref:bde48fb1]`; `[kit-ref:be08e135]`.
- Status: **Verified** in code: we route them to ignored state and shade at full rate.

### CL-4. Root tables keep only 32 bits; console CBVs align to 16 bytes
- Claim: setting a root descriptor table stores only the low 32 bits of the handle in the packet; root data beyond a small number of user registers spills to memory. Console constant-buffer views are 16 bytes (address plus size) and align to 16 bytes, where the PC host needs 256.
- Kit: `[kit-ref:bde48fb1]` (inline root-table setters, CBV placement alignment, inline descriptor creation).
- Status: **Unverified** as a lever (descriptor copying is only about 0.5-1 µs per draw of our cost; no code change).

## Descriptors and views

### DV-1. Hardware descriptor sizes
- Claim: a texture or UAV hardware descriptor is 8 dwords, a buffer descriptor 4, a sampler 4; render-target and depth descriptors are larger. The title's inline view creation writes these with plain stores; the CPU handle is a pointer.
- Kit: `[kit-ref:bde48fb1]`; `[kit-ref:cfeaa54c]`.
- Status: **Used**: we keep the title's create and copy calls out of line (one call per descriptor) and keep our own tag records in its slots.

### DV-2. Words 12-15 of the placed raw view descriptions carry no view state
- Claim: the placed raw SRV and UAV creation calls take a 64-byte console view description. For the SRV, the words after the address are a hardware image format, a reserved memory-type word that must be zero, and two older-console-only debug and tuning fields. For the UAV, they are the address of an append/consume counter, a reserved word and padding. Zero is legal in all of them. Raw placed views have no resource object, so no barriers or copies apply to them; they exist for static placed content and UAV-only data.
- Kit: `[kit-ref:cb95bb78]`; `[kit-ref:a29591d5]`; `[kit-ref:f4383895]` (and the UAV twin).
- Status: **Verified** in code: we never read those words, before or after zeroing them, so zeroing changes no decoding; its only effect is fewer slot remakes. Raw-UAV counters are not emulated (**Unverified** if any title needs them).

### DV-3. Compression metadata belongs to the resource
- Claim: colour and depth metadata (DCC, CMask, FMask, HTile) come from the resource and its flags, not from views; metadata surfaces exist only for render-target or depth resources, and new metadata must be initialised by a discard or clear. This console can compress UAV writes and read them in place.
- Kit: `[kit-ref:c4aab32d]`; `[kit-ref:3d926824]`; `[kit-ref:9e5961b5]`; `[kit-ref:bbd853d5]`.
- Status: **Used** to judge an early-copy change for small UAV-only textures: one memory serves the SRV and UAV of a texture, as in our host copy. Console compression states with no host twin: **Unverified**, only if a corruption case points there.

### DV-4. Typed UAVs in another format family
- Claim: no kit rule; our host refuses such views and they become null.
- Kit: **Kit silent**.
- Status: **Unverified** (a logging check was proposed).

## Mesh and indirect

### MI-1. Mesh dispatches are one-dimensional on this console
- Claim: Y and Z of a mesh dispatch must be 1, and X is not capped at the PC's 64K. The standard three-count mesh argument struct is marked unsupported. The console's own indirect mesh record is four words: group count, a reserved zero word, then two words of a payload address that take the place of base vertex and base instance for the mesh shader. Only mesh-only pipelines can launch this way; pipelines with an amplification stage cannot go through ExecuteIndirect.
- Kit: `[kit-ref:1877ea73]`; `[kit-ref:a0a121ce]`; `[kit-ref:ba7f01ef]`; `[kit-ref:8f7f823d]`.
- Status: **Verified** in game: reading the title's records as (X, 1, 1) drew geometry that had been missing (a shore). Lane tests on WARP prove the clamp keeps X and empties unfilled slots. The payload words are not passed to our mesh shaders: **Unverified** whether any title mesh shader reads them.

### MI-2. ExecuteIndirect counts and limits
- Claim: the PC rules apply (exact count without a count buffer, otherwise the minimum of both; records stride apart, 4-byte aligned), with a console maximum command count of 65,535. Nothing is said about stale records.
- Kit: `[kit-ref:64abf260]`; `[kit-ref:5bf05843]`; `[kit-ref:bde48fb1]`.
- Status: **Used**. Our "X above 65,535 means empty" is a host safety guard, not console behaviour; a counter for such records was proposed.

## XG texture computer

### XG-1. Size, alignment and mip-offset methods return 64-bit values
- Claim: the texture computer's resource size, base alignment and mip offset methods return 64-bit values; is-tiled returns a boolean; a swizzle-pattern method sits past where our table ended. The swizzle suggestion call distinguishes performance and footprint preferences; copy-from-subresource takes a sample index.
- Kit: `[kit-ref:cf10e0c2]`.
- Status: **Used** (return-width fixes in dev.17). Link to any flicker: **Unverified**.
