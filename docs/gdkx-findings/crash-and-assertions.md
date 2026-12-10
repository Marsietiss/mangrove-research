# Crashes, assertions, hangs and time limits

Kit 10.0.26100.9661. Path key and status words: see [README.md](README.md). Our own wording throughout.

## CR-1. A title's own inline breakpoint is a deliberate fatal stop
- Claim: an inline `int3` in title code with no debugger attached ends the process, on the console as on a PC. The kit's error-options page only covers break and fail-fast handling for errors of its own API calls, not a title's own breakpoint.
- Kit: `[kit-dir:6d20f3a7]` (error options pages).
- Status: **Verified** for one crash: the trapped state sat in the title image's data section, which we never guard, land into or write-track, and the code after the breakpoint jumps back to the same failed check, so skipping it would loop. No contract change needed.

## CR-2. No hang or activation time-out for GDK titles
- Claim: older app models had a short hang time-out; for GDK titles the kit's table marks it not applicable. The only time-out left is the suspend handler (about one second), which runs on the title's own state-change thread.
- Kit: `[kit-ref:1736f258]` (working with GDK time-outs).
- Status: **Used** to justify holding a recording thread while pipelines finish (see FP-11).

## CR-3. The GPU time-out cannot be disabled, and no number is given
- Claim: the queue flag that would turn off the GPU time-out is ignored on this console. Hangs here mean GPU work that does not finish (shader exception, page fault, stuck wave) and end in a hang dump.
- Kit: `[kit-ref:a4b6ec18]`; `[kit-ref:2e32fbb1]`; `[kit-ref:12de6ac9]`; `[kit-ref:60e83ae6]`.
- Status: **Used**. Our load-time hold stalls on the CPU before the draw is recorded, so no GPU work is outstanding and neither the console nor the PC GPU time-out can fire.

## CR-4. Certification limits bound how long a title may stall
- Claim: a screen that stays frozen without taking input for more than 20 s fails certification; a 10-20 s pause is rated minor. A loading screen over two minutes without progress, or three with progress, fails.
- Kit: `[kit-ref:57e160f5]` (title stability); `[kit-ref:e30333c4]`.
- Status: **Used** (cut each continuous hold at 20 s, cap a load's holds at 60 s, log stalls cut and the longest stall).

## CR-5. Null descriptors read zero and drop writes, also on the console
- Claim: a null descriptor reads as zero and drops writes, as on PC; a debug flag can report draws that read one, and the kit calls that possibly expected and harmless, so shipped titles may bind nulls in unused slots.
- Kit: `[kit-ref:9366ec29]`; `[kit-ref:a6517c55]`; `[kit-ref:f1533fe9]`.
- Status: **Used**. The title never samples a "not made yet" texture on the console (unified memory always has bytes there), so our null stand-in is ours. A neutral mid-grey stand-in decodes to zero chroma and a flat normal, the closest match without the real bytes; it removed neon-green far foliage.
- Built: `VICTORY_NEUTRAL_UNMAKE`, unit test `a_texture_not_there_yet_has_a_neutral_stand_in`.

## CR-6. Missing method slots are logged, not guessed
- Claim: method slots past our tables in the kit's function order (queue live-debugging and wait, XG texture computer methods that return 64-bit sizes, the information getter on pipelines) would read garbage or jump past a table if a title called them.
- Kit: `[kit-ref:bde48fb1]`; `[kit-ref:cf10e0c2]`.
- Status: **Used**: tables were extended and every unwritten slot logs "method not implemented" once with its offset, so a call shows up in the log before anything is implemented.
