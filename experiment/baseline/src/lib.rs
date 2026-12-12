//! Reference implementations: plain, idiomatic Rust. They are both the oracle
//! for the hidden tests and the speed baseline.
use std::slice::{from_raw_parts, from_raw_parts_mut};

unsafe fn s<'a, T>(p: *const T, n: usize) -> &'a [T] { unsafe { from_raw_parts(p, n) } }
unsafe fn m<'a, T>(p: *mut T, n: usize) -> &'a mut [T] { unsafe { from_raw_parts_mut(p, n) } }

#[unsafe(no_mangle)]
pub extern "C" fn add(x: i64, y: i64) -> i64 { x.wrapping_add(y) }

#[unsafe(no_mangle)]
pub extern "C" fn fibonacci(n: i64) -> i64 {
    const M: u64 = 1_000_000_007;
    let n = n as u64;
    let (mut a, mut b) = (0u64, 1u64);
    for i in (0..64 - n.leading_zeros()).rev() {
        let c = a * ((2 * b + M - a) % M) % M;
        let d = (a * a + b * b) % M;
        (a, b) = if n >> i & 1 == 1 { (d, (c + d) % M) } else { (c, d) };
    }
    a as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn is_prime(n: i64) -> i64 {
    if n < 2 { return 0; }
    if n % 2 == 0 { return (n == 2) as i64; }
    let mut d = 3;
    while d * d <= n {
        if n % d == 0 { return 0; }
        d += 2;
    }
    1
}

#[unsafe(no_mangle)]
pub extern "C" fn count_primes(n: i64) -> i64 {
    if n < 3 { return 0; }
    let n = n as usize;
    let mut sieve = vec![true; n];
    sieve[0] = false;
    sieve[1] = false;
    let mut i = 2;
    while i * i < n {
        if sieve[i] {
            for j in (i * i..n).step_by(i) { sieve[j] = false; }
        }
        i += 1;
    }
    sieve.iter().filter(|&&p| p).count() as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn collatz(n: i64) -> i64 {
    let (mut best, mut best_len) = (1, 0);
    for start in 1..=n {
        let (mut x, mut len) = (start as u64, 0);
        while x != 1 {
            x = if x % 2 == 0 { x / 2 } else { 3 * x + 1 };
            len += 1;
        }
        if len > best_len { (best, best_len) = (start, len); }
    }
    best
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sum_list(p: *const i64, n: usize) -> i64 {
    unsafe { s(p, n) }.iter().fold(0i64, |a, &b| a.wrapping_add(b))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn max_subarray(p: *const i64, n: usize) -> i64 {
    let (mut best, mut cur) = (i64::MIN, 0i64);
    for &x in unsafe { s(p, n) } {
        cur = cur.max(0) + x;
        best = best.max(cur);
    }
    best
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sort_list(p: *mut i64, n: usize) -> i64 {
    unsafe { m(p, n) }.sort_unstable();
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn inversions(p: *const i64, n: usize) -> i64 {
    fn go(v: &mut [i64], tmp: &mut [i64]) -> i64 {
        if v.len() < 2 { return 0; }
        let mid = v.len() / 2;
        let mut count = go(&mut v[..mid], tmp) + go(&mut v[mid..], tmp);
        let (mut i, mut j) = (0, mid);
        for k in 0..v.len() {
            if j == v.len() || (i < mid && v[i] <= v[j]) {
                tmp[k] = v[i];
                i += 1;
            } else {
                tmp[k] = v[j];
                j += 1;
                count += (mid - i) as i64;
            }
        }
        v.copy_from_slice(&tmp[..v.len()]);
        count
    }
    go(&mut unsafe { s(p, n) }.to_vec(), &mut vec![0; n])
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn count_distinct(p: *const i64, n: usize) -> i64 {
    let mut v = unsafe { s(p, n) }.to_vec();
    v.sort_unstable();
    v.dedup();
    v.len() as i64
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn longest_increasing(p: *const i64, n: usize) -> i64 {
    let mut tails: Vec<i64> = Vec::new();
    for &x in unsafe { s(p, n) } {
        let i = tails.partition_point(|&t| t < x);
        if i == tails.len() { tails.push(x) } else { tails[i] = x }
    }
    tails.len() as i64
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn reverse_text(p: *mut u8, n: usize) -> i64 {
    unsafe { m(p, n) }.reverse();
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn palindrome(p: *const u8, n: usize) -> i64 {
    let it = unsafe { s(p, n) }.iter().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_lowercase());
    it.clone().eq(it.rev()) as i64
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn count_words(p: *const u8, n: usize) -> i64 {
    unsafe { s(p, n) }.split(|c| matches!(c, b' ' | b'\t' | b'\n')).filter(|w| !w.is_empty()).count() as i64
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn caesar(p: *mut u8, n: usize, shift: i64) -> i64 {
    let k = shift.rem_euclid(26) as u8;
    for c in unsafe { m(p, n) } {
        match *c {
            b'a'..=b'z' => *c = (*c - b'a' + k) % 26 + b'a',
            b'A'..=b'Z' => *c = (*c - b'A' + k) % 26 + b'A',
            _ => {}
        }
    }
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn parse_number(p: *const u8, n: usize) -> i64 {
    let t = unsafe { s(p, n) };
    let (neg, digits) = match t.first() {
        Some(b'-') => (true, &t[1..]),
        Some(b'+') => (false, &t[1..]),
        _ => (false, t),
    };
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) { return 0; }
    let v = digits.iter().fold(0i64, |a, d| a.wrapping_mul(10).wrapping_add((d - b'0') as i64));
    if neg { -v } else { v }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn crc32(p: *const u8, n: usize) -> i64 {
    const TABLE: [u32; 256] = {
        let mut t = [0u32; 256];
        let mut i = 0;
        while i < 256 {
            let mut c = i as u32;
            let mut k = 0;
            while k < 8 {
                c = if c & 1 == 1 { 0xEDB88320 ^ (c >> 1) } else { c >> 1 };
                k += 1;
            }
            t[i] = c;
            i += 1;
        }
        t
    };
    !unsafe { s(p, n) }.iter().fold(!0u32, |c, &b| TABLE[((c ^ b as u32) & 255) as usize] ^ (c >> 8)) as i64
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn edit_distance(p: *const u8, n: usize, q: *const u8, k: usize) -> i64 {
    let (a, b) = unsafe { (s(p, n), s(q, k)) };
    let mut row: Vec<u32> = (0..=b.len() as u32).collect();
    for (i, x) in a.iter().enumerate() {
        let mut diag = row[0];
        row[0] = i as u32 + 1;
        for (j, y) in b.iter().enumerate() {
            let sub = diag + (x != y) as u32;
            diag = row[j + 1];
            row[j + 1] = sub.min(diag + 1).min(row[j] + 1);
        }
    }
    row[b.len()] as i64
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn evaluate(p: *const u8, n: usize) -> i64 {
    struct P<'a>(&'a [u8], usize);
    impl P<'_> {
        fn peek(&mut self) -> u8 {
            while self.0.get(self.1) == Some(&b' ') { self.1 += 1; }
            *self.0.get(self.1).unwrap_or(&0)
        }
        fn expr(&mut self) -> i64 {
            let mut v = self.term();
            loop {
                match self.peek() {
                    b'+' => { self.1 += 1; v = v.wrapping_add(self.term()) }
                    b'-' => { self.1 += 1; v = v.wrapping_sub(self.term()) }
                    _ => return v,
                }
            }
        }
        fn term(&mut self) -> i64 {
            let mut v = self.atom();
            while self.peek() == b'*' { self.1 += 1; v = v.wrapping_mul(self.atom()); }
            v
        }
        fn atom(&mut self) -> i64 {
            if self.peek() == b'(' {
                self.1 += 1;
                let v = self.expr();
                self.peek();
                self.1 += 1;
                return v;
            }
            let mut v = 0i64;
            while let Some(d @ b'0'..=b'9') = self.0.get(self.1) {
                v = v.wrapping_mul(10).wrapping_add((d - b'0') as i64);
                self.1 += 1;
            }
            v
        }
    }
    P(unsafe { s(p, n) }, 0).expr()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn balanced(p: *const u8, n: usize) -> i64 {
    let mut stack = Vec::new();
    for &c in unsafe { s(p, n) } {
        match c {
            b'(' => stack.push(b')'),
            b'[' => stack.push(b']'),
            b'{' => stack.push(b'}'),
            b')' | b']' | b'}' => if stack.pop() != Some(c) { return 0; },
            _ => {}
        }
    }
    stack.is_empty() as i64
}
