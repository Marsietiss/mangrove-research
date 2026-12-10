# Threads, cores and priorities

Kit 10.0.26100.9661. Path key and status words: see [README.md](README.md). Our own wording throughout.


## TH-1. Seven title cores; two of them shared with OS work
- Claim: the console has eight physical cores in two clusters of four, each cluster with its own L3. The eighth core belongs to the system and the title cannot see it. The title gets seven cores (fourteen logical processors with SMT). OS work is kept to the last two title-visible processors and shares them with the title; the other twelve logical processors run only title threads. On the current console the title gets all of the seventh core's time. SMT on or off is fixed for the whole run in the title's config (with a small clock gain when off). CPU-usage tools count seven cores as 100 %.
- Kit: `[kit-ref:5f6922a1]` (core indexing, SMT overview); `[kit-ref:d27ccba6]`.
- Status: **Used**. A sentence in the core-indexing section reads as if it disagrees with the SMT map; read with the diagram, both maps agree.

## TH-2. Plain Windows priority and affinity rules; no other scheduler
- Claim: on the shared cores title threads follow the usual Windows affinity and priority rules. Title code uses ordinary Win32 priority values (the media decoder takes masks and priorities with the same meaning). The kit defines no other scale, no floor for idle threads, no boost, and no priority constants in its headers.
- Kit: `[kit-ref:5f6922a1]` (note under the core map); `[kit-ref:95696425]`.
- Status: **Used**. Consequence: on the console an idle-priority title thread competes only with the title's own threads; on a PC it competes with everything, including our workers.

## TH-3. Priority inversion appears only as a title bug
- Claim: the kit names priority inversion only as a common cause of title stalls (a low thread holding a lock a high one needs) and names no inheritance or boost.
- Kit: `[kit-ref:01422ba1]`.
- Status: **Used**. Our guard, view and page-table locks and our write-fault handler do not exist on the console, so a title priority that lands on them is our artefact. The kit's own timing sample raises a thread around one piece of work and restores it afterwards; our raise switch follows that pattern but restores what the title asked for last.
- Built: `title_raise` (raise a below-normal title thread while it is inside our locked code; off by default), level-3 opening outside the lock (on by default).

## TH-4. Floating threads and pinning
- Claim: by default a thread may move between cores when switched back in, losing its cache and possibly stalling a thread the title reserved a core for. The kit suggests masking the second logical processor of cores that hold critical threads. Pinning is implied rather than stated as a rule. Idle cores are fixed by changing affinities or adding work.
- Kit: `[kit-ref:d506fe2e]`; `[kit-ref:d27ccba6]`; `[kit-ref:5f6922a1]`.
- Status: **Verified** on the title binary (import scan): it sets group affinity masks and queries the logical-processor layout, and sets thread priorities; it does not use plain affinity masks, ideal processors or CPU sets. Nothing in our tree saw those calls before.
- Built: `VICTORY_THREAD_CALLS_LOG` (logs the title's thread calls; not yet run in game), `VICTORY_TITLE_AFFINITY` (option to ignore title masks).

## TH-5. Time-sensitive threads have no scheduling effect
- Claim: marking a thread time-sensitive only sets a thread-local bit that makes unsafe calls assert (and emits an event).
- Kit: `[kit-ref:7dd9c4b9]`; `[kit-ref:ae3c3eb5]`.
- Status: **Unverified** (not needed so far).

## TH-6. System components' own threads
- Claim: the input library's worker runs slightly above normal by default; party chat audio threads are high priority with settable affinity; storage work runs on the last two cores unless the title moves it.
- Kit: `[kit-ref:6c0bce95]`; `[kit-ref:a43821fc]` (comments); `[kit-ref:b64c0f08]`.
- Status: **Unverified** for this title.

## TH-7. PC guidance prefers CPU sets and a few cores to float on
- Claim: the kit's PC pages prefer CPU sets over hard masks and keep frame-critical threads free to float on at least three or four cores.
- Kit: `[kit-ref:a726844b]`.
- Status: **Unverified**. Our reading for a two-die desktop CPU: the title's processor numbers 0-13 fall on one die (one cache domain), so the faithful layout is "title on that die, host threads on the other". Not run yet.

## TH-8. Constrained mode
- Claim: when a system UI is in front, the title gets fewer resources; the kit gives no numbers.
- Kit: `[kit-ref:b7b95da2]`.
- Status: **Unverified**; not relevant on a PC.
