(module
  (memory (export "memory") 16)
  (global $fold (mut i32) (i32.const 0))

  ;; memory layout:
  ;; 0..16384       slicing tables T0..T15
  ;; 16384..17584   folding history (1200 bytes)
  ;; 17584..33968   folded chunk
  ;; 40960..42160   folded remainder

  (func $init
    (local $i i32) (local $j i32) (local $v i32) (local $acc i32)
    (loop $a
      (local.set $v (local.get $i))
      (local.set $j (i32.const 8))
      (loop $b
        (local.set $v
          (i32.xor
            (i32.shr_u (local.get $v) (i32.const 1))
            (i32.and (i32.const 0xEDB88320)
              (i32.sub (i32.const 0) (i32.and (local.get $v) (i32.const 1))))))
        (br_if $b (local.tee $j (i32.sub (local.get $j) (i32.const 1)))))
      (i32.store (i32.shl (local.get $i) (i32.const 2)) (local.get $v))
      (br_if $a (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 256))))
    (local.set $i (i32.const 0))
    (loop $c
      (local.set $v (i32.load (local.get $i)))
      (i32.store offset=1024 (local.get $i)
        (i32.xor
          (i32.shr_u (local.get $v) (i32.const 8))
          (i32.load (i32.shl (i32.and (local.get $v) (i32.const 255)) (i32.const 2)))))
      (br_if $c (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 4))) (i32.const 15360))))
    ;; confirm x^300 + x^155 + x^117 + x^89 + 1 is a multiple of the CRC polynomial
    (local.set $v (i32.const 0x80000000))
    (local.set $i (i32.const 0))
    (loop $d
      (if (i32.or
            (i32.or
              (i32.or (i32.eqz (local.get $i)) (i32.eq (local.get $i) (i32.const 89)))
              (i32.or (i32.eq (local.get $i) (i32.const 117)) (i32.eq (local.get $i) (i32.const 155))))
            (i32.eq (local.get $i) (i32.const 300)))
        (then (local.set $acc (i32.xor (local.get $acc) (local.get $v)))))
      (local.set $v
        (i32.xor
          (i32.shr_u (local.get $v) (i32.const 1))
          (i32.and (i32.const 0xEDB88320)
            (i32.sub (i32.const 0) (i32.and (local.get $v) (i32.const 1))))))
      (br_if $d (i32.le_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 300))))
    (global.set $fold (i32.eqz (local.get $acc))))
  (start $init)

  ;; table driven update, 16 bytes per step
  (func $update (param $crc i32) (param $p i32) (param $len i32) (result i32)
    (local $a i32) (local $b i32) (local $c i32) (local $d i32)
    (if (i32.ge_u (local.get $len) (i32.const 16))
      (then
        (loop $l
          (local.set $a (i32.xor (local.get $crc) (i32.load (local.get $p))))
          (local.set $b (i32.load offset=4 (local.get $p)))
          (local.set $c (i32.load offset=8 (local.get $p)))
          (local.set $d (i32.load offset=12 (local.get $p)))
          (i32.load offset=0 (i32.and (i32.shr_u (local.get $d) (i32.const 22)) (i32.const 1020)))
          (i32.load offset=1024 (i32.and (i32.shr_u (local.get $d) (i32.const 14)) (i32.const 1020)))
          i32.xor
          (i32.load offset=2048 (i32.and (i32.shr_u (local.get $d) (i32.const 6)) (i32.const 1020)))
          i32.xor
          (i32.load offset=3072 (i32.and (i32.shl (local.get $d) (i32.const 2)) (i32.const 1020)))
          i32.xor
          (i32.load offset=4096 (i32.and (i32.shr_u (local.get $c) (i32.const 22)) (i32.const 1020)))
          i32.xor
          (i32.load offset=5120 (i32.and (i32.shr_u (local.get $c) (i32.const 14)) (i32.const 1020)))
          i32.xor
          (i32.load offset=6144 (i32.and (i32.shr_u (local.get $c) (i32.const 6)) (i32.const 1020)))
          i32.xor
          (i32.load offset=7168 (i32.and (i32.shl (local.get $c) (i32.const 2)) (i32.const 1020)))
          i32.xor
          (i32.load offset=8192 (i32.and (i32.shr_u (local.get $b) (i32.const 22)) (i32.const 1020)))
          i32.xor
          (i32.load offset=9216 (i32.and (i32.shr_u (local.get $b) (i32.const 14)) (i32.const 1020)))
          i32.xor
          (i32.load offset=10240 (i32.and (i32.shr_u (local.get $b) (i32.const 6)) (i32.const 1020)))
          i32.xor
          (i32.load offset=11264 (i32.and (i32.shl (local.get $b) (i32.const 2)) (i32.const 1020)))
          i32.xor
          (i32.xor
            (i32.xor
              (i32.load offset=12288 (i32.and (i32.shr_u (local.get $a) (i32.const 22)) (i32.const 1020)))
              (i32.load offset=13312 (i32.and (i32.shr_u (local.get $a) (i32.const 14)) (i32.const 1020))))
            (i32.xor
              (i32.load offset=14336 (i32.and (i32.shr_u (local.get $a) (i32.const 6)) (i32.const 1020)))
              (i32.load offset=15360 (i32.and (i32.shl (local.get $a) (i32.const 2)) (i32.const 1020)))))
          i32.xor
          local.set $crc
          (local.set $p (i32.add (local.get $p) (i32.const 16)))
          (br_if $l (i32.ge_u
            (local.tee $len (i32.sub (local.get $len) (i32.const 16)))
            (i32.const 16))))))
    (if (i32.ge_u (local.get $len) (i32.const 4))
      (then
        (loop $m
          (local.set $a (i32.xor (local.get $crc) (i32.load (local.get $p))))
          (local.set $crc
            (i32.xor
              (i32.xor
                (i32.load offset=0 (i32.and (i32.shr_u (local.get $a) (i32.const 22)) (i32.const 1020)))
                (i32.load offset=1024 (i32.and (i32.shr_u (local.get $a) (i32.const 14)) (i32.const 1020))))
              (i32.xor
                (i32.load offset=2048 (i32.and (i32.shr_u (local.get $a) (i32.const 6)) (i32.const 1020)))
                (i32.load offset=3072 (i32.and (i32.shl (local.get $a) (i32.const 2)) (i32.const 1020))))))
          (local.set $p (i32.add (local.get $p) (i32.const 4)))
          (br_if $m (i32.ge_u
            (local.tee $len (i32.sub (local.get $len) (i32.const 4)))
            (i32.const 4))))))
    (if (local.get $len)
      (then
        (loop $n
          (local.set $crc
            (i32.xor
              (i32.shr_u (local.get $crc) (i32.const 8))
              (i32.load
                (i32.shl
                  (i32.and
                    (i32.xor (local.get $crc) (i32.load8_u (local.get $p)))
                    (i32.const 255))
                  (i32.const 2)))))
          (local.set $p (i32.add (local.get $p) (i32.const 1)))
          (br_if $n (local.tee $len (i32.sub (local.get $len) (i32.const 1)))))))
    (local.get $crc))

  (func (export "crc32") (param $p i32) (param $len i32) (result i64)
    (local $crc i32) (local $f i32) (local $n i32) (local $q i32) (local $end i32)
    (local.set $crc (i32.const -1))
    (if (i32.and (global.get $fold) (i32.ge_u (local.get $len) (i32.const 2048)))
      (then
        ;; empty history, with the initial CRC value injected into the first word
        (memory.fill (i32.const 16384) (i32.const 0) (i32.const 1200))
        (i32.store (i32.const 16384) (i32.const -1))
        (local.set $f (i32.and (i32.sub (local.get $len) (i32.const 1200)) (i32.const -64)))
        (local.set $len (i32.sub (i32.sub (local.get $len) (local.get $f)) (i32.const 1200)))
        (loop $chunk
          (local.set $n
            (select (local.get $f) (i32.const 16384)
              (i32.lt_u (local.get $f) (i32.const 16384))))
          (local.set $q (i32.const 16384))
          (local.set $end (i32.add (i32.const 16384) (local.get $n)))
          (loop $l
            (v128.store offset=1200 (local.get $q)
              (v128.xor
                (v128.xor
                  (v128.xor (v128.load align=1 (local.get $p)) (v128.load (local.get $q)))
                  (v128.xor (v128.load offset=356 align=4 (local.get $q)) (v128.load offset=468 align=4 (local.get $q))))
                (v128.load offset=620 align=4 (local.get $q))))
            (v128.store offset=1216 (local.get $q)
              (v128.xor
                (v128.xor
                  (v128.xor (v128.load offset=16 align=1 (local.get $p)) (v128.load offset=16 (local.get $q)))
                  (v128.xor (v128.load offset=372 align=4 (local.get $q)) (v128.load offset=484 align=4 (local.get $q))))
                (v128.load offset=636 align=4 (local.get $q))))
            (v128.store offset=1232 (local.get $q)
              (v128.xor
                (v128.xor
                  (v128.xor (v128.load offset=32 align=1 (local.get $p)) (v128.load offset=32 (local.get $q)))
                  (v128.xor (v128.load offset=388 align=4 (local.get $q)) (v128.load offset=500 align=4 (local.get $q))))
                (v128.load offset=652 align=4 (local.get $q))))
            (v128.store offset=1248 (local.get $q)
              (v128.xor
                (v128.xor
                  (v128.xor (v128.load offset=48 align=1 (local.get $p)) (v128.load offset=48 (local.get $q)))
                  (v128.xor (v128.load offset=404 align=4 (local.get $q)) (v128.load offset=516 align=4 (local.get $q))))
                (v128.load offset=668 align=4 (local.get $q))))
            (local.set $p (i32.add (local.get $p) (i32.const 64)))
            (br_if $l (i32.lt_u
              (local.tee $q (i32.add (local.get $q) (i32.const 64)))
              (local.get $end))))
          ;; keep the last 1200 folded bytes as history
          (memory.copy (i32.const 16384) (local.get $end) (i32.const 1200))
          (br_if $chunk (local.tee $f (i32.sub (local.get $f) (local.get $n)))))
        ;; fold the history into the next 1200 message bytes
        (memory.fill (i32.const 17584) (i32.const 0) (i32.const 1200))
        (local.set $q (i32.const 16384))
        (loop $t
          (v128.store offset=24576 (local.get $q)
            (v128.xor
              (v128.xor
                (v128.xor (v128.load align=1 (local.get $p)) (v128.load (local.get $q)))
                (v128.xor (v128.load offset=356 align=4 (local.get $q)) (v128.load offset=468 align=4 (local.get $q))))
              (v128.load offset=620 align=4 (local.get $q))))
          (local.set $p (i32.add (local.get $p) (i32.const 16)))
          (br_if $t (i32.lt_u
            (local.tee $q (i32.add (local.get $q) (i32.const 16)))
            (i32.const 17584))))
        (local.set $crc (call $update (i32.const 0) (i32.const 40960) (i32.const 1200)))))
    (i64.extend_i32_u
      (i32.xor
        (call $update (local.get $crc) (local.get $p) (local.get $len))
        (i32.const -1))))
)