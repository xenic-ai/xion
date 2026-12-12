#![allow(clippy::all)]

// Combinatorial prime counting (Lucy/Meissel style), about O(N^(3/4) / log N).

const CAP: usize = 1200; // at least (isqrt(5_000_000) + 1) / 2

#[inline(always)]
unsafe fn div(a: f64, b: u32) -> u32 {
    // The truncated f64 quotient is exact for integers this small.
    unsafe { (a / (b as i32 as f64)).to_int_unchecked::<i32>() as u32 }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn count_primes(n0: i64) -> i64 {
    if n0 <= 2 {
        return 0;
    }
    if n0 == 3 {
        return 1;
    }
    let n = (n0 - 1) as u32; // count primes <= n, n >= 3
    let nf = n as f64;
    let mut v = nf.sqrt() as u32;
    while v * v > n {
        v -= 1;
    }
    while (v + 1) * (v + 1) <= n {
        v += 1;
    }

    let mut smalls_a = [0u16; CAP];
    let mut roughs_a = [0u16; CAP];
    let mut larges_a = [0u32; CAP];
    let mut skip_a = [0u8; CAP]; // index i represents the odd number 2i+1
    let smalls = smalls_a.as_mut_ptr();
    let roughs = roughs_a.as_mut_ptr();
    let larges = larges_a.as_mut_ptr();
    let skip = skip_a.as_mut_ptr();

    unsafe {
        let half_v = ((v - 1) >> 1) as usize;
        let mut s = ((v + 1) / 2) as usize;
        for i in 0..s {
            *smalls.add(i) = i as u16;
            *roughs.add(i) = (2 * i + 1) as u16;
            *larges.add(i) = (div(nf, (2 * i + 1) as u32) - 1) >> 1;
        }

        let mut pc: u32 = 0;
        let mut p: u32 = 3;
        while p <= v {
            if *skip.add((p >> 1) as usize) != 0 {
                p += 2;
                continue;
            }
            let q = p * p;
            if q * q > n {
                break;
            }
            *skip.add((p >> 1) as usize) = 1;
            let mut i = (q >> 1) as usize;
            while i <= half_v {
                *skip.add(i) = 1;
                i += p as usize;
            }

            let mut ns = 0usize;
            for k in 0..s {
                let r = *roughs.add(k) as u32;
                if *skip.add((r >> 1) as usize) != 0 {
                    continue;
                }
                let d = r * p;
                let sub = if d <= v {
                    *larges.add((*smalls.add((d >> 1) as usize) as u32 - pc) as usize)
                } else {
                    *smalls.add(((div(nf, d) - 1) >> 1) as usize) as u32
                };
                *larges.add(ns) = (*larges.add(k)).wrapping_sub(sub).wrapping_add(pc);
                *roughs.add(ns) = r as u16;
                ns += 1;
            }
            s = ns;

            let mut end = half_v + 1; // exclusive
            let mut j = (v / p - 1) | 1;
            while j >= p {
                let c = (*smalls.add((j >> 1) as usize)).wrapping_sub(pc as u16);
                let e = ((j * p) >> 1) as usize;
                let mut x = e;
                while x < end {
                    *smalls.add(x) = (*smalls.add(x)).wrapping_sub(c);
                    x += 1;
                }
                if e < end {
                    end = e;
                }
                j -= 2;
            }
            pc += 1;
            p += 2;
        }

        let si = s as i64;
        let pci = pc as i64;
        let mut total = *larges as i64 + (si + 2 * (pci - 1)) * (si - 1) / 2;
        for k in 1..s {
            total -= *larges.add(k) as i64;
        }

        for l in 1..s {
            let q = *roughs.add(l) as u32;
            let m = div(nf, q);
            let mf = m as i32 as f64;
            let e = *smalls.add(((div(mf, q) - 1) >> 1) as usize) as i64 - pci;
            if e < l as i64 + 1 {
                break;
            }
            let mut t: u32 = 0;
            for k in (l + 1)..(e as usize + 1) {
                let r = *roughs.add(k) as u32;
                t += *smalls.add(((div(mf, r) - 1) >> 1) as usize) as u32;
            }
            total += t as i64 - (e - l as i64) * (pci + l as i64 - 1);
        }
        total + 1
    }
}