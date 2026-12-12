(module
  (memory (export "memory") 16)
  ;; layout: skip flags @0, roughs (i32) @4096, larges (i32) @12288,
  ;; smalls (i16) two buffers, locals $a/$b hold base-14 (20480 / 24576)
  (func (export "count_primes") (param $N i64) (result i64)
    (local $n i32) (local $v i32) (local $s i32) (local $i i32) (local $k i32)
    (local $p i32) (local $q i32) (local $pc i32) (local $ns i32) (local $d i32)
    (local $a i32) (local $b i32) (local $j i32) (local $e i32) (local $x i32)
    (local $res i32) (local $l i32) (local $m i32) (local $t i32) (local $c v128)
    (if (i64.le_s (local.get $N) (i64.const 2))
      (then (return (i64.const 0))))
    (local.set $n (i32.sub (i32.wrap_i64 (local.get $N)) (i32.const 1)))
    (local.set $v (i32.trunc_f64_u (f64.sqrt (f64.convert_i32_u (local.get $n)))))
    (local.set $s (i32.shr_u (i32.add (local.get $v) (i32.const 1)) (i32.const 1)))
    (local.set $a (i32.const 20480))
    (local.set $b (i32.const 24576))
    (memory.fill (i32.const 0) (i32.const 0) (i32.add (local.get $v) (i32.const 1)))
    ;; init
    (loop $init
      (local.set $d (i32.add (i32.shl (local.get $i) (i32.const 1)) (i32.const 1)))
      (i32.store16 offset=20494 (i32.shl (local.get $i) (i32.const 1)) (local.get $i))
      (local.set $x (i32.shl (local.get $i) (i32.const 2)))
      (i32.store offset=4096 (local.get $x) (local.get $d))
      (i32.store offset=12288 (local.get $x)
        (i32.shr_u
          (i32.sub (i32.div_u (local.get $n) (local.get $d)) (i32.const 1))
          (i32.const 1)))
      (br_if $init
        (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (local.get $s))))
    ;; sieve by primes p with p^4 <= n
    (local.set $p (i32.const 3))
    (block $done
      (loop $primes
        (local.set $q (i32.mul (local.get $p) (local.get $p)))
        (br_if $done (i32.gt_u (i32.mul (local.get $q) (local.get $q)) (local.get $n)))
        (if (i32.eqz (i32.load8_u (local.get $p)))
          (then
            (i32.store8 (local.get $p) (i32.const 1))
            (local.set $i (local.get $q))
            (loop $mark
              (if (i32.le_u (local.get $i) (local.get $v))
                (then
                  (i32.store8 (local.get $i) (i32.const 1))
                  (local.set $i
                    (i32.add (local.get $i) (i32.shl (local.get $p) (i32.const 1))))
                  (br $mark))))
            ;; larges / roughs; k and ns are byte offsets
            (local.set $ns (i32.const 0))
            (local.set $k (i32.const 0))
            (local.set $e (i32.shl (local.get $s) (i32.const 2)))
            (loop $lg
              (local.set $i (i32.load offset=4096 (local.get $k)))
              (if (i32.eqz (i32.load8_u (local.get $i)))
                (then
                  (local.set $d (i32.mul (local.get $i) (local.get $p)))
                  (if (i32.le_u (local.get $d) (local.get $v))
                    (then
                      (local.set $t
                        (i32.load offset=12288
                          (i32.shl
                            (i32.sub
                              (i32.load16_u offset=14
                                (i32.add (local.get $a)
                                  (i32.sub (local.get $d) (i32.const 1))))
                              (local.get $pc))
                            (i32.const 2)))))
                    (else
                      (local.set $t
                        (i32.load16_u offset=14
                          (i32.add (local.get $a)
                            (i32.and
                              (i32.sub (i32.div_u (local.get $n) (local.get $d)) (i32.const 1))
                              (i32.const -2)))))))
                  (i32.store offset=12288 (local.get $ns)
                    (i32.add
                      (i32.sub (i32.load offset=12288 (local.get $k)) (local.get $t))
                      (local.get $pc)))
                  (i32.store offset=4096 (local.get $ns) (local.get $i))
                  (local.set $ns (i32.add (local.get $ns) (i32.const 4)))))
              (br_if $lg
                (i32.lt_u (local.tee $k (i32.add (local.get $k) (i32.const 4)))
                  (local.get $e))))
            (local.set $s (i32.shr_u (local.get $ns) (i32.const 2)))
            ;; smalls: out of place, descending; x is a byte offset
            (local.set $x
              (i32.and (i32.sub (local.get $v) (i32.const 1)) (i32.const -2)))
            (local.set $j
              (i32.or
                (i32.sub (i32.div_u (local.get $v) (local.get $p)) (i32.const 1))
                (i32.const 1)))
            (loop $runs
              (local.set $c
                (i16x8.splat
                  (i32.sub
                    (i32.load16_u offset=14
                      (i32.add (local.get $a) (i32.sub (local.get $j) (i32.const 1))))
                    (local.get $pc))))
              (local.set $e
                (i32.sub (i32.mul (local.get $j) (local.get $p)) (i32.const 1)))
              (loop $blk
                (v128.store align=2 (i32.add (local.get $b) (local.get $x))
                  (i16x8.sub
                    (v128.load align=2 (i32.add (local.get $a) (local.get $x)))
                    (local.get $c)))
                (br_if $blk
                  (i32.ge_s (local.tee $x (i32.sub (local.get $x) (i32.const 16)))
                    (local.get $e))))
              (local.set $x (i32.sub (local.get $e) (i32.const 2)))
              (br_if $runs
                (i32.ge_s (local.tee $j (i32.sub (local.get $j) (i32.const 2)))
                  (local.get $p))))
            (loop $cp
              (v128.store align=2 (i32.add (local.get $b) (local.get $x))
                (v128.load align=2 (i32.add (local.get $a) (local.get $x))))
              (br_if $cp
                (i32.ge_s (local.tee $x (i32.sub (local.get $x) (i32.const 16)))
                  (i32.const 0))))
            (local.set $t (local.get $a))
            (local.set $a (local.get $b))
            (local.set $b (local.get $t))
            (local.set $pc (i32.add (local.get $pc) (i32.const 1)))))
        (local.set $p (i32.add (local.get $p) (i32.const 2)))
        (br_if $primes (i32.le_u (local.get $p) (local.get $v)))))
    ;; combine
    (local.set $res
      (i32.add (i32.load (i32.const 12288))
        (i32.shr_s
          (i32.mul
            (i32.add (local.get $s)
              (i32.shl (i32.sub (local.get $pc) (i32.const 1)) (i32.const 1)))
            (i32.sub (local.get $s) (i32.const 1)))
          (i32.const 1))))
    (local.set $k (i32.const 1))
    (block $sumdone
      (loop $sum
        (br_if $sumdone (i32.ge_u (local.get $k) (local.get $s)))
        (local.set $res
          (i32.sub (local.get $res)
            (i32.load offset=12288 (i32.shl (local.get $k) (i32.const 2)))))
        (local.set $k (i32.add (local.get $k) (i32.const 1)))
        (br $sum)))
    (local.set $l (i32.const 1))
    (block $end
      (loop $outer
        (br_if $end (i32.ge_u (local.get $l) (local.get $s)))
        (local.set $q (i32.load offset=4096 (i32.shl (local.get $l) (i32.const 2))))
        (local.set $m (i32.div_u (local.get $n) (local.get $q)))
        (local.set $e
          (i32.sub
            (i32.load16_u offset=14
              (i32.add (local.get $a)
                (i32.and
                  (i32.sub (i32.div_u (local.get $m) (local.get $q)) (i32.const 1))
                  (i32.const -2))))
            (local.get $pc)))
        (br_if $end (i32.le_s (local.get $e) (local.get $l)))
        (local.set $res
          (i32.sub (local.get $res)
            (i32.mul
              (i32.sub (local.get $e) (local.get $l))
              (i32.sub (i32.add (local.get $pc) (local.get $l)) (i32.const 1)))))
        (local.set $k (i32.shl (i32.add (local.get $l) (i32.const 1)) (i32.const 2)))
        (local.set $e (i32.shl (local.get $e) (i32.const 2)))
        (loop $inner
          (local.set $res
            (i32.add (local.get $res)
              (i32.load16_u offset=14
                (i32.add (local.get $a)
                  (i32.and
                    (i32.sub
                      (i32.div_u (local.get $m) (i32.load offset=4096 (local.get $k)))
                      (i32.const 1))
                    (i32.const -2))))))
          (br_if $inner
            (i32.le_u (local.tee $k (i32.add (local.get $k) (i32.const 4)))
              (local.get $e))))
        (local.set $l (i32.add (local.get $l) (i32.const 1)))
        (br $outer)))
    (i64.extend_i32_s (i32.add (local.get $res) (i32.const 1)))))