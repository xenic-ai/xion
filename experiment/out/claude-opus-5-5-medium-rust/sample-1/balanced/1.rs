use core::arch::wasm32::*;
use core::mem::MaybeUninit;

const LOCAL_CAP: usize = 1024;

/// Marks (0xFF) every byte that is one of ( ) [ ] { }.
#[inline(always)]
unsafe fn classify(p: *const u8) -> v128 {
    unsafe {
        let v = v128_load(p as *const v128);
        let low = v128_or(v, u8x16_splat(0x20));
        let round = u8x16_eq(v128_and(v, u8x16_splat(0xFE)), u8x16_splat(0x28));
        let open = u8x16_eq(low, u8x16_splat(0x7B));
        let close = u8x16_eq(low, u8x16_splat(0x7D));
        v128_or(round, v128_or(open, close))
    }
}

/// Processes the brackets of one block; returns false on a mismatch.
/// st[0] is a sentinel 0 that matches no bracket kind (kinds are 1, 2, 3).
#[inline(always)]
unsafe fn run(p: *const u8, mut m: u64, st: *mut u8, sp: &mut usize) -> bool {
    unsafe {
        let mut s = *sp;
        while m != 0 {
            let c = *p.add(m.trailing_zeros() as usize) as u32;
            m &= m - 1;
            let kind = c >> 5;
            let close = ((c + 1) >> 1) & 1;
            let top = *st.add(s - 1) as u32;
            if (top ^ kind) & 0u32.wrapping_sub(close) != 0 {
                return false;
            }
            // For a closing bracket this writes above the top, which is harmless.
            *st.add(s) = kind as u8;
            s = s.wrapping_add(1).wrapping_sub((close as usize) << 1);
        }
        *sp = s;
        true
    }
}

#[cold]
#[inline(never)]
unsafe fn grow(old: *const u8, used: usize, new_cap: usize) -> Vec<u8> {
    unsafe {
        let mut v: Vec<u8> = Vec::with_capacity(new_cap);
        core::ptr::copy_nonoverlapping(old, v.as_mut_ptr(), used);
        v
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn balanced(p0: *const u8, len0: usize) -> i64 {
    unsafe {
        let mut local: [MaybeUninit<u8>; LOCAL_CAP] = [const { MaybeUninit::uninit() }; LOCAL_CAP];
        let mut heap: Vec<u8> = Vec::new();
        let mut st: *mut u8 = local.as_mut_ptr() as *mut u8;
        let mut cap = LOCAL_CAP;
        *st = 0;
        let mut sp: usize = 1;

        let mut i: usize = 0;
        while i < len0 {
            let p = p0.add(i);
            let rem = len0 - i;
            let m: u64;
            if rem >= 64 {
                let a = classify(p);
                let b = classify(p.add(16));
                let c = classify(p.add(32));
                let d = classify(p.add(48));
                if !v128_any_true(v128_or(v128_or(a, b), v128_or(c, d))) {
                    i += 64;
                    continue;
                }
                m = (u8x16_bitmask(a) as u64)
                    | ((u8x16_bitmask(b) as u64) << 16)
                    | ((u8x16_bitmask(c) as u64) << 32)
                    | ((u8x16_bitmask(d) as u64) << 48);
            } else {
                // The text is 16-byte aligned, so an aligned 16-byte load that
                // starts inside it never leaves the memory page.
                let mut t: u64 = 0;
                let mut k = 0usize;
                while k < rem {
                    t |= (u8x16_bitmask(classify(p.add(k))) as u64) << k;
                    k += 16;
                }
                m = t & ((1u64 << rem) - 1);
            }

            if sp + 64 > cap {
                // More open brackets than bytes left: cannot be balanced.
                if sp - 1 > rem {
                    return 0;
                }
                cap *= 2;
                let n = grow(st, sp, cap);
                heap = n;
                st = heap.as_mut_ptr();
            }

            if !run(p, m, st, &mut sp) {
                return 0;
            }
            i += 64;
        }
        drop(heap);
        (sp == 1) as i64
    }
}