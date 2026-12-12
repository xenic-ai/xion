(module
  (memory (export "memory") 16)
  (func (export "sum_list") (param $p i32) (param $n i32) (result i64)
    (local $a v128) (local $b v128) (local $c v128) (local $d v128)
    (local $s i64)
    (if (i32.le_s (local.get $n) (i32.const 0))
      (then (return (i64.const 0))))
    (if (i32.ge_u (local.get $n) (i32.const 8))
      (then
        (loop $l
          (local.set $a (i64x2.add (local.get $a) (v128.load (local.get $p))))
          (local.set $b (i64x2.add (local.get $b) (v128.load offset=16 (local.get $p))))
          (local.set $c (i64x2.add (local.get $c) (v128.load offset=32 (local.get $p))))
          (local.set $d (i64x2.add (local.get $d) (v128.load offset=48 (local.get $p))))
          (local.set $p (i32.add (local.get $p) (i32.const 64)))
          (local.set $n (i32.sub (local.get $n) (i32.const 8)))
          (br_if $l (i32.ge_u (local.get $n) (i32.const 8))))
        (local.set $a
          (i64x2.add
            (i64x2.add (local.get $a) (local.get $b))
            (i64x2.add (local.get $c) (local.get $d))))
        (local.set $s
          (i64.add
            (i64x2.extract_lane 0 (local.get $a))
            (i64x2.extract_lane 1 (local.get $a))))))
    (if (local.get $n)
      (then
        (loop $t
          (local.set $s (i64.add (local.get $s) (i64.load (local.get $p))))
          (local.set $p (i32.add (local.get $p) (i32.const 8)))
          (br_if $t (local.tee $n (i32.sub (local.get $n) (i32.const 1)))))))
    (local.get $s)))