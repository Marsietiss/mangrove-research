# ARCH4-SEMANTIC-1 brief (MAX, 2026-12-06). no PR/issue comment, no shared docs.

You are ARCH4-SEMANTIC-1 (role: architecture and difficult implementation).
W = W

Read first, in order: `W\notes\process\RESTART-0830-COMMON.md` (binding rules: cargo only through tools\lock, tests through
tools\check.py, no game launch (MAX runs games), no sub-agents, notes location, sources), `W\CLAUDE.md` (contracts base; H_Lim /
I_Lim / U_Lim, default I_Lim / U_Lim), `W\AGENTS.md`, `W\CONDUCTOR.md` (reachability and vacuous-zero rules; "Cheapest valid
route"), then `W\notes\process\SEMANTIC-OWN-1-BRIEF.md`, the SEMANTIC-OWN-1 notes in `W\notes\current\` (and its build log), the
worktree `W\build-semantic-own` (branch max/semantic-own, HEAD dd36688c3: `git log`, the diff against 641e4078a),
`W\notes\current\UMA-POSITIVE-2.md` (the route table per memory population, owned by another agent), `W\docs\contracts`.

## The user's idea (2026-12-06, verbatim)
"ARCH-4: stop discovering memory ownership and start deriving it from the title's behaviour. Everything so far is largely
reactive. We're trying to reconstruct the title's memory intentions from its effects: page faults, dirty bytes, aliases,
submissions and fences. What if Mangrove knew why the memory was being accessed in the first place?
ARCH-1 Protect memory while it's consumed. ARCH-2 Track what changed. ARCH-3 Version backing when ownership conflicts.
ARCH-4 Establish ownership from semantic operations.
Semantic UMA: instead of treating all memory as anonymous bytes, recognize operations that establish meaningful lifetimes:
buffer allocation and destruction; resource mapping and unmapping; explicit full overwrites; temporary allocation reuse;
GPU-only resource usage; CPU readback requests. Where these operations provide sufficient guarantees, Mangrove could choose the
cheapest valid memory route before the first access. The existing semantic GPU-owned buffer research is already a potential
starting point for this. The difficult part is establishing that the observed operations actually cover every relevant access,
including aliases and unexpected readers. A wrong ownership inference could silently corrupt memory. So this would initially be
a selective optimization, not a universal replacement. But imagine eliminating the need for thousands of protection operations
and version checks simply because the relevant ownership information is already available."
Design principle (user, same day): every memory operation takes the cheapest semantically valid route; success is ms/frame.

## State you inherit (do not restart; continue)
SEMANTIC-OWN-1 (GPU-owned buffers from creation flags + XMem class, a read observer with a positive control, demote on read,
generic path kept as fallback) is committed on max/semantic-own (dd36688c3) on top of the old base 641e4078a. Its check.py
result is VACUOUS: every group reads "did not run to a test result (fails on the base too)", because the lib tests did not
compile on 641e4078a. So it is NOT verified. The lib tests compile on the local branch `integration` (36ed40990).

## Your job, in this order
1. Make the existing work real: merge local `integration` into max/semantic-own (in `W\build-semantic-own`), build, run its own
   tests through the lock, then `python -I W\tools\check.py W\build-semantic-own --base 36ed40990` and quote the line (groups must
   actually run; "NO TESTS RAN" groups are named as such). Fix what breaks. Release exe per the common rules. Hand back this
   stage on its own (commit, check line, exe + sha256, the switch set and the log lines a game run must read, including the
   observer's positive control and what "demoted on read" looks like). MAX sends it to independent review, then runs it.
2. ARCH-4 as a COUNT, not a mechanism: a census (off by default, no behaviour change) of the user's six operation kinds as the
   title actually performs them, per memory population, at the API boundary we already intercept (XMem alloc / free, resource
   and heap creation with their flags, map / unmap equivalents, placed-resource creation, discard / full-overwrite evidence,
   readback requests): how many bytes per frame of today's copies (FAST: ~33-36 MB/frame, ~8 ms) fall under an operation that
   would have told us the ownership BEFORE the first access, and how many are touched by an access the operations did not
   predict (an alias, a CPU read of "GPU-only" memory, a write outside any map). The second number is the one that decides
   whether a route is safe: it needs an observer with a positive control (a zero must mean no unexpected access, not no
   observer), and it must count aliases (the same physical page through another view).
   Contract first (kit GDKX 10.0.26100.9661 via graphify-kit; `W\docs\contracts`): for each operation kind, what does the console
   guarantee it means (rule id), and where is the kit SILENT.
3. From the census design (do not build) the next selective route: ONE population where the operations cover every access, as a
   contract map with its must-fail test and its fallback (demote to the generic path on the first unpredicted access). It goes to
   independent refute before any build.
Coordinate, do not duplicate: UMA-POSITIVE-2 owns the route table (write your result in a form it can paste as rows); ARCH3-1
(backing versioning) and ARCH2-V2-1 (change tracking) are other routes; ARCH1_HOT is the read-only-lease route.
Note: `W\notes\current\ARCH4-SEMANTIC-1.md`. One WORKBOARD line per hand-back, starting `- HH:MM ARCH4-SEMANTIC-1:`. Final reply
short: what is verified, what is not, what a game run must look at.
