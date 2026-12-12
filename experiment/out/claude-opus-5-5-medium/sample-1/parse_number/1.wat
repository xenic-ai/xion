(module
  (memory (export "memory") 16)
  (func (export "parse_number") (param $p i32) (param $n i32) (result i64)
    (local $c i32)
    (local $neg i64)
    (local $r i64)
    (local $v i64)
    (if (i32.le_s (local.get $n) (i32.const 0))
      (then (return (i64.const 0))))
    (local.set $c (i32.load8_u (local.get $p)))
    ;; '+' is 43, '-' is 45
    (if (i32.eqz (i32.and (i32.sub (local.get $c) (i32.const 43)) (i32.const -3)))
      (then
        (local.set $neg (i64.extend_i32_u (i32.eq (local.get $c) (i32.const 45))))
        (local.set $p (i32.add (local.get $p) (i32.const 1)))
        (local.set $n (i32.sub (local.get $n) (i32.const 1)))
        (if (i32.eqz (local.get $n))
          (then (return (i64.const 0))))))
    ;; eight digits at a time
    (block $tail
      (loop $chunk
        (br_if $tail (i32.lt_u (local.get $n) (i32.const 8)))
        (local.set $v (i64.load align=1 (local.get $p)))
        (if (i64.ne
              (i64.or
                (i64.and (local.get $v) (i64.const 0xF0F0F0F0F0F0F0F0))
                (i64.shr_u
                  (i64.and
                    (i64.add (local.get $v) (i64.const 0x0606060606060606))
                    (i64.const 0xF0F0F0F0F0F0F0F0))
                  (i64.const 4)))
              (i64.const 0x3333333333333333))
          (then (return (i64.const 0))))
        (local.set $v (i64.sub (local.get $v) (i64.const 0x3030303030303030)))
        (local.set $v
          (i64.add
            (i64.mul (local.get $v) (i64.const 10))
            (i64.shr_u (local.get $v) (i64.const 8))))
        (local.set $r
          (i64.add
            (i64.mul (local.get $r) (i64.const 100000000))
            (i64.shr_u
              (i64.add
                (i64.mul
                  (i64.and (local.get $v) (i64.const 0x000000FF000000FF))
                  (i64.const 0x000F424000000064))
                (i64.mul
                  (i64.and
                    (i64.shr_u (local.get $v) (i64.const 16))
                    (i64.const 0x000000FF000000FF))
                  (i64.const 0x0000271000000001)))
              (i64.const 32))))
        (local.set $p (i32.add (local.get $p) (i32.const 8)))
        (local.set $n (i32.sub (local.get $n) (i32.const 8)))
        (br $chunk)))
    ;; remaining 0 to 7 digits
    (if (local.get $n)
      (then
        (loop $byte
          (local.set $c
            (i32.sub (i32.load8_u (local.get $p)) (i32.const 48)))
          (if (i32.gt_u (local.get $c) (i32.const 9))
            (then (return (i64.const 0))))
          (local.set $r
            (i64.add
              (i64.mul (local.get $r) (i64.const 10))
              (i64.extend_i32_u (local.get $c))))
          (local.set $p (i32.add (local.get $p) (i32.const 1)))
          (br_if $byte
            (local.tee $n (i32.sub (local.get $n) (i32.const 1)))))))
    ;; conditional negate
    (i64.add
      (i64.xor
        (local.get $r)
        (i64.sub (i64.const 0) (local.get $neg)))
      (local.get $neg))))