(module
  (memory (export "memory") 16)

  ;; transforms 16 bytes; $s = splat(shift), $h = splat(-103 - shift)
  (func $rot (param $v v128) (param $s v128) (param $h v128) (result v128)
    (local $l v128)
    (local.set $l
      (i8x16.add
        (v128.or (local.get $v) (v128.const i32x4 0x20202020 0x20202020 0x20202020 0x20202020))
        (v128.const i32x4 0x1f1f1f1f 0x1f1f1f1f 0x1f1f1f1f 0x1f1f1f1f)))
    (i8x16.add
      (local.get $v)
      (v128.and
        (i8x16.lt_s (local.get $l) (i8x16.splat (i32.const -102)))
        (i8x16.sub
          (local.get $s)
          (v128.and
            (i8x16.gt_s (local.get $l) (local.get $h))
            (i8x16.splat (i32.const 26)))))))

  (func (export "caesar") (param $p i32) (param $n i32) (param $shift i64) (result i64)
    (local $k i32) (local $r i32) (local $q i32) (local $m i32)
    (local $s v128) (local $h v128) (local $tail v128)
    (local $c20 v128) (local $c1f v128) (local $lim v128) (local $c26 v128)
    (local $a v128) (local $b v128) (local $c v128) (local $d v128)
    (local $la v128) (local $lb v128) (local $lc v128) (local $ld v128)

    ;; normalize the shift to 0..25
    (local.set $k (i32.wrap_i64 (i64.rem_s (local.get $shift) (i64.const 26))))
    (local.set $k
      (i32.add (local.get $k)
        (i32.and (i32.shr_s (local.get $k) (i32.const 31)) (i32.const 26))))
    (if (i32.or (i32.eqz (local.get $k)) (i32.eqz (local.get $n)))
      (then (return (i64.const 0))))
    (local.set $s (i8x16.splat (local.get $k)))
    (local.set $h (i8x16.splat (i32.sub (i32.const -103) (local.get $k))))

    (if (i32.lt_u (local.get $n) (i32.const 16))
      (then
        (if (i32.ge_u (local.get $n) (i32.const 8))
          (then
            (local.set $q (i32.sub (i32.add (local.get $p) (local.get $n)) (i32.const 8)))
            (local.set $a
              (call $rot
                (v128.load64_lane 1 (local.get $q) (v128.load64_zero (local.get $p)))
                (local.get $s) (local.get $h)))
            (v128.store64_lane 0 (local.get $p) (local.get $a))
            (v128.store64_lane 1 (local.get $q) (local.get $a))
            (return (i64.const 0))))
        (if (i32.ge_u (local.get $n) (i32.const 4))
          (then
            (local.set $q (i32.sub (i32.add (local.get $p) (local.get $n)) (i32.const 4)))
            (local.set $a
              (call $rot
                (v128.load32_lane 1 (local.get $q) (v128.load32_zero (local.get $p)))
                (local.get $s) (local.get $h)))
            (v128.store32_lane 0 (local.get $p) (local.get $a))
            (v128.store32_lane 1 (local.get $q) (local.get $a))
            (return (i64.const 0))))
        ;; 1..3 bytes: first, middle, last
        (local.set $m (i32.add (local.get $p) (i32.shr_u (local.get $n) (i32.const 1))))
        (local.set $q (i32.sub (i32.add (local.get $p) (local.get $n)) (i32.const 1)))
        (local.set $a
          (call $rot
            (v128.load8_lane 2 (local.get $q)
              (v128.load8_lane 1 (local.get $m)
                (v128.load8_splat (local.get $p))))
            (local.get $s) (local.get $h)))
        (v128.store8_lane 0 (local.get $p) (local.get $a))
        (v128.store8_lane 1 (local.get $m) (local.get $a))
        (v128.store8_lane 2 (local.get $q) (local.get $a))
        (return (i64.const 0))))

    ;; n >= 16: transform the last 16 bytes up front, store them at the end
    (local.set $r (i32.sub (local.get $n) (i32.const 16)))
    (local.set $q (i32.add (local.get $p) (local.get $r)))
    (local.set $tail
      (call $rot (v128.load (local.get $q)) (local.get $s) (local.get $h)))

    (local.set $c20 (i8x16.splat (i32.const 0x20)))
    (local.set $c1f (i8x16.splat (i32.const 0x1f)))
    (local.set $lim (i8x16.splat (i32.const -102)))
    (local.set $c26 (i8x16.splat (i32.const 26)))

    (if (i32.ge_u (local.get $r) (i32.const 64))
      (then
        (loop $big
          (local.set $a (v128.load (local.get $p)))
          (local.set $b (v128.load offset=16 (local.get $p)))
          (local.set $c (v128.load offset=32 (local.get $p)))
          (local.set $d (v128.load offset=48 (local.get $p)))
          (local.set $la (i8x16.add (v128.or (local.get $a) (local.get $c20)) (local.get $c1f)))
          (local.set $lb (i8x16.add (v128.or (local.get $b) (local.get $c20)) (local.get $c1f)))
          (local.set $lc (i8x16.add (v128.or (local.get $c) (local.get $c20)) (local.get $c1f)))
          (local.set $ld (i8x16.add (v128.or (local.get $d) (local.get $c20)) (local.get $c1f)))
          (v128.store (local.get $p)
            (i8x16.add (local.get $a)
              (v128.and
                (i8x16.lt_s (local.get $la) (local.get $lim))
                (i8x16.sub (local.get $s)
                  (v128.and (i8x16.gt_s (local.get $la) (local.get $h)) (local.get $c26))))))
          (v128.store offset=16 (local.get $p)
            (i8x16.add (local.get $b)
              (v128.and
                (i8x16.lt_s (local.get $lb) (local.get $lim))
                (i8x16.sub (local.get $s)
                  (v128.and (i8x16.gt_s (local.get $lb) (local.get $h)) (local.get $c26))))))
          (v128.store offset=32 (local.get $p)
            (i8x16.add (local.get $c)
              (v128.and
                (i8x16.lt_s (local.get $lc) (local.get $lim))
                (i8x16.sub (local.get $s)
                  (v128.and (i8x16.gt_s (local.get $lc) (local.get $h)) (local.get $c26))))))
          (v128.store offset=48 (local.get $p)
            (i8x16.add (local.get $d)
              (v128.and
                (i8x16.lt_s (local.get $ld) (local.get $lim))
                (i8x16.sub (local.get $s)
                  (v128.and (i8x16.gt_s (local.get $ld) (local.get $h)) (local.get $c26))))))
          (local.set $p (i32.add (local.get $p) (i32.const 64)))
          (local.set $r (i32.sub (local.get $r) (i32.const 64)))
          (br_if $big (i32.ge_u (local.get $r) (i32.const 64))))))

    (if (local.get $r)
      (then
        (loop $small
          (local.set $a (v128.load (local.get $p)))
          (local.set $la (i8x16.add (v128.or (local.get $a) (local.get $c20)) (local.get $c1f)))
          (v128.store (local.get $p)
            (i8x16.add (local.get $a)
              (v128.and
                (i8x16.lt_s (local.get $la) (local.get $lim))
                (i8x16.sub (local.get $s)
                  (v128.and (i8x16.gt_s (local.get $la) (local.get $h)) (local.get $c26))))))
          (local.set $p (i32.add (local.get $p) (i32.const 16)))
          (local.set $r (i32.sub (local.get $r) (i32.const 16)))
          (br_if $small (i32.gt_s (local.get $r) (i32.const 0))))))

    (v128.store (local.get $q) (local.get $tail))
    (i64.const 0))
)