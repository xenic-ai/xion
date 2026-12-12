(module
  (memory (export "memory") 16)
  (global $basePage (mut i32) (i32.const 0))
  (global $capPages (mut i32) (i32.const 16))

  ;; make sure the stack region has at least $need pages
  (func $reserve (param $need i32)
    (local $r i32)
    (if (i32.eq (memory.size) (i32.add (global.get $basePage) (global.get $capPages)))
      (then
        (if (i32.eq (memory.grow (i32.sub (local.get $need) (global.get $capPages))) (i32.const -1))
          (then (unreachable))))
      (else
        (local.set $r (memory.grow (local.get $need)))
        (if (i32.eq (local.get $r) (i32.const -1)) (then (unreachable)))
        (global.set $basePage (local.get $r))))
    (global.set $capPages (local.get $need)))

  (func (export "balanced") (param $p i32) (param $rem i32) (result i64)
    (local $q i32) (local $s i32) (local $sp i32) (local $err i32)
    (local $c i32) (local $close i32) (local $need i32)
    (local $m i64) (local $keep i64)
    (local $a v128) (local $b v128) (local $d v128) (local $e v128)

    (if (i32.eqz (local.get $rem)) (then (return (i64.const 1))))

    ;; depth never exceeds n/2 + 64 thanks to the per-block depth check
    (local.set $need
      (i32.shr_u
        (i32.add (i32.shr_u (local.get $rem) (i32.const 1)) (i32.const 65791))
        (i32.const 16)))
    (if (i32.gt_u (local.get $need) (global.get $capPages))
      (then (call $reserve (local.get $need))))

    (local.set $s
      (i32.add (i32.shl (global.get $basePage) (i32.const 16)) (i32.const 128)))
    (local.set $sp (local.get $s))
    ;; sentinel below the stack: matches no bracket kind
    (i32.store8 (i32.sub (local.get $s) (i32.const 1)) (i32.const 0))

    (loop $blocks
      (if (i32.ge_u (local.get $rem) (i32.const 64))
        (then
          (local.set $q (local.get $p))
          (local.set $keep (i64.const -1))
          (local.set $p (i32.add (local.get $p) (i32.const 64)))
          (local.set $rem (i32.sub (local.get $rem) (i32.const 64))))
        (else
          ;; last partial block: load the 64 bytes ending at the text end
          ;; (safe, since arguments lie above the initial pages)
          (local.set $q
            (i32.sub (i32.add (local.get $p) (local.get $rem)) (i32.const 64)))
          (local.set $keep
            (i64.shl (i64.const -1)
              (i64.extend_i32_u (i32.sub (i32.const 64) (local.get $rem)))))
          (local.set $rem (i32.const 0))))

      (local.set $a (v128.load align=1 (local.get $q)))
      (local.set $b (v128.load offset=16 align=1 (local.get $q)))
      (local.set $d (v128.load offset=32 align=1 (local.get $q)))
      (local.set $e (v128.load offset=48 align=1 (local.get $q)))

      (local.set $a
        (v128.or
          (i8x16.eq (v128.and (local.get $a) (i32x4.splat (i32.const 0xFEFEFEFE))) (i32x4.splat (i32.const 0x28282828)))
          (v128.or
            (i8x16.eq (v128.and (local.get $a) (i32x4.splat (i32.const 0xDFDFDFDF))) (i32x4.splat (i32.const 0x5B5B5B5B)))
            (i8x16.eq (v128.and (local.get $a) (i32x4.splat (i32.const 0xDFDFDFDF))) (i32x4.splat (i32.const 0x5D5D5D5D))))))
      (local.set $b
        (v128.or
          (i8x16.eq (v128.and (local.get $b) (i32x4.splat (i32.const 0xFEFEFEFE))) (i32x4.splat (i32.const 0x28282828)))
          (v128.or
            (i8x16.eq (v128.and (local.get $b) (i32x4.splat (i32.const 0xDFDFDFDF))) (i32x4.splat (i32.const 0x5B5B5B5B)))
            (i8x16.eq (v128.and (local.get $b) (i32x4.splat (i32.const 0xDFDFDFDF))) (i32x4.splat (i32.const 0x5D5D5D5D))))))
      (local.set $d
        (v128.or
          (i8x16.eq (v128.and (local.get $d) (i32x4.splat (i32.const 0xFEFEFEFE))) (i32x4.splat (i32.const 0x28282828)))
          (v128.or
            (i8x16.eq (v128.and (local.get $d) (i32x4.splat (i32.const 0xDFDFDFDF))) (i32x4.splat (i32.const 0x5B5B5B5B)))
            (i8x16.eq (v128.and (local.get $d) (i32x4.splat (i32.const 0xDFDFDFDF))) (i32x4.splat (i32.const 0x5D5D5D5D))))))
      (local.set $e
        (v128.or
          (i8x16.eq (v128.and (local.get $e) (i32x4.splat (i32.const 0xFEFEFEFE))) (i32x4.splat (i32.const 0x28282828)))
          (v128.or
            (i8x16.eq (v128.and (local.get $e) (i32x4.splat (i32.const 0xDFDFDFDF))) (i32x4.splat (i32.const 0x5B5B5B5B)))
            (i8x16.eq (v128.and (local.get $e) (i32x4.splat (i32.const 0xDFDFDFDF))) (i32x4.splat (i32.const 0x5D5D5D5D))))))

      (if (v128.any_true
            (v128.or
              (v128.or (local.get $a) (local.get $b))
              (v128.or (local.get $d) (local.get $e))))
        (then
          (local.set $m
            (i64.and
              (local.get $keep)
              (i64.or
                (i64.or
                  (i64.extend_i32_u (i8x16.bitmask (local.get $a)))
                  (i64.shl (i64.extend_i32_u (i8x16.bitmask (local.get $b))) (i64.const 16)))
                (i64.or
                  (i64.shl (i64.extend_i32_u (i8x16.bitmask (local.get $d))) (i64.const 32))
                  (i64.shl (i64.extend_i32_u (i8x16.bitmask (local.get $e))) (i64.const 48))))))
          (if (i64.ne (local.get $m) (i64.const 0))
            (then
              (loop $bits
                (local.set $c
                  (i32.load8_u
                    (i32.add (local.get $q) (i32.wrap_i64 (i64.ctz (local.get $m))))))
                ;; bit 1 of c+1 is set exactly for closing brackets
                (local.set $close
                  (i32.and
                    (i32.shr_u (i32.add (local.get $c) (i32.const 1)) (i32.const 1))
                    (i32.const 1)))
                ;; kind: 1 round, 2 square, 3 curly
                (local.set $c (i32.shr_u (local.get $c) (i32.const 5)))
                (local.set $err
                  (i32.or (local.get $err)
                    (i32.and
                      (i32.xor
                        (i32.load8_u (i32.sub (local.get $sp) (i32.const 1)))
                        (local.get $c))
                      (i32.sub (i32.const 0) (local.get $close)))))
                (i32.store8 (local.get $sp) (local.get $c))
                (local.set $sp
                  (i32.sub
                    (i32.add (local.get $sp) (i32.const 1))
                    (i32.shl (local.get $close) (i32.const 1))))
                (br_if $bits
                  (i64.ne
                    (local.tee $m
                      (i64.and (local.get $m) (i64.sub (local.get $m) (i64.const 1))))
                    (i64.const 0))))
              (if (local.get $err) (then (return (i64.const 0))))
              ;; more open brackets than bytes left: cannot be closed
              (if (i32.gt_u (i32.sub (local.get $sp) (local.get $s)) (local.get $rem))
                (then (return (i64.const 0))))))))

      (br_if $blocks (local.get $rem)))

    (i64.extend_i32_u (i32.eq (local.get $sp) (local.get $s))))
)