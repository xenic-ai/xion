(module
  (memory (export "memory") 66)
  (func (export "count_distinct") (param $p i32) (param $n i32) (result i64)
    (local $end i32) (local $q i32) (local $vend i32)
    (local $a i32) (local $mask i32) (local $size i32)
    (local $min i64) (local $max i64) (local $x i64) (local $t i64)
    (local $range i64) (local $count i64) (local $shift i64)
    (local $v0 v128) (local $v1 v128)
    (local $mn0 v128) (local $mn1 v128) (local $mx0 v128) (local $mx1 v128)
    (local $acc v128)
    (if (i32.le_s (local.get $n) (i32.const 0))
      (then (return (i64.const 0))))
    (local.set $end (i32.add (local.get $p) (i32.shl (local.get $n) (i32.const 3))))
    (local.set $q (local.get $p))
    (local.set $min (i64.load (local.get $p)))
    (local.set $max (local.get $min))

    ;; minimum and maximum, four elements at a time
    (if (i32.ge_u (local.get $n) (i32.const 4))
      (then
        (local.set $vend
          (i32.add (local.get $p)
            (i32.shl (i32.and (local.get $n) (i32.const -4)) (i32.const 3))))
        (local.set $mn0 (i64x2.splat (local.get $min)))
        (local.set $mn1 (local.get $mn0))
        (local.set $mx0 (local.get $mn0))
        (local.set $mx1 (local.get $mn0))
        (loop $mm
          (local.set $v0 (v128.load (local.get $q)))
          (local.set $v1 (v128.load offset=16 (local.get $q)))
          (local.set $mn0 (v128.bitselect (local.get $v0) (local.get $mn0)
            (i64x2.gt_s (local.get $mn0) (local.get $v0))))
          (local.set $mn1 (v128.bitselect (local.get $v1) (local.get $mn1)
            (i64x2.gt_s (local.get $mn1) (local.get $v1))))
          (local.set $mx0 (v128.bitselect (local.get $v0) (local.get $mx0)
            (i64x2.gt_s (local.get $v0) (local.get $mx0))))
          (local.set $mx1 (v128.bitselect (local.get $v1) (local.get $mx1)
            (i64x2.gt_s (local.get $v1) (local.get $mx1))))
          (local.set $q (i32.add (local.get $q) (i32.const 32)))
          (br_if $mm (i32.lt_u (local.get $q) (local.get $vend))))
        (local.set $mn0 (v128.bitselect (local.get $mn1) (local.get $mn0)
          (i64x2.gt_s (local.get $mn0) (local.get $mn1))))
        (local.set $mx0 (v128.bitselect (local.get $mx1) (local.get $mx0)
          (i64x2.gt_s (local.get $mx1) (local.get $mx0))))
        (local.set $min (i64x2.extract_lane 0 (local.get $mn0)))
        (local.set $x (i64x2.extract_lane 1 (local.get $mn0)))
        (local.set $min (select (local.get $x) (local.get $min)
          (i64.lt_s (local.get $x) (local.get $min))))
        (local.set $max (i64x2.extract_lane 0 (local.get $mx0)))
        (local.set $x (i64x2.extract_lane 1 (local.get $mx0)))
        (local.set $max (select (local.get $x) (local.get $max)
          (i64.gt_s (local.get $x) (local.get $max))))))
    (block $mmdone
      (loop $mt
        (br_if $mmdone (i32.ge_u (local.get $q) (local.get $end)))
        (local.set $x (i64.load (local.get $q)))
        (local.set $min (select (local.get $x) (local.get $min)
          (i64.lt_s (local.get $x) (local.get $min))))
        (local.set $max (select (local.get $x) (local.get $max)
          (i64.gt_s (local.get $x) (local.get $max))))
        (local.set $q (i32.add (local.get $q) (i32.const 8)))
        (br $mt)))

    (local.set $range (i64.sub (local.get $max) (local.get $min)))
    (local.set $q (local.get $p))

    ;; dense values: one byte per possible value
    (if (i64.lt_u (local.get $range)
          (i64.shl (i64.extend_i32_u (local.get $n)) (i64.const 2)))
      (then
        (local.set $size
          (i32.and (i32.add (i32.wrap_i64 (local.get $range)) (i32.const 64))
                   (i32.const -64)))
        (memory.fill (i32.const 0) (i32.const 0) (local.get $size))
        (loop $mark
          (i32.store8
            (i32.wrap_i64 (i64.sub (i64.load (local.get $q)) (local.get $min)))
            (i32.const 1))
          (local.set $q (i32.add (local.get $q) (i32.const 8)))
          (br_if $mark (i32.lt_u (local.get $q) (local.get $end))))
        (local.set $a (i32.const 0))
        (local.set $acc (v128.const i64x2 0 0))
        (loop $sum
          (local.set $acc
            (i32x4.add (local.get $acc)
              (i32x4.extadd_pairwise_i16x8_u
                (i16x8.extadd_pairwise_i8x16_u
                  (i8x16.add
                    (i8x16.add
                      (v128.load (local.get $a))
                      (v128.load offset=16 (local.get $a)))
                    (i8x16.add
                      (v128.load offset=32 (local.get $a))
                      (v128.load offset=48 (local.get $a))))))))
          (local.set $a (i32.add (local.get $a) (i32.const 64)))
          (br_if $sum (i32.lt_u (local.get $a) (local.get $size))))
        (return
          (i64.extend_i32_u
            (i32.add
              (i32.add (i32x4.extract_lane 0 (local.get $acc))
                       (i32x4.extract_lane 1 (local.get $acc)))
              (i32.add (i32x4.extract_lane 2 (local.get $acc))
                       (i32x4.extract_lane 3 (local.get $acc))))))))

    ;; moderately dense values: one bit per possible value
    (if (i64.lt_u (local.get $range)
          (i64.shl (i64.extend_i32_u (local.get $n)) (i64.const 7)))
      (then
        (memory.fill (i32.const 0) (i32.const 0)
          (i32.shl
            (i32.add
              (i32.wrap_i64 (i64.shr_u (local.get $range) (i64.const 6)))
              (i32.const 1))
            (i32.const 3)))
        (loop $bits
          (local.set $x (i64.sub (i64.load (local.get $q)) (local.get $min)))
          (local.set $a
            (i32.shl (i32.wrap_i64 (i64.shr_u (local.get $x) (i64.const 6)))
                     (i32.const 3)))
          (local.set $t (i64.load (local.get $a)))
          (i64.store (local.get $a)
            (i64.or (local.get $t) (i64.shl (i64.const 1) (local.get $x))))
          (local.set $count
            (i64.add (local.get $count)
              (i64.xor
                (i64.and (i64.shr_u (local.get $t) (local.get $x)) (i64.const 1))
                (i64.const 1))))
          (local.set $q (i32.add (local.get $q) (i32.const 8)))
          (br_if $bits (i32.lt_u (local.get $q) (local.get $end))))
        (return (local.get $count))))

    ;; sparse values: open addressing hash table of (value - min), 0 = empty.
    ;; The minimum itself maps to 0 and is counted once at the end.
    (local.set $shift
      (i64.clz
        (i64.sub (i64.shl (i64.extend_i32_u (local.get $n)) (i64.const 1))
                 (i64.const 1))))
    (local.set $size
      (i32.shl (i32.const 8)
        (i32.sub (i32.const 64) (i32.wrap_i64 (local.get $shift)))))
    (local.set $mask (i32.sub (local.get $size) (i32.const 8)))
    (memory.fill (i32.const 0) (i32.const 0) (local.get $size))
    (loop $next
      (local.set $x (i64.sub (i64.load (local.get $q)) (local.get $min)))
      (local.set $t (i64.mul (local.get $x) (i64.const 0x9E3779B97F4A7C15)))
      (local.set $a
        (i32.shl
          (i32.wrap_i64
            (i64.shr_u
              (i64.mul
                (i64.xor (local.get $t) (i64.shr_u (local.get $t) (i64.const 32)))
                (i64.const 0xD6E8FEB86659FD93))
              (local.get $shift)))
          (i32.const 3)))
      (block $found
        (loop $probe
          (local.set $t (i64.load (local.get $a)))
          (br_if $found
            (i32.or (i64.eqz (local.get $t))
                    (i64.eq (local.get $t) (local.get $x))))
          (local.set $a
            (i32.and (i32.add (local.get $a) (i32.const 8)) (local.get $mask)))
          (br $probe)))
      (i64.store (local.get $a) (local.get $x))
      (local.set $count
        (i64.add (local.get $count)
          (i64.extend_i32_u
            (i32.and (i64.eqz (local.get $t))
                     (i64.ne (local.get $x) (i64.const 0))))))
      (local.set $q (i32.add (local.get $q) (i32.const 8)))
      (br_if $next (i32.lt_u (local.get $q) (local.get $end))))
    (i64.add (local.get $count) (i64.const 1))))