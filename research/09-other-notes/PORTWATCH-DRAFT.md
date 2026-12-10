# PortWatch issue (4lwayz/portwatch-vi): POSTED 12-01 16:5x as #398 (text changed from this draft)

Before posting: (1) the public README must name the current release (it still says 0.4.0-dev.1 / "dev.2 being prepared"; PortWatch hashes READMEs); (2) replace [RELEASE] below with the newest published tag; (3) check that every claim is still in the public repo or a linked post.

Title: Review request: Marsietiss/Mangrove, a measured fork of VIctory

---

**What it is.** A GPL-3.0 fork of VIctory that follows the VIctory-NVIDIA line and adds its own work. It ships no game files; you need your own copy. One PC does the testing (RTX 5080, Ryzen 9 9950X3D, 32 GB, Series S mode, 1080p), so all numbers are ours unless marked as a tester's. Newest release: [RELEASE].

**What is ours, not upstream's:** matched-draw A/B measurements (the README's frame-time table, with its ranges and what they do not show), a launcher, an F8 mod menu, native mouse aiming and seat-based vehicle controls, and the repeat-launch face fix in 0.4.5-dev.2. Ports from other forks are in `CREDITS.md`, with their authors.

**What it does not claim.** It is a pre-release: about 21-30 fps at our test spots, with picture bugs listed in the README (white flashes, missing heads in a crowd, hair colour, stair steps). Not playable by a "runs well" standard. We have not measured any other PC.

**Public evidence of the testing:** card tests and contract notes on [VIctory-NVIDIA discussion #4515](https://github.com/trustno1-coder/VIctory-NVIDIA/discussions/4515) (a 3070 tester reproduced them), and our RTX 5080 capture for the raw-descriptor research on [Mangrove #9](https://github.com/Marsietiss/Mangrove/pull/9).

**Please review it as a fork with its own code and measurements**, under whatever tier fits. If it only fits "fork of VIctory-NVIDIA", that is fine; I would like the credit line to say what is measured here.

---

Left out on purpose (the user's word needed): the xcl-frontier flag. If it is true: "`Marsietiss/xcl-frontier` is a private, unused mirror of `ivall/xcl`, not something we distribute."
