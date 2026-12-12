(module
  (memory (export "memory") 16)
  (global $calls (mut i32) (i32.const 0))

  ;; F(0)..F(32) as u32
  (data (i32.const 0)
    "\00\00\00\00\01\00\00\00\01\00\00\00\02\00\00\00"
    "\03\00\00\00\05\00\00\00\08\00\00\00\0d\00\00\00"
    "\15\00\00\00\22\00\00\00\37\00\00\00\59\00\00\00"
    "\90\00\00\00\e9\00\00\00\79\01\00\00\62\02\00\00"
    "\db\03\00\00\3d\06\00\00\18\0a\00\00\55\10\00\00"
    "\6d\1a\00\00\c2\2a\00\00\2f\45\00\00\f1\6f\00\00"
    "\20\b5\00\00\11\25\01\00\31\da\01\00\42\ff\02\00"
    "\73\d9\04\00\b5\d8\07\00\28\b2\0c\00\dd\8a\14\00"
    "\05\3d\21\00")

  ;; Three tables of 1024 pairs (F(i*s), F(i*s+1)), s = 1, 2^10, 2^20, at 4096
  (func $build
    (local $s i64) (local $t i64) (local $a i64) (local $b i64) (local $c i64)
    (local $ptr i32) (local $end i32)
    (local.set $s (i64.const 1))
    (local.set $t (i64.const 1))
    (local.set $ptr (i32.const 4096))
    (loop $outer
      (local.set $a (i64.const 0))
      (local.set $b (i64.const 1))
      (local.set $end (i32.add (local.get $ptr) (i32.const 8192)))
      (loop $inner
        (i64.store32 (local.get $ptr) (local.get $a))
        (i64.store32 offset=4 (local.get $ptr) (local.get $b))
        (local.set $c
          (i64.rem_u
            (i64.add
              (i64.mul (local.get $a) (local.get $t))
              (i64.mul
                (i64.add (i64.sub (local.get $b) (local.get $a)) (i64.const 1000000007))
                (local.get $s)))
            (i64.const 1000000007)))
        (local.set $b
          (i64.rem_u
            (i64.add
              (i64.mul (local.get $a) (local.get $s))
              (i64.mul (local.get $b) (local.get $t)))
            (i64.const 1000000007)))
        (local.set $a (local.get $c))
        (local.set $ptr (i32.add (local.get $ptr) (i32.const 8)))
        (br_if $inner (i32.lt_u (local.get $ptr) (local.get $end))))
      (local.set $s (local.get $a))
      (local.set $t (local.get $b))
      (br_if $outer (i32.lt_u (local.get $ptr) (i32.const 28672)))))

  ;; Fast doubling, n < 2^30
  (func $doubling (param $n i64) (result i64)
    (local $sh i64) (local $a i64) (local $b i64) (local $c i64) (local $d i64)
    (local $bit i64) (local $k i32)
    (local.set $sh (i64.sub (i64.const 59) (i64.clz (local.get $n))))
    (if (i64.lt_s (local.get $sh) (i64.const 0))
      (then (local.set $sh (i64.const 0))))
    (local.set $k
      (i32.shl (i32.wrap_i64 (i64.shr_u (local.get $n) (local.get $sh))) (i32.const 2)))
    (local.set $a (i64.load32_u (local.get $k)))
    (local.set $b (i64.load32_u offset=4 (local.get $k)))
    (block $done
      (br_if $done (i64.eqz (local.get $sh)))
      (loop $l
        (local.set $sh (i64.sub (local.get $sh) (i64.const 1)))
        (local.set $bit
          (i64.and (i64.shr_u (local.get $n) (local.get $sh)) (i64.const 1)))
        (local.set $c
          (i64.mul (local.get $a)
            (i64.add
              (i64.sub (i64.shl (local.get $b) (i64.const 1)) (local.get $a))
              (i64.const 1000000007))))
        (local.set $d
          (i64.add
            (i64.mul (local.get $a) (local.get $a))
            (i64.mul (local.get $b) (local.get $b))))
        (local.set $a
          (i64.rem_u
            (select (local.get $d) (local.get $c) (i32.wrap_i64 (local.get $bit)))
            (i64.const 1000000007)))
        (local.set $b
          (i64.rem_u
            (i64.add (local.get $d)
              (i64.and (local.get $c) (i64.sub (i64.const 0) (local.get $bit))))
            (i64.const 1000000007)))
        (br_if $l (i64.ne (local.get $sh) (i64.const 0)))))
    (local.get $a))

  ;; Table lookup, n < 2^30
  (func $lookup (param $n i64) (result i64)
    (local $i i32) (local $p i32)
    (local $xa i64) (local $xb i64) (local $ya i64) (local $yb i64)
    (local $za i64) (local $zb i64) (local $a i64) (local $b i64)
    (local.set $i (i32.wrap_i64 (local.get $n)))
    (local.set $p
      (i32.shl (i32.and (local.get $i) (i32.const 1023)) (i32.const 3)))
    (local.set $xa (i64.load32_u offset=4096 (local.get $p)))
    (local.set $xb (i64.load32_u offset=4100 (local.get $p)))
    (local.set $p
      (i32.and (i32.shr_u (local.get $i) (i32.const 7)) (i32.const 8184)))
    (local.set $ya (i64.load32_u offset=12288 (local.get $p)))
    (local.set $yb (i64.load32_u offset=12292 (local.get $p)))
    (local.set $p
      (i32.and (i32.shr_u (local.get $i) (i32.const 17)) (i32.const 8184)))
    (local.set $za (i64.load32_u offset=20480 (local.get $p)))
    (local.set $zb (i64.load32_u offset=20484 (local.get $p)))
    (local.set $a
      (i64.rem_u
        (i64.add
          (i64.mul (local.get $ya) (local.get $zb))
          (i64.mul
            (i64.add (i64.sub (local.get $yb) (local.get $ya)) (i64.const 1000000007))
            (local.get $za)))
        (i64.const 1000000007)))
    (local.set $b
      (i64.rem_u
        (i64.add
          (i64.mul (local.get $ya) (local.get $za))
          (i64.mul (local.get $yb) (local.get $zb)))
        (i64.const 1000000007)))
    (i64.rem_u
      (i64.add
        (i64.mul (local.get $a) (local.get $xb))
        (i64.mul
          (i64.add (i64.sub (local.get $b) (local.get $a)) (i64.const 1000000007))
          (local.get $xa)))
      (i64.const 1000000007)))

  ;; With p = 1000000007: F(n + (p+1)) = -F(n) mod p
  (func (export "fibonacci") (param $n i64) (result i64)
    (local $q i64) (local $r i64)
    (local.set $q (i64.div_u (local.get $n) (i64.const 1000000008)))
    (local.set $n
      (i64.sub (local.get $n) (i64.mul (local.get $q) (i64.const 1000000008))))
    (block $have
      (block $fast
        (br_if $fast (i32.ge_u (global.get $calls) (i32.const 65)))
        (global.set $calls (i32.add (global.get $calls) (i32.const 1)))
        (if (i32.eq (global.get $calls) (i32.const 65))
          (then
            (call $build)
            (br $fast)))
        (local.set $r (call $doubling (local.get $n)))
        (br $have))
      (local.set $r (call $lookup (local.get $n))))
    (select
      (i64.sub (i64.const 1000000007) (local.get $r))
      (local.get $r)
      (i32.and
        (i32.wrap_i64 (local.get $q))
        (i64.ne (local.get $r) (i64.const 0))))))