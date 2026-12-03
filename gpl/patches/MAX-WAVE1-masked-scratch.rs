// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from VIctory (upstream Marvisak/VIctory and contributors), GPL-3.0. See gpl/NOTICE.md.
//! MAX scratch, NOT for the branch (Wave 1 check on the RTX 5080): the byte
//! race of `super::race` measured instead of asserted, a masked-store variant
//! of the pass (stage 0's store pattern) run in the same harness, and the
//! pass timed over 8 MiB.

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::time::Instant;

use windows::Win32::Graphics::Direct3D12::*;
use windows_sys::Win32::System::Memory as mem;

use super::*;

/// The pass with masked stores (shader model 6.2, dxc): the card stores only
/// the bytes it changed and never reads title memory. A dword all changed: a
/// 32-bit store. A half all changed: a 16-bit store. A half with one changed
/// byte, a dword partly another piece's, and every changed dword of a piece
/// whose block the title wrote after the put: left to the CPU, with the
/// reference kept and the piece's unlanded bit set.
const MASKED: &str = r#"
#define RS "RootConstants(num32BitConstants=18, b0), SRV(t0), SRV(t1), UAV(u0), UAV(u1), UAV(u2), UAV(u3)"
#define SLOTS 262144u
#define SLOT_BITS 18u
#define KEY_MASK 0xFFFFFFu
#define MAX_BLOCKS 8u
#define FLAG_TITLE_WINS 1u
#define STAT_LOOKED 0u
#define STAT_DWORDS_WRITTEN 12u
#define STAT_CAS_EXHAUSTED 20u
#if WIDE
#define THREADS 256u
#else
#define THREADS 64u
#endif
cbuffer Piece : register(b0) {
    uint card_at;
    uint ref_at;
    uint title_at;
    uint lead;
    uint byte_len;
    uint put_lo;
    uint put_hi;
    uint flags;
    uint4 blocks_lo;
    uint4 blocks_hi;
    uint block_count;
    uint bitmap_bit;
};
ByteAddressBuffer card : register(t0);
ByteAddressBuffer stamps : register(t1);
RWByteAddressBuffer held : register(u0);
RWByteAddressBuffer title : register(u1);
RWByteAddressBuffer bitmap : register(u2);
RWByteAddressBuffer stats : register(u3);

groupshared uint wrote_after;
groupshared uint group_written;
groupshared uint group_left;

uint differ_bytes(uint a, uint b) {
    uint x = a ^ b;
    return (((((x & 0x7F7F7F7Fu) + 0x7F7F7F7Fu) | x) & 0x80808080u) >> 7u) * 0xFFu;
}

uint valid_bytes(uint d, uint end) {
    uint mask = 0xFFFFFFFFu;
    if (d == 0u) mask <<= 8u * lead;
    uint lo = d * 4u;
    if (lo + 4u > end) mask &= 0xFFFFFFFFu >> (8u * (lo + 4u - end));
    return mask;
}

bool stamped_after(uint block) {
    uint2 word = stamps.Load2((block & (SLOTS - 1u)) * 8u);
    uint key = ((block >> SLOT_BITS) + 1u) & KEY_MASK;
    uint time_hi = word.y & 0xFFu;
    return (word.y >> 8u) == key && (time_hi > put_hi || (time_hi == put_hi && word.x > put_lo));
}

// counts = (written, left to the CPU)
void land_dword(uint d, uint now, uint was, uint valid, inout uint2 counts) {
    uint changed = differ_bytes(now, was) & valid;
    if (changed == 0u) return;
    uint lo = changed & 0xFFFFu;
    uint hi = changed >> 16u;
    if (wrote_after != 0u || valid != 0xFFFFFFFFu || (lo != 0u && lo != 0xFFFFu) || (hi != 0u && hi != 0xFFFFu)) {
        counts.y += 1u;
        return;
    }
    uint at = title_at + d * 4u;
    if (changed == 0xFFFFFFFFu) {
        title.Store(at, now);
    } else if (lo != 0u) {
        title.Store<uint16_t>(at, (uint16_t)(now & 0xFFFFu));
    } else {
        title.Store<uint16_t>(at + 2u, (uint16_t)(now >> 16u));
    }
    held.Store(ref_at + d * 4u, (was & ~changed) | (now & changed));
    counts.x += 1u;
}

