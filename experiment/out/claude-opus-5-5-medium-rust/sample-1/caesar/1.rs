#![allow(unsafe_op_in_unsafe_fn)]

#[cfg(target_arch = "wasm32")]
use core::arch::wasm32::*;

#[inline(always)]
fn shift_byte(b: u8, s: u8) -> u8 {
    let case = b & 0x20;
    let l = (b | 0x20).wrapping_sub(b'a');
    if l < 26 {
        let mut x = l + s;
        if x >= 26 {
            x -= 26;
        }
        (x + b'A') | case
    } else {
        b
    }
}

#[cfg(target_arch = "wasm32")]
#[inline(always)]
unsafe fn shift_vec(v: v128, s: v128, wrap: v128) -> v128 {
    // l = letter index 0..25 for letters, >= 26 (unsigned) otherwise
    let l = u8x16_sub(v128_or(v, u8x16_splat(0x20)), u8x16_splat(b'a'));
    let is_letter = u8x16_lt(l, u8x16_splat(26));
    // l >= 26 - s means the shifted letter wraps around
    let wraps = u8x16_ge(l, wrap);
    let delta = u8x16_sub(s, v128_and(wraps, u8x16_splat(26)));
    u8x16_add(v, v128_and(delta, is_letter))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn caesar(p0: *mut u8, len0: usize, n1: i64) -> i64 {
    let s = n1.rem_euclid(26) as u8;
    if s == 0 || len0 == 0 {
        return 0;
    }
    let mut i = 0usize;

    #[cfg(target_arch = "wasm32")]
    {
        let sv = u8x16_splat(s);
        let wrap = u8x16_splat(26 - s);
        while len0 - i >= 64 {
            let p = p0.add(i) as *mut v128;
            let a = shift_vec(v128_load(p), sv, wrap);
            let b = shift_vec(v128_load(p.add(1)), sv, wrap);
            let c = shift_vec(v128_load(p.add(2)), sv, wrap);
            let d = shift_vec(v128_load(p.add(3)), sv, wrap);
            v128_store(p, a);
            v128_store(p.add(1), b);
            v128_store(p.add(2), c);
            v128_store(p.add(3), d);
            i += 64;
        }
        while len0 - i >= 16 {
            let p = p0.add(i) as *mut v128;
            v128_store(p, shift_vec(v128_load(p), sv, wrap));
            i += 16;
        }
    }

    while i < len0 {
        let p = p0.add(i);
        *p = shift_byte(*p, s);
        i += 1;
    }
    0
}