use std::ptr;

/// Sorts 4 elements from `s` into `d` using only adjacent compare-exchanges,
/// so the number of swaps equals the number of inversions.
#[inline(always)]
unsafe fn sort4(s: *const i64, d: *mut i64) -> i64 {
    unsafe {
        #[inline(always)]
        fn cs(a: &mut i64, b: &mut i64, c: &mut i64) {
            let (x, y) = (*a, *b);
            let t = y < x;
            *a = if t { y } else { x };
            *b = if t { x } else { y };
            *c += t as i64;
        }
        let mut a = *s;
        let mut b = *s.add(1);
        let mut e = *s.add(2);
        let mut f = *s.add(3);
        let mut c = 0i64;
        cs(&mut a, &mut b, &mut c);
        cs(&mut e, &mut f, &mut c);
        cs(&mut b, &mut e, &mut c);
        cs(&mut a, &mut b, &mut c);
        cs(&mut e, &mut f, &mut c);
        cs(&mut b, &mut e, &mut c);
        *d = a;
        *d.add(1) = b;
        *d.add(2) = e;
        *d.add(3) = f;
        c
    }
}

/// Emits `s` elements from the front and `s` from the back of the merge of
/// left (pl0, la) and right (pr0, lb) into out[0..la+lb].
/// Requires 1 <= s <= min(la, lb). `lback` is the number of left elements
/// already placed after this window.
/// Returns (right taken at front, right taken at back, inversions).
#[inline(always)]
unsafe fn bimerge(
    pl0: *const i64,
    la: usize,
    pr0: *const i64,
    lb: usize,
    out: *mut i64,
    s: usize,
    lback: usize,
) -> (usize, usize, i64) {
    unsafe {
        let mut pl = pl0;
        let mut pr = pr0;
        let ql0 = pl0.wrapping_add(la).wrapping_sub(1);
        let qr0 = pr0.wrapping_add(lb).wrapping_sub(1);
        let mut ql = ql0;
        let mut qr = qr0;
        let mut of = out;
        let mut ob = out.wrapping_add(la + lb).wrapping_sub(1);
        let mut accf = 0i64;
        let mut accb = 0i64;
        let mut k = s;
        while k != 0 {
            accf = accf.wrapping_add(pr as usize as i64);
            let x = *pl;
            let y = *pr;
            let t = y < x;
            *of = if t { y } else { x };
            pr = pr.wrapping_add(t as usize);
            pl = pl.wrapping_add(!t as usize);
            of = of.wrapping_add(1);

            accb = accb.wrapping_add(qr as usize as i64);
            let x = *ql;
            let y = *qr;
            let t = y >= x;
            *ob = if t { y } else { x };
            qr = qr.wrapping_sub(t as usize);
            ql = ql.wrapping_sub(!t as usize);
            ob = ob.wrapping_sub(1);

            k -= 1;
        }
        let jf = ((pr as usize).wrapping_sub(pr0 as usize)) >> 3;
        let jb = ((qr0 as usize).wrapping_sub(qr as usize)) >> 3;
        let si = s as i64;
        // Sums, over the steps, of the right elements taken before each step.
        let sf = accf.wrapping_sub(si.wrapping_mul(pr0 as usize as i64)) >> 3;
        let sb = si.wrapping_mul(qr0 as usize as i64).wrapping_sub(accb) >> 3;
        let f = jf as i64;
        let b = jb as i64;
        let lbk = lback as i64;
        let cf = f * (la as i64 + lbk) + f * (f - 1) / 2 - f * (si - 1) + sf;
        let cb = b * lbk + b * (si - 1) - sb - b * (b - 1) / 2;
        (jf, jb, cf + cb)
    }
}

unsafe fn merge(
    mut pl: *const i64,
    mut la: usize,
    mut pr: *const i64,
    mut lb: usize,
    mut out: *mut i64,
) -> i64 {
    unsafe {
        let mut count = 0i64;
        let mut lback = 0usize;
        loop {
            let s = if la < lb { la } else { lb };
            if s == 0 {
                break;
            }
            let (jf, jb, c) = bimerge(pl, la, pr, lb, out, s, lback);
            count += c;
            pl = pl.wrapping_add(s - jf);
            pr = pr.wrapping_add(jf);
            la -= (s - jf) + (s - jb);
            lb -= jf + jb;
            lback += s - jb;
            out = out.wrapping_add(s);
        }
        if la != 0 {
            ptr::copy_nonoverlapping(pl, out, la);
        } else if lb != 0 {
            ptr::copy_nonoverlapping(pr, out, lb);
            count += lb as i64 * lback as i64;
        }
        count
    }
}

/// Sorts src[0..n] into a[0..n] using b[0..n] as scratch; returns inversions.
unsafe fn rec(src: *const i64, a: *mut i64, b: *mut i64, n: usize) -> i64 {
    unsafe {
        if n == 8 {
            let c = sort4(src, b) + sort4(src.add(4), b.add(4));
            let (_, _, m) = bimerge(b, 4, b.add(4), 4, a, 4, 0);
            return c + m;
        }
        if n <= 4 {
            if n == 4 {
                return sort4(src, a);
            }
            let mut c = 0i64;
            let mut i = 0;
            while i < n {
                let v = *src.add(i);
                let mut j = i;
                while j > 0 && *a.add(j - 1) > v {
                    *a.add(j) = *a.add(j - 1);
                    j -= 1;
                }
                *a.add(j) = v;
                c += (i - j) as i64;
                i += 1;
            }
            return c;
        }
        // Largest power of two strictly below n.
        let h = 1usize << (usize::BITS - 1 - (n - 1).leading_zeros());
        let r = n - h;
        let c = rec(src, b, a, h) + rec(src.add(h), b.add(h), a.add(h), r);
        if *b.add(h - 1) <= *b.add(h) {
            ptr::copy_nonoverlapping(b, a, n);
            return c;
        }
        if *b.add(n - 1) < *b {
            ptr::copy_nonoverlapping(b.add(h), a, r);
            ptr::copy_nonoverlapping(b, a.add(r), h);
            return c + h as i64 * r as i64;
        }
        c + merge(b, h, b.add(h), r, a)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn inversions(p0: *const i64, len0: usize) -> i64 {
    unsafe {
        if len0 < 2 {
            return 0;
        }
        let mut buf: Vec<i64> = Vec::with_capacity(len0 * 2);
        let a = buf.as_mut_ptr();
        let b = a.add(len0);
        rec(p0, a, b, len0)
    }
}