[RootSignature(RS)]
[numthreads(THREADS, 1, 1)]
void main(uint thread : SV_GroupIndex) {
    if (thread == 0u) {
        uint after = 0u;
        if ((flags & FLAG_TITLE_WINS) != 0u && (put_lo | put_hi) != 0u) {
            uint count = min(block_count, MAX_BLOCKS);
            if (count > 0u && stamped_after(blocks_lo.x)) after = 1u;
            if (after == 0u && count > 1u && stamped_after(blocks_lo.y)) after = 1u;
            if (after == 0u && count > 2u && stamped_after(blocks_lo.z)) after = 1u;
            if (after == 0u && count > 3u && stamped_after(blocks_lo.w)) after = 1u;
            if (after == 0u && count > 4u && stamped_after(blocks_hi.x)) after = 1u;
            if (after == 0u && count > 5u && stamped_after(blocks_hi.y)) after = 1u;
            if (after == 0u && count > 6u && stamped_after(blocks_hi.z)) after = 1u;
            if (after == 0u && count > 7u && stamped_after(blocks_hi.w)) after = 1u;
        }
        wrote_after = after;
        group_written = 0u;
        group_left = 0u;
    }
    GroupMemoryBarrierWithGroupSync();

    uint2 counts = uint2(0u, 0u);
    uint end = lead + byte_len;
    uint total = (end + 3u) >> 2u;
    [loop]
    for (uint c = thread * 4u; c < total; c += THREADS * 4u) {
        if (c + 4u <= total) {
            uint4 now4 = card.Load4(card_at + c * 4u);
            uint4 was4 = held.Load4(ref_at + c * 4u);
            if (any(now4 != was4)) {
                land_dword(c, now4.x, was4.x, valid_bytes(c, end), counts);
                land_dword(c + 1u, now4.y, was4.y, valid_bytes(c + 1u, end), counts);
                land_dword(c + 2u, now4.z, was4.z, valid_bytes(c + 2u, end), counts);
                land_dword(c + 3u, now4.w, was4.w, valid_bytes(c + 3u, end), counts);
            }
        } else {
            [loop]
            for (uint d = c; d < total; ++d) {
                land_dword(d, card.Load(card_at + d * 4u), held.Load(ref_at + d * 4u), valid_bytes(d, end), counts);
            }
        }
    }

    if (counts.x != 0u) InterlockedAdd(group_written, counts.x);
    if (counts.y != 0u) InterlockedAdd(group_left, counts.y);
    GroupMemoryBarrierWithGroupSync();

    if (thread == 0u) {
        uint unused;
        uint word_at = (bitmap_bit >> 5u) * 8u;
        uint mask = 1u << (bitmap_bit & 31u);
        if (group_written != 0u) bitmap.InterlockedOr(word_at, mask, unused);
        if (group_left != 0u) bitmap.InterlockedOr(word_at + 4u, mask, unused);
        if (wrote_after != 0u) stats.InterlockedAdd(STAT_LOOKED, 1u, unused);
        if (group_written != 0u) stats.InterlockedAdd(STAT_DWORDS_WRITTEN, group_written, unused);
        if (group_left != 0u) stats.InterlockedAdd(STAT_CAS_EXHAUSTED, group_left, unused);
    }
}
"#;

/// The Windows SDK's `dxc.exe` (`MAX_DXC` overrides).
fn dxc() -> Option<std::path::PathBuf> {
    if let Some(p) = std::env::var_os("MAX_DXC") {
        return Some(p.into());
    }
    let kits = std::path::Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let mut found: Vec<_> =
        std::fs::read_dir(kits).ok()?.flatten().map(|e| e.path().join(r"x64\dxc.exe")).filter(|p| p.exists()).collect();
    found.sort();
    found.pop()
}

fn dxc_compile(source: &str, wide: bool) -> Option<Vec<u8>> {
    let dxc = dxc()?;
    let dir = std::env::temp_dir().join(format!("max-wave1-{}-{}", std::process::id(), u8::from(wide)));
    std::fs::create_dir_all(&dir).ok()?;
    let (src, out) = (dir.join("k.hlsl"), dir.join("k.cso"));
    std::fs::write(&src, source).ok()?;
    let done = std::process::Command::new(&dxc)
        .args(["-T", "cs_6_2", "-E", "main", "-enable-16bit-types", "-D"])
        .arg(format!("WIDE={}", u8::from(wide)))
        .arg("-Fo")
        .arg(&out)
        .arg(&src)
        .output()
        .ok()?;
    if !done.status.success() {
        eprintln!("dxc: {}", String::from_utf8_lossy(&done.stderr));
        return None;
    }
    let bytes = std::fs::read(&out).ok()?;
    let _ = std::fs::remove_dir_all(&dir);
    Some(bytes)
}

