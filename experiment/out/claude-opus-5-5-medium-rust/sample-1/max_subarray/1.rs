use core::arch::wasm32::*;

const MAX_SEG: usize = 128;
const BIAS: i64 = 1 << 23;

#[inline]
#[target_feature(enable = "simd128")]
unsafe fn solve(a: *const i64, n: usize) -> i64 {
    unsafe {
        let mut best = i64::MIN;
        // Best sum of a run ending just before index i (or 0 at the start).
        let mut cur: i64 = 0;
        let mut i = 0usize;

        // Fast path: four consecutive segments are processed in 32-bit lanes.
        // It is valid while all values of the block are in [-2^23, 2^23).
        while n - i >= 32 {
            let seg = core::cmp::min(MAX_SEG, (n - i) / 4) & !1;
            let pa = a.add(i);
            let pb = pa.add(seg);
            let pc = pb.add(seg);
            let pd = pc.add(seg);

            let zero = i32x4_splat(0);
            let bias = i64x2_splat(BIAS);
            let mut acc = zero;
            let mut c = zero;
            let mut b = i32x4_splat(i32::MIN);
            let mut s = zero;
            let mut m = i32x4_splat(i32::MIN);

            let mut k = 0usize;
            while k < seg {
                let va = v128_load(pa.add(k) as *const v128);
                let vb = v128_load(pb.add(k) as *const v128);
                let vc = v128_load(pc.add(k) as *const v128);
                let vd = v128_load(pd.add(k) as *const v128);

                let o1 = v128_or(i64x2_add(va, bias), i64x2_add(vb, bias));
                let o2 = v128_or(i64x2_add(vc, bias), i64x2_add(vd, bias));
                acc = v128_or(acc, v128_or(o1, o2));

                let ab = i32x4_shuffle::<0, 2, 4, 6>(va, vb);
                let cd = i32x4_shuffle::<0, 2, 4, 6>(vc, vd);
                let x0 = i32x4_shuffle::<0, 2, 4, 6>(ab, cd);
                let x1 = i32x4_shuffle::<1, 3, 5, 7>(ab, cd);

                c = i32x4_add(i32x4_max(c, zero), x0);
                b = i32x4_max(b, c);
                s = i32x4_add(s, x0);
                m = i32x4_max(m, s);

                c = i32x4_add(i32x4_max(c, zero), x1);
                b = i32x4_max(b, c);
                s = i32x4_add(s, x1);
                m = i32x4_max(m, s);

                k += 2;
            }

            if v128_any_true(v128_and(acc, i64x2_splat(!(2 * BIAS - 1)))) {
                break;
            }

            let mut ca = [0i32; 4];
            let mut ba = [0i32; 4];
            let mut sa = [0i32; 4];
            let mut ma = [0i32; 4];
            v128_store(ca.as_mut_ptr() as *mut v128, c);
            v128_store(ba.as_mut_ptr() as *mut v128, b);
            v128_store(sa.as_mut_ptr() as *mut v128, s);
            v128_store(ma.as_mut_ptr() as *mut v128, m);
            for j in 0..4 {
                let base = cur.max(0);
                best = best
                    .max(ba[j] as i64)
                    .max(base.wrapping_add(ma[j] as i64));
                cur = (ca[j] as i64).max(base.wrapping_add(sa[j] as i64));
            }
            i += seg * 4;
        }

        // Remainder: scan from both ends towards the middle.
        let rem = n - i;
        let half = rem / 2;
        let mut l = cur;
        let mut r: i64 = 0;
        let mut bl = best;
        let mut br = i64::MIN;
        let mut lo = a.wrapping_add(i);
        let mut hi = a.wrapping_add(n);
        for _ in 0..half {
            hi = hi.wrapping_sub(1);
            l = l.max(0).wrapping_add(*lo);
            r = r.max(0).wrapping_add(*hi);
            bl = bl.max(l);
            br = br.max(r);
            lo = lo.wrapping_add(1);
        }
        if rem & 1 == 1 {
            l = l.max(0).wrapping_add(*lo);
            bl = bl.max(l);
        }
        best = bl.max(br);
        if l > 0 && r > 0 {
            best = best.max(l.wrapping_add(r));
        }
        best
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn max_subarray(p0: *const i64, len0: usize) -> i64 {
    if len0 == 0 {
        return 0;
    }
    unsafe { solve(p0, len0) }
}