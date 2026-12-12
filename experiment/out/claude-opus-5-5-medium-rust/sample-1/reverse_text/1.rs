#![allow(unsafe_op_in_unsafe_fn)]

#[cfg(target_arch = "wasm32")]
use core::arch::wasm32::*;

#[cfg(target_arch = "wasm32")]
#[inline(always)]
unsafe fn rev16(v: v128) -> v128 {
    i8x16_shuffle::<15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0>(v, v)
}

#[unsafe(no_mangle)]
#[target_feature(enable = "simd128")]
pub unsafe extern "C" fn reverse_text(p0: *mut u8, len0: usize) -> i64 {
    if len0 < 2 {
        return 0;
    }
    let mut lo = p0;
    let mut n = len0;

    // Invariant: the bytes still to be reversed are lo..lo+n.
    while n >= 64 {
        let hi = lo.add(n - 32);
        let a0 = v128_load(lo as *const v128);
        let a1 = v128_load(lo.add(16) as *const v128);
        let b0 = v128_load(hi as *const v128);
        let b1 = v128_load(hi.add(16) as *const v128);
        v128_store(lo as *mut v128, rev16(b1));
        v128_store(lo.add(16) as *mut v128, rev16(b0));
        v128_store(hi as *mut v128, rev16(a1));
        v128_store(hi.add(16) as *mut v128, rev16(a0));
        lo = lo.add(32);
        n -= 64;
    }

    if n >= 32 {
        let hi = lo.add(n - 16);
        let a = v128_load(lo as *const v128);
        let b = v128_load(hi as *const v128);
        v128_store(lo as *mut v128, rev16(b));
        v128_store(hi as *mut v128, rev16(a));
        lo = lo.add(16);
        n -= 32;
    }

    // Remaining n < 32. Both loads happen before both stores, so the
    // two blocks may overlap: overlapping bytes get the same values.
    if n >= 16 {
        let hi = lo.add(n - 16);
        let a = v128_load(lo as *const v128);
        let b = v128_load(hi as *const v128);
        v128_store(lo as *mut v128, rev16(b));
        v128_store(hi as *mut v128, rev16(a));
    } else if n >= 8 {
        let hi = lo.add(n - 8);
        let a = (lo as *const u64).read_unaligned();
        let b = (hi as *const u64).read_unaligned();
        (lo as *mut u64).write_unaligned(b.swap_bytes());
        (hi as *mut u64).write_unaligned(a.swap_bytes());
    } else if n >= 4 {
        let hi = lo.add(n - 4);
        let a = (lo as *const u32).read_unaligned();
        let b = (hi as *const u32).read_unaligned();
        (lo as *mut u32).write_unaligned(b.swap_bytes());
        (hi as *mut u32).write_unaligned(a.swap_bytes());
    } else if n >= 2 {
        let hi = lo.add(n - 1);
        let a = *lo;
        let b = *hi;
        *lo = b;
        *hi = a;
    }
    0
}