/// [`MASKED`] as the pass's pipelines.
fn masked_pipeline(device: &ID3D12Device) -> Option<LandInPlacePipeline> {
    pipeline_dxc(device, MASKED)
}

/// [`MASKED`] with one thread per 16 bytes and as many groups as the piece
/// needs, instead of one group whose threads loop over the piece.
fn flat_source() -> String {
    let (prelude, _) = MASKED.split_once("[RootSignature(RS)]").unwrap();
    format!("{prelude}{FLAT_MAIN}")
}

const FLAT_MAIN: &str = r#"
[RootSignature(RS)]
[numthreads(THREADS, 1, 1)]
void main(uint thread : SV_GroupIndex, uint3 id : SV_DispatchThreadID) {
    if (thread == 0u) {
        uint after = 0u;
        if ((flags & FLAG_TITLE_WINS) != 0u && (put_lo | put_hi) != 0u) {
            uint count = min(block_count, MAX_BLOCKS);
            if (count > 0u && stamped_after(blocks_lo.x)) after = 1u;
            if (after == 0u && count > 1u && stamped_after(blocks_lo.y)) after = 1u;
            if (after == 0u && count > 2u && stamped_after(blocks_lo.z)) after = 1u;
            if (after == 0u && count > 3u && stamped_after(blocks_lo.w)) after = 1u;
            if (after == 0u && count > 4u && stamped_after(blocks_hi.x)) after = 1u;
            if (after == 0u && count > 5u && stamped_after(blocks_hi.y)) after = 1u;
            if (after == 0u && count > 6u && stamped_after(blocks_hi.z)) after = 1u;
            if (after == 0u && count > 7u && stamped_after(blocks_hi.w)) after = 1u;
        }
        wrote_after = after;
        group_written = 0u;
        group_left = 0u;
    }
    GroupMemoryBarrierWithGroupSync();

    uint2 counts = uint2(0u, 0u);
    uint end = lead + byte_len;
    uint total = (end + 3u) >> 2u;
    uint c = id.x * 4u;
    if (c < total) {
        if (c + 4u <= total) {
            uint4 now4 = card.Load4(card_at + c * 4u);
            uint4 was4 = held.Load4(ref_at + c * 4u);
            if (any(now4 != was4)) {
                land_dword(c, now4.x, was4.x, valid_bytes(c, end), counts);
                land_dword(c + 1u, now4.y, was4.y, valid_bytes(c + 1u, end), counts);
                land_dword(c + 2u, now4.z, was4.z, valid_bytes(c + 2u, end), counts);
                land_dword(c + 3u, now4.w, was4.w, valid_bytes(c + 3u, end), counts);
            }
        } else {
            [loop]
            for (uint d = c; d < total; ++d) {
                land_dword(d, card.Load(card_at + d * 4u), held.Load(ref_at + d * 4u), valid_bytes(d, end), counts);
            }
        }
    }

    if (counts.x != 0u) InterlockedAdd(group_written, counts.x);
    if (counts.y != 0u) InterlockedAdd(group_left, counts.y);
    GroupMemoryBarrierWithGroupSync();

    if (thread == 0u) {
        uint unused;
        uint word_at = (bitmap_bit >> 5u) * 8u;
        uint mask = 1u << (bitmap_bit & 31u);
        if (group_written != 0u) bitmap.InterlockedOr(word_at, mask, unused);
        if (group_left != 0u) bitmap.InterlockedOr(word_at + 4u, mask, unused);
        if (wrote_after != 0u) stats.InterlockedAdd(STAT_LOOKED, 1u, unused);
        if (group_written != 0u) stats.InterlockedAdd(STAT_DWORDS_WRITTEN, group_written, unused);
        if (group_left != 0u) stats.InterlockedAdd(STAT_CAS_EXHAUSTED, group_left, unused);
    }
}
"#;

/// [`FLAT_MAIN`] with `body` in place of its work on the piece.
fn variant_source(body: &str) -> String {
    const WORK: &str = "    uint c = id.x * 4u;";
    const AFTER: &str = "    if (counts.x != 0u) InterlockedAdd(group_written, counts.x);";
    let (prelude, _) = MASKED.split_once("[RootSignature(RS)]").unwrap();
    let (head, rest) = FLAT_MAIN.split_once(WORK).unwrap();
    let (_, tail) = rest.split_once(AFTER).unwrap();
    format!("{prelude}{head}{body}{AFTER}{tail}")
}

