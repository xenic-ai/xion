(module
  (memory (export "memory") 16)
  (func (export "count_words") (param $p i32) (param $len i32) (result i64)
    (local $rem i32) (local $n i32) (local $c i32) (local $prevb i32) (local $cnt i32)
    (local $x v128) (local $prev v128) (local $a v128) (local $b v128)
    (local $acc v128) (local $total v128)
    (local $sp v128) (local $tab v128) (local $nl v128)
    (local.set $rem (local.get $len))

    ;; short texts: scalar
    (if (i32.lt_u (local.get $len) (i32.const 16))
      (then
        (if (i32.eqz (local.get $len)) (then (return (i64.const 0))))
        (local.set $prevb (i32.const 1))
        (loop $s
          (local.set $c (i32.load8_u (local.get $p)))
          (local.set $c
            (i32.or
              (i32.eq (local.get $c) (i32.const 32))
              (i32.lt_u (i32.sub (local.get $c) (i32.const 9)) (i32.const 2))))
          (local.set $cnt
            (i32.add (local.get $cnt)
              (i32.gt_u (local.get $prevb) (local.get $c))))
          (local.set $prevb (local.get $c))
          (local.set $p (i32.add (local.get $p) (i32.const 1)))
          (br_if $s (local.tee $rem (i32.sub (local.get $rem) (i32.const 1)))))
        (return (i64.extend_i32_u (local.get $cnt)))))

    (local.set $sp (i8x16.splat (i32.const 32)))
    (local.set $tab (i8x16.splat (i32.const 9)))
    (local.set $nl (i8x16.splat (i32.const 10)))
    ;; the position before the text counts as a separator
    (local.set $prev (i8x16.splat (i32.const -1)))

    (block $done
      (loop $outer
        (local.set $n (i32.shr_u (local.get $rem) (i32.const 6)))
        (br_if $done (i32.eqz (local.get $n)))
        (if (i32.gt_u (local.get $n) (i32.const 63))
          (then (local.set $n (i32.const 63))))
        (local.set $rem (i32.sub (local.get $rem) (i32.shl (local.get $n) (i32.const 6))))
        (local.set $acc (v128.const i64x2 0 0))
        (loop $in
          ;; block 0
          (local.set $x (v128.load (local.get $p)))
          (local.set $a
            (v128.or
              (v128.or
                (i8x16.eq (local.get $x) (local.get $sp))
                (i8x16.eq (local.get $x) (local.get $tab)))
              (i8x16.eq (local.get $x) (local.get $nl))))
          (local.set $acc
            (i8x16.sub (local.get $acc)
              (v128.andnot
                (i8x16.shuffle 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30
                  (local.get $prev) (local.get $a))
                (local.get $a))))
          ;; block 1
          (local.set $x (v128.load offset=16 (local.get $p)))
          (local.set $b
            (v128.or
              (v128.or
                (i8x16.eq (local.get $x) (local.get $sp))
                (i8x16.eq (local.get $x) (local.get $tab)))
              (i8x16.eq (local.get $x) (local.get $nl))))
          (local.set $acc
            (i8x16.sub (local.get $acc)
              (v128.andnot
                (i8x16.shuffle 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30
                  (local.get $a) (local.get $b))
                (local.get $b))))
          ;; block 2
          (local.set $x (v128.load offset=32 (local.get $p)))
          (local.set $a
            (v128.or
              (v128.or
                (i8x16.eq (local.get $x) (local.get $sp))
                (i8x16.eq (local.get $x) (local.get $tab)))
              (i8x16.eq (local.get $x) (local.get $nl))))
          (local.set $acc
            (i8x16.sub (local.get $acc)
              (v128.andnot
                (i8x16.shuffle 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30
                  (local.get $b) (local.get $a))
                (local.get $a))))
          ;; block 3
          (local.set $x (v128.load offset=48 (local.get $p)))
          (local.set $prev
            (v128.or
              (v128.or
                (i8x16.eq (local.get $x) (local.get $sp))
                (i8x16.eq (local.get $x) (local.get $tab)))
              (i8x16.eq (local.get $x) (local.get $nl))))
          (local.set $acc
            (i8x16.sub (local.get $acc)
              (v128.andnot
                (i8x16.shuffle 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30
                  (local.get $a) (local.get $prev))
                (local.get $prev))))
          (local.set $p (i32.add (local.get $p) (i32.const 64)))
          (br_if $in (local.tee $n (i32.sub (local.get $n) (i32.const 1)))))
        (local.set $total
          (i32x4.add (local.get $total)
            (i32x4.extadd_pairwise_i16x8_u
              (i16x8.extadd_pairwise_i8x16_u (local.get $acc)))))
        (br $outer)))

    ;; up to three whole 16-byte blocks
    (local.set $acc (v128.const i64x2 0 0))
    (block $done16
      (loop $l16
        (br_if $done16 (i32.lt_u (local.get $rem) (i32.const 16)))
        (local.set $x (v128.load (local.get $p)))
        (local.set $a
          (v128.or
            (v128.or
              (i8x16.eq (local.get $x) (local.get $sp))
              (i8x16.eq (local.get $x) (local.get $tab)))
            (i8x16.eq (local.get $x) (local.get $nl))))
        (local.set $acc
          (i8x16.sub (local.get $acc)
            (v128.andnot
              (i8x16.shuffle 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30
                (local.get $prev) (local.get $a))
              (local.get $a))))
        (local.set $prev (local.get $a))
        (local.set $p (i32.add (local.get $p) (i32.const 16)))
        (local.set $rem (i32.sub (local.get $rem) (i32.const 16)))
        (br $l16)))
    (local.set $total
      (i32x4.add (local.get $total)
        (i32x4.extadd_pairwise_i16x8_u
          (i16x8.extadd_pairwise_i8x16_u (local.get $acc)))))

    ;; last 1..15 bytes, using a block that overlaps the previous one
    (if (local.get $rem)
      (then
        (local.set $x
          (v128.load
            (i32.sub (i32.add (local.get $p) (local.get $rem)) (i32.const 16))))
        (local.set $c
          (i8x16.bitmask
            (v128.or
              (v128.or
                (i8x16.eq (local.get $x) (local.get $sp))
                (i8x16.eq (local.get $x) (local.get $tab)))
              (i8x16.eq (local.get $x) (local.get $nl)))))
        (local.set $cnt
          (i32.popcnt
            (i32.shr_u
              (i32.and
                (i32.shl (local.get $c) (i32.const 1))
                (i32.xor (local.get $c) (i32.const 65535)))
              (i32.sub (i32.const 16) (local.get $rem)))))))

    (local.set $total
      (i32x4.add (local.get $total)
        (i8x16.shuffle 8 9 10 11 12 13 14 15 0 1 2 3 4 5 6 7
          (local.get $total) (local.get $total))))
    (i64.extend_i32_u
      (i32.add (local.get $cnt)
        (i32.add
          (i32x4.extract_lane 0 (local.get $total))
          (i32x4.extract_lane 1 (local.get $total)))))))