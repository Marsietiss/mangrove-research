# Frame pacing, present and the frame origin

Kit 10.0.26100.9661. Path key and status words: see [README.md](README.md). Our own wording throughout.


## FP-1. The frame period is the title's run-ahead budget
- Claim: the frame-interval call takes an interval length and a period of 1 to 4 intervals. The period is the depth from a frame's origin to its display, so the CPU may be at most period minus one frames ahead of the GPU. A frame that misses its deadline (the end of the interval period-1 after its origin) holds back the next origin until it has been presented and flipped. A changed interval applies at the next flip.
- Kit: `[kit-ref:d9db9f60]` (remarks); `[kit-ref:280507b5]`.
- Status: **Verified** on the title: it asks for a 16.667 ms interval with period 3 (logged since we added the period to the log line). Our frame clock logs the period but does not use it.

## FP-2. The origin wait is the throttle, and it looks at GPU completion
- Claim: the origin wait gives out a fresh frame token only once the earlier frames are finished and shown on screen, or while those frames are still within their deadlines. With period P, a signalled origin N means frame N-P has finished on the GPU and flipped. A GPU hang on an earlier present makes the wait report device removal.
- Kit: `[kit-ref:f03dc5b6]` (remarks, return value); `[kit-ref:280507b5]` (example code).
- Status: **Used** as a known gap: our origin is a clock tick that never looks at card completion or at our landings. Measured lag of landing behind the title (well under one frame at our list caps) is far below the three frames the contract allows, so this gap is not the cause of the stretched-mesh bug we chased.
- Built: a present-time drain switch (stricter than the console, always legal), a landing gate that holds the origin until the last writer flight of the previous frame has landed, and a throttle line that counts what each gate waited for.

## FP-3. Early tokens move the wait to the present
- Claim: with the token-on-timeout flag, a timed-out origin wait still hands out a token and the title may build the frame early; that frame's present then blocks until its origin really comes.
- Kit: `[kit-ref:f03dc5b6]`; `[kit-ref:8bee4177]`.
- Status: **Verified** on the title from our frame-event log: it polls the origin with time-out 0 and this flag, blocks on the flip event with no time-out, schedules origin and flip at offset 0, and reads statistics. So on the console with period 3 it may write frame N+1 while N-1 and N are still on the GPU; the console does not promise "frame N finished when N+1 starts".

## FP-4. Present only queues, in token order
- Claim: every token from the origin wait must be ended by exactly one present, in creation order, with no drops or reordering. At most two planes. Presenting the same resource and token again keeps a plane up. By default the present blocks only while a named resource is still queued or being scanned out (the do-not-wait flag returns a still-drawing code instead); this matters only when the period exceeds the swap pool. The immediate flag flips after queued entries and triggers the next origin.
- Kit: `[kit-ref:c9a4726e]`; `[kit-ref:1d349b31]`.
- Status: **Unverified** for flags (we ignore them; no run shows the title relying on them). Token order: **Used** (one present per token, preserved by frame generation, which runs on our host swap chain only).

## FP-5. The frame token is identification, not ordering
- Claim: the token is opaque, made by the system at the origin, deliberately not sequential between runs, and zero means none. The submit call that takes a token marks which frame a submission contributes to; its flags only change kickoff. Nothing holds or orders work by token.
- Kit: `[kit-ref:eddba78c]`; `[kit-ref:9abd9f6e]`; `[kit-ref:280507b5]` (introduction).
- Status: **Used**. Our consecutive frame count as token is fine. Our per-frame passes are keyed on present order, not the origin count, because the title polls the origin with time-out 0 and our origin can run ahead of the lists.

## FP-6. Frame events and statistics
- Claim: three events exist (origin, vblank, flip); only the origin takes an offset inside the interval, and the others are notices that may fire more than once. Titles are meant to tune the origin offset from per-token statistics (roughly period times length minus measured time minus a margin) and to feed dynamic resolution. Statistics keep a short history of timing per token; there is no vsync counter. Input is sampled just before the origin.
- Kit: `[kit-ref:c5a8bfb3]`; `[kit-ref:bfd48dce]`; `[kit-ref:73ead628]`; `[kit-ref:7425d982]`.
- Status: **Used** as a constraint for frame generation: we return no statistics, so the title cannot see generated frames. If statistics are ever returned, they must hold one entry per title token timed at that frame's flip.

## FP-7. Frame-indexed reuse without fences is legal for titles
- Claim: because origin N implies frame N-P done and flipped, a title may reuse per-frame buffers indexed by frame modulo P without fences of its own, as long as it keeps at least P slots. The platform's own command-queue ring sizes are not the title's rings.
- Kit: `[kit-ref:d9db9f60]`; `[kit-ref:f03dc5b6]`; `[kit-ref:4b9ffd3f]`.
- Status: **Unverified** for this title's actual ring depth. Risk class for us: GPU read-backs the title reads (exposure, occlusion, streaming feedback) could be stale while landing lags. Tested once: two sent frames ahead instead of one was neutral.

## FP-8. GPU timestamps drive dynamic resolution on the smaller console
- Claim: on the smaller console model the kit recommends dynamic resolution and variable-rate shading paired with an upscaler. The dynamic-resolution paper has the title compare GPU time from its own timestamps with the frame budget.
- Kit: `[kit-ref:382200ae]`; `[kit-ref:51d021ec]`.
- Status: **Unverified** lead. We write the title's timestamp pairs when submissions land; under load the start and end of a pair can land apart, which would look like GPU time spikes to the title. Hardware VRS is ruled out (we ignore the shading-rate call and always shade at full rate). A counter for split timestamp pairs exists, never run.

## FP-9. Upscalers are title code, not a console interface
- Claim: the kit has no upscaler or temporal-AA interface in any header; FSR and TAA are title shader code and title-shipped libraries, with advice and samples only. FSR replaces TAA and needs per-frame jitter and per-pixel motion vectors; samples suggest a LOD bias tied to the upscale ratio and optional reactive and transparency masks. The only console-side upscale is the display-plane scaler.
- Kit: `[kit-ref:382200ae]`; `[kit-ref:43b0400f]`; `[kit-ref:103f9f34]`; `[kit-ref:ddbd1a56]`.
- Status: **Used**. Our opt-in DLSS replaces the title's own FidelityFX call in place, reading its dispatch constants; no title shader is touched. The dropped transparency mask and LOD bias differences are **Unverified** flicker leads.

## FP-10. Variable-rate shading with TAA
- Claim: with TAA under VRS the kit suggests biasing pixel centres toward the frame's true sample through the shading-rate call and using coarse rather than sub-pixel jitter.
- Kit: `[kit-ref:c694dc7e]`; `[kit-ref:43b0400f]`.
- Status: **Verified** not relevant here: the title never makes that call on us (no missing-method line).

## FP-11. Pipeline stalls versus time limits
- Claim: a GDK title has no activation or hang time-out (only a one-second suspend handler limit). The origin wait returns "not yet" on its time-out, not an error. Certification fails a non-interactive static screen over 20 s and long loading screens over a few minutes.
- Kit: `[kit-ref:1736f258]` (time-outs table); `[kit-ref:f03dc5b6]`; `[kit-ref:57e160f5]`; `[kit-ref:e30333c4]`.
- Status: **Used** to bound our load-time pipeline hold: one continuous stall is cut at 20 s, a hold is capped at 60 s per load. The title's own 30 s frame watchdog is our finding, not the kit's.
