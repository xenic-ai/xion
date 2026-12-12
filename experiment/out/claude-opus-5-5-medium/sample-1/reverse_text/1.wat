(module
  (memory (export "memory") 16)
  (func (export "reverse_text") (param $lo i32) (param $n i32) (result i64)
    (local $hi i32) (local $t i32)
    (local $a v128) (local $b v128) (local $c v128) (local $d v128)
    (local.set $hi (i32.add (local.get $lo) (local.get $n)))
    ;; 64 bytes per step: 32 from each end
    (if (i32.ge_u (local.get $n) (i32.const 64))
      (then
        (loop $l
          (local.set $hi (i32.sub (local.get $hi) (i32.const 32)))
          (local.set $a (v128.load (local.get $lo)))
          (local.set $b (v128.load offset=16 (local.get $lo)))
          (local.set $c (v128.load (local.get $hi)))
          (local.set $d (v128.load offset=16 (local.get $hi)))
          (v128.store (local.get $lo)
            (i8x16.shuffle 15 14 13 12 11 10 9 8 7 6 5 4 3 2 1 0
              (local.get $d) (local.get $d)))
          (v128.store offset=16 (local.get $lo)
            (i8x16.shuffle 15 14 13 12 11 10 9 8 7 6 5 4 3 2 1 0
              (local.get $c) (local.get $c)))
          (v128.store (local.get $hi)
            (i8x16.shuffle 15 14 13 12 11 10 9 8 7 6 5 4 3 2 1 0
              (local.get $b) (local.get $b)))
          (v128.store offset=16 (local.get $hi)
            (i8x16.shuffle 15 14 13 12 11 10 9 8 7 6 5 4 3 2 1 0
              (local.get $a) (local.get $a)))
          (local.set $lo (i32.add (local.get $lo) (i32.const 32)))
          (local.set $n (i32.sub (local.get $n) (i32.const 64)))
          (br_if $l (i32.ge_u (local.get $n) (i32.const 64))))))
    ;; at most one 32-byte step
    (if (i32.ge_u (local.get $n) (i32.const 32))
      (then
        (local.set $hi (i32.sub (local.get $hi) (i32.const 16)))
        (local.set $a (v128.load (local.get $lo)))
        (local.set $b (v128.load (local.get $hi)))
        (v128.store (local.get $lo)
          (i8x16.shuffle 15 14 13 12 11 10 9 8 7 6 5 4 3 2 1 0
            (local.get $b) (local.get $b)))
        (v128.store (local.get $hi)
          (i8x16.shuffle 15 14 13 12 11 10 9 8 7 6 5 4 3 2 1 0
            (local.get $a) (local.get $a)))
        (local.set $lo (i32.add (local.get $lo) (i32.const 16)))
        (local.set $n (i32.sub (local.get $n) (i32.const 32)))))
    ;; 16..31 left: overlapping ends, both loaded before storing
    (if (i32.ge_u (local.get $n) (i32.const 16))
      (then
        (local.set $hi (i32.sub (local.get $hi) (i32.const 16)))
        (local.set $a (v128.load (local.get $lo)))
        (local.set $b (v128.load (local.get $hi)))
        (v128.store (local.get $lo)
          (i8x16.shuffle 15 14 13 12 11 10 9 8 7 6 5 4 3 2 1 0
            (local.get $b) (local.get $b)))
        (v128.store (local.get $hi)
          (i8x16.shuffle 15 14 13 12 11 10 9 8 7 6 5 4 3 2 1 0
            (local.get $a) (local.get $a)))
        (return (i64.const 0))))
    ;; 8..15 left
    (if (i32.ge_u (local.get $n) (i32.const 8))
      (then
        (local.set $hi (i32.sub (local.get $hi) (i32.const 8)))
        (local.set $a
          (v128.load64_lane 1 (local.get $hi)
            (v128.load64_zero (local.get $lo))))
        (local.set $a
          (i8x16.shuffle 15 14 13 12 11 10 9 8 7 6 5 4 3 2 1 0
            (local.get $a) (local.get $a)))
        (v128.store64_lane 0 (local.get $lo) (local.get $a))
        (v128.store64_lane 1 (local.get $hi) (local.get $a))
        (return (i64.const 0))))
    ;; 4..7 left
    (if (i32.ge_u (local.get $n) (i32.const 4))
      (then
        (local.set $hi (i32.sub (local.get $hi) (i32.const 4)))
        (local.set $a
          (v128.load32_lane 1 (local.get $hi)
            (v128.load32_zero (local.get $lo))))
        (local.set $a
          (i8x16.shuffle 7 6 5 4 3 2 1 0 15 14 13 12 11 10 9 8
            (local.get $a) (local.get $a)))
        (v128.store32_lane 0 (local.get $lo) (local.get $a))
        (v128.store32_lane 1 (local.get $hi) (local.get $a))
        (return (i64.const 0))))
    ;; 2..3 left
    (if (i32.ge_u (local.get $n) (i32.const 2))
      (then
        (local.set $hi (i32.sub (local.get $hi) (i32.const 1)))
        (local.set $t (i32.load8_u (local.get $lo)))
        (i32.store8 (local.get $lo) (i32.load8_u (local.get $hi)))
        (i32.store8 (local.get $hi) (local.get $t))))
    (i64.const 0)))