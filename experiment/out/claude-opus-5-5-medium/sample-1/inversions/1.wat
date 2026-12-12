(module
  (memory (export "memory") 32)
  ;; Layout:
  ;;   0x0000  top counters   16 x u32
  ;;   0x0100  mask table     64 zero bytes, then 64 0xff bytes
  ;;   0x0200  level-2 counters 256 x u16
  ;;   0x1000  level-1 counters 2048 x u16
  ;;   0x2000  radix histogram  2048 x u32
  ;;   0x4000  bitset           16 KiB
  ;;   65536   buffer A, 917632 buffer B
  (data (i32.const 0x140) "\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff\ff")

  ;; Stable LSD radix sort on kb key bits starting at bit 17.
  ;; Returns the buffer that holds the result.
  (func $sort (param $src i32) (param $n i32) (param $kb i32) (result i32)
    (local $dst i32) (local $passes i32) (local $w i32) (local $mask i32)
    (local $sh i64) (local $p i32) (local $end i32) (local $d i32)
    (local $pos i32) (local $c i32) (local $x i64) (local $cend i32)
    (local.set $w (select (i32.const 8) (i32.const 11)
      (i32.lt_u (local.get $n) (i32.const 1500))))
    (local.set $passes
      (i32.div_u
        (i32.sub (i32.add (local.get $kb) (local.get $w)) (i32.const 1))
        (local.get $w)))
    (local.set $w
      (i32.div_u
        (i32.sub (i32.add (local.get $kb) (local.get $passes)) (i32.const 1))
        (local.get $passes)))
    (local.set $mask (i32.sub (i32.shl (i32.const 1) (local.get $w)) (i32.const 1)))
    (local.set $cend (i32.add (i32.const 0x2000) (i32.shl (i32.const 4) (local.get $w))))
    (local.set $sh (i64.const 17))
    (loop $pass
      (local.set $dst (i32.sub (i32.const 983168) (local.get $src)))
      (local.set $end (i32.add (local.get $src) (i32.shl (local.get $n) (i32.const 3))))
      (memory.fill (i32.const 0x2000) (i32.const 0) (i32.shl (i32.const 4) (local.get $w)))
      ;; histogram
      (local.set $p (local.get $src))
      (loop $h
        (local.set $d
          (i32.shl
            (i32.and
              (i32.wrap_i64 (i64.shr_u (i64.load (local.get $p)) (local.get $sh)))
              (local.get $mask))
            (i32.const 2)))
        (i32.store offset=0x2000 (local.get $d)
          (i32.add (i32.load offset=0x2000 (local.get $d)) (i32.const 8)))
        (br_if $h (i32.lt_u
          (local.tee $p (i32.add (local.get $p) (i32.const 8)))
          (local.get $end))))
      ;; prefix sums as destination addresses
      (local.set $pos (local.get $dst))
      (local.set $d (i32.const 0x2000))
      (loop $s
        (local.set $c (i32.load (local.get $d)))
        (i32.store (local.get $d) (local.get $pos))
        (local.set $pos (i32.add (local.get $pos) (local.get $c)))
        (br_if $s (i32.lt_u
          (local.tee $d (i32.add (local.get $d) (i32.const 4)))
          (local.get $cend))))
      ;; scatter
      (local.set $p (local.get $src))
      (loop $m
        (local.set $x (i64.load (local.get $p)))
        (local.set $d
          (i32.shl
            (i32.and
              (i32.wrap_i64 (i64.shr_u (local.get $x) (local.get $sh)))
              (local.get $mask))
            (i32.const 2)))
        (local.set $pos (i32.load offset=0x2000 (local.get $d)))
        (i64.store (local.get $pos) (local.get $x))
        (i32.store offset=0x2000 (local.get $d) (i32.add (local.get $pos) (i32.const 8)))
        (br_if $m (i32.lt_u
          (local.tee $p (i32.add (local.get $p) (i32.const 8)))
          (local.get $end))))
      (local.set $src (local.get $dst))
      (local.set $sh (i64.add (local.get $sh) (i64.extend_i32_u (local.get $w))))
      (br_if $pass (local.tee $passes (i32.sub (local.get $passes) (i32.const 1)))))
    (local.get $src))

  ;; Quadratic SIMD count for short lists (n >= 2).
  (func $brute (param $ptr i32) (param $n i32) (result i64)
    (local $i i32) (local $j i32) (local $end i32) (local $x v128) (local $acc v128)
    (local.set $end (i32.add (local.get $ptr) (i32.shl (local.get $n) (i32.const 3))))
    (local.set $i (i32.add (local.get $ptr) (i32.const 8)))
    (loop $o
      (local.set $x (v128.load64_splat (local.get $i)))
      (local.set $j (local.get $ptr))
      (loop $in
        ;; an odd tail also compares the element with itself, which adds 0
        (local.set $acc (i64x2.sub (local.get $acc)
          (i64x2.gt_s (v128.load (local.get $j)) (local.get $x))))
        (br_if $in (i32.lt_u
          (local.tee $j (i32.add (local.get $j) (i32.const 16)))
          (local.get $i))))
      (br_if $o (i32.lt_u
        (local.tee $i (i32.add (local.get $i) (i32.const 8)))
        (local.get $end))))
    (i64.add
      (i64x2.extract_lane 0 (local.get $acc))
      (i64x2.extract_lane 1 (local.get $acc))))

  (func (export "inversions") (param $ptr i32) (param $n i32) (result i64)
    (local $p i32) (local $end i32) (local $q i32) (local $x i64)
    (local $min i64) (local $max i64) (local $bits i32) (local $src i32)
    (local $idx i64) (local $a i32) (local $t i32) (local $bit i64)
    (local $word i64) (local $sum i64) (local $m i32)
    (if (i32.lt_s (local.get $n) (i32.const 2)) (then (return (i64.const 0))))
    (if (i32.le_u (local.get $n) (i32.const 64))
      (then (return (call $brute (local.get $ptr) (local.get $n)))))
    ;; value range
    (local.set $end (i32.add (local.get $ptr) (i32.shl (local.get $n) (i32.const 3))))
    (local.set $min (i64.load (local.get $ptr)))
    (local.set $max (local.get $min))
    (local.set $p (i32.add (local.get $ptr) (i32.const 8)))
    (loop $r
      (local.set $x (i64.load (local.get $p)))
      (local.set $min (select (local.get $x) (local.get $min)
        (i64.lt_s (local.get $x) (local.get $min))))
      (local.set $max (select (local.get $x) (local.get $max)
        (i64.gt_s (local.get $x) (local.get $max))))
      (br_if $r (i32.lt_u
        (local.tee $p (i32.add (local.get $p) (i32.const 8)))
        (local.get $end))))
    (if (i64.eq (local.get $min) (local.get $max)) (then (return (i64.const 0))))
    (local.set $bits (i32.wrap_i64 (i64.sub (i64.const 64)
      (i64.clz (i64.sub (local.get $max) (local.get $min))))))
    ;; pack (value - min) << 17 | index
    (local.set $p (local.get $ptr))
    (local.set $q (i32.const 65536))
    (loop $k
      (i64.store (local.get $q)
        (i64.or
          (i64.shl (i64.sub (i64.load (local.get $p)) (local.get $min)) (i64.const 17))
          (local.get $idx)))
      (local.set $idx (i64.add (local.get $idx) (i64.const 1)))
      (local.set $q (i32.add (local.get $q) (i32.const 8)))
      (br_if $k (i32.lt_u
        (local.tee $p (i32.add (local.get $p) (i32.const 8)))
        (local.get $end))))
    (if (i32.le_u (local.get $bits) (i32.const 47))
      (then
        (local.set $src (call $sort (i32.const 65536) (local.get $n) (local.get $bits))))
      (else
        ;; wide range: sort by the low 33 bits, then by the remaining high bits
        (local.set $src (call $sort (i32.const 65536) (local.get $n) (i32.const 33)))
        (local.set $p (local.get $src))
        (local.set $end (i32.add (local.get $src) (i32.shl (local.get $n) (i32.const 3))))
        (loop $k2
          (local.set $idx (i64.and (i64.load (local.get $p)) (i64.const 0x1ffff)))
          (i64.store (local.get $p)
            (i64.or
              (i64.shl
                (i64.shr_u
                  (i64.sub
                    (i64.load (i32.add (local.get $ptr)
                      (i32.shl (i32.wrap_i64 (local.get $idx)) (i32.const 3))))
                    (local.get $min))
                  (i64.const 33))
                (i64.const 17))
              (local.get $idx)))
          (br_if $k2 (i32.lt_u
            (local.tee $p (i32.add (local.get $p) (i32.const 8)))
            (local.get $end))))
        (local.set $src (call $sort (local.get $src) (local.get $n)
          (i32.sub (local.get $bits) (i32.const 33))))))
    ;; clear the rank structure
    (memory.fill (i32.const 0) (i32.const 0) (i32.const 64))
    (memory.fill (i32.const 0x200) (i32.const 0) (i32.const 512))
    (memory.fill (i32.const 0x1000) (i32.const 0)
      (i32.shl (i32.add (i32.shr_u (local.get $n) (i32.const 9)) (i32.const 1)) (i32.const 4)))
    (memory.fill (i32.const 0x4000) (i32.const 0)
      (i32.shl (i32.add (i32.shr_u (local.get $n) (i32.const 6)) (i32.const 1)) (i32.const 3)))
    ;; insert positions in value order, summing how many inserted ones lie before each
    (local.set $p (local.get $src))
    (local.set $end (i32.add (local.get $src) (i32.shl (local.get $n) (i32.const 3))))
    (loop $c
      (local.set $x (i64.and (i64.load (local.get $p)) (i64.const 0x1ffff)))
      (local.set $q (i32.wrap_i64 (local.get $x)))
      (local.set $bit (i64.shl (i64.const 1) (local.get $x)))
      (local.set $a (i32.and (i32.shr_u (local.get $q) (i32.const 3)) (i32.const -8)))
      (local.set $word (i64.load offset=0x4000 (local.get $a)))
      (i64.store offset=0x4000 (local.get $a) (i64.or (local.get $word) (local.get $bit)))
      (local.set $t (i32.shl (i32.shr_u (local.get $q) (i32.const 13)) (i32.const 2)))
      (local.set $sum
        (i64.add
          (i64.add (local.get $sum)
            (i64.popcnt (i64.and (local.get $word)
              (i64.sub (local.get $bit) (i64.const 1)))))
          (i64.extend_i32_u
            (i32.add
              (i32.add
                (i32.load (local.get $t))
                (i32.load16_u offset=0x200
                  (i32.and (i32.shr_u (local.get $q) (i32.const 8)) (i32.const -2))))
              (i32.load16_u offset=0x1000
                (i32.and (i32.shr_u (local.get $q) (i32.const 5)) (i32.const -2)))))))
      ;; level 1: later words in the same 512-position block
      (local.set $a (i32.and (i32.shr_u (local.get $q) (i32.const 5)) (i32.const -16)))
      (local.set $m (i32.sub (i32.const 0x13e)
        (i32.and (i32.shr_u (local.get $q) (i32.const 5)) (i32.const 14))))
      (v128.store offset=0x1000 (local.get $a)
        (i16x8.sub (v128.load offset=0x1000 (local.get $a))
          (v128.load align=1 (local.get $m))))
      ;; level 2: later 512-blocks in the same 8192-position block
      (local.set $a (i32.and (i32.shr_u (local.get $q) (i32.const 8)) (i32.const -32)))
      (local.set $m (i32.sub (i32.const 0x13e)
        (i32.and (i32.shr_u (local.get $q) (i32.const 8)) (i32.const 30))))
      (v128.store offset=0x200 (local.get $a)
        (i16x8.sub (v128.load offset=0x200 (local.get $a))
          (v128.load align=1 (local.get $m))))
      (v128.store offset=0x210 (local.get $a)
        (i16x8.sub (v128.load offset=0x210 (local.get $a))
          (v128.load offset=16 align=1 (local.get $m))))
      ;; top: later 8192-blocks
      (local.set $m (i32.sub (i32.const 0x13c) (local.get $t)))
      (v128.store (i32.const 0)
        (i32x4.sub (v128.load (i32.const 0))
          (v128.load align=1 (local.get $m))))
      (v128.store (i32.const 16)
        (i32x4.sub (v128.load (i32.const 16))
          (v128.load offset=16 align=1 (local.get $m))))
      (v128.store (i32.const 32)
        (i32x4.sub (v128.load (i32.const 32))
          (v128.load offset=32 align=1 (local.get $m))))
      (v128.store (i32.const 48)
        (i32x4.sub (v128.load (i32.const 48))
          (v128.load offset=48 align=1 (local.get $m))))
      (br_if $c (i32.lt_u
        (local.tee $p (i32.add (local.get $p) (i32.const 8)))
        (local.get $end))))
    ;; all pairs minus the non-inverted ones
    (local.set $x (i64.extend_i32_u (local.get $n)))
    (i64.sub
      (i64.shr_u
        (i64.mul (local.get $x) (i64.sub (local.get $x) (i64.const 1)))
        (i64.const 1))
      (local.get $sum)))
)