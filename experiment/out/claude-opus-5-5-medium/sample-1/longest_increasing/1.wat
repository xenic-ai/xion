(module
  (memory (export "memory") 16)
  ;; tails[i] lives at address 8 + 8*i, so the last tail is at address len*8
  (func (export "longest_increasing") (param $p i32) (param $c i32) (result i64)
    (local $stop i32) (local $end i32) (local $base i32)
    (local $n i32) (local $half i32) (local $off i32) (local $x i64)
    (if (i32.le_s (local.get $c) (i32.const 0))
      (then (return (i64.const 0))))
    (local.set $stop
      (i32.add (local.get $p) (i32.shl (local.get $c) (i32.const 3))))
    (i64.store (i32.const 8) (i64.load (local.get $p)))
    (local.set $end (i32.const 8))
    (local.set $p (i32.add (local.get $p) (i32.const 8)))
    (block $done
      (br_if $done (i32.eq (local.get $p) (local.get $stop)))
      (loop $next
        (local.set $x (i64.load (local.get $p)))
        (if (i64.gt_s (local.get $x) (i64.load (local.get $end)))
          (then
            (local.set $end (i32.add (local.get $end) (i32.const 8)))
            (i64.store (local.get $end) (local.get $x)))
          (else
            ;; branchless lower bound; the answer is known to exist
            (local.set $base (i32.const 0))
            (local.set $n (i32.shr_u (local.get $end) (i32.const 3)))
            (block $found
              (br_if $found (i32.le_u (local.get $n) (i32.const 1)))
              (loop $search
                (local.set $half (i32.shr_u (local.get $n) (i32.const 1)))
                (local.set $off (i32.shl (local.get $half) (i32.const 3)))
                (local.set $base
                  (i32.add
                    (local.get $base)
                    (i32.and
                      (local.get $off)
                      (i32.sub
                        (i32.const 0)
                        (i64.lt_s
                          (i64.load (i32.add (local.get $base) (local.get $off)))
                          (local.get $x))))))
                (local.set $n (i32.sub (local.get $n) (local.get $half)))
                (br_if $search (i32.gt_u (local.get $n) (i32.const 1)))))
            (i64.store offset=8 (local.get $base) (local.get $x))))
        (local.set $p (i32.add (local.get $p) (i32.const 8)))
        (br_if $next (i32.ne (local.get $p) (local.get $stop)))))
    (i64.extend_i32_u (i32.shr_u (local.get $end) (i32.const 3)))))