/// One thread per dword: the threads of a group store 64 dwords in a row.
const DWORD_BODY: &str = r#"    uint d = id.x;
    if (d < total) {
        land_dword(d, card.Load(card_at + d * 4u), held.Load(ref_at + d * 4u), valid_bytes(d, end), counts);
    }

"#;

/// One thread per 16 bytes; 16 bytes all changed go out as one store.
const STORE4_BODY: &str = r#"    uint c = id.x * 4u;
    if (c < total) {
        if (c + 4u <= total) {
            uint4 now4 = card.Load4(card_at + c * 4u);
            uint4 was4 = held.Load4(ref_at + c * 4u);
            if (any(now4 != was4)) {
                uint4 ch = uint4(differ_bytes(now4.x, was4.x), differ_bytes(now4.y, was4.y),
                                 differ_bytes(now4.z, was4.z), differ_bytes(now4.w, was4.w));
                if (wrote_after == 0u && lead == 0u && (c + 4u) * 4u <= end && all(ch == 0xFFFFFFFFu)) {
                    title.Store4(title_at + c * 4u, now4);
                    held.Store4(ref_at + c * 4u, now4);
                    counts.x += 4u;
                } else {
                    land_dword(c, now4.x, was4.x, valid_bytes(c, end), counts);
                    land_dword(c + 1u, now4.y, was4.y, valid_bytes(c + 1u, end), counts);
                    land_dword(c + 2u, now4.z, was4.z, valid_bytes(c + 2u, end), counts);
                    land_dword(c + 3u, now4.w, was4.w, valid_bytes(c + 3u, end), counts);
                }
            }
        } else {
            [loop]
            for (uint d = c; d < total; ++d) {
                land_dword(d, card.Load(card_at + d * 4u), held.Load(ref_at + d * 4u), valid_bytes(d, end), counts);
            }
        }
    }

"#;

/// The pieces recorded with as many groups each as [`FLAT_MAIN`] needs.
///
/// # Safety
/// As `record_land_pieces`.
unsafe fn record_flat(
    list: &ID3D12GraphicsCommandList,
    pipeline: &LandInPlacePipeline,
    [stamps, bitmap, stats]: [u64; 3],
    pieces: &[LandPieceDesc],
    unit: u32,
) {
    // SAFETY: the caller's.
    unsafe {
        list.SetComputeRootSignature(&pipeline.root);
        list.SetPipelineState(&pipeline.pso);
        list.SetComputeRootShaderResourceView(2, stamps);
        list.SetComputeRootUnorderedAccessView(5, bitmap);
        list.SetComputeRootUnorderedAccessView(6, stats);
        for piece in pieces {
            let bound = piece.bind().expect("the card can land it");
            let constants = bound.constants.dwords();
            list.SetComputeRoot32BitConstants(0, constants.len() as u32, constants.as_ptr().cast(), 0);
            list.SetComputeRootShaderResourceView(1, bound.card_va);
            list.SetComputeRootUnorderedAccessView(3, bound.ref_va);
            list.SetComputeRootUnorderedAccessView(4, bound.title_va);
            let chunks = (bound.constants.lead + bound.constants.byte_len).div_ceil(unit);
            list.Dispatch(chunks.div_ceil(64), 1, 1);
        }
    }
}

/// `source` (shader model 6.2, dxc) as the pass's pipelines.
fn pipeline_dxc(device: &ID3D12Device, source: &str) -> Option<LandInPlacePipeline> {
    let (code, wide) = (dxc_compile(source, false)?, dxc_compile(source, true)?);
    // SAFETY: compiled, signed containers with the root signature inside.
    unsafe {
        let root: ID3D12RootSignature = crate::pipeline::create_root_signature(device, &code, "max masked land")
            .map_err(|e| eprintln!("masked root: {e}"))
            .ok()?;
        let make = |code: &[u8]| -> windows::core::Result<ID3D12PipelineState> {
            device.CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::transmute_copy(&root),
                CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
                ..Default::default()
            })
        };
        let pso = make(&code).map_err(|e| eprintln!("masked pso: {e}")).ok()?;
        let pso_wide = make(&wide).map_err(|e| eprintln!("masked wide pso: {e}")).ok()?;
        Some(LandInPlacePipeline { root, pso, pso_wide })
    }
}

