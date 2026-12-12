#[unsafe(no_mangle)]
pub unsafe extern "C" fn parse_number(p0: *const u8, len0: usize) -> i64 {
    unsafe {
        if len0 == 0 {
            return 0;
        }
        let mut p = p0;
        let mut n = len0;
        let first = *p;
        let neg = first == b'-';
        if neg || first == b'+' {
            p = p.add(1);
            n -= 1;
            if n == 0 {
                return 0;
            }
        }

        let mut acc: u64 = 0;

        // Eight digits at a time.
        while n >= 8 {
            let v = (p as *const u64).read_unaligned();
            let x = v ^ 0x3030_3030_3030_3030;
            // Every byte of x must be in 0..=9.
            if ((x & 0x7f7f_7f7f_7f7f_7f7f).wrapping_add(0x7676_7676_7676_7676) | x)
                & 0x8080_8080_8080_8080
                != 0
            {
                return 0;
            }
            // Combine neighbours: 1 -> 2 -> 4 -> 8 digits.
            let a = x.wrapping_mul(10).wrapping_add(x >> 8) & 0x00ff_00ff_00ff_00ff;
            let b = a.wrapping_mul(100).wrapping_add(a >> 16) & 0x0000_ffff_0000_ffff;
            let c = b.wrapping_mul(10000).wrapping_add(b >> 32) & 0xffff_ffff;
            acc = acc.wrapping_mul(100_000_000).wrapping_add(c);
            p = p.add(8);
            n -= 8;
        }

        while n != 0 {
            let d = (*p).wrapping_sub(b'0');
            if d > 9 {
                return 0;
            }
            acc = acc.wrapping_mul(10).wrapping_add(d as u64);
            p = p.add(1);
            n -= 1;
        }

        let r = acc as i64;
        if neg { r.wrapping_neg() } else { r }
    }
}