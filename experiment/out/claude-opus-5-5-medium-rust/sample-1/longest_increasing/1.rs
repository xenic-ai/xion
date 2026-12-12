#[unsafe(no_mangle)]
pub unsafe extern "C" fn longest_increasing(p0: *const i64, len0: usize) -> i64 {
    if len0 == 0 {
        return 0;
    }
    unsafe {
        // tails[k] = smallest possible last element of an increasing
        // subsequence of length k + 1; strictly increasing in k.
        let mut buf: Vec<i64> = Vec::with_capacity(len0);
        let tails = buf.as_mut_ptr();
        let mut last = *p0;
        *tails = last;
        let mut size: usize = 1;

        let mut p = p0.add(1);
        let end = p0.add(len0);
        while p != end {
            let x = *p;
            p = p.add(1);
            if x > last {
                *tails.add(size) = x;
                size += 1;
                last = x;
            } else {
                // The first tail >= x exists and lies in [0, size - 1].
                let mut base = tails;
                let mut n = size;
                while n > 1 {
                    let half = n >> 1;
                    let next = base.add(half);
                    base = if *next.sub(1) < x { next } else { base };
                    n -= half;
                }
                *base = x;
                last = *tails.add(size - 1);
            }
        }
        size as i64
    }
}