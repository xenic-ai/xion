(module
  (memory (export "memory") 16)
  ;; Layout:
  ;; 0x0000  match table for a strip: 256 entries * 32 bytes (always left zeroed)
  ;; 0x2000  match table for short patterns: 256 * 8 bytes (always left zeroed)
  ;; 0x2800  strip state: Pv(32) Mv(32) hp(32) hm(32)
  ;; 0x2900  initial Pv (32)
  ;; 0x10040 horizontal +1 flags, 0x40440 horizontal -1 flags (byte per column)
  ;; 0x70840 text as u16, scaled by 32, 1-based

  (func $run (param $t i32) (param $end i32)
    (local $a0 i32) (local $a1 i32) (local $a2 i32) (local $a3 i32)
    (local $pv0 v128) (local $pv1 v128) (local $mv0 v128) (local $mv1 v128)
    (local $hp0 v128) (local $hp1 v128) (local $hm0 v128) (local $hm1 v128)
    (local $np0 v128) (local $np1 v128) (local $nm0 v128) (local $nm1 v128)
    (local $e v128) (local $xv v128) (local $xh v128) (local $ph v128) (local $mh v128)
    (local.set $a0 (i32.load16_u offset=0x7083E (i32.shl (local.get $t) (i32.const 1))))
    (local.set $a1 (i32.load16_u offset=0x7083C (i32.shl (local.get $t) (i32.const 1))))
    (local.set $a2 (i32.load16_u offset=0x7083A (i32.shl (local.get $t) (i32.const 1))))
    (local.set $pv0 (v128.load offset=0x2800 (i32.const 0)))
    (local.set $pv1 (v128.load offset=0x2810 (i32.const 0)))
    (local.set $mv0 (v128.load offset=0x2820 (i32.const 0)))
    (local.set $mv1 (v128.load offset=0x2830 (i32.const 0)))
    (local.set $hp0 (v128.load offset=0x2840 (i32.const 0)))
    (local.set $hp1 (v128.load offset=0x2850 (i32.const 0)))
    (local.set $hm0 (v128.load offset=0x2860 (i32.const 0)))
    (local.set $hm1 (v128.load offset=0x2870 (i32.const 0)))
    (loop $l
      (local.set $a3 (local.get $a2))
      (local.set $a2 (local.get $a1))
      (local.set $a1 (local.get $a0))
      (local.set $a0 (i32.load16_u offset=0x70840 (i32.shl (local.get $t) (i32.const 1))))
      ;; incoming horizontal deltas
      (local.set $np1 (i8x16.shuffle 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23
        (local.get $hp0) (local.get $hp1)))
      (local.set $nm1 (i8x16.shuffle 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23
        (local.get $hm0) (local.get $hm1)))
      (local.set $np0 (i8x16.shuffle 0 1 2 3 4 5 6 7 16 17 18 19 20 21 22 23
        (v128.load8_lane offset=0x10040 0 (local.get $t) (v128.const i64x2 0 0))
        (local.get $hp0)))
      (local.set $nm0 (i8x16.shuffle 0 1 2 3 4 5 6 7 16 17 18 19 20 21 22 23
        (v128.load8_lane offset=0x40440 0 (local.get $t) (v128.const i64x2 0 0))
        (local.get $hm0)))
      ;; blocks 0,1
      (local.set $e (v128.load64_lane offset=8 1 (local.get $a1)
        (v128.load64_zero (local.get $a0))))
      (local.set $xv (v128.or (local.get $e) (local.get $mv0)))
      (local.set $e (v128.or (local.get $e) (local.get $nm0)))
      (local.set $xh (v128.or (local.get $e)
        (v128.xor (local.get $pv0)
          (i64x2.add (local.get $pv0) (v128.and (local.get $e) (local.get $pv0))))))
      (local.set $ph (v128.or (local.get $mv0)
        (v128.not (v128.or (local.get $xh) (local.get $pv0)))))
      (local.set $mh (v128.and (local.get $pv0) (local.get $xh)))
      (local.set $hp0 (i64x2.shr_u (local.get $ph) (i32.const 63)))
      (local.set $hm0 (i64x2.shr_u (local.get $mh) (i32.const 63)))
      (local.set $ph (v128.or (i64x2.add (local.get $ph) (local.get $ph)) (local.get $np0)))
      (local.set $mh (v128.or (i64x2.add (local.get $mh) (local.get $mh)) (local.get $nm0)))
      (local.set $pv0 (v128.or (local.get $mh)
        (v128.not (v128.or (local.get $xv) (local.get $ph)))))
      (local.set $mv0 (v128.and (local.get $ph) (local.get $xv)))
      ;; blocks 2,3
      (local.set $e (v128.load64_lane offset=24 1 (local.get $a3)
        (v128.load64_zero offset=16 (local.get $a2))))
      (local.set $xv (v128.or (local.get $e) (local.get $mv1)))
      (local.set $e (v128.or (local.get $e) (local.get $nm1)))
      (local.set $xh (v128.or (local.get $e)
        (v128.xor (local.get $pv1)
          (i64x2.add (local.get $pv1) (v128.and (local.get $e) (local.get $pv1))))))
      (local.set $ph (v128.or (local.get $mv1)
        (v128.not (v128.or (local.get $xh) (local.get $pv1)))))
      (local.set $mh (v128.and (local.get $pv1) (local.get $xh)))
      (local.set $hp1 (i64x2.shr_u (local.get $ph) (i32.const 63)))
      (local.set $hm1 (i64x2.shr_u (local.get $mh) (i32.const 63)))
      (local.set $ph (v128.or (i64x2.add (local.get $ph) (local.get $ph)) (local.get $np1)))
      (local.set $mh (v128.or (i64x2.add (local.get $mh) (local.get $mh)) (local.get $nm1)))
      (local.set $pv1 (v128.or (local.get $mh)
        (v128.not (v128.or (local.get $xv) (local.get $ph)))))
      (local.set $mv1 (v128.and (local.get $ph) (local.get $xv)))
      ;; outgoing deltas of the strip, for column t-3
      (v128.store8_lane offset=0x1003D 8 (local.get $t) (local.get $hp1))
      (v128.store8_lane offset=0x4043D 8 (local.get $t) (local.get $hm1))
      (local.set $t (i32.add (local.get $t) (i32.const 1)))
      (br_if $l (i32.le_s (local.get $t) (local.get $end))))
    (v128.store offset=0x2800 (i32.const 0) (local.get $pv0))
    (v128.store offset=0x2810 (i32.const 0) (local.get $pv1))
    (v128.store offset=0x2820 (i32.const 0) (local.get $mv0))
    (v128.store offset=0x2830 (i32.const 0) (local.get $mv1))
    (v128.store offset=0x2840 (i32.const 0) (local.get $hp0))
    (v128.store offset=0x2850 (i32.const 0) (local.get $hp1))
    (v128.store offset=0x2860 (i32.const 0) (local.get $hm0))
    (v128.store offset=0x2870 (i32.const 0) (local.get $hm1)))

  ;; reset blocks k..3 to their initial vertical deltas
  (func $reset (param $k i32)
    (local $p i32)
    (local.set $p (i32.shl (local.get $k) (i32.const 3)))
    (loop $l
      (i64.store offset=0x2800 (local.get $p) (i64.load offset=0x2900 (local.get $p)))
      (i64.store offset=0x2820 (local.get $p) (i64.const 0))
      (local.set $p (i32.add (local.get $p) (i32.const 8)))
      (br_if $l (i32.lt_u (local.get $p) (i32.const 32)))))

  ;; sum of cnt 0/1 bytes
  (func $sum (param $p i32) (param $cnt i32) (result i32)
    (local $s i32)
    (block $d
      (loop $l
        (br_if $d (i32.lt_s (local.get $cnt) (i32.const 8)))
        (local.set $s (i32.add (local.get $s)
          (i32.wrap_i64 (i64.popcnt (i64.load (local.get $p))))))
        (local.set $p (i32.add (local.get $p) (i32.const 8)))
        (local.set $cnt (i32.sub (local.get $cnt) (i32.const 8)))
        (br $l)))
    (block $d2
      (loop $l2
        (br_if $d2 (i32.le_s (local.get $cnt) (i32.const 0)))
        (local.set $s (i32.add (local.get $s) (i32.load8_u (local.get $p))))
        (local.set $p (i32.add (local.get $p) (i32.const 1)))
        (local.set $cnt (i32.sub (local.get $cnt) (i32.const 1)))
        (br $l2)))
    (local.get $s))

  ;; banded distance: diagonals -e .. (n-m)+e are covered
  (func $pass (param $pa i32) (param $m i32) (param $n i32) (param $e i32) (result i32)
    (local $r0 i32) (local $jlo i32) (local $jhi i32) (local $s i32)
    (local $i i32) (local $i0 i32) (local $q i32) (local $next i32) (local $pad i32)
    (memory.fill (i32.const 0x10040) (i32.const 1) (i32.add (local.get $n) (i32.const 8)))
    (memory.fill (i32.const 0x40440) (i32.const 0) (i32.add (local.get $n) (i32.const 8)))
    (local.set $pad (i32.and (i32.sub (i32.const 0) (local.get $m)) (i32.const 255)))
    (local.set $r0 (i32.sub (i32.const 0) (local.get $pad)))
    (local.set $s (local.get $r0))
    ;; initial Pv: zero in the padding rows
    (loop $k
      (i64.store offset=0x2900 (local.get $i)
        (if (result i64) (i32.ge_s (local.get $pad) (i32.const 64))
          (then (i64.const 0))
          (else
            (if (result i64) (i32.gt_s (local.get $pad) (i32.const 0))
              (then (i64.shl (i64.const -1) (i64.extend_i32_u (local.get $pad))))
              (else (i64.const -1))))))
      (local.set $pad (i32.sub (local.get $pad) (i32.const 64)))
      (local.set $i (i32.add (local.get $i) (i32.const 8)))
      (br_if $k (i32.lt_u (local.get $i) (i32.const 32))))
    (loop $strip
      (local.set $i0 (select (i32.sub (i32.const 0) (local.get $r0)) (i32.const 0)
        (i32.lt_s (local.get $r0) (i32.const 0))))
      ;; build match table
      (local.set $i (local.get $i0))
      (loop $b
        (local.set $q (i32.add
          (i32.shl (i32.load8_u (i32.add (local.get $pa) (i32.add (local.get $r0) (local.get $i))))
            (i32.const 5))
          (i32.shl (i32.shr_u (local.get $i) (i32.const 6)) (i32.const 3))))
        (i64.store (local.get $q) (i64.or (i64.load (local.get $q))
          (i64.shl (i64.const 1) (i64.extend_i32_u (local.get $i)))))
        (local.set $i (i32.add (local.get $i) (i32.const 1)))
        (br_if $b (i32.lt_u (local.get $i) (i32.const 256))))
      (local.set $jhi (i32.add (i32.add (local.get $r0) (i32.const 256))
        (i32.add (i32.sub (local.get $n) (local.get $m)) (local.get $e))))
      (if (i32.gt_s (local.get $jhi) (local.get $n))
        (then (local.set $jhi (local.get $n))))
      ;; staggered start
      (call $reset (i32.const 0))
      (call $run (i32.add (local.get $jlo) (i32.const 1)) (i32.add (local.get $jlo) (i32.const 1)))
      (call $reset (i32.const 1))
      (call $run (i32.add (local.get $jlo) (i32.const 2)) (i32.add (local.get $jlo) (i32.const 2)))
      (call $reset (i32.const 2))
      (call $run (i32.add (local.get $jlo) (i32.const 3)) (i32.add (local.get $jlo) (i32.const 3)))
      (call $reset (i32.const 3))
      (call $run (i32.add (local.get $jlo) (i32.const 4)) (i32.add (local.get $jhi) (i32.const 3)))
      ;; clear match table
      (local.set $i (local.get $i0))
      (loop $c
        (local.set $q
          (i32.shl (i32.load8_u (i32.add (local.get $pa) (i32.add (local.get $r0) (local.get $i))))
            (i32.const 5)))
        (v128.store (local.get $q) (v128.const i64x2 0 0))
        (v128.store offset=16 (local.get $q) (v128.const i64x2 0 0))
        (local.set $i (i32.add (local.get $i) (i32.const 1)))
        (br_if $c (i32.lt_u (local.get $i) (i32.const 256))))
      (v128.store offset=0x2900 (i32.const 0) (v128.const i64x2 -1 -1))
      (v128.store offset=0x2910 (i32.const 0) (v128.const i64x2 -1 -1))
      ;; advance
      (local.set $r0 (i32.add (local.get $r0) (i32.const 256)))
      (local.set $s (i32.add (local.get $s) (i32.const 256)))
      (if (i32.ge_s (local.get $r0) (local.get $m))
        (then (local.set $next (local.get $n)))
        (else
          (local.set $next (i32.sub (local.get $r0) (local.get $e)))
          (if (i32.lt_s (local.get $next) (i32.const 0))
            (then (local.set $next (i32.const 0))))))
      (local.set $s (i32.add (local.get $s)
        (i32.sub
          (call $sum (i32.add (local.get $jlo) (i32.const 0x10041))
            (i32.sub (local.get $next) (local.get $jlo)))
          (call $sum (i32.add (local.get $jlo) (i32.const 0x40441))
            (i32.sub (local.get $next) (local.get $jlo))))))
      (local.set $jlo (local.get $next))
      (br_if $strip (i32.lt_s (local.get $r0) (local.get $m))))
    (local.get $s))

  ;; pattern of 1..64 bytes
  (func $small (param $pa i32) (param $m i32) (param $pb i32) (param $n i32) (result i64)
    (local $i i32) (local $q i32) (local $end i32)
    (local $bit i64) (local $pv i64) (local $mv i64) (local $eq i64)
    (local $xh i64) (local $ph i64) (local $mh i64) (local $score i64)
    (local.set $pv (i64.shl (i64.const -1)
      (i64.extend_i32_u (i32.sub (i32.const 64) (local.get $m)))))
    (local.set $bit (i64.shl (i64.const 1)
      (i64.extend_i32_u (i32.sub (i32.const 64) (local.get $m)))))
    (loop $b
      (local.set $q (i32.shl (i32.load8_u (i32.add (local.get $pa) (local.get $i))) (i32.const 3)))
      (i64.store offset=0x2000 (local.get $q)
        (i64.or (i64.load offset=0x2000 (local.get $q)) (local.get $bit)))
      (local.set $bit (i64.shl (local.get $bit) (i64.const 1)))
      (local.set $i (i32.add (local.get $i) (i32.const 1)))
      (br_if $b (i32.lt_u (local.get $i) (local.get $m))))
    (local.set $score (i64.extend_i32_u (local.get $m)))
    (local.set $end (i32.add (local.get $pb) (local.get $n)))
    (loop $l
      (local.set $eq (i64.load offset=0x2000
        (i32.shl (i32.load8_u (local.get $pb)) (i32.const 3))))
      (local.set $xh (i64.or (local.get $eq)
        (i64.xor (local.get $pv)
          (i64.add (local.get $pv) (i64.and (local.get $eq) (local.get $pv))))))
      (local.set $eq (i64.or (local.get $eq) (local.get $mv)))
      (local.set $ph (i64.or (local.get $mv)
        (i64.xor (i64.or (local.get $xh) (local.get $pv)) (i64.const -1))))
      (local.set $mh (i64.and (local.get $pv) (local.get $xh)))
      (local.set $score (i64.sub
        (i64.add (local.get $score) (i64.shr_u (local.get $ph) (i64.const 63)))
        (i64.shr_u (local.get $mh) (i64.const 63))))
      (local.set $ph (i64.or (i64.shl (local.get $ph) (i64.const 1)) (i64.const 1)))
      (local.set $pv (i64.or (i64.shl (local.get $mh) (i64.const 1))
        (i64.xor (i64.or (local.get $eq) (local.get $ph)) (i64.const -1))))
      (local.set $mv (i64.and (local.get $ph) (local.get $eq)))
      (local.set $pb (i32.add (local.get $pb) (i32.const 1)))
      (br_if $l (i32.ne (local.get $pb) (local.get $end))))
    (local.set $i (i32.const 0))
    (loop $c
      (i64.store offset=0x2000
        (i32.shl (i32.load8_u (i32.add (local.get $pa) (local.get $i))) (i32.const 3))
        (i64.const 0))
      (local.set $i (i32.add (local.get $i) (i32.const 1)))
      (br_if $c (i32.lt_u (local.get $i) (local.get $m))))
    (local.get $score))

  (func (export "edit_distance") (param $pa i32) (param $m i32) (param $pb i32) (param $n i32) (result i64)
    (local $i i32) (local $d i32) (local $e i32) (local $r i32)
    ;; make A the shorter text
    (if (i32.gt_u (local.get $m) (local.get $n))
      (then
        (local.set $i (local.get $pa))
        (local.set $pa (local.get $pb))
        (local.set $pb (local.get $i))
        (local.set $i (local.get $m))
        (local.set $m (local.get $n))
        (local.set $n (local.get $i))))
    ;; strip common prefix
    (block $d1
      (loop $l1
        (br_if $d1 (i32.lt_u (local.get $m) (i32.const 8)))
        (br_if $d1 (i64.ne (i64.load align=1 (local.get $pa)) (i64.load align=1 (local.get $pb))))
        (local.set $pa (i32.add (local.get $pa) (i32.const 8)))
        (local.set $pb (i32.add (local.get $pb) (i32.const 8)))
        (local.set $m (i32.sub (local.get $m) (i32.const 8)))
        (local.set $n (i32.sub (local.get $n) (i32.const 8)))
        (br $l1)))
    (block $d2
      (loop $l2
        (br_if $d2 (i32.eqz (local.get $m)))
        (br_if $d2 (i32.ne (i32.load8_u (local.get $pa)) (i32.load8_u (local.get $pb))))
        (local.set $pa (i32.add (local.get $pa) (i32.const 1)))
        (local.set $pb (i32.add (local.get $pb) (i32.const 1)))
        (local.set $m (i32.sub (local.get $m) (i32.const 1)))
        (local.set $n (i32.sub (local.get $n) (i32.const 1)))
        (br $l2)))
    ;; strip common suffix
    (block $d3
      (loop $l3
        (br_if $d3 (i32.lt_u (local.get $m) (i32.const 8)))
        (br_if $d3 (i64.ne
          (i64.load align=1 (i32.sub (i32.add (local.get $pa) (local.get $m)) (i32.const 8)))
          (i64.load align=1 (i32.sub (i32.add (local.get $pb) (local.get $n)) (i32.const 8)))))
        (local.set $m (i32.sub (local.get $m) (i32.const 8)))
        (local.set $n (i32.sub (local.get $n) (i32.const 8)))
        (br $l3)))
    (block $d4
      (loop $l4
        (br_if $d4 (i32.eqz (local.get $m)))
        (br_if $d4 (i32.ne
          (i32.load8_u (i32.sub (i32.add (local.get $pa) (local.get $m)) (i32.const 1)))
          (i32.load8_u (i32.sub (i32.add (local.get $pb) (local.get $n)) (i32.const 1)))))
        (local.set $m (i32.sub (local.get $m) (i32.const 1)))
        (local.set $n (i32.sub (local.get $n) (i32.const 1)))
        (br $l4)))
    (if (i32.eqz (local.get $m))
      (then (return (i64.extend_i32_u (local.get $n)))))
    (if (i32.le_u (local.get $m) (i32.const 64))
      (then (return (call $small (local.get $pa) (local.get $m) (local.get $pb) (local.get $n)))))
    ;; scaled copy of the longer text
    (local.set $i (i32.const 0))
    (block $d5
      (loop $l5
        (br_if $d5 (i32.gt_u (i32.add (local.get $i) (i32.const 8)) (local.get $n)))
        (v128.store offset=0x70842 align=1 (i32.shl (local.get $i) (i32.const 1))
          (i16x8.shl (v128.load8x8_u align=1 (i32.add (local.get $pb) (local.get $i)))
            (i32.const 5)))
        (local.set $i (i32.add (local.get $i) (i32.const 8)))
        (br $l5)))
    (block $d6
      (loop $l6
        (br_if $d6 (i32.ge_u (local.get $i) (local.get $n)))
        (i32.store16 offset=0x70842 (i32.shl (local.get $i) (i32.const 1))
          (i32.shl (i32.load8_u (i32.add (local.get $pb) (local.get $i))) (i32.const 5)))
        (local.set $i (i32.add (local.get $i) (i32.const 1)))
        (br $l6)))
    (local.set $d (i32.sub (local.get $n) (local.get $m)))
    ;; try a narrow band first when it is cheap
    (local.set $e (i32.add (i32.const 64) (i32.shr_u (local.get $m) (i32.const 6))))
    (if (i32.lt_u
          (i32.add (i32.add (local.get $d) (i32.const 256)) (i32.shl (local.get $e) (i32.const 1)))
          (i32.shr_u (local.get $n) (i32.const 2)))
      (then
        (local.set $r (call $pass (local.get $pa) (local.get $m) (local.get $n) (local.get $e)))
        (if (i32.le_s (local.get $r)
              (i32.add (i32.add (local.get $d) (i32.const 1)) (i32.shl (local.get $e) (i32.const 1))))
          (then (return (i64.extend_i32_u (local.get $r)))))
        ;; r is an upper bound on the distance
        (local.set $e (i32.shr_u (i32.sub (local.get $r) (local.get $d)) (i32.const 1)))
        (if (i32.gt_u (local.get $e) (i32.shr_u (local.get $m) (i32.const 1)))
          (then (local.set $e (i32.shr_u (local.get $m) (i32.const 1))))))
      (else
        (local.set $e (i32.shr_u (local.get $m) (i32.const 1)))))
    (i64.extend_i32_u
      (call $pass (local.get $pa) (local.get $m) (local.get $n) (local.get $e))))
)