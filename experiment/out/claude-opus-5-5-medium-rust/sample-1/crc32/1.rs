#![allow(unsafe_op_in_unsafe_fn)]
#![allow(unused_unsafe)]

use core::arch::wasm32::*;

// ---------- Tables ----------

const fn make_tables() -> [[[u32; 256]; 8]; 2] {
    let mut t = [[0u32; 256]; 32];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 != 0 { (c >> 1) ^ 0xEDB8_8320 } else { c >> 1 };
            k += 1;
        }
        t[0][i] = c;
        i += 1;
    }
    let mut n = 1;
    while n < 32 {
        let mut i = 0;
        while i < 256 {
            let p = t[n - 1][i];
            t[n][i] = (p >> 8) ^ t[0][(p & 255) as usize];
            i += 1;
        }
        n += 1;
    }
    // Entry j is for byte j of a little-endian 64-bit word.
    let mut r = [[[0u32; 256]; 8]; 2];
    let mut j = 0;
    while j < 8 {
        r[0][j] = t[7 - j];
        r[1][j] = t[31 - j];
        j += 1;
    }
    r
}

// [0]: advance by 8 bytes, [1]: advance by 32 bytes.
static TABLES: [[[u32; 256]; 8]; 2] = make_tables();

#[inline(always)]
unsafe fn step<const K: usize>(w: u64) -> u32 {
    let t = TABLES.get_unchecked(K);
    let lo = w as u32;
    let hi = (w >> 32) as u32;
    *t[0].get_unchecked((lo & 255) as usize)
        ^ *t[1].get_unchecked(((lo >> 8) & 255) as usize)
        ^ *t[2].get_unchecked(((lo >> 16) & 255) as usize)
        ^ *t[3].get_unchecked((lo >> 24) as usize)
        ^ *t[4].get_unchecked((hi & 255) as usize)
        ^ *t[5].get_unchecked(((hi >> 8) & 255) as usize)
        ^ *t[6].get_unchecked(((hi >> 16) & 255) as usize)
        ^ *t[7].get_unchecked((hi >> 24) as usize)
}

#[inline(always)]
unsafe fn load64(p: *const u8) -> u64 {
    (p as *const u64).read_unaligned()
}

// Table-driven CRC register update using four interleaved streams.
#[inline(never)]
unsafe fn braid(mut p: *const u8, mut n: usize, mut crc: u32) -> u32 {
    if n >= 64 {
        let mut c0 = crc;
        let mut c1 = 0u32;
        let mut c2 = 0u32;
        let mut c3 = 0u32;
        while n >= 64 {
            c0 = step::<1>(load64(p) ^ c0 as u64);
            c1 = step::<1>(load64(p.add(8)) ^ c1 as u64);
            c2 = step::<1>(load64(p.add(16)) ^ c2 as u64);
            c3 = step::<1>(load64(p.add(24)) ^ c3 as u64);
            p = p.add(32);
            n -= 32;
        }
        crc = step::<0>(load64(p) ^ c0 as u64);
        crc = step::<0>(load64(p.add(8)) ^ (c1 ^ crc) as u64);
        crc = step::<0>(load64(p.add(16)) ^ (c2 ^ crc) as u64);
        crc = step::<0>(load64(p.add(24)) ^ (c3 ^ crc) as u64);
        p = p.add(32);
        n -= 32;
    }
    while n >= 8 {
        crc = step::<0>(load64(p) ^ crc as u64);
        p = p.add(8);
        n -= 8;
    }
    while n > 0 {
        // TABLES[0][7] is the classic one-byte table.
        crc = (crc >> 8)
            ^ *TABLES[0][7].get_unchecked(((crc ^ *p as u32) & 255) as usize);
        p = p.add(1);
        n -= 1;
    }
    crc
}

// ---------- Folding with a sparse multiple of the CRC polynomial ----------
//
// If x^300 = x^(300-a) + x^(300-b) + x^(300-c) + 1 (mod P), then the same holds
// with x replaced by x^(8*S), so leading message bytes can be eliminated by
// XORing them into positions a*S, b*S, c*S and 300*S bytes later.

const fn xpow(n: usize) -> u32 {
    let mut r = 1u32;
    let mut i = 0;
    while i < n {
        r = if r >> 31 != 0 { (r << 1) ^ 0x04C1_1DB7 } else { r << 1 };
        i += 1;
    }
    r
}

