//! Hidden test inputs and benchmark inputs. The model never sees any of these.
use crate::task::Arg::{self, List, Num, Text};

pub struct Rng(pub u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    fn range(&mut self, lo: i64, hi: i64) -> i64 { lo + (self.next() % (hi - lo + 1) as u64) as i64 }
    fn list(&mut self, len: usize, lo: i64, hi: i64) -> Arg { List((0..len).map(|_| self.range(lo, hi)).collect()) }
    fn text(&mut self, len: usize, alphabet: &str) -> Arg {
        let a = alphabet.as_bytes();
        Text((0..len).map(|_| a[self.next() as usize % a.len()]).collect())
    }
    fn expr(&mut self, depth: u32) -> String {
        let pad = |r: &mut Rng| " ".repeat(r.range(0, 2) as usize);
        if depth == 0 || self.range(0, 4) == 0 { return self.range(0, 999).to_string(); }
        let (a, b) = (self.expr(depth - 1), self.expr(depth - 1));
        let op = ["+", "-", "*"][self.range(0, 2) as usize];
        let (p, q) = (pad(self), pad(self));
        if self.range(0, 1) == 0 { format!("({p}{a}{q}{op}{p}{b}{q})") } else { format!("{a}{p}{op}{q}{b}") }
    }
}

const ANY: &str = "abcXYZ019 ,.!?\t\n-_";
fn t(s: &str) -> Arg { Text(s.as_bytes().to_vec()) }
fn every_byte() -> Arg { Text((0..=255).collect()) }

/// Lists of awkward sizes and values: around SIMD widths, sorted, reversed, constant, extreme.
fn lists(r: &mut Rng, bound: i64, max: usize) -> Vec<Vec<Arg>> {
    let mut v = vec![];
    for len in (0..=40).chain([63, 64, 65, 127, 128, 129, 1000, max]) {
        v.push(r.list(len, -bound, bound));
        v.push(r.list(len, -3, 3));
    }
    for len in [33, 2000, 20000] {
        v.push(List((0..len).collect()));
        v.push(List((0..len).rev().collect()));
        v.push(List(vec![7; len as usize]));
        v.push(List((0..len).map(|i| i.min(len - i)).collect()));
    }
    v.push(List(vec![bound, -bound, 0, bound, -bound, -1, 1]));
    v.into_iter().map(|a| vec![a]).collect()
}