#[derive(Default, Debug)]
struct Raced {
    rounds: u32,
    cpu_stores: u64,
    /// Stores of the CPU thread found undone at its next visit, or at the end.
    lost: u64,
    /// Card bytes not at the card's value right after their round.
    card_missing: u64,
    written: u64,
    misses: u64,
    given_up: u64,
    unlanded_rounds: u32,
    secs: f64,
}

/// `super::race`, counting instead of asserting. `halves`: the card owns a
/// whole 16-bit half of each dword (low in even dwords, high in odd ones) and
/// the CPU thread the other half; else every other byte, as `super::race`.
/// The piece is `[from, to)`; `pipeline`: the pass to run instead of the
/// branch's.
fn race_measured(
    device: ID3D12Device,
    pipeline: Option<LandInPlacePipeline>,
    halves: bool,
    from: usize,
    to: usize,
    rounds: u32,
) -> Raced {
    const BYTES: usize = PIECE_MOST as usize;
    let pattern = move |i: usize| if halves { (i % 4) / 2 == (i / 4) % 2 } else { i.is_multiple_of(2) };
    let cards = move |i: usize| (from..to).contains(&i) && pattern(i);
    const MEM_WRITE_WATCH: u32 = 0x20_0000;
    // SAFETY: an allocation of the test's own.
    let base = unsafe {
        mem::VirtualAlloc(std::ptr::null(), BYTES, mem::MEM_RESERVE | mem::MEM_COMMIT | MEM_WRITE_WATCH, mem::PAGE_READWRITE)
    };
    assert!(!base.is_null());
    // SAFETY: the allocation's bytes, touched by the CPU only as atomics.
    let memory = unsafe { std::slice::from_raw_parts(base.cast::<AtomicU8>(), BYTES) };
    let heap = crate::inplace::open(&device, crate::inplace::From::Part(base as usize, BYTES)).expect("a part opens");
    let title = crate::inplace::place(&device, &heap, 0, BYTES as u64).expect("a buffer in it");
    let mut rig = Rig::new(device);
    if let Some(pipeline) = pipeline {
        rig.pipeline = pipeline;
    }
    let card_buffer = rig.gpu.buffer(BYTES);
    let held = rig.gpu.buffer(BYTES);
    let at = va(702);
    let piece = LandPieceDesc {
        card_gpu: card_buffer.va(),
        card_offset: from as u32,
        ref_gpu: held.va(),
        ref_offset: from as u32,
        // SAFETY: a live buffer.
        title_gpu: unsafe { title.GetGPUVirtualAddress() },
        title_offset: from as u32,
        byte_len: (to - from) as u32,
        primary_block: (at >> 16) as u64,
        // (No stamp after the put: the card's bytes go in, as in most landings.)
        put_us: 1_000,
        title_wins: true,
        ..Default::default()
    };
    struct Stop<'a>(&'a AtomicBool);
    impl Drop for Stop<'_> {
        fn drop(&mut self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }
    let stop = AtomicBool::new(false);
    let mut out = Raced { rounds, ..Default::default() };
    let began = Instant::now();
    let (lost, stores, last) = std::thread::scope(|scope| {
        let cpu = scope.spawn(|| {
            let mine: Vec<usize> = (0..BYTES).filter(|&i| !cards(i)).collect();
            let mut last = vec![0u8; BYTES];
            let (mut lost, mut stores) = (0u64, 0u64);
            while !stop.load(Ordering::SeqCst) {
                for &i in &mine {
                    lost += u64::from(memory[i].load(Ordering::SeqCst) != last[i]);
                    last[i] = last[i].wrapping_add(1);
                    memory[i].store(last[i], Ordering::Release);
                }
                stores += mine.len() as u64;
            }
            (lost, stores, last)
        });
        let ending = Stop(&stop);
        let mut card_side = vec![0u8; BYTES];
        for round in 1..=rounds {
            for (i, b) in card_side.iter_mut().enumerate() {
                if pattern(i) {
                    *b = round as u8;
                }
            }
            card_buffer.put(0, &card_side);
            let landed = rig.land_one(round % 2 == 0, &piece);
            out.card_missing +=
                (0..BYTES).filter(|&i| cards(i) && memory[i].load(Ordering::SeqCst) != round as u8).count() as u64;
            out.written += u64::from(landed.counts[STAT_DWORDS_WRITTEN]);
            out.misses += u64::from(landed.counts[STAT_CAS_MISSES]);
            out.given_up += u64::from(landed.counts[STAT_CAS_EXHAUSTED]);
            out.unlanded_rounds += u32::from(unlanded_bit(&landed.bitmap, 0));
        }
        out.secs = began.elapsed().as_secs_f64();
        drop(ending);
        cpu.join().unwrap()
    });
    let final_wrong = (0..BYTES).filter(|&i| !cards(i) && memory[i].load(Ordering::SeqCst) != last[i]).count() as u64;
    out.lost = lost + final_wrong;
    out.cpu_stores = stores;
    drop((rig, title, heap));
    // SAFETY: our allocation.
    unsafe { mem::VirtualFree(base, 0, mem::MEM_RELEASE) };
    out
}

