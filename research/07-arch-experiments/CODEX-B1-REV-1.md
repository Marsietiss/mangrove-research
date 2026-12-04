# ARCH-1 B1 read-lease revision

Branch exp/codex-b1-rev, commit 176eb3dc9. The base ca41eb564 already includes 2a1859b7b and descends from 02257a00f. VICTORY_ARCH1_LEASE remains launch-time and default-off, with a 50 ms default polling budget. The revision adds no protection or read-path change when that switch is off. Binary equivalence was unverified.

## Reconciled mechanisms

- Keep per-view protection holders for fault dispatch, and section handle plus aligned offset for aliases. Keep overlapping-holder reference counts, the alias publication hook, and saved guard-aware restoration.
- Keep ca41eb564's write registration before the holder snapshot, one polling deadline for that snapshot, and lock-independent prompt fence query. The earlier retry loop could chase new holders, and the query could block behind prompt canary work.
- Keep recovery limited to recorded failed restores using the saved protection. A section registry hit alone does not establish that the lease installed the protection. Keep explicit clean outcomes and confirmed completion for judged samples. Missing outcomes, broken leases and failed signals invalidate the affected samples.
- Move the deferred lease acquisition ahead of the first deferred GPU read command. The fence is useful for releasing coverage after the read. It cannot cover a mutation before acquisition. Prompt already acquires and stages before recording.

## Run 014635 and crash control

At 53b97effd, host/send.rs:907 copied the staged mirror into the canary reference at layout, and host/send.rs:409 later acquired the lease for the prompt list. A store can land between those steps. The GPU then reads the new bytes, the canary compares the old bytes, and there is no protection fault or broken lease. That is a code-confirmed explanation for the signature. The run did not capture per-sample write provenance, so attribution for each of the four mismatches remains open. The old handler order, fresh aliases and host-side writes also permitted untracked mutations. Restaging under protection tests the later interval and does not establish equality to the original mirror.

inplace.rs:468 drops the entire registry entry intersecting a partial remap. A protected tail address can still fault after that drop. The old lookup needed cover() and could chain the fault. The revised test at shadow/arch1_lease.rs:1478 removes the old record, republishes the prefix, confirms the tail is still absent from cover(), then attempts a real store in the tail. It expects a blocked store before the fence and observes the bytes via the other view afterward. The workboard records 0xC0000005 from the earlier mutation control without the prefix republication. The expanded control was not executed in this revision.

## Open correctness issues

- Acquisition checks that each physical page has at least one registered alias. A still-live alias forgotten by views_gone may escape the next lease if another alias remains. Release-time protection checks cover tracked aliases only. Existing host-write holds cover their instrumented lifetimes; full mutation coverage remains open.
- Retirement marks heaps and waits before applicable frees. The lease identity still uses a raw section handle and offset, without a generation, and address-keyed restoration still needs a lifetime audit across unmap and reuse.
- Broken acquisition or timeout is reported as a correctness failure. The direct command can still run, because there is no same-submission copied fallback. Acquiring earlier fixes deferred record ordering but cannot establish full publication correctness when lease acquisition or validation fails.

## Verification

git diff --check passed. Zero cargo checks, tests or mutation runs executed for 176eb3dc9. C: had about 19.7 GiB free after checkout and the existing build caches belong to other worktrees. A fresh compile and link would risk crossing the disk floor. No game, release exe, push or posting.
