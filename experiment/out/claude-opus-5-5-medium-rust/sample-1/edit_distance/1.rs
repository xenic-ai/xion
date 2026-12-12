#![allow(unsafe_op_in_unsafe_fn)]

use core::arch::wasm32::*;

// Myers/Hyyro bit-parallel edit distance. The pattern is cut into strips of up
// to 8 words, and every word of a strip is processed one column behind the word
// above it, so all words of a strip can be updated independently with SIMD.
// Only the diagonals that can contain an optimal path are computed.

#[target_feature(enable = "simd128")]
unsafe fn strip<const V: usize>(
    peq: *const u8,
    txt: *const u32,
    hp: *mut u64,
    hn: *mut u64,
    cs: usize,
    ce: usize,
    pad0: u64,
    pad1: u64,
) {
    let lag = 2 * V - 1;
    let ones = u64x2_splat(!0);
    let mut pv = [ones; V];
    let mut mv = [u64x2_splat(0); V];
    let mut ph = [u64x2_splat(0); V];
    let mut mh = [u64x2_splat(0); V];
    pv[0] = u64x2(!pad0, !pad1);

    macro_rules! step {
        ($t:expr, $j:expr) => {{
            let t: *const u32 = $t;
            let mut cp = v128_load64_splat(hp.add($j) as *const u64);
            let mut cn = v128_load64_splat(hn.add($j) as *const u64);
            let mut v = 0;
            while v < V {
                let k = 2 * v;
                let e0 = peq.add(*t.sub(k) as usize + k * 8) as *const u64;
                let e1 = peq.add(*t.sub(k + 1) as usize + k * 8 + 8) as *const u64;
                let eq = v128_load64_lane::<1>(v128_load64_zero(e0), e1);
                let op = ph[v];
                let on = mh[v];
                let hip = u64x2_shr(i64x2_shuffle::<1, 2>(cp, op), 63);
                let hin = u64x2_shr(i64x2_shuffle::<1, 2>(cn, on), 63);
                cp = op;
                cn = on;
                let p = pv[v];
                let m = mv[v];
                let xv = v128_or(eq, m);
                let eq2 = v128_or(eq, hin);
                let xh = v128_or(v128_xor(i64x2_add(v128_and(eq2, p), p), p), eq2);
                let nph = v128_or(m, v128_not(v128_or(xh, p)));
                let nmh = v128_and(p, xh);
                ph[v] = nph;
                mh[v] = nmh;
                let phs = v128_or(i64x2_add(nph, nph), hip);
                let mhs = v128_or(i64x2_add(nmh, nmh), hin);
                pv[v] = v128_or(mhs, v128_not(v128_or(xv, phs)));
                mv[v] = v128_and(phs, xv);
                v += 1;
            }
        }};
    }

    // Warm-up: lanes that have not reached column cs yet see the "before start"
    // symbol (id 1), which leaves their state unchanged.
    let mut tmp = [64u32; 16];
    for i in 0..lag {
        tmp[7 + i] = *txt.add(cs + i);
    }
    let tp = tmp.as_ptr();
    for s in 0..lag {
        step!(tp.add(7 + s), cs + s);
    }
    let mut j = cs + lag;
    let end = ce + lag;
    while j < end {
        step!(txt.add(j), j);
        v128_store64_lane::<1>(ph[V - 1], hp.add(j - lag));
        v128_store64_lane::<1>(mh[V - 1], hn.add(j - lag));
        j += 1;
    }
}

// Upper bound on the distance using diagonals -p ..= (n-m)+p; exact if an
// optimal path stays inside them.
unsafe fn banded(
    pat: &[u32],
    txt: &[u32],
    n: usize,
    peq: &mut [u64],
    hp: &mut [u64],
    hn: &mut [u64],
    p: usize,
) -> i64 {
    let m = pat.len();
    let d = n - m;
    hp.fill(1u64 << 63);
    hn.fill(0);

    let vecs = m.div_ceil(128);
    let t = vecs * 128 - m;
    let mut vcount = vecs % 4;
    if vcount == 0 {
        vcount = 4;
    }
    let mut pad = t;
    let mut r0 = 0usize;
    let mut cs = 0usize;
    let mut score = 0i64;
    loop {
        let r1 = r0 + vcount * 128 - pad;
        let ce = n.min(r1 + d + p);
        let rows = &pat[r0..r1];
        for (i, &c) in rows.iter().enumerate() {
            let q = i + pad;
            peq[c as usize * 8 + (q >> 6)] |= 1u64 << (q & 63);
        }
        let (pad0, pad1) = if pad < 64 {
            ((1u64 << pad) - 1, 0)
        } else {
            (!0u64, (1u64 << (pad - 64)) - 1)
        };
        peq[8] = pad0;
        peq[9] = pad1;

        let pp = peq.as_ptr() as *const u8;
        let tp = txt.as_ptr();
        let a = hp.as_mut_ptr();
        let b = hn.as_mut_ptr();
        match vcount {
            1 => strip::<1>(pp, tp, a, b, cs, ce, pad0, pad1),
            2 => strip::<2>(pp, tp, a, b, cs, ce, pad0, pad1),
            3 => strip::<3>(pp, tp, a, b, cs, ce, pad0, pad1),
            _ => strip::<4>(pp, tp, a, b, cs, ce, pad0, pad1),
        }

        for (i, &c) in rows.iter().enumerate() {
            peq[c as usize * 8 + ((i + pad) >> 6)] = 0;
        }
        peq[8] = 0;
        peq[9] = 0;

        score += (r1 - r0) as i64;
        let last = r1 == m;
        let next = if last { n } else { cs.max(r1.saturating_sub(p)) };
        for (x, y) in hp[cs..next].iter().zip(hn[cs..next].iter()) {
            score += (*x >> 63) as i64 - (*y >> 63) as i64;
        }
        if last {
            return score;
        }
        cs = next;
        r0 = r1;
        pad = 0;
        vcount = 4;
    }
}

// pat: symbol ids (>= 2). txt: symbol ids * 64 (0 = not in pattern), followed
// by 8 padding entries.
unsafe fn core_distance(pat: &[u32], txt: &[u32], nsym: usize) -> i64 {
    let m = pat.len();
    let n = txt.len() - 8;
    let mut peq = vec![0u64; nsym * 8];
    let mut hp = vec![0u64; n + 8];
    let mut hn = vec![0u64; n + 8];
    if m <= 1024 {
        return banded(pat, txt, n, &mut peq, &mut hp, &mut hn, m);
    }
    let p = 128usize;
    let r = banded(pat, txt, n, &mut peq, &mut hp, &mut hn, p);
    // r is an upper bound, so an optimal path strays at most this far.
    let need = (r as usize - (n - m)) / 2;
    if need <= p {
        return r;
    }
    banded(pat, txt, n, &mut peq, &mut hp, &mut hn, need)
}

#[inline(always)]
fn small(m: usize, eqs: impl Iterator<Item = u64>) -> i64 {
    let mut pv = !0u64;
    let mut mv = 0u64;
    let mut score = m as i64;
    let sh = (m - 1) as u32;
    for eq in eqs {
        let xv = eq | mv;
        let xh = ((eq & pv).wrapping_add(pv) ^ pv) | eq;
        let ph = mv | !(xh | pv);
        let mh = pv & xh;
        score += ((ph >> sh) & 1) as i64;
        score -= ((mh >> sh) & 1) as i64;
        let ph = (ph << 1) | 1;
        let mh = mh << 1;
        pv = mh | !(xv | ph);
        mv = ph & xv;
    }
    score
}

// Strips the common prefix and suffix and puts the shorter sequence first.
fn trim<'a, T: Copy + Eq>(mut a: &'a [T], mut b: &'a [T]) -> (&'a [T], &'a [T]) {
    if a.len() > b.len() {
        core::mem::swap(&mut a, &mut b);
    }
    let pre = a.iter().zip(b.iter()).take_while(|(x, y)| x == y).count();
    a = &a[pre..];
    b = &b[pre..];
    let suf = a
        .iter()
        .rev()
        .zip(b.iter().rev())
        .take_while(|(x, y)| x == y)
        .count();
    (&a[..a.len() - suf], &b[..b.len() - suf])
}

unsafe fn dist_bytes(a: &[u8], b: &[u8]) -> i64 {
    let (a, b) = trim(a, b);
    let m = a.len();
    if m == 0 {
        return b.len() as i64;
    }
    if m <= 64 {
        let mut peq = [0u64; 256];
        for (i, &c) in a.iter().enumerate() {
            peq[c as usize] |= 1u64 << i;
        }
        return small(m, b.iter().map(|&c| peq[c as usize]));
    }
    let mut map = [0u32; 256];
    let mut nsym = 2u32;
    let mut pat = Vec::with_capacity(m);
    for &c in a {
        let e = &mut map[c as usize];
        if *e == 0 {
            *e = nsym;
            nsym += 1;
        }
        pat.push(*e);
    }
    let mut txt = Vec::with_capacity(b.len() + 8);
    txt.extend(b.iter().map(|&c| map[c as usize] * 64));
    txt.extend_from_slice(&[0u32; 8]);
    core_distance(&pat, &txt, nsym as usize)
}

unsafe fn dist_chars(a: &[char], b: &[char]) -> i64 {
    let (a, b) = trim(a, b);
    let m = a.len();
    if m == 0 {
        return b.len() as i64;
    }
    let mut syms = a.to_vec();
    syms.sort_unstable();
    syms.dedup();
    let id = |c: &char| -> u32 {
        match syms.binary_search(c) {
            Ok(i) => i as u32 + 2,
            Err(_) => 0,
        }
    };
    let nsym = syms.len() + 2;
    if m <= 64 {
        let mut peq = vec![0u64; nsym];
        for (i, c) in a.iter().enumerate() {
            peq[id(c) as usize] |= 1u64 << i;
        }
        return small(m, b.iter().map(|c| peq[id(c) as usize]));
    }
    let pat: Vec<u32> = a.iter().map(|c| id(c)).collect();
    let mut txt = Vec::with_capacity(b.len() + 8);
    txt.extend(b.iter().map(|c| id(c) * 64));
    txt.extend_from_slice(&[0u32; 8]);
    core_distance(&pat, &txt, nsym)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn edit_distance(
    p0: *const u8,
    len0: usize,
    p1: *const u8,
    len1: usize,
) -> i64 {
    let a: &[u8] = if len0 == 0 {
        &[]
    } else {
        core::slice::from_raw_parts(p0, len0)
    };
    let b: &[u8] = if len1 == 0 {
        &[]
    } else {
        core::slice::from_raw_parts(p1, len1)
    };
    if !(a.is_ascii() && b.is_ascii()) {
        // Non-ASCII text: compare whole characters when it is valid UTF-8.
        if let (Ok(x), Ok(y)) = (core::str::from_utf8(a), core::str::from_utf8(b)) {
            let x: Vec<char> = x.chars().collect();
            let y: Vec<char> = y.chars().collect();
            return dist_chars(&x, &y);
        }
    }
    dist_bytes(a, b)
}