pub fn hidden(task: &str) -> Vec<Vec<Arg>> {
    let r = &mut Rng(task.bytes().fold(42u64, |a, b| a.wrapping_mul(31).wrapping_add(b as u64)));
    let nums = |v: Vec<i64>| v.into_iter().map(|n| vec![Num(n)]).collect::<Vec<_>>();
    let mut lens: Vec<usize> = (0..=40).chain([63, 64, 65, 255, 256, 1000, 70000]).collect();
    lens.extend([15, 16, 17, 31, 32, 33]);
    match task {
        "add" => {
            let mut v: Vec<_> = (0..200).map(|_| vec![Num(r.next() as i64), Num(r.next() as i64)]).collect();
            v.extend([vec![Num(i64::MAX), Num(1)], vec![Num(i64::MIN), Num(-1)], vec![Num(0), Num(0)]]);
            v
        }
        "fibonacci" => {
            let mut v: Vec<i64> = (0..=100).collect();
            v.extend((0..200).map(|_| r.range(0, 1_000_000_000_000_000_000)));
            v.extend([1_000_000_000_000_000_000, 1_000_000_007, 2_000_000_016, (1 << 59) - 1, 1 << 59]);
            nums(v)
        }
        "is_prime" => {
            let mut v: Vec<i64> = (-5..=400).collect();
            v.extend([i64::MIN, i64::MAX / i64::MAX, 561, 1729, 2047, 3215031751, 25326001, 999999999989, 1_000_000_000_000,
                999983 * 999983, 999983 * 999979, 341550071728 + 593, 4759123141, 2152302898747 % 1_000_000_000_000, 1373653, 4294967291, 4294967296, 4294967311]);
            v.extend((0..150).map(|_| r.range(1, 1_000_000_000_000) | 1));
            nums(v)
        }
        "count_primes" => {
            let mut v: Vec<i64> = (-3..=300).collect();
            v.extend([65536, 65537, 65538, 1_000_000, 4_999_999, 5_000_000]);
            v.extend((0..30).map(|_| r.range(300, 300_000)));
            nums(v)
        }
        "collatz" => {
            let mut v: Vec<i64> = (1..=200).collect();
            v.extend([837799, 837798, 1_000_000]);
            v.extend((0..30).map(|_| r.range(200, 20_000)));
            nums(v)
        }
        "sum_list" | "sort_list" => {
            let mut v = lists(r, i64::MAX / 2, 100_000);
            v.push(vec![List(vec![i64::MAX, i64::MIN, 0, i64::MAX, i64::MIN, -1])]);
            v
        }
        "inversions" | "longest_increasing" => {
            let mut v = lists(r, i64::MAX / 2, 100_000);
            v.push(vec![List(vec![i64::MAX, i64::MIN, 0, i64::MAX, i64::MIN, -1])]);
            v.push(vec![List((0..100_000).rev().collect())]);
            v.push(vec![List((0..100_000).collect())]);
            v
        }
        "count_distinct" => {
            let mut v = lists(r, i64::MAX / 2, 200_000);
            v.push(vec![List(vec![i64::MAX, i64::MIN, 0, i64::MAX, i64::MIN, -1, 0])]);
            // Values that collide under weak hashes.
            v.push(vec![List((0..50_000).map(|i| i << 32).collect())]);
            v.push(vec![List((0..200_000).map(|i| i << 20).collect())]);
            v
        }
        "max_subarray" => lists(r, 1_000_000_000, 100_000).into_iter().filter(|a| a[0] != List(vec![]))
            .chain((1..60).map(|n| vec![r.list(n, -1_000_000_000, -1)])).collect(),
        "reverse_text" => {
            let mut v: Vec<_> = lens.iter().map(|&n| vec![r.text(n, ANY)]).collect();
            v.push(vec![every_byte()]);
            v
        }
        "palindrome" => {
            let mut v: Vec<_> = lens.iter().map(|&n| vec![r.text(n, ANY)]).collect();
            for &n in &lens {
                let Text(half) = r.text(n, "aAbB1, ") else { unreachable!() };
                let mut whole = half.clone();
                whole.extend(half.iter().rev().map(|c| c.to_ascii_uppercase()));
                v.push(vec![Text(whole.clone())]);
                if n > 2 { whole[1] = b'z'; v.push(vec![Text(whole)]); }
            }
            // Neighbours of the letter and digit ranges, and pairs that differ only in bit 5.
            v.extend(["@`", "[{", "0P", "a@", "Z[", "/0", ":9", "1\u{11}", "aA", "`a", "{z", "a", ""].map(|s| vec![t(s)]));
            v
        }
        "count_words" => {
            let mut v: Vec<_> = lens.iter().flat_map(|&n| [vec![r.text(n, "ab  \t\n")], vec![r.text(n, "word ")]]).collect();
            v.extend(["\n\n", "a", " a", "a ", "\ta\n", "a\tb\nc d"].map(|s| vec![t(s)]));
            v.push(vec![Text([&[b'x'; 40][..], &[0xC5, 0x82, b' ', 0xC4, 0x85]].concat())]);
            v
        }
        "caesar" => {
            let mut v: Vec<_> = lens.iter().map(|&n| vec![r.text(n, "azAZmM@[`{ 09"), Num(r.range(-100, 100))]).collect();
            v.extend([0, 26, -26, 27, -27, 25, -25, i64::MAX, i64::MIN, i64::MIN + 1, 1 << 32, 1 << 40]
                .map(|k| vec![t("The quick brown fox jumps over THE LAZY DOG. azAZ@[`{"), Num(k)]));
            v
        }
        "parse_number" => {
            let mut v: Vec<_> = (0..200).map(|_| vec![t(&(r.next() as i64 % 10i64.pow(r.range(1, 18) as u32)).to_string())]).collect();
            v.extend(["", "+", "-", "--1", "+-1", "-0", "007", "1 ", " 1", "1-", "12.5", "/", ":", "1:", "1/", "999999999999999999",
                "-999999999999999999", "+000000000000000001", "1+1", "abc", "0x10"].map(|s| vec![t(s)]));
            v
        }
        "crc32" => {
            let mut v: Vec<_> = lens.iter().map(|&n| vec![r.text(n, ANY)]).collect();
            v.extend([vec![every_byte()], vec![Text(vec![0; 100])], vec![Text(vec![255; 4])]]);
            v
        }
        "edit_distance" => {
            let mut v = vec![];
            for &(a, b) in &[(0, 0), (0, 5), (5, 0), (1, 1), (1, 9), (9, 1), (200, 200), (300, 17), (17, 300), (1000, 999), (10000, 10000), (10000, 3)] {
                v.push(vec![r.text(a, "abc"), r.text(b, "abc")]);
            }
            for _ in 0..150 {
                let (a, b) = (r.range(0, 80) as usize, r.range(0, 80) as usize);
                v.push(vec![r.text(a, "ab"), r.text(b, "ab")]);
            }
            let same = r.text(500, ANY);
            v.push(vec![same.clone(), same]);
            v
        }
        "evaluate" => {
            let mut v: Vec<_> = (0..200).map(|i| vec![t(&r.expr(1 + i % 7))]).collect();
            v.extend(["0", " 42 ", "((((5))))", "1-2-3-4", "2*3*4", "1-(2-(3-(4-5)))", "9223372036854775807 + 1", "( 1 ) - ( 2 )",
                "2 * (3 + 4) * 5 - 6"].map(|s| vec![t(s)]));
            v.push(vec![t(&format!("{}1{}", "(".repeat(500), ")".repeat(500)))]);
            v.push(vec![t(&format!("{}1{}", "(1-".repeat(500), ")".repeat(500)))]);
            v
        }
        "balanced" => {
            let mut v: Vec<_> = (0..200).map(|_| { let n = r.range(0, 12) as usize; vec![r.text(n, "()[]{}a")] }).collect();
            v.extend(["", "abc", "()[]{}", "([{}])", "([)]", ")(", "}", "(((", "{[(])}"].map(|s| vec![t(s)]));
            for n in [63, 64, 65, 1000, 50_000, 2_000_000] {
                v.push(vec![t(&format!("{}{}", "(".repeat(n), ")".repeat(n)))]);
                v.push(vec![t(&format!("{}{}", "[".repeat(n), ")".repeat(n)))]);
            }
            v
        }
        _ => panic!("no hidden cases for task {task}"),
    }
}