fn row(what: &str, run: u32, r: &Raced) {
    eprintln!(
        "| {what} | {run} | {} | {} | {} | {:.6} % | {} | {} | {} | {} | {} | {:.2} |",
        r.rounds,
        r.cpu_stores,
        r.lost,
        100.0 * r.lost as f64 / r.cpu_stores.max(1) as f64,
        r.card_missing,
        r.written,
        r.misses,
        r.given_up,
        r.unlanded_rounds,
        1000.0 * r.secs / f64::from(r.rounds.max(1)),
    );
}

const HEAD: &str = "| pass, pattern | run | rounds | CPU stores | CPU stores lost | lost % | card bytes missing | dwords written | CAS misses | dwords given up | rounds with unlanded bit | ms/round (wall) |";

const BYTES: usize = PIECE_MOST as usize;

/// The branch's own race test, measured: its pass (CAS), its pattern.
#[test]
#[ignore = "MAX scratch: the card"]
fn max_card_race_branch_pass_measured() {
    eprintln!("{HEAD}");
    for run in 0..3 {
        let device = card().expect("a card");
        let r = race_measured(device, None, false, 5, BYTES - 5, 2_000);
        row("branch CAS pass, alternate bytes (the branch's test)", run, &r);
    }
    for run in 0..3 {
        let device = card().expect("a card");
        let r = race_measured(device, None, true, 8, BYTES - 8, 2_000);
        row("branch CAS pass, card owns a 16-bit half per dword", run, &r);
    }
}

/// The masked-store variant in the same harness.
#[test]
#[ignore = "MAX scratch: the card"]
fn max_card_race_masked_pass_measured() {
    eprintln!("dxc: {:?}", dxc());
    eprintln!("{HEAD}");
    for run in 0..3 {
        let device = card().expect("a card");
        let pipeline = masked_pipeline(&device).expect("the masked pass builds (dxc, cs_6_2)");
        let r = race_measured(device, Some(pipeline), true, 8, BYTES - 8, 2_000);
        row("masked stores, card owns a 16-bit half per dword", run, &r);
    }
    // The branch's pattern: every card byte has a CPU byte beside it in its
    // half, so the card must land none of it.
    let device = card().expect("a card");
    let pipeline = masked_pipeline(&device).expect("the masked pass builds");
    let r = race_measured(device, Some(pipeline), false, 5, BYTES - 5, 2_000);
    row("masked stores, alternate bytes (all lone bytes: the CPU's)", 0, &r);
}

/// The same on the software adapter, for the variant's logic.
#[test]
#[ignore = "MAX scratch: software adapter"]
fn max_warp_race_masked_pass_measured() {
    let _turn = warp_turn();
    let Some(device) = warp() else { return };
    eprintln!("{HEAD}");
    let Some(pipeline) = masked_pipeline(&device) else {
        eprintln!("no masked pass on the software adapter");
        return;
    };
    let r = race_measured(device, Some(pipeline), true, 8, BYTES - 8, 100);
    row("WARP masked stores, 16-bit halves", 0, &r);
}

