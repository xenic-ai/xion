const P: u64 = 1_000_000_007;
// P % 5 == 2, so the Pisano period of P divides 2 * (P + 1).
const PERIOD: u64 = 2 * (P + 1);

// A pair (F(k), F(k+1)) modulo P.
type Pair = (u32, u32);

#[inline(always)]
const fn combine(a: Pair, b: Pair) -> Pair {
    let (a0, a1) = (a.0 as u64, a.1 as u64);
    let (b0, b1) = (b.0 as u64, b.1 as u64);
    let f = (a0 * b1 + (a1 + P - a0) * b0) % P;
    let g = (a1 * b1 + a0 * b0) % P;
    (f as u32, g as u32)
}

// Entry i holds the pair for index i * step, where base is the pair for step.
const fn table<const N: usize>(base: Pair) -> [Pair; N] {
    let mut t = [(0u32, 1u32); N];
    let mut i = 1;
    while i < N {
        t[i] = combine(t[i - 1], base);
        i += 1;
    }
    t
}

static LO: [Pair; 2048] = table::<2048>((1, 1));

const BASE_MID: Pair = {
    // Pair for 2^11
    let mut b: Pair = (1, 1);
    let mut i = 0;
    while i < 11 {
        b = combine(b, b);
        i += 1;
    }
    b
};

const BASE_HI: Pair = {
    // Pair for 2^21
    let mut b: Pair = BASE_MID;
    let mut i = 0;
    while i < 10 {
        b = combine(b, b);
        i += 1;
    }
    b
};

static MID: [Pair; 1024] = table::<1024>(BASE_MID);
static HI: [Pair; 1024] = table::<1024>(BASE_HI);

#[unsafe(no_mangle)]
pub unsafe extern "C" fn fibonacci(n0: i64) -> i64 {
    let mut n = n0 as u64;
    if n >= PERIOD {
        n %= PERIOD;
    }
    let n = n as u32 as usize;
    let lo = LO[n & 2047];
    if n < 2048 {
        return lo.0 as i64;
    }
    let mid = MID[(n >> 11) & 1023];
    let hi = HI[(n >> 21) & 1023];
    let m = if n < (1 << 21) { mid } else { combine(hi, mid) };
    let (a0, a1) = (m.0 as u64, m.1 as u64);
    let (b0, b1) = (lo.0 as u64, lo.1 as u64);
    ((a0 * b1 + (a1 + P - a0) * b0) % P) as i64
}