const fn valid(t: [usize; 3]) -> bool {
    xpow(300) ^ xpow(300 - t[0]) ^ xpow(300 - t[1]) ^ xpow(300 - t[2]) ^ 1 == 0
}

const TAPS_A: [usize; 3] = [145, 183, 211];
const TAPS_B: [usize; 3] = [89, 117, 155];
const TAPS: [usize; 3] = if valid(TAPS_A) { TAPS_A } else { TAPS_B };
const FOLD_OK: bool = valid(TAPS);

const CHUNK: usize = 16384;
const WIN_BIG: usize = 4800;
const WIN_SMALL: usize = 1200;
const MIN_BIG: usize = 32768;
const MIN_SMALL: usize = 3072;

#[repr(C, align(16))]
struct Aligned<const N: usize>([u8; N]);

static mut BUF: Aligned<{ WIN_BIG + CHUNK }> = Aligned([0; WIN_BIG + CHUNK]);
static mut OUT_BIG: Aligned<WIN_BIG> = Aligned([0; WIN_BIG]);
static mut OUT_SMALL: Aligned<WIN_SMALL> = Aligned([0; WIN_SMALL]);

#[inline(always)]
unsafe fn one<const S: usize>(src: *const u8, hist: *const u8, out: *mut u8, t: usize) {
    let h = hist.add(t);
    let d = v128_load(src.add(t) as *const v128);
    let a = v128_load(h.sub(TAPS[0] * S) as *const v128);
    let b = v128_load(h.sub(TAPS[1] * S) as *const v128);
    let c = v128_load(h.sub(TAPS[2] * S) as *const v128);
    let e = v128_load(h.sub(300 * S) as *const v128);
    let r = v128_xor(v128_xor(v128_xor(d, a), v128_xor(b, c)), e);
    v128_store(out.add(t) as *mut v128, r);
}

// c must be a multiple of 16.
#[inline(always)]
unsafe fn run<const S: usize>(src: *const u8, hist: *const u8, out: *mut u8, c: usize) {
    let mut t = 0usize;
    while t + 64 <= c {
        one::<S>(src, hist, out, t);
        one::<S>(src, hist, out, t + 16);
        one::<S>(src, hist, out, t + 32);
        one::<S>(src, hist, out, t + 48);
        t += 64;
    }
    while t < c {
        one::<S>(src, hist, out, t);
        t += 16;
    }
}

// Eliminates the first m bytes (a multiple of 16) of src, and writes the
// equivalent 300*S bytes that replace src[m .. m + 300*S] to out.
#[inline(never)]
unsafe fn fold<const S: usize>(src: *const u8, m: usize, state: u32, out: *mut u8) {
    let w = 300 * S;
    let buf = &raw mut BUF as *mut u8;
    core::ptr::write_bytes(buf, 0, w);
    // This slot only feeds message position 0, which injects the initial state.
    (buf as *mut u32).write(state);
    let cur = buf.add(w);
    let mut pos = 0usize;
    while pos < m {
        let left = m - pos;
        let c = if left < CHUNK { left } else { CHUNK };
        run::<S>(src.add(pos), cur, cur, c);
        core::ptr::copy(buf.add(c), buf, w);
        pos += c;
    }
    core::ptr::write_bytes(cur, 0, w);
    run::<S>(src.add(m), cur, out, w);
}

unsafe fn update_small(p: *const u8, n: usize, state: u32) -> u32 {
    if FOLD_OK && n >= MIN_SMALL {
        let m = (n - WIN_SMALL) & !15;
        let out = &raw mut OUT_SMALL as *mut u8;
        fold::<4>(p, m, state, out);
        let s = braid(out, WIN_SMALL, 0);
        let done = m + WIN_SMALL;
        braid(p.add(done), n - done, s)
    } else {
        braid(p, n, state)
    }
}

unsafe fn update(p: *const u8, n: usize, state: u32) -> u32 {
    if FOLD_OK && n >= MIN_BIG {
        let m = (n - WIN_BIG) & !15;
        let out = &raw mut OUT_BIG as *mut u8;
        fold::<16>(p, m, state, out);
        let s = update_small(out, WIN_BIG, 0);
        let done = m + WIN_BIG;
        braid(p.add(done), n - done, s)
    } else {
        update_small(p, n, state)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn crc32(p0: *const u8, len0: usize) -> i64 {
    if len0 == 0 {
        return 0;
    }
    let r = update(p0, len0, 0xFFFF_FFFF);
    (!r) as i64
}