(module
  (memory (export "memory") 16)

  (func (export "palindrome") (param $i i32) (param $m i32) (result i64)
    ;; $i = start of the remaining range, $m = its length in bytes
    (local $l v128) (local $r v128) (local $t v128) (local $w v128)
    (local $ne i32) (local $n i32) (local $a i32) (local $b i32)
    (local $s i32) (local $e i32)

    (if (i32.eqz (local.get $m)) (then (return (i64.const 1))))

    (block $tail
      (loop $main
        (br_if $tail (i32.lt_u (local.get $m) (i32.const 16)))

        ;; left window, normalized: lower case letters and digits, all else 0
        (local.set $l (v128.load align=1 (local.get $i)))
        (local.set $t (v128.or (local.get $l) (v128.const i32x4 0x20202020 0x20202020 0x20202020 0x20202020)))
        (local.set $l
          (v128.and
            (local.get $t)
            (v128.or
              (i8x16.lt_s
                (i8x16.add (local.get $t) (v128.const i32x4 0x1f1f1f1f 0x1f1f1f1f 0x1f1f1f1f 0x1f1f1f1f))
                (v128.const i8x16 -102 -102 -102 -102 -102 -102 -102 -102 -102 -102 -102 -102 -102 -102 -102 -102))
              (i8x16.lt_s
                (i8x16.add (local.get $l) (v128.const i32x4 0x50505050 0x50505050 0x50505050 0x50505050))
                (v128.const i8x16 -118 -118 -118 -118 -118 -118 -118 -118 -118 -118 -118 -118 -118 -118 -118 -118)))))

        ;; right window, reversed and normalized
        (local.set $r
          (v128.load align=1
            (i32.sub (i32.add (local.get $i) (local.get $m)) (i32.const 16))))
        (local.set $r
          (i8x16.shuffle 15 14 13 12 11 10 9 8 7 6 5 4 3 2 1 0
            (local.get $r) (local.get $r)))
        (local.set $t (v128.or (local.get $r) (v128.const i32x4 0x20202020 0x20202020 0x20202020 0x20202020)))
        (local.set $r
          (v128.and
            (local.get $t)
            (v128.or
              (i8x16.lt_s
                (i8x16.add (local.get $t) (v128.const i32x4 0x1f1f1f1f 0x1f1f1f1f 0x1f1f1f1f 0x1f1f1f1f))
                (v128.const i8x16 -102 -102 -102 -102 -102 -102 -102 -102 -102 -102 -102 -102 -102 -102 -102 -102))
              (i8x16.lt_s
                (i8x16.add (local.get $r) (v128.const i32x4 0x50505050 0x50505050 0x50505050 0x50505050))
                (v128.const i8x16 -118 -118 -118 -118 -118 -118 -118 -118 -118 -118 -118 -118 -118 -118 -118 -118)))))

        (local.set $ne (i8x16.bitmask (i8x16.ne (local.get $l) (local.get $r))))
        (if (i32.eqz (local.get $ne))
          (then
            (if (i32.le_u (local.get $m) (i32.const 32))
              (then (return (i64.const 1))))
            (local.set $i (i32.add (local.get $i) (i32.const 16)))
            (local.set $m (i32.sub (local.get $m) (i32.const 32)))
            (br $main)))

        ;; first difference: skip ignorable bytes on whichever side has them
        (local.set $n (i32.shl (i32.const -1) (i32.ctz (local.get $ne))))
        (local.set $a
          (i32.ctz
            (i32.and
              (i32.or
                (i8x16.bitmask (i8x16.gt_s (local.get $l) (v128.const i64x2 0 0)))
                (i32.const 0x10000))
              (local.get $n))))
        (local.set $b
          (i32.ctz
            (i32.and
              (i32.or
                (i8x16.bitmask (i8x16.gt_s (local.get $r) (v128.const i64x2 0 0)))
                (i32.const 0x10000))
              (local.get $n))))
        ;; both sides stop at the same place: two real characters differ
        (if (i32.eq (local.get $a) (local.get $b))
          (then (return (i64.const 0))))
        (local.set $i (i32.add (local.get $i) (local.get $a)))
        (local.set $m
          (i32.sub (local.get $m) (i32.add (local.get $a) (local.get $b))))
        (br $main)))

    ;; 1..15 bytes remain: get them into one register without leaving memory
    (local.set $a (i32.and (local.get $i) (i32.const 65535)))
    (if (i32.or
          (i32.le_u (local.get $a) (i32.const 65520))
          (i32.gt_u (i32.add (local.get $a) (local.get $m)) (i32.const 65536)))
      (then
        (local.set $w (v128.load align=1 (local.get $i)))
        (local.set $e (local.get $m)))
      (else
        (local.set $w (v128.load align=1 (i32.and (local.get $i) (i32.const -16))))
        (local.set $s (i32.and (local.get $i) (i32.const 15)))
        (local.set $e (i32.add (local.get $s) (local.get $m)))))

    (local.set $t (v128.or (local.get $w) (v128.const i32x4 0x20202020 0x20202020 0x20202020 0x20202020)))
    (local.set $w
      (v128.and
        (local.get $t)
        (v128.or
          (i8x16.lt_s
            (i8x16.add (local.get $t) (v128.const i32x4 0x1f1f1f1f 0x1f1f1f1f 0x1f1f1f1f 0x1f1f1f1f))
            (v128.const i8x16 -102 -102 -102 -102 -102 -102 -102 -102 -102 -102 -102 -102 -102 -102 -102 -102))
          (i8x16.lt_s
            (i8x16.add (local.get $w) (v128.const i32x4 0x50505050 0x50505050 0x50505050 0x50505050))
            (v128.const i8x16 -118 -118 -118 -118 -118 -118 -118 -118 -118 -118 -118 -118 -118 -118 -118 -118)))))

    (loop $small
      (local.set $l
        (i8x16.swizzle
          (local.get $w)
          (i8x16.add
            (i8x16.splat (local.get $s))
            (v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15))))
      (local.set $r
        (i8x16.swizzle
          (local.get $w)
          (i8x16.sub
            (i8x16.splat (i32.sub (local.get $e) (i32.const 1)))
            (v128.const i8x16 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15))))
      (local.set $n
        (i32.ctz
          (i32.or
            (i8x16.bitmask (i8x16.ne (local.get $l) (local.get $r)))
            (i32.const 0x10000))))
      (if (i32.ge_s (local.get $n) (i32.sub (local.get $e) (local.get $s)))
        (then (return (i64.const 1))))
      (local.set $n (i32.shl (i32.const -1) (local.get $n)))
      (local.set $a
        (i32.ctz
          (i32.and
            (i32.or
              (i8x16.bitmask (i8x16.gt_s (local.get $l) (v128.const i64x2 0 0)))
              (i32.const 0x10000))
            (local.get $n))))
      (local.set $b
        (i32.ctz
          (i32.and
            (i32.or
              (i8x16.bitmask (i8x16.gt_s (local.get $r) (v128.const i64x2 0 0)))
              (i32.const 0x10000))
            (local.get $n))))
      (if (i32.eq (local.get $a) (local.get $b))
        (then (return (i64.const 0))))
      (local.set $s (i32.add (local.get $s) (local.get $a)))
      (local.set $e (i32.sub (local.get $e) (local.get $b)))
      (br $small))
    (unreachable))
)