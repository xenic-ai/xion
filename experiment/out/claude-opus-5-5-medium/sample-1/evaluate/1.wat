(module
  (memory (export "memory") 16)
  ;; Stack region: starts as the initial pages, moves to a grown region only
  ;; when the nesting is too deep. It is kept for later calls.
  (global $base (mut i32) (i32.const 0))
  (global $cap (mut i32) (i32.const 1048576))

  ;; Doubles the stack, keeps its contents, returns the new stack pointer.
  (func $grow_stack (result i32)
    (local $old i32) (local $new i32)
    (local.set $old (global.get $cap))
    (local.set $new
      (memory.grow (i32.shr_u (local.get $old) (i32.const 15))))
    (if (i32.eq (local.get $new) (i32.const -1))
      (then (unreachable)))
    (local.set $new (i32.shl (local.get $new) (i32.const 16)))
    (memory.copy (local.get $new) (global.get $base) (local.get $old))
    (global.set $base (local.get $new))
    (global.set $cap (i32.shl (local.get $old) (i32.const 1)))
    (i32.add (local.get $new) (local.get $old)))

  (func (export "evaluate") (param $p i32) (param $len i32) (result i64)
    (local $end i32) (local $c i32) (local $d i32)
    (local $sp i32) (local $lim i32) (local $star i32)
    (local $sum i64) (local $mul i64) (local $v i64) (local $t i64)
    (local.set $end (i32.add (local.get $p) (local.get $len)))
    (local.set $sp (global.get $base))
    (local.set $lim (i32.add (local.get $sp) (global.get $cap)))
    (local.set $mul (i64.const 1))
    (block $done
      (loop $operand
        (br_if $done (i32.eq (local.get $p) (local.get $end)))
        (local.set $c (i32.load8_u (local.get $p)))
        (local.set $p (i32.add (local.get $p) (i32.const 1)))
        (br_if $operand (i32.le_u (local.get $c) (i32.const 32)))
        (local.set $d (i32.sub (local.get $c) (i32.const 48)))
        (if (i32.ge_u (local.get $d) (i32.const 10))
          (then
            (if (i32.eq (local.get $c) (i32.const 40))
              (then
                (if (i32.eq (local.get $sp) (local.get $lim))
                  (then
                    (local.set $sp (call $grow_stack))
                    (local.set $lim
                      (i32.add (global.get $base) (global.get $cap)))))
                (i64.store (local.get $sp) (local.get $sum))
                (i64.store offset=8 (local.get $sp) (local.get $mul))
                (local.set $sp (i32.add (local.get $sp) (i32.const 16)))
                (local.set $sum (i64.const 0))
                (local.set $mul (i64.const 1)))
              (else
                (if (i32.eq (local.get $c) (i32.const 45))
                  (then
                    (local.set $mul
                      (i64.sub (i64.const 0) (local.get $mul)))))))
            (br $operand)))
        ;; number
        (local.set $v (i64.extend_i32_u (local.get $d)))
        (loop $digits
          (br_if $done (i32.eq (local.get $p) (local.get $end)))
          (local.set $c (i32.load8_u (local.get $p)))
          (local.set $p (i32.add (local.get $p) (i32.const 1)))
          (local.set $d (i32.sub (local.get $c) (i32.const 48)))
          (if (i32.lt_u (local.get $d) (i32.const 10))
            (then
              (local.set $v
                (i64.add
                  (i64.mul (local.get $v) (i64.const 10))
                  (i64.extend_i32_u (local.get $d))))
              (br $digits))))
        ;; after an operand: $c holds the current character
        (loop $operator
          (if (i32.le_u (local.get $c) (i32.const 41))
            (then
              (if (i32.eq (local.get $c) (i32.const 41))
                (then
                  (local.set $v
                    (i64.add (local.get $sum)
                      (i64.mul (local.get $mul) (local.get $v))))
                  (local.set $sp (i32.sub (local.get $sp) (i32.const 16)))
                  (local.set $sum (i64.load (local.get $sp)))
                  (local.set $mul (i64.load offset=8 (local.get $sp)))))
              (br_if $done (i32.eq (local.get $p) (local.get $end)))
              (local.set $c (i32.load8_u (local.get $p)))
              (local.set $p (i32.add (local.get $p) (i32.const 1)))
              (br $operator))))
        ;; '*', '+' or '-'
        (local.set $t (i64.mul (local.get $mul) (local.get $v)))
        (local.set $star (i32.eq (local.get $c) (i32.const 42)))
        (local.set $sum
          (i64.add (local.get $sum)
            (select (i64.const 0) (local.get $t) (local.get $star))))
        (local.set $mul
          (select
            (local.get $t)
            (i64.extend_i32_s (i32.sub (i32.const 44) (local.get $c)))
            (local.get $star)))
        (br $operand)))
    (i64.add (local.get $sum)
      (i64.mul (local.get $mul) (local.get $v)))))