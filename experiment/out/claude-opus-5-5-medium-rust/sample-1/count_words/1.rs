#![allow(unused_unsafe)]

use core::arch::wasm32::*;

#[inline]
#[target_feature(enable = "simd128")]
unsafe fn classify(p: *const u8) -> v128 {
    unsafe {
        let x = v128_load(p as *const v128);
        v128_or(
            i8x16_eq(x, i8x16_splat(32)),
            v128_or(i8x16_eq(x, i8x16_splat(9)), i8x16_eq(x, i8x16_splat(10))),
        )
    }
}

// Lanes are -1 where a word starts: not a separator, and preceded by one.
#[inline]
#[target_feature(enable = "simd128")]
unsafe fn starts(prev: v128, cur: v128) -> v128 {
    let before = i8x16_shuffle::<15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30>(
        prev, cur,
    );
    v128_andnot(before, cur)
}

#[inline]
#[target_feature(enable = "simd128")]
unsafe fn hsum(acc: v128) -> i64 {
    let s = u32x4_extadd_pairwise_u16x8(u16x8_extadd_pairwise_u8x16(acc));
    let s = i32x4_add(s, i32x4_shuffle::<2, 3, 0, 1>(s, s));
    (i32x4_extract_lane::<0>(s) + i32x4_extract_lane::<1>(s)) as i64
}

#[unsafe(no_mangle)]
#[target_feature(enable = "simd128")]
pub unsafe extern "C" fn count_words(p0: *const u8, len0: usize) -> i64 {
    unsafe {
        let mut p = p0;
        let mut n = len0;
        let mut total: i64 = 0;
        let mut prev_sep = true;

        if n >= 16 {
            let mut prev = i8x16_splat(-1);

            while n >= 64 {
                // Each block adds at most 4 per byte lane, so 63 blocks fit in u8.
                let blocks = (n / 64).min(63);
                n -= blocks * 64;
                let end = p.add(blocks * 64);
                let mut acc = i8x16_splat(0);
                while p != end {
                    let a = classify(p);
                    let b = classify(p.add(16));
                    let c = classify(p.add(32));
                    let d = classify(p.add(48));
                    let s0 = i8x16_add(starts(prev, a), starts(a, b));
                    let s1 = i8x16_add(starts(b, c), starts(c, d));
                    acc = i8x16_sub(acc, i8x16_add(s0, s1));
                    prev = d;
                    p = p.add(64);
                }
                total += hsum(acc);
            }

            let mut acc = i8x16_splat(0);
            while n >= 16 {
                let a = classify(p);
                acc = i8x16_sub(acc, starts(prev, a));
                prev = a;
                p = p.add(16);
                n -= 16;
            }
            total += hsum(acc);
            prev_sep = i8x16_extract_lane::<15>(prev) != 0;
        }

        while n > 0 {
            let c = *p;
            let sep = (c == 32) | (c == 9) | (c == 10);
            total += (prev_sep & !sep) as i64;
            prev_sep = sep;
            p = p.add(1);
            n -= 1;
        }
        total
    }
}