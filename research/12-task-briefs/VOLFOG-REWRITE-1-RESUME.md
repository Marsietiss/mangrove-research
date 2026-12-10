# VOLFOG-REWRITE-1 resume: MAX's answer to the approach question (12-10 17:3x)

Approach: (c). Use the native.rs framework DC-NATIVE-1 built and MAX accepted (perf/larp-dc-native-1 2326667 + 7ba8cc380; note W\notes\current\DC-NATIVE-1.md): hash-keyed native replacement with a per-dispatch contract, translation fallback counted, exact variant byte-identical, differential test on the 5080 with planted faults.

- Merge or cherry-pick that framework into perf/larp-volfog (worktree W\larp-volfog, now at 47f89bf).
- Write the fog programs (your note sec. 1 set, 87df9971 first) as native replacements through it, algorithm-level: hoist dispatch-uniform march values, tile-coherent access. Add an exact variant wherever the console's rounding must be kept.
- Use your verified bitcode tool (47f89bf) only where it is needed to reach exactness (strip !dx.precise from a -Gis compile). If that needs the abbreviated-bitcode parser (your I_Lim item 3), finish it as part of this task.
- The rewrite must beat the translation: the plain -Gis native form of twin 915ed81e measured 0.93x (slower) in LARP-SHADER-1 part B.
- DC-NATIVE-2 (another agent) owns GI final gather / probe resolve / tiled cascades in W\larp-dc-native-2: do not touch those programs.
- The CPU read-back programs 5aaa5696 / 13698681 are not targets; their inputs must stay exact (KIT LD-A2/A3).
- No separate run: the user decided (12-10 17:2x) one combined build of all accumulated branches with every new switch on, one run, bisect only if it fails. Hand back the switch values for that build.
- Two independent reviews follow your hand-back (user 16:5x): write the note so a reviewer can check each claim.

Hand-back needs on disk: commits; exe W\builds\larp-volfog\larp.exe + sha256; the differential results as printed (per program: card us translation vs native on the 5080, max ulp, planted fault caught); the note W\notes\current\VOLFOG-REWRITE-1.md; one WORKBOARD line.
