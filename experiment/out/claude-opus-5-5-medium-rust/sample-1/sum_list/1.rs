#![no_std]

extern crate std;

use core::arch::wasm32::*;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sum_list(p0: *const i64, len0: usize) -> i64 {
    unsafe {
        let mut p = p0;
        let mut n = len0;
        let mut a = i64x2_splat(0);
        let mut b = i64x2_splat(0);
        let mut c = i64x2_splat(0);
        let mut d = i64x2_splat(0);
        while n >= 16 {
            let q = p as *const v128;
            a = i64x2_add(a, v128_load(q));
            b = i64x2_add(b, v128_load(q.add(1)));
            c = i64x2_add(c, v128_load(q.add(2)));
            d = i64x2_add(d, v128_load(q.add(3)));
            a = i64x2_add(a, v128_load(q.add(4)));
            b = i64x2_add(b, v128_load(q.add(5)));
            c = i64x2_add(c, v128_load(q.add(6)));
            d = i64x2_add(d, v128_load(q.add(7)));
            p = p.add(16);
            n -= 16;
        }
        while n >= 2 {
            a = i64x2_add(a, v128_load(p as *const v128));
            p = p.add(2);
            n -= 2;
        }
        let s = i64x2_add(i64x2_add(a, b), i64x2_add(c, d));
        let mut r = i64x2_extract_lane::<0>(s).wrapping_add(i64x2_extract_lane::<1>(s));
        if n != 0 {
            r = r.wrapping_add(*p);
        }
        r
    }
}