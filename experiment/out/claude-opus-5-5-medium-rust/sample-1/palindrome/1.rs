#![allow(unused_unsafe)]

use core::arch::wasm32::*;

// Lowercased byte for letters and digits, 0 for everything else.
static NORM: [u8; 256] = {
    let mut t = [0u8; 256];
    let mut i = 0usize;
    while i < 256 {
        let c = i as u8;
        if c.is_ascii_alphanumeric() {
            t[i] = c.to_ascii_lowercase();
        }
        i += 1;
    }
    t
};

#[target_feature(enable = "simd128")]
unsafe fn run(p: *const u8, len: usize) -> i64 {
    unsafe {
        let mut l = p;
        // One past the last unprocessed byte.
        let mut r = p.wrapping_add(len);
        // Unprocessed byte count; may become negative when the sides cross.
        let mut n = len as isize;

        while n >= 16 {
            let a = v128_load(l as *const v128);
            let b0 = v128_load(r.wrapping_sub(16) as *const v128);
            let b = i8x16_shuffle::<15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0>(b0, b0);

            let case = u8x16_splat(0x20);
            let la = v128_or(a, case);
            let lb = v128_or(b, case);

            let ca = u8x16_splat(b'a');
            let c0 = u8x16_splat(b'0');
            let c26 = u8x16_splat(26);
            let c10 = u8x16_splat(10);

            let va = v128_or(
                u8x16_lt(u8x16_sub(la, ca), c26),
                u8x16_lt(u8x16_sub(a, c0), c10),
            );
            let vb = v128_or(
                u8x16_lt(u8x16_sub(lb, ca), c26),
                u8x16_lt(u8x16_sub(b, c0), c10),
            );
            let eq = i8x16_eq(la, lb);

            if i8x16_all_true(v128_and(va, vb)) {
                if !i8x16_all_true(eq) {
                    return 0;
                }
                l = l.wrapping_add(16);
                r = r.wrapping_sub(16);
                n -= 32;
                continue;
            }

            // Bits set where the byte is ignored.
            let ma = (i8x16_bitmask(va) as u32) ^ 0xFFFF;
            let mb = (i8x16_bitmask(vb) as u32) ^ 0xFFFF;
            // Common run of relevant bytes; below 16 here.
            let k = (ma | mb).trailing_zeros();
            let ne = (i8x16_bitmask(eq) as u32) ^ 0xFFFF;
            if ne & ((1u32 << k) - 1) != 0 {
                return 0;
            }
            // Consume the run and any ignored bytes directly after it.
            let sa = (k + (!(ma >> k)).trailing_zeros()) as usize;
            let sb = (k + (!(mb >> k)).trailing_zeros()) as usize;
            l = l.wrapping_add(sa);
            r = r.wrapping_sub(sb);
            n -= (sa + sb) as isize;
        }

        while n > 1 {
            let x = NORM[*l as usize];
            let y = NORM[*r.wrapping_sub(1) as usize];
            if x == y {
                l = l.wrapping_add(1);
                r = r.wrapping_sub(1);
                n -= 2;
            } else if x == 0 {
                l = l.wrapping_add(1);
                n -= 1;
            } else if y == 0 {
                r = r.wrapping_sub(1);
                n -= 1;
            } else {
                return 0;
            }
        }
        1
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn palindrome(p0: *const u8, len0: usize) -> i64 {
    unsafe { run(p0, len0) }
}