pub fn bench(task: &str) -> Vec<Arg> {
    let r = &mut Rng(7);
    match task {
        "add" => vec![Num(4), Num(5)],
        "fibonacci" => vec![Num(987_654_321_987_654_321)],
        "is_prime" => vec![Num(999_999_999_989)],
        "count_primes" => vec![Num(5_000_000)],
        "collatz" => vec![Num(300_000)],
        "sum_list" | "max_subarray" | "sort_list" | "inversions" | "longest_increasing" => vec![r.list(100_000, -1_000_000_000, 1_000_000_000)],
        "count_distinct" => vec![r.list(200_000, 0, 100_000)],
        "reverse_text" | "crc32" => vec![r.text(1_000_000, ANY)],
        "palindrome" => {
            let Text(mut half) = r.text(500_000, ANY) else { unreachable!() };
            half.extend(half.clone().iter().rev());
            vec![Text(half)]
        }
        "count_words" => vec![r.text(1_000_000, "abcdefg ")],
        "caesar" => vec![r.text(1_000_000, ANY), Num(3)],
        "parse_number" => vec![t("-123456789012345678")],
        "edit_distance" => vec![r.text(2000, "abcdefgh"), r.text(2000, "abcdefgh")],
        "evaluate" => vec![t(&(0..2000).map(|_| format!("({})", r.expr(5))).collect::<Vec<_>>().join(" + "))],
        "balanced" => vec![t(&"a(b[c]{d})".repeat(100_000))],
        _ => panic!("no benchmark for task {task}"),
    }
}
