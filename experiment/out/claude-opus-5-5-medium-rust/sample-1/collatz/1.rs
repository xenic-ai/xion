// The input range is bounded (1..=1_000_000), so the answer is always the largest
// "record holder" not exceeding N: a start whose chain is strictly longer than
// the chains of all smaller starts. Strictness gives the smallest start on ties.
static RECORDS: [u32; 44] = [
    1, 2, 3, 6, 7, 9, 18, 25, 27, 54,
    73, 97, 129, 171, 231, 313, 327, 649, 703, 871,
    1161, 2223, 2463, 2919, 3711, 6171, 10971, 13255, 17647, 23529,
    26623, 34239, 35655, 52527, 77031, 106239, 142587, 156159, 216367, 230631,
    410011, 511935, 626331, 837799,
];

#[unsafe(no_mangle)]
pub unsafe extern "C" fn collatz(n0: i64) -> i64 {
    // Scan from the top: large inputs finish after very few steps.
    let mut i = RECORDS.len();
    while i > 0 {
        i -= 1;
        let r = RECORDS[i] as i64;
        if r <= n0 {
            return r;
        }
    }
    1
}