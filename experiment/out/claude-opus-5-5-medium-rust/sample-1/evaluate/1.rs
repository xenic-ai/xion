use std::vec::Vec;

// Reused between calls, so nesting costs no allocation once warmed up.
static mut STACK: Vec<(i64, i64)> = Vec::new();

#[unsafe(no_mangle)]
pub unsafe extern "C" fn evaluate(p0: *const u8, len0: usize) -> i64 {
    unsafe {
        if len0 == 0 {
            return 0;
        }
        let stack: &mut Vec<(i64, i64)> = &mut *(&raw mut STACK);
        stack.clear();

        let mut p = p0;
        let end = p0.add(len0);

        // Value so far = acc + cur, where cur is the signed current product.
        // mul is the signed coefficient applied to the next factor.
        let mut acc: i64 = 0;
        let mut mul: i64 = 1;
        let mut cur: i64 = 0;

        while p < end {
            let c = *p;
            p = p.add(1);
            let d = c.wrapping_sub(b'0');
            if d < 10 {
                let mut n = d as i64;
                while p < end {
                    let e = (*p).wrapping_sub(b'0');
                    if e > 9 {
                        break;
                    }
                    n = n.wrapping_mul(10).wrapping_add(e as i64);
                    p = p.add(1);
                }
                cur = mul.wrapping_mul(n);
                continue;
            }
            if c == b' ' {
                continue;
            }
            match c {
                b'*' => {
                    mul = cur;
                }
                b'+' => {
                    acc = acc.wrapping_add(cur);
                    cur = 0;
                    mul = 1;
                }
                b'-' => {
                    acc = acc.wrapping_add(cur);
                    cur = 0;
                    mul = -1;
                }
                b'(' => {
                    stack.push((acc, mul));
                    acc = 0;
                    cur = 0;
                    mul = 1;
                }
                b')' => {
                    let v = acc.wrapping_add(cur);
                    if let Some((a, m)) = stack.pop() {
                        acc = a;
                        mul = m;
                        cur = m.wrapping_mul(v);
                    }
                }
                _ => {}
            }
        }
        acc.wrapping_add(cur)
    }
}