/// The pass over 128 pieces of 64 KiB (8 MiB) of title memory opened in
/// place, the card side in the card's memory and the reference in the PC's
/// (as `host::zerocopy` has them): GPU time by timestamps, best of 5.
#[test]
#[ignore = "MAX scratch: the card"]
fn max_card_timing_8mib() {
    const PIECES: usize = 128;
    const ALL: usize = PIECES * BYTES;
    let device = card().expect("a card");
    // SAFETY: an allocation of the test's own.
    let base = unsafe { mem::VirtualAlloc(std::ptr::null(), ALL, mem::MEM_RESERVE | mem::MEM_COMMIT, mem::PAGE_READWRITE) };
    assert!(!base.is_null());
    let heap = crate::inplace::open(&device, crate::inplace::From::Part(base as usize, ALL)).expect("a part opens");
    let title = crate::inplace::place(&device, &heap, 0, ALL as u64).expect("a buffer in it");
    let cas = LandInPlacePipeline::new(&device).expect("the branch's pass");
    let masked = masked_pipeline(&device);
    let flat = pipeline_dxc(&device, &flat_source());
    let per_dword = pipeline_dxc(&device, &variant_source(DWORD_BODY));
    let store4 = pipeline_dxc(&device, &variant_source(STORE4_BODY));
    let mut rig = Rig::new(device.clone());
    let staging = rig.gpu.buffer(ALL);
    let zeros = rig.gpu.buffer(ALL);
    let held = rig.gpu.buffer(ALL);
    let times = rig.gpu.buffer(16);
    let desc = |flags| D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: ALL as u64,
        Height: 1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        Flags: flags,
        ..Default::default()
    };
    let in_vram = |flags| {
        let mut made: Option<ID3D12Resource> = None;
        // SAFETY: plain creation.
        unsafe {
            device
                .CreateCommittedResource(
                    &D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() },
                    D3D12_HEAP_FLAG_NONE,
                    &desc(flags),
                    D3D12_RESOURCE_STATE_COMMON,
                    None,
                    &mut made,
                )
                .unwrap();
        }
        made.unwrap()
    };
    // The card side in the card's memory; a reference there too, to compare.
    let vram = in_vram(D3D12_RESOURCE_FLAG_NONE);
    let held_vram = in_vram(D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS);
    // The pass's bitmap (at 0) and counts (at 2048) in the card's memory, for the last variant.
    let bits_vram = in_vram(D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS);
    let bits_back = rig.gpu.buffer(4096);
    let mut queries: Option<ID3D12QueryHeap> = None;
    // SAFETY: plain creation.
    let (queries, frequency) = unsafe {
        device
            .CreateQueryHeap(&D3D12_QUERY_HEAP_DESC { Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP, Count: 2, NodeMask: 0 }, &mut queries)
            .unwrap();
        (queries.unwrap(), rig.gpu.queue.GetTimestampFrequency().unwrap())
    };
    // SAFETY: live buffers.
    let (card_va, title_va, held_vram_va) =
        unsafe { (vram.GetGPUVirtualAddress(), title.GetGPUVirtualAddress(), held_vram.GetGPUVirtualAddress()) };
    // SAFETY: a live buffer.
    let bits_va = unsafe { bits_vram.GetGPUVirtualAddress() };
    let pieces_with = |ref_gpu: u64| -> Vec<LandPieceDesc> {
        (0..PIECES)
            .map(|k| LandPieceDesc {
                card_gpu: card_va,
                card_offset: (k * BYTES) as u32,
                ref_gpu,
                ref_offset: (k * BYTES) as u32,
                title_gpu: title_va,
                title_offset: (k * BYTES) as u32,
                byte_len: BYTES as u32,
                primary_block: (0x4000_0000u64 >> 16) + k as u64,
                bitmap_bit: k as u32,
                ..Default::default()
            })
            .collect()
    };
    let (pieces_pc, pieces_vram) = (pieces_with(held.va()), pieces_with(held_vram_va));
    // SAFETY: the allocation's bytes; the card is idle when they are used.
    let memory = unsafe { std::slice::from_raw_parts_mut(base.cast::<u8>(), ALL) };
    let value = |d: usize| (d as u32).wrapping_mul(2_654_435_761) | 0x0101_0101;
    type Fill = (&'static str, fn(usize) -> bool);
    let fills: [Fill; 5] = [
        ("every dword (8 MiB)", |_| true),
        ("every dword of 1 piece in 8 (1 MiB, in runs of 64 KiB)", |d| (d / 16384) % 8 == 0),
        ("1 dword of 16 (0.5 MiB)", |d| d % 16 == 0),
        ("1 dword of 256 (32 KiB)", |d| d % 256 == 0),
        ("nothing", |_| false),
    ];
    eprintln!("| pass | dispatch | reference in | changed | GPU ms best of 5 | wall ms best | dwords written | CAS misses | given up | title right |");
    for (what, changed) in fills {
        let mut side = vec![0u8; ALL];
        for (d, w) in side.chunks_exact_mut(4).enumerate() {
            if changed(d) {
                w.copy_from_slice(&value(d).to_le_bytes());
            }
        }
        staging.put(0, &side);
        // SAFETY: an open list; live buffers (buffers promote from common).
        rig.gpu.run(|list| unsafe { list.CopyBufferRegion(&vram, 0, &staging.resource, 0, ALL as u64) });
        // (pass, its pipeline, wide, bytes a thread works on if not looping)
        let passes: [(&str, Option<&LandInPlacePipeline>, bool, u32); 8] = [
            ("branch CAS", Some(&cas), false, 0),
            ("branch CAS", Some(&cas), true, 0),
            ("masked stores", masked.as_ref(), false, 0),
            ("masked stores", masked.as_ref(), true, 0),
            ("masked stores", flat.as_ref(), false, 16),
            ("masked stores, one thread per dword", per_dword.as_ref(), false, 4),
            ("masked stores, 16 B all changed as one store", store4.as_ref(), false, 16),
            ("masked stores, one thread per dword, bitmap and counts in the card's memory", per_dword.as_ref(), false, 4),
        ];
        for (name, pipeline, wide, unit) in passes {
            let is_flat = unit != 0;
            let bits_on_card = name.ends_with("card's memory");
            let Some(pipeline) = pipeline else {
                eprintln!("| {name} | not built |");
                continue;
            };
            for ref_in_vram in [false, true] {
                let pieces = if ref_in_vram { &pieces_vram } else { &pieces_pc };
                let (mut best, mut best_wall) = (f64::MAX, f64::MAX);
                let mut last = None;
                for _ in 0..5 {
                    if ref_in_vram {
                        // SAFETY: an open list; live buffers.
                        rig.gpu.run(|list| unsafe { list.CopyBufferRegion(&held_vram, 0, &zeros.resource, 0, ALL as u64) });
                    } else {
                        held.zero();
                    }
                    memory.fill(0);
                    if bits_on_card {
                        // SAFETY: an open list; live buffers.
                        rig.gpu.run(|list| unsafe { list.CopyBufferRegion(&bits_vram, 0, &zeros.resource, 0, 4096) });
                    }
                    let began = Instant::now();
                    let mut landed = rig.run(|list, _, shared| {
                        let shared = if bits_on_card { [shared[0], bits_va, bits_va + 2048] } else { shared };
                        let [stamps, bitmap, stats] = shared;
                        // SAFETY: an open list; the buffers live until it has run.
                        unsafe {
                            list.EndQuery(&queries, D3D12_QUERY_TYPE_TIMESTAMP, 0);
                            if is_flat {
                                record_flat(list, pipeline, shared, pieces, unit);
                            } else {
                                let left = record_land_pieces(list, pipeline, wide, stamps, bitmap, stats, pieces);
                                assert!(left.is_empty());
                            }
                            list.EndQuery(&queries, D3D12_QUERY_TYPE_TIMESTAMP, 1);
                            list.ResolveQueryData(&queries, D3D12_QUERY_TYPE_TIMESTAMP, 0, 2, &times.resource, 0);
                        }
                    });
                    best_wall = best_wall.min(began.elapsed().as_secs_f64() * 1e3);
                    if bits_on_card {
                        // SAFETY: an open list; live buffers.
                        rig.gpu.run(|list| unsafe { list.CopyBufferRegion(&bits_back.resource, 0, &bits_vram, 0, 4096) });
                        landed.counts = bits_back.words()[512..520].to_vec();
                    }
                    let t = times.get(0, 16);
                    let (t0, t1) =
                        (u64::from_le_bytes(t[..8].try_into().unwrap()), u64::from_le_bytes(t[8..].try_into().unwrap()));
                    best = best.min(t1.saturating_sub(t0) as f64 * 1e3 / frequency as f64);
                    last = Some(landed);
                }
                let landed = last.unwrap();
                let right = memory == &side[..];
                eprintln!(
                    "| {name} | {} | {} | {what} | {best:.3} | {best_wall:.3} | {} | {} | {} | {right} |",
                    if unit == 4 {
                        "256 groups a piece, 1 thread per dword"
                    } else if is_flat {
                        "64 groups a piece, 1 thread per 16 B"
                    } else if wide {
                        "1 group a piece, 256 threads loop"
                    } else {
                        "1 group a piece, 64 threads loop"
                    },
                    if ref_in_vram { "the card's memory" } else { "the PC's memory" },
                    landed.counts[STAT_DWORDS_WRITTEN],
                    landed.counts[STAT_CAS_MISSES],
                    landed.counts[STAT_CAS_EXHAUSTED],
                );
            }
        }
    }
    drop((rig, title, heap, vram, held_vram, bits_vram));
    // SAFETY: our allocation.
    unsafe { mem::VirtualFree(base, 0, mem::MEM_RELEASE) };
}
