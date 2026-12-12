use core::arch::wasm32::*;

const STATIC_WORDS: usize = 1 << 19;
static mut TABLE: [u64; STATIC_WORDS] = [0; STATIC_WORDS];

#[inline(always)]
unsafe fn min_max(p: *const i64, n: usize) -> (i64, i64) {
    unsafe {
        let first = *p;
        let mut lo = i64x2_splat(first);
        let mut hi = lo;
        let mut i = 0usize;
        while i + 2 <= n {
            let v = v128_load(p.add(i) as *const v128);
            lo = v128_bitselect(v, lo, i64x2_lt(v, lo));
            hi = v128_bitselect(v, hi, i64x2_gt(v, hi));
            i += 2;
        }
        let mut mn = i64x2_extract_lane::<0>(lo).min(i64x2_extract_lane::<1>(lo));
        let mut mx = i64x2_extract_lane::<0>(hi).max(i64x2_extract_lane::<1>(hi));
        if i < n {
            let x = *p.add(i);
            mn = mn.min(x);
            mx = mx.max(x);
        }
        (mn, mx)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn count_distinct(p0: *const i64, len0: usize) -> i64 {
    unsafe {
        if len0 == 0 {
            return 0;
        }
        if len0 == 1 {
            return 1;
        }
        let (mn, mx) = min_max(p0, len0);
        if mn == mx {
            return 1;
        }
        let range = (mx as u64).wrapping_sub(mn as u64);
        let cap = (len0 * 2).next_power_of_two();
        let use_bitmap = (range >> 6) < cap as u64;
        let words = if use_bitmap {
            (range >> 6) as usize + 1
        } else {
            cap
        };

        // Holds the fallback allocation, if any, until the end of the call.
        let mut heap: Vec<u64> = Vec::new();
        let t: *mut u64 = if words <= STATIC_WORDS {
            let t = (&raw mut TABLE) as *mut u64;
            core::ptr::write_bytes(t, 0, words);
            t
        } else {
            heap.resize(words, 0);
            heap.as_mut_ptr()
        };

        let mut p = p0;
        let end = p0.add(len0);

        if use_bitmap {
            let mut count: u32 = 0;
            while p != end {
                let k = (*p as u64).wrapping_sub(mn as u64);
                let slot = t.add((k >> 6) as usize);
                let w = *slot;
                let b = k & 63;
                count += (!(w >> b) & 1) as u32;
                *slot = w | (1u64 << b);
                p = p.add(1);
            }
            return count as i64;
        }

        // Keys are offsets from the minimum. Key 0 (the minimum itself) is the
        // same as an empty slot, so it is never counted here; start at 1.
        let shift = 64 - cap.trailing_zeros() as u64;
        let mask = cap - 1;
        let mut count: u32 = 1;
        while p != end {
            let k = (*p as u64).wrapping_sub(mn as u64);
            let mut h = ((k ^ (k >> 32)).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> shift) as usize;
            let mut s = *t.add(h);
            while (s != k) & (s != 0) {
                h = (h + 1) & mask;
                s = *t.add(h);
            }
            *t.add(h) = k;
            count += (s != k) as u32;
            p = p.add(1);
        }
        count as i64
    }
}