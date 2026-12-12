use std::alloc::{alloc, dealloc, Layout};

const COUNTS_LEN: usize = 8 * 2048;
static mut COUNTS: [u32; COUNTS_LEN] = [0; COUNTS_LEN];

#[inline(always)]
unsafe fn histogram<const P: usize>(
    src: *const i64,
    n: usize,
    min: i64,
    width: u32,
    counts: *mut u32,
) {
    unsafe {
        let mask = (1u64 << width) - 1;
        for i in 0..n {
            let mut k = (*src.add(i)).wrapping_sub(min) as u64;
            for p in 0..P {
                let c = counts.add((p << width) + (k & mask) as usize);
                *c += 1;
                k >>= width;
            }
        }
    }
}

unsafe fn counting_sort(a: *mut i64, n: usize, min: i64, range: usize) {
    unsafe {
        let counts = &raw mut COUNTS as *mut u32;
        std::ptr::write_bytes(counts, 0, range + 1);
        for i in 0..n {
            let k = (*a.add(i)).wrapping_sub(min) as usize;
            *counts.add(k) += 1;
        }
        let mut out = a;
        for k in 0..=range {
            let c = *counts.add(k) as usize;
            let v = min.wrapping_add(k as i64);
            for j in 0..c {
                *out.add(j) = v;
            }
            out = out.add(c);
        }
    }
}

/// Returns false if scratch memory could not be obtained (input is untouched).
unsafe fn radix_sort(a: *mut i64, n: usize, min: i64, passes: usize, width: u32) -> bool {
    unsafe {
        let Ok(layout) = Layout::array::<i64>(n) else {
            return false;
        };
        let scratch = alloc(layout) as *mut i64;
        if scratch.is_null() {
            return false;
        }
        let counts = &raw mut COUNTS as *mut u32;
        let buckets = 1usize << width;
        std::ptr::write_bytes(counts, 0, passes << width);
        match passes {
            1 => histogram::<1>(a, n, min, width, counts),
            2 => histogram::<2>(a, n, min, width, counts),
            3 => histogram::<3>(a, n, min, width, counts),
            4 => histogram::<4>(a, n, min, width, counts),
            5 => histogram::<5>(a, n, min, width, counts),
            6 => histogram::<6>(a, n, min, width, counts),
            7 => histogram::<7>(a, n, min, width, counts),
            _ => histogram::<8>(a, n, min, width, counts),
        }

        let mask = (buckets - 1) as u64;
        let mut src = a;
        let mut dst = scratch;
        for p in 0..passes {
            let shift = p as u32 * width;
            let table = counts.add(p << width);
            let first = (((*src).wrapping_sub(min) as u64 >> shift) & mask) as usize;
            if *table.add(first) as usize == n {
                continue;
            }
            let mut sum = 0u32;
            for b in 0..buckets {
                let c = *table.add(b);
                *table.add(b) = sum;
                sum += c;
            }
            for i in 0..n {
                let x = *src.add(i);
                let d = ((x.wrapping_sub(min) as u64 >> shift) & mask) as usize;
                let slot = table.add(d);
                let pos = *slot;
                *slot = pos + 1;
                *dst.add(pos as usize) = x;
            }
            std::mem::swap(&mut src, &mut dst);
        }
        if src != a {
            std::ptr::copy_nonoverlapping(src as *const i64, a, n);
        }
        dealloc(scratch as *mut u8, layout);
        true
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sort_list(p0: *mut i64, len0: usize) -> i64 {
    unsafe {
        let n = len0;
        if n < 2 {
            return 0;
        }
        let s = std::slice::from_raw_parts_mut(p0, n);
        if n < 128 {
            s.sort_unstable();
            return 0;
        }

        let mut min = *p0;
        let mut max = min;
        let mut prev = min;
        let mut ascending = true;
        let mut descending = true;
        for i in 1..n {
            let x = *p0.add(i);
            ascending &= prev <= x;
            descending &= prev >= x;
            min = if x < min { x } else { min };
            max = if x > max { x } else { max };
            prev = x;
        }
        if ascending {
            return 0;
        }
        if descending {
            s.reverse();
            return 0;
        }

        let range = max.wrapping_sub(min) as u64;
        if range < COUNTS_LEN as u64 && range <= 4 * n as u64 {
            counting_sort(p0, n, min, range as usize);
            return 0;
        }

        let bits = 64 - range.leading_zeros();
        let max_width: u32 = if n < 8192 { 8 } else { 11 };
        let passes = bits.div_ceil(max_width);
        let width = bits.div_ceil(passes);
        let log2n = usize::BITS - 1 - n.leading_zeros();

        if passes * 3 <= log2n * 2 && radix_sort(p0, n, min, passes as usize, width) {
            return 0;
        }
        s.sort_unstable();
        0
    }
}