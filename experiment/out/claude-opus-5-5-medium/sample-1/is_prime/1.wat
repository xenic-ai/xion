(module
  (memory (export "memory") 16)
  ;; rows of five i32: 2^e 3^e 5^e 7^e 11^e for e = 0..7
  (data (i32.const 1024)
    "\01\00\00\00\01\00\00\00\01\00\00\00\01\00\00\00\01\00\00\00"
    "\02\00\00\00\03\00\00\00\05\00\00\00\07\00\00\00\0b\00\00\00"
    "\04\00\00\00\09\00\00\00\19\00\00\00\31\00\00\00\79\00\00\00"
    "\08\00\00\00\1b\00\00\00\7d\00\00\00\57\01\00\00\33\05\00\00"
    "\10\00\00\00\51\00\00\00\71\02\00\00\61\09\00\00\31\39\00\00"
    "\20\00\00\00\f3\00\00\00\35\0c\00\00\a7\41\00\00\1b\75\02\00"
    "\40\00\00\00\d9\02\00\00\09\3d\00\00\91\cb\01\00\29\08\1b\00"
    "\80\00\00\00\8b\08\00\00\2d\31\01\00\f7\90\0c\00\c3\59\29\01")
  (func (export "is_prime") (param $n i64) (result i64)
    (local $d i64) (local $s i64) (local $k i64) (local $c i64) (local $mask i64)
    (local $a i64) (local $b i64) (local $e i64) (local $g i64) (local $h i64)
    (local $inv f64) (local $f f64) (local $p i32)
    (local $oa i32) (local $ob i32) (local $oe i32) (local $og i32) (local $oh i32)
    (if (i64.lt_s (local.get $n) (i64.const 2)) (then (return (i64.const 0))))
    (if (i64.eqz (i64.and (local.get $n) (i64.const 1)))
      (then (return (i64.extend_i32_u (i64.eq (local.get $n) (i64.const 2))))))
    ;; divisibility by small primes via modular inverses
    (if (i64.le_u (i64.mul (local.get $n) (i64.const 0xAAAAAAAAAAAAAAAB)) (i64.const 0x5555555555555555))
      (then (return (i64.extend_i32_u (i64.eq (local.get $n) (i64.const 3))))))
    (if (i64.le_u (i64.mul (local.get $n) (i64.const 0xCCCCCCCCCCCCCCCD)) (i64.const 0x3333333333333333))
      (then (return (i64.extend_i32_u (i64.eq (local.get $n) (i64.const 5))))))
    (if (i64.le_u (i64.mul (local.get $n) (i64.const 0x6DB6DB6DB6DB6DB7)) (i64.const 0x2492492492492492))
      (then (return (i64.extend_i32_u (i64.eq (local.get $n) (i64.const 7))))))
    (if (i64.le_u (i64.mul (local.get $n) (i64.const 0x2E8BA2E8BA2E8BA3)) (i64.const 0x1745D1745D1745D1))
      (then (return (i64.extend_i32_u (i64.eq (local.get $n) (i64.const 11))))))
    (if (i64.le_u (i64.mul (local.get $n) (i64.const 0x4EC4EC4EC4EC4EC5)) (i64.const 0x13B13B13B13B13B1))
      (then (return (i64.extend_i32_u (i64.eq (local.get $n) (i64.const 13))))))
    (if (i64.le_u (i64.mul (local.get $n) (i64.const 0xF0F0F0F0F0F0F0F1)) (i64.const 0x0F0F0F0F0F0F0F0F))
      (then (return (i64.extend_i32_u (i64.eq (local.get $n) (i64.const 17))))))
    (if (i64.le_u (i64.mul (local.get $n) (i64.const 0x86BCA1AF286BCA1B)) (i64.const 0x0D79435E50D79435))
      (then (return (i64.extend_i32_u (i64.eq (local.get $n) (i64.const 19))))))
    (if (i64.le_u (i64.mul (local.get $n) (i64.const 0xD37A6F4DE9BD37A7)) (i64.const 0x0B21642C8590B216))
      (then (return (i64.extend_i32_u (i64.eq (local.get $n) (i64.const 23))))))
    (if (i64.le_u (i64.mul (local.get $n) (i64.const 0x34F72C234F72C235)) (i64.const 0x08D3DCB08D3DCB08))
      (then (return (i64.extend_i32_u (i64.eq (local.get $n) (i64.const 29))))))
    (if (i64.le_u (i64.mul (local.get $n) (i64.const 0xEF7BDEF7BDEF7BDF)) (i64.const 0x0842108421084210))
      (then (return (i64.extend_i32_u (i64.eq (local.get $n) (i64.const 31))))))
    (if (i64.lt_u (local.get $n) (i64.const 1369)) (then (return (i64.const 1))))

    ;; strong probable prime test, bases 2 3 5 7 11 interleaved (exact below 2.15e12)
    (local.set $inv (f64.div (f64.const 1) (f64.convert_i64_s (local.get $n))))
    (local.set $c (i64.mul (local.get $n) (i64.const 0x4338000000000000)))
    (local.set $d (i64.sub (local.get $n) (i64.const 1)))
    (local.set $s (i64.ctz (local.get $d)))
    (local.set $d (i64.shr_u (local.get $d) (local.get $s)))
    (local.set $k (i64.sub (i64.const 61) (i64.clz (local.get $d))))
    (if (i64.lt_s (local.get $k) (i64.const 0)) (then (local.set $k (i64.const 0))))
    (local.set $p (i32.mul (i32.wrap_i64 (i64.shr_u (local.get $d) (local.get $k))) (i32.const 20)))
    (local.set $a (i64.load32_u offset=1024 (local.get $p)))
    (local.set $b (i64.load32_u offset=1028 (local.get $p)))
    (local.set $e (i64.load32_u offset=1032 (local.get $p)))
    (local.set $g (i64.load32_u offset=1036 (local.get $p)))
    (local.set $h (i64.load32_u offset=1040 (local.get $p)))
    (if (i64.ne (local.get $k) (i64.const 0)) (then
      (loop $pow
        (local.set $k (i64.sub (local.get $k) (i64.const 1)))
        (local.set $mask (i64.sub (i64.const 0)
          (i64.and (i64.shr_u (local.get $d) (local.get $k)) (i64.const 1))))
        ;; square with signed reduction
        (local.set $f (f64.convert_i64_s (local.get $a)))
        (local.set $a (i64.sub (i64.add (i64.mul (local.get $a) (local.get $a)) (local.get $c))
          (i64.mul (local.get $n) (i64.reinterpret_f64 (f64.add
            (f64.mul (f64.mul (local.get $f) (local.get $f)) (local.get $inv)) (f64.const 6755399441055744))))))
        (local.set $f (f64.convert_i64_s (local.get $b)))
        (local.set $b (i64.sub (i64.add (i64.mul (local.get $b) (local.get $b)) (local.get $c))
          (i64.mul (local.get $n) (i64.reinterpret_f64 (f64.add
            (f64.mul (f64.mul (local.get $f) (local.get $f)) (local.get $inv)) (f64.const 6755399441055744))))))
        (local.set $f (f64.convert_i64_s (local.get $e)))
        (local.set $e (i64.sub (i64.add (i64.mul (local.get $e) (local.get $e)) (local.get $c))
          (i64.mul (local.get $n) (i64.reinterpret_f64 (f64.add
            (f64.mul (f64.mul (local.get $f) (local.get $f)) (local.get $inv)) (f64.const 6755399441055744))))))
        (local.set $f (f64.convert_i64_s (local.get $g)))
        (local.set $g (i64.sub (i64.add (i64.mul (local.get $g) (local.get $g)) (local.get $c))
          (i64.mul (local.get $n) (i64.reinterpret_f64 (f64.add
            (f64.mul (f64.mul (local.get $f) (local.get $f)) (local.get $inv)) (f64.const 6755399441055744))))))
        (local.set $f (f64.convert_i64_s (local.get $h)))
        (local.set $h (i64.sub (i64.add (i64.mul (local.get $h) (local.get $h)) (local.get $c))
          (i64.mul (local.get $n) (i64.reinterpret_f64 (f64.add
            (f64.mul (f64.mul (local.get $f) (local.get $f)) (local.get $inv)) (f64.const 6755399441055744))))))
        ;; multiply by the base when the exponent bit is set
        (local.set $a (i64.add (local.get $a) (i64.and (local.get $a) (local.get $mask))))
        (local.set $b (i64.add (local.get $b)
          (i64.shl (i64.and (local.get $b) (local.get $mask)) (i64.const 1))))
        (local.set $e (i64.add (local.get $e)
          (i64.shl (i64.and (local.get $e) (local.get $mask)) (i64.const 2))))
        (local.set $g (i64.add (local.get $g)
          (i64.mul (i64.and (local.get $g) (local.get $mask)) (i64.const 6))))
        (local.set $h (i64.add (local.get $h)
          (i64.mul (i64.and (local.get $h) (local.get $mask)) (i64.const 10))))
        (br_if $pow (i64.ne (local.get $k) (i64.const 0))))))

    ;; reduce a^d to the symmetric range
    (local.set $a (i64.sub (i64.add (local.get $a) (local.get $c))
      (i64.mul (local.get $n) (i64.reinterpret_f64 (f64.add
        (f64.mul (f64.convert_i64_s (local.get $a)) (local.get $inv)) (f64.const 6755399441055744))))))
    (local.set $b (i64.sub (i64.add (local.get $b) (local.get $c))
      (i64.mul (local.get $n) (i64.reinterpret_f64 (f64.add
        (f64.mul (f64.convert_i64_s (local.get $b)) (local.get $inv)) (f64.const 6755399441055744))))))
    (local.set $e (i64.sub (i64.add (local.get $e) (local.get $c))
      (i64.mul (local.get $n) (i64.reinterpret_f64 (f64.add
        (f64.mul (f64.convert_i64_s (local.get $e)) (local.get $inv)) (f64.const 6755399441055744))))))
    (local.set $g (i64.sub (i64.add (local.get $g) (local.get $c))
      (i64.mul (local.get $n) (i64.reinterpret_f64 (f64.add
        (f64.mul (f64.convert_i64_s (local.get $g)) (local.get $inv)) (f64.const 6755399441055744))))))
    (local.set $h (i64.sub (i64.add (local.get $h) (local.get $c))
      (i64.mul (local.get $n) (i64.reinterpret_f64 (f64.add
        (f64.mul (f64.convert_i64_s (local.get $h)) (local.get $inv)) (f64.const 6755399441055744))))))
    ;; is it 1 or -1
    (local.set $oa (i64.eqz (i64.and (i64.add (local.get $a) (i64.const 1)) (i64.const -3))))
    (local.set $ob (i64.eqz (i64.and (i64.add (local.get $b) (i64.const 1)) (i64.const -3))))
    (local.set $oe (i64.eqz (i64.and (i64.add (local.get $e) (i64.const 1)) (i64.const -3))))
    (local.set $og (i64.eqz (i64.and (i64.add (local.get $g) (i64.const 1)) (i64.const -3))))
    (local.set $oh (i64.eqz (i64.and (i64.add (local.get $h) (i64.const 1)) (i64.const -3))))
    (loop $sq
      (if (i32.and (i32.and (i32.and (local.get $oa) (local.get $ob))
                            (i32.and (local.get $oe) (local.get $og))) (local.get $oh))
        (then (return (i64.const 1))))
      (local.set $s (i64.sub (local.get $s) (i64.const 1)))
      (if (i64.eqz (local.get $s)) (then (return (i64.const 0))))
      (local.set $f (f64.convert_i64_s (local.get $a)))
      (local.set $a (i64.sub (i64.add (i64.mul (local.get $a) (local.get $a)) (local.get $c))
        (i64.mul (local.get $n) (i64.reinterpret_f64 (f64.add
          (f64.mul (f64.mul (local.get $f) (local.get $f)) (local.get $inv)) (f64.const 6755399441055744))))))
      (local.set $f (f64.convert_i64_s (local.get $b)))
      (local.set $b (i64.sub (i64.add (i64.mul (local.get $b) (local.get $b)) (local.get $c))
        (i64.mul (local.get $n) (i64.reinterpret_f64 (f64.add
          (f64.mul (f64.mul (local.get $f) (local.get $f)) (local.get $inv)) (f64.const 6755399441055744))))))
      (local.set $f (f64.convert_i64_s (local.get $e)))
      (local.set $e (i64.sub (i64.add (i64.mul (local.get $e) (local.get $e)) (local.get $c))
        (i64.mul (local.get $n) (i64.reinterpret_f64 (f64.add
          (f64.mul (f64.mul (local.get $f) (local.get $f)) (local.get $inv)) (f64.const 6755399441055744))))))
      (local.set $f (f64.convert_i64_s (local.get $g)))
      (local.set $g (i64.sub (i64.add (i64.mul (local.get $g) (local.get $g)) (local.get $c))
        (i64.mul (local.get $n) (i64.reinterpret_f64 (f64.add
          (f64.mul (f64.mul (local.get $f) (local.get $f)) (local.get $inv)) (f64.const 6755399441055744))))))
      (local.set $f (f64.convert_i64_s (local.get $h)))
      (local.set $h (i64.sub (i64.add (i64.mul (local.get $h) (local.get $h)) (local.get $c))
        (i64.mul (local.get $n) (i64.reinterpret_f64 (f64.add
          (f64.mul (f64.mul (local.get $f) (local.get $f)) (local.get $inv)) (f64.const 6755399441055744))))))
      (local.set $oa (i32.or (local.get $oa) (i64.eq (local.get $a) (i64.const -1))))
      (local.set $ob (i32.or (local.get $ob) (i64.eq (local.get $b) (i64.const -1))))
      (local.set $oe (i32.or (local.get $oe) (i64.eq (local.get $e) (i64.const -1))))
      (local.set $og (i32.or (local.get $og) (i64.eq (local.get $g) (i64.const -1))))
      (local.set $oh (i32.or (local.get $oh) (i64.eq (local.get $h) (i64.const -1))))
      (br $sq))
    (unreachable))
)