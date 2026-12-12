#![allow(clippy::all)]

// Strong pseudoprime tests with bases 2, 3, 5, 7, 11 are deterministic for
// every n < 2_152_302_898_747, which covers the permitted range.

const MAGIC: f64 = 6755399441055744.0; // 2^52 + 2^51
const MAGIC_BITS: i64 = 0x4338_0000_0000_0000;

const fn small_mask() -> u64 {
    let mut m = 0u64;
    let mut i = 2u64;
    while i < 64 {
        let mut p = true;
        let mut j = 2u64;
        while j * j <= i {
            if i % j == 0 {
                p = false;
            }
            j += 1;
        }
        if p {
            m |= 1 << i;
        }
        i += 1;
    }
    m
}

const SMALL: u64 = small_mask();

const BASES: [i64; 4] = [3, 5, 7, 11];

const fn pow_table() -> [[i64; 4]; 8] {
    let mut t = [[1i64; 4]; 8];
    let mut e = 1;
    while e < 8 {
        let mut b = 0;
        while b < 4 {
            t[e][b] = t[e - 1][b] * BASES[b];
            b += 1;
        }
        e += 1;
    }
    t
}

static POWS: [[i64; 4]; 8] = pow_table();

// Returns the representative of x*x mod n that is nearest to zero
// (up to a tiny rounding slack).
#[inline(always)]
fn sq(x: i64, n: i64, ninv: f64) -> i64 {
    let f = x as f64;
    let t = f * f * ninv + MAGIC;
    let q = (t.to_bits() as i64).wrapping_sub(MAGIC_BITS);
    x.wrapping_mul(x).wrapping_sub(q.wrapping_mul(n))
}

#[inline(always)]
fn reduce(x: i64, n: i64, ninv: f64) -> i64 {
    let t = (x as f64) * ninv + MAGIC;
    let q = (t.to_bits() as i64).wrapping_sub(MAGIC_BITS);
    x.wrapping_sub(q.wrapping_mul(n))
}

#[inline(always)]
fn strong2(n: i64, ninv: f64, d: u64, s: u32) -> bool {
    let len = 64 - d.leading_zeros();
    let k = if n >= (1 << 24) { 5 } else { 4 };
    let mut sh = len.saturating_sub(k);
    let mut x: i64 = 1i64 << ((d >> sh) & 31);
    while sh > 0 {
        sh -= 1;
        x = sq(x, n, ninv);
        x <<= (d >> sh) & 1;
    }
    x = reduce(x, n, ninv);
    if x == 1 || x == -1 {
        return true;
    }
    let mut i = 1;
    while i < s {
        x = sq(x, n, ninv);
        if x == -1 {
            return true;
        }
        i += 1;
    }
    false
}

#[inline(always)]
fn strong_multi<const C: usize>(n: i64, ninv: f64, d: u64, s: u32) -> bool {
    let len = 64 - d.leading_zeros();
    let mut sh = len.saturating_sub(3);
    let row = &POWS[((d >> sh) & 7) as usize];
    let mut x = [0i64; C];
    for j in 0..C {
        x[j] = row[j];
    }
    while sh > 0 {
        sh -= 1;
        let mask = (((d >> sh) & 1) as i64).wrapping_neg();
        for j in 0..C {
            let r = sq(x[j], n, ninv);
            x[j] = r.wrapping_add(r.wrapping_mul(BASES[j] - 1) & mask);
        }
    }
    let mut ok = [false; C];
    for j in 0..C {
        x[j] = reduce(x[j], n, ninv);
        ok[j] = (x[j] == 1) | (x[j] == -1);
    }
    let mut i = 1;
    while i < s {
        for j in 0..C {
            x[j] = sq(x[j], n, ninv);
            ok[j] |= x[j] == -1;
        }
        i += 1;
    }
    let mut all = true;
    for j in 0..C {
        all &= ok[j];
    }
    all
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_prime(n0: i64) -> i64 {
    if n0 < 64 {
        if n0 < 2 {
            return 0;
        }
        return ((SMALL >> n0) & 1) as i64;
    }
    let u = n0 as u64;
    if u & 1 == 0 {
        return 0;
    }
    if u % 3 == 0 {
        return 0;
    }
    if u % 5 == 0 {
        return 0;
    }
    if u % 7 == 0 {
        return 0;
    }
    if (u % 11 == 0) | (u % 13 == 0) | (u % 17 == 0) | (u % 19 == 0) {
        return 0;
    }
    if (u % 23 == 0)
        | (u % 29 == 0)
        | (u % 31 == 0)
        | (u % 37 == 0)
        | (u % 41 == 0)
        | (u % 43 == 0)
        | (u % 47 == 0)
        | (u % 53 == 0)
        | (u % 59 == 0)
        | (u % 61 == 0)
    {
        return 0;
    }
    if u < 67 * 67 {
        return 1;
    }

    let n = n0;
    let ninv = 1.0 / (n as f64);
    let m = u - 1;
    let s = m.trailing_zeros();
    let d = m >> s;

    if !strong2(n, ninv, d, s) {
        return 0;
    }
    let r = if n < 1_373_653 {
        strong_multi::<1>(n, ninv, d, s)
    } else if n < 25_326_001 {
        strong_multi::<2>(n, ninv, d, s)
    } else if n < 3_215_031_751 {
        strong_multi::<3>(n, ninv, d, s)
    } else {
        strong_multi::<4>(n, ninv, d, s)
    };
